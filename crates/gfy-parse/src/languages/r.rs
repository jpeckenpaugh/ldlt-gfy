//! R AST extractor built on `tree-sitter-r`.

use std::collections::{BTreeMap, BTreeSet};

use gfy_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall,
};

/// Extractor for R source files.
pub struct RExtractor;

impl super::Extractor for RExtractor {
    fn name(&self) -> &'static str {
        "r"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["r"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract function assignments, `library`/`require` imports, and calls from R.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_r::LANGUAGE.into())
        .is_err()
    {
        return ExtractionBatch::new();
    }
    let Some(tree) = parser.parse(source, None) else {
        return ExtractionBatch::new();
    };

    let mut batch = ExtractionBatch::new();
    let file_id = file_stem_id(source_file);
    batch.push_node(code_node(
        file_id.clone(),
        basename(source_file),
        source_file,
        "L1",
        "file",
    ));

    let mut ctx = RContext {
        source_file,
        source,
        batch: &mut batch,
        file_id: file_id.clone(),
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

struct RContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

impl RContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str) {
        if node.kind() == "binary_operator" {
            if let (Some(lhs), Some(rhs)) = (
                node.child_by_field_name("lhs"),
                node.child_by_field_name("rhs"),
            ) {
                if rhs.kind() == "function_definition" && lhs.kind() == "identifier" {
                    let name = node_text(lhs, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[parent_id, name]), line);
                        add_contained_node(
                            self.batch,
                            code_node(id.clone(), name, self.source_file, &loc, "function"),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                        register_symbol(&mut self.symbols, name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        let mut cursor = rhs.walk();
                        for child in rhs.children(&mut cursor) {
                            self.collect_defs(child, &id);
                        }
                        return;
                    }
                }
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

        if node.kind() == "call" {
            if let Some(func_node) = node.child_by_field_name("function") {
                let callee = node_text(func_node, self.source).trim();
                let line = node.start_position().row + 1;
                if matches!(callee, "library" | "require" | "source") {
                    if let Some(args) = node.child_by_field_name("arguments") {
                        let raw = node_text(args, self.source)
                            .trim()
                            .trim_start_matches('(')
                            .trim_end_matches(')')
                            .trim()
                            .trim_matches(|c| c == '"' || c == '\'');
                        if let Some(pkg) = raw.split(',').next() {
                            let pkg = pkg.trim().trim_matches(|c| c == '"' || c == '\'');
                            if !pkg.is_empty() {
                                self.batch.push_edge(import_edge(
                                    &self.file_id,
                                    pkg,
                                    "imports",
                                    self.source_file,
                                    line,
                                ));
                            }
                        }
                    }
                } else if !callee.is_empty() {
                    self.calls.push(PendingCall {
                        caller: next_scope.clone(),
                        callee: callee.to_string(),
                        last_segment: last_segment(callee).to_string(),
                        line,
                    });
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_calls_and_imports(child, &next_scope);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extension() {
        assert_eq!(RExtractor.name(), "r");
        assert_eq!(RExtractor.extensions(), &["r"]);
    }

    #[test]
    fn extracts_r_functions_and_imports() {
        let src = r#"
library(ggplot2)

compute <- function(x) {
  helper(x)
}
"#;
        let batch = extract("analysis/plot.R", src);
        assert!(batch.nodes.iter().any(|n| n.label == "compute"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "ggplot2"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "helper"));
    }
}
