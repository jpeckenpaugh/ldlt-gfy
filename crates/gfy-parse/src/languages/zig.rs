//! Zig AST extractor built on `tree-sitter-zig`.

use std::collections::{BTreeMap, BTreeSet};

use gfy_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, flush_pending, import_edge, last_segment, make_id,
    node_location, node_text, register_symbol, PendingCall,
};

/// Extractor for Zig source files.
pub struct ZigExtractor;

impl super::Extractor for ZigExtractor {
    fn name(&self) -> &'static str {
        "zig"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["zig"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract functions, `@import` dependencies, and function calls from a Zig file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_zig::LANGUAGE.into())
        .is_err()
    {
        return ExtractionBatch::new();
    }
    let Some(tree) = parser.parse(source, None) else {
        return ExtractionBatch::new();
    };

    let mut batch = ExtractionBatch::new();
    let file_id = make_id(&[source_file]);
    batch.push_node(code_node(
        file_id.clone(),
        basename(source_file),
        source_file,
        "L1",
        "file",
    ));

    let mut ctx = ZigContext {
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
    ctx.collect_defs(tree.root_node(), &file_id, None, None);
    ctx.collect_calls_and_imports(tree.root_node(), &file_id);

    let mut batch = std::mem::take(ctx.batch);
    let symbols = ctx.symbols;
    let calls = ctx.calls;
    flush_pending(&mut batch, source_file, &symbols, calls, Vec::new());
    batch
}

struct ZigContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

impl ZigContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(
        &mut self,
        node: Node<'_>,
        parent_id: &str,
        parent_struct_id: Option<&str>,
        container_kind: Option<&str>,
    ) {
        let kind = node.kind();
        if kind == "container_field" {
            if let Some(ps) = parent_struct_id {
                if matches!(container_kind, Some("enum") | Some("union_enum")) {
                    let name_node = node.child_by_field_name("name").or_else(|| {
                        let mut cursor = node.walk();
                        let found = node
                            .children(&mut cursor)
                            .find(|c| c.kind() == "identifier");
                        found
                    });
                    if let Some(name_node) = name_node {
                        let member_name = node_text(name_node, self.source).trim();
                        if !member_name.is_empty() {
                            let loc = node_location(node);
                            let id = make_id(&[ps, member_name]);
                            if self.used_ids.insert(id.clone()) {
                                add_contained_node(
                                    self.batch,
                                    code_node(
                                        id.clone(),
                                        member_name,
                                        self.source_file,
                                        &loc,
                                        "constant",
                                    ),
                                    ps,
                                    "contains",
                                    self.source_file,
                                    &loc,
                                );
                            }
                        }
                    }
                }
            }
            return;
        }

        if kind == "function_declaration" {
            if let Some(name_node) = node.child_by_field_name("name") {
                let name = node_text(name_node, self.source).trim();
                if !name.is_empty() {
                    let loc = node_location(node);
                    let id = make_id(&[parent_id, name]);
                    register_symbol(&mut self.symbols, name, &id);
                    self.def_ids
                        .insert((node.start_byte(), node.end_byte()), id.clone());
                    let label = if parent_struct_id.is_some() {
                        format!(".{name}()")
                    } else {
                        format!("{name}()")
                    };
                    let relation = if parent_struct_id.is_some() {
                        "method"
                    } else {
                        "contains"
                    };
                    if self.used_ids.insert(id.clone()) {
                        add_contained_node(
                            self.batch,
                            code_node(id.clone(), label, self.source_file, &loc, "function"),
                            parent_id,
                            relation,
                            self.source_file,
                            &loc,
                        );
                    }
                }
            }
            return;
        }

        if kind == "variable_declaration" {
            let mut name_node = None;
            let mut value_node = None;
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "identifier" && name_node.is_none() {
                    name_node = Some(child);
                } else if matches!(
                    child.kind(),
                    "struct_declaration"
                        | "enum_declaration"
                        | "union_declaration"
                        | "error_set_declaration"
                        | "builtin_function"
                        | "field_expression"
                ) {
                    value_node = Some(child);
                }
            }
            if let (Some(name_node), Some(value_node)) = (name_node, value_node) {
                let value_kind = value_node.kind();
                if matches!(
                    value_kind,
                    "struct_declaration"
                        | "enum_declaration"
                        | "union_declaration"
                        | "error_set_declaration"
                ) {
                    let type_name = node_text(name_node, self.source).trim();
                    if !type_name.is_empty() {
                        let loc = node_location(node);
                        let type_id = make_id(&[&self.file_id, type_name]);
                        if self.used_ids.insert(type_id.clone()) {
                            add_contained_node(
                                self.batch,
                                code_node(
                                    type_id.clone(),
                                    type_name,
                                    self.source_file,
                                    &loc,
                                    "class",
                                ),
                                parent_id,
                                "contains",
                                self.source_file,
                                &loc,
                            );
                        }
                        if value_kind == "error_set_declaration" {
                            let mut children = value_node.walk();
                            for child in value_node.children(&mut children) {
                                if child.kind() != "identifier" {
                                    continue;
                                }
                                let member = node_text(child, self.source).trim();
                                if member.is_empty() {
                                    continue;
                                }
                                let m_line = child.start_position().row + 1;
                                let m_loc = format!("L{m_line}");
                                let member_id = make_id(&[type_id.as_str(), member]);
                                if self.used_ids.insert(member_id.clone()) {
                                    add_contained_node(
                                        self.batch,
                                        code_node(
                                            member_id.clone(),
                                            member,
                                            self.source_file,
                                            &m_loc,
                                            "constant",
                                        ),
                                        &type_id,
                                        "case_of",
                                        self.source_file,
                                        &m_loc,
                                    );
                                }
                            }
                        } else {
                            let mut tagged = false;
                            if value_kind == "union_declaration" {
                                let mut children = value_node.walk();
                                tagged =
                                    value_node.children(&mut children).any(|c| c.kind() == "(");
                            }
                            let inner_kind = match value_kind {
                                "struct_declaration" => "struct",
                                "enum_declaration" => "enum",
                                "union_declaration" if tagged => "union_enum",
                                "union_declaration" => "union",
                                _ => "other",
                            };
                            let mut children = value_node.walk();
                            for child in value_node.children(&mut children) {
                                self.collect_defs(
                                    child,
                                    &type_id,
                                    Some(&type_id),
                                    Some(inner_kind),
                                );
                            }
                        }
                    }
                }
            }
            return;
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_defs(child, parent_id, parent_struct_id, container_kind);
        }
    }

    fn collect_calls_and_imports(&mut self, node: Node<'_>, scope_id: &str) {
        let next_scope = self
            .def_ids
            .get(&(node.start_byte(), node.end_byte()))
            .cloned()
            .unwrap_or_else(|| scope_id.to_string());

        match node.kind() {
            "builtin_function" => {
                let text = node_text(node, self.source).trim();
                if let Some(rest) = text.strip_prefix("@import") {
                    let arg = rest
                        .trim()
                        .trim_matches(|c| c == '(' || c == ')' || c == '"');
                    let target = last_segment(arg.trim_end_matches(".zig"));
                    if !target.is_empty() {
                        let line = node.start_position().row + 1;
                        self.batch.push_edge(import_edge(
                            &self.file_id,
                            target,
                            "imports_from",
                            self.source_file,
                            line,
                        ));
                    }
                }
            }
            "call_expression" => {
                if let Some(callee) = node.child_by_field_name("function") {
                    let raw = node_text(callee, self.source).trim();
                    let target = last_segment(raw);
                    if !target.is_empty() {
                        self.calls.push(PendingCall {
                            caller: next_scope.to_string(),
                            callee: target.to_string(),
                            last_segment: target.to_string(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extension() {
        let extractor = ZigExtractor;
        assert_eq!(extractor.name(), "zig");
        assert_eq!(extractor.extensions(), &["zig"]);
    }

    #[test]
    fn extracts_zig_functions_imports_and_calls() {
        let src = r#"
const std = @import("std");

fn helper(x: i32) i32 {
    return x + 1;
}

pub fn main() void {
    _ = helper(41);
}
"#;
        let batch = extract("src/main.zig", src);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.node_type.as_deref() == Some("file")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "helper()" && n.node_type.as_deref() == Some("function")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "main()" && n.node_type.as_deref() == Some("function")));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports_from" && e.target == "std"));
        assert!(batch.edges.iter().any(|e| e.relation == "calls"));
    }
}
