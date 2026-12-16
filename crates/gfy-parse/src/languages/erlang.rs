//! Erlang AST extractor built on `tree-sitter-erlang`.

use std::collections::{BTreeMap, BTreeSet};

use gfy_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall,
};

/// Extractor for Erlang source and header files.
pub struct ErlangExtractor;

impl super::Extractor for ErlangExtractor {
    fn name(&self) -> &'static str {
        "erlang"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["erl", "hrl"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract module attributes, functions, `-include`/`-import`, and calls from Erlang.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_erlang::LANGUAGE.into())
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

    let mut ctx = ErlangContext {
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

struct ErlangContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

impl ErlangContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str) {
        if node.kind() == "fun_decl" {
            if let Some(name) = first_atom(node, self.source) {
                let line = node.start_position().row + 1;
                let loc = node_location(node);
                let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                add_contained_node(
                    self.batch,
                    code_node(id.clone(), &name, self.source_file, &loc, "function"),
                    parent_id,
                    "contains",
                    self.source_file,
                    &loc,
                );
                register_symbol(&mut self.symbols, &name, &id);
                self.def_ids
                    .insert((node.start_byte(), node.end_byte()), id);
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
            "pp_include" | "pp_include_lib" | "import_attribute" => {
                let text = node_text(node, self.source);
                if let Some(target) = extract_quoted_or_atom(text) {
                    self.batch.push_edge(import_edge(
                        &self.file_id,
                        &target,
                        "imports",
                        self.source_file,
                        node.start_position().row + 1,
                    ));
                }
            }
            "call" => {
                if let Some(expr) = node.child_by_field_name("expr") {
                    let callee = node_text(expr, self.source).trim();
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

fn first_atom(node: Node<'_>, source: &str) -> Option<String> {
    if node.kind() == "atom" {
        let txt = node_text(node, source).trim();
        if !txt.is_empty() {
            return Some(txt.to_string());
        }
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(atom) = first_atom(child, source) {
            return Some(atom);
        }
    }
    None
}

fn extract_quoted_or_atom(text: &str) -> Option<String> {
    if let Some(start) = text.find('"') {
        if let Some(end) = text[start + 1..].find('"') {
            let val = text[start + 1..start + 1 + end].trim();
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    if let Some(start) = text.find('(') {
        if let Some(end) = text[start + 1..].find(',') {
            let val = text[start + 1..start + 1 + end].trim();
            if !val.is_empty() {
                return Some(val.to_string());
            }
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
        assert_eq!(ErlangExtractor.name(), "erlang");
        assert_eq!(ErlangExtractor.extensions(), &["erl", "hrl"]);
    }

    #[test]
    fn extracts_erlang_functions_and_includes() {
        let src = r#"
-module(math_util).
-include("defs.hrl").

add(A, B) ->
    helper(A + B).
"#;
        let batch = extract("src/math_util.erl", src);
        assert!(batch.nodes.iter().any(|n| n.label == "add"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target.contains("defs")));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "helper"));
    }
}
