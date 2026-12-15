//! Julia AST extractor built on `tree-sitter-julia`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall,
};

/// Extractor for Julia source files.
pub struct JuliaExtractor;

impl super::Extractor for JuliaExtractor {
    fn name(&self) -> &'static str {
        "julia"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["jl"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract modules, structs, functions, `using`/`import` statements, and calls from Julia.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_julia::LANGUAGE.into())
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

    let mut ctx = JuliaContext {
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

struct JuliaContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

impl JuliaContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str) {
        let kind = match node.kind() {
            "module_definition" => Some("module"),
            "struct_definition" | "abstract_definition" => Some("class"),
            "function_definition" | "short_function_definition" => Some("function"),
            _ => None,
        };

        if let Some(node_kind) = kind {
            if let Some(name) = first_identifier(node, self.source) {
                let line = node.start_position().row + 1;
                let loc = node_location(node);
                let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                add_contained_node(
                    self.batch,
                    code_node(id.clone(), &name, self.source_file, &loc, node_kind),
                    parent_id,
                    "contains",
                    self.source_file,
                    &loc,
                );
                register_symbol(&mut self.symbols, &name, &id);
                self.def_ids.insert((node.start_byte(), node.end_byte()), id.clone());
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
            "using_statement" | "import_statement" => {
                let line = node.start_position().row + 1;
                let text = node_text(node, self.source);
                for part in text
                    .trim_start_matches("using")
                    .trim_start_matches("import")
                    .split(',')
                {
                    let target = part.split(':').next().unwrap_or("").trim();
                    if !target.is_empty() {
                        self.batch.push_edge(import_edge(
                            &self.file_id,
                            target,
                            "imports",
                            self.source_file,
                            line,
                        ));
                    }
                }
            }
            "call_expression" => {
                if let Some(callee_node) = node.child(0) {
                    let callee = node_text(callee_node, self.source).trim();
                    if !callee.is_empty() {
                        self.calls.push(PendingCall {
                            caller: next_scope.clone(),
                            callee: callee.to_string(),
                            last_segment: last_segment(callee).to_string(),
                            line: node.start_position().row + 1,
                        });
                    }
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

fn first_identifier(node: Node<'_>, source: &str) -> Option<String> {
    if node.kind() == "identifier" {
        let txt = node_text(node, source).trim();
        if !txt.is_empty() {
            return Some(txt.to_string());
        }
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(id) = first_identifier(child, source) {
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
    fn trait_dispatch_reports_extension() {
        assert_eq!(JuliaExtractor.name(), "julia");
        assert_eq!(JuliaExtractor.extensions(), &["jl"]);
    }

    #[test]
    fn extracts_julia_functions_and_imports() {
        let src = r#"
using LinearAlgebra

struct Point
    x::Float64
end

function norm_point(p)
    sqrt(p.x)
end
"#;
        let batch = extract("src/geom.jl", src);
        assert!(batch.nodes.iter().any(|n| n.label == "Point"));
        assert!(batch.nodes.iter().any(|n| n.label == "norm_point"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "LinearAlgebra"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "sqrt"));
    }
}
