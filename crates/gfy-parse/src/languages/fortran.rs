//! Fortran AST extractor built on `tree-sitter-fortran`.

use std::collections::{BTreeMap, BTreeSet};

use gfy_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, flush_pending, import_edge, last_segment, make_id,
    node_location, node_text, register_symbol, PendingCall,
};

/// Extractor for Fortran source files.
pub struct FortranExtractor;

impl super::Extractor for FortranExtractor {
    fn name(&self) -> &'static str {
        "fortran"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["f90", "f95", "f03"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract modules, programs, subroutines, functions, `use` statements, and calls from Fortran.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_fortran::LANGUAGE.into())
        .is_err()
    {
        return ExtractionBatch::new();
    }
    let Some(tree) = parser.parse(source, None) else {
        return ExtractionBatch::new();
    };

    let mut batch = ExtractionBatch::new();
    // Keep the extension in the file id so same-stem siblings do not collide.
    let file_id = make_id(&[source_file]);
    batch.push_node(code_node(
        file_id.clone(),
        basename(source_file),
        source_file,
        "L1",
        "file",
    ));

    let mut ctx = FortranContext {
        source_file,
        source,
        batch: &mut batch,
        symbols: BTreeMap::new(),
        def_ids: BTreeMap::new(),
        used_ids: BTreeSet::new(),
        calls: Vec::new(),
    };
    ctx.used_ids.insert(file_id.clone());
    ctx.collect_defs(tree.root_node(), &file_id);
    ctx.collect_calls_and_imports(tree.root_node(), &file_id);

    let mut batch = std::mem::take(ctx.batch);
    let symbols = ctx.symbols;
    let calls = ctx.calls;
    flush_pending(&mut batch, source_file, &symbols, calls, Vec::new());
    batch
}

struct FortranContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

impl FortranContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str) {
        let kind_and_callable = match node.kind() {
            "module" | "program" => Some(("module", false)),
            "subroutine" | "function" => Some(("function", true)),
            "derived_type_definition" => Some(("class", false)),
            _ => None,
        };

        if let Some((node_kind, callable)) = kind_and_callable {
            if let Some(name) = first_name(node, self.source).map(|n| n.to_ascii_lowercase()) {
                let line = node.start_position().row + 1;
                let loc = node_location(node);
                let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                let label = if callable {
                    format!("{name}()")
                } else {
                    name.clone()
                };
                add_contained_node(
                    self.batch,
                    code_node(id.clone(), label, self.source_file, &loc, node_kind),
                    parent_id,
                    "contains",
                    self.source_file,
                    &loc,
                );
                register_symbol(&mut self.symbols, &name, &id);
                self.def_ids
                    .insert((node.start_byte(), node.end_byte()), id.clone());
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    self.collect_defs(child, &id);
                }
                return;
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_defs(child, parent_id);
        }
    }

    fn collect_calls_and_imports(&mut self, node: Node<'_>, scope_id: &str) {
        let next_scope = self
            .def_ids
            .get(&(node.start_byte(), node.end_byte()))
            .cloned()
            .unwrap_or_else(|| scope_id.to_string());

        match node.kind() {
            "use_statement" => {
                let target = first_name(node, self.source)
                    .or_else(|| {
                        node_text(node, self.source)
                            .split_whitespace()
                            .nth(1)
                            .map(|s| s.trim_end_matches(',').to_string())
                    })
                    .map(|name| name.to_ascii_lowercase());
                if let Some(target) = target {
                    let line = node.start_position().row + 1;
                    let target_id = make_id(&[&target]);
                    if self.used_ids.insert(target_id.clone()) {
                        self.batch.push_node(code_node(
                            target_id.clone(),
                            &target,
                            self.source_file,
                            format!("L{line}"),
                            "module",
                        ));
                    }
                    self.batch.push_edge(import_edge(
                        &next_scope,
                        target_id,
                        "imports",
                        self.source_file,
                        line,
                    ));
                }
            }
            "subroutine_call" => {
                if let Some(callee) = first_name(node, self.source) {
                    let last = last_segment(&callee).to_string();
                    self.calls.push(PendingCall {
                        caller: next_scope.clone(),
                        callee,
                        last_segment: last,
                        line: node.start_position().row + 1,
                    });
                }
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_calls_and_imports(child, &next_scope);
        }
    }
}

fn first_name(node: Node<'_>, source: &str) -> Option<String> {
    if matches!(
        node.kind(),
        "name" | "identifier" | "type_name" | "module_name"
    ) {
        let txt = node_text(node, source).trim();
        if !txt.is_empty() {
            return Some(txt.to_string());
        }
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(id) = first_name(child, source) {
            return Some(id);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extensions() {
        assert_eq!(FortranExtractor.name(), "fortran");
        assert_eq!(FortranExtractor.extensions(), &["f90", "f95", "f03"]);
    }

    #[test]
    fn extracts_fortran_modules_subroutines_and_uses() {
        let src = r#"
module solver
  use math_core
contains
  subroutine step(x)
    call helper(x)
  end subroutine step
end module solver
"#;
        let batch = extract("src/solver.f90", src);
        assert!(batch.nodes.iter().any(|n| n.label == "solver"));
        assert!(batch.nodes.iter().any(|n| n.label == "step()"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "math_core"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "helper"));
    }
}
