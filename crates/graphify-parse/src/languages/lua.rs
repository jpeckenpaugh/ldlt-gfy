//! Lua AST extractor built on `tree-sitter-lua`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall,
};

/// Extractor for Lua source files.
pub struct LuaExtractor;

impl super::Extractor for LuaExtractor {
    fn name(&self) -> &'static str {
        "lua"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["lua"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract function declarations, `require` imports, and function calls from a Lua file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_lua::LANGUAGE.into())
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

    let mut ctx = LuaContext {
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

struct LuaContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

impl LuaContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str) {
        if matches!(
            node.kind(),
            "function_declaration" | "local_function_declaration"
        ) {
            if let Some(name_node) = node.child_by_field_name("name") {
                let raw = node_text(name_node, self.source).trim();
                let name = last_segment(raw);
                if !name.is_empty() {
                    let line = node.start_position().row + 1;
                    let loc = node_location(node);
                    let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                    register_symbol(&mut self.symbols, &name, &id);
                    self.def_ids
                        .insert((node.start_byte(), node.end_byte()), id.clone());
                    add_contained_node(
                        self.batch,
                        code_node(
                            id.clone(),
                            name,
                            self.source_file,
                            &loc,
                            "function",
                        ),
                        parent_id,
                        "contains",
                        self.source_file,
                        &loc,
                    );
                    let mut cursor = node.walk();
                    for child in node.children(&mut cursor) {
                        self.collect_defs(child, &id);
                    }
                    return;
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

        if node.kind() == "function_call" {
            if let Some(callee) = node.child_by_field_name("name") {
                let raw = node_text(callee, self.source).trim();
                let target = last_segment(raw);
                if target == "require" {
                    if let Some(args) = node.child_by_field_name("arguments") {
                        let arg_text = node_text(args, self.source)
                            .trim()
                            .trim_matches(|c| c == '(' || c == ')' || c == '"' || c == '\'');
                        let mod_name = last_segment(arg_text);
                        if !mod_name.is_empty() {
                            let line = node.start_position().row + 1;
                            self.batch.push_edge(import_edge(
                                &self.file_id,
                                mod_name,
                                "imports_from",
                                self.source_file,
                                line,
                            ));
                        }
                    }
                } else if !target.is_empty() {
                    self.calls.push(PendingCall {
                        caller: next_scope.to_string(),
                        callee: target.to_string(),
                        last_segment: target.to_string(),
                        line: node.start_position().row + 1,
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
        let extractor = LuaExtractor;
        assert_eq!(extractor.name(), "lua");
        assert_eq!(extractor.extensions(), &["lua"]);
    }

    #[test]
    fn extracts_lua_functions_requires_and_calls() {
        let src = r#"
local json = require("dkjson")

local function helper()
    return 1
end

function run()
    return helper()
end
"#;
        let batch = extract("scripts/app.lua", src);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.node_type.as_deref() == Some("file")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "helper" && n.node_type.as_deref() == Some("function")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "run" && n.node_type.as_deref() == Some("function")));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports_from" && e.target == "dkjson"));
        assert!(batch.edges.iter().any(|e| e.relation == "calls"));
    }
}
