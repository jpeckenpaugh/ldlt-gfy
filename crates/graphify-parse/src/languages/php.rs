//! PHP AST extractor built on `tree-sitter-php`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall, PendingEdge,
};

/// Extractor for PHP source files.
pub struct PhpExtractor;

impl super::Extractor for PhpExtractor {
    fn name(&self) -> &'static str {
        "php"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["php"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract classes, interfaces, traits, enums, functions, methods, imports,
/// inheritance, and calls from a PHP source file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_php::LANGUAGE_PHP.into())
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

    let mut ctx = PhpContext {
        source_file,
        source,
        batch: &mut batch,
        file_id: file_id.clone(),
        symbols: BTreeMap::new(),
        def_ids: BTreeMap::new(),
        used_ids: BTreeSet::new(),
        calls: Vec::new(),
        pending_edges: Vec::new(),
    };
    ctx.used_ids.insert(file_id.clone());
    ctx.collect_defs(tree.root_node(), &file_id, false);
    ctx.collect_imports(tree.root_node());
    ctx.collect_calls(tree.root_node(), &file_id);

    let mut batch = std::mem::take(ctx.batch);
    let symbols = ctx.symbols;
    let calls = ctx.calls;
    let edges = ctx.pending_edges;
    flush_pending(&mut batch, source_file, &symbols, calls, edges);
    batch
}

struct PhpContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
    pending_edges: Vec<PendingEdge>,
}

impl PhpContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str, in_type_body: bool) {
        match node.kind() {
            "class_declaration"
            | "interface_declaration"
            | "trait_declaration"
            | "enum_declaration" => {
                let node_type = match node.kind() {
                    "interface_declaration" => "interface",
                    "trait_declaration" => "trait",
                    "enum_declaration" => "enum",
                    _ => "class",
                };
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[parent_id, name]), line);
                        register_symbol(&mut self.symbols, name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        add_contained_node(
                            self.batch,
                            code_node(id.clone(), name, self.source_file, &loc, node_type),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                        self.collect_inheritance(node, &id, line);

                        let mut cursor = node.walk();
                        for child in node.children(&mut cursor) {
                            self.collect_defs(child, &id, true);
                        }
                        return;
                    }
                }
            }
            "function_definition" | "method_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let (label, node_type) =
                            if in_type_body && node.kind() == "method_declaration" {
                                (format!(".{name}()"), "method")
                            } else {
                                (format!("{name}()"), "function")
                            };
                        let id = self.fresh_id(make_id(&[parent_id, name]), line);
                        register_symbol(&mut self.symbols, name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        add_contained_node(
                            self.batch,
                            code_node(id.clone(), label, self.source_file, &loc, node_type),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                        let mut cursor = node.walk();
                        for child in node.children(&mut cursor) {
                            self.collect_defs(child, &id, in_type_body);
                        }
                        return;
                    }
                }
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_defs(child, parent_id, in_type_body);
        }
    }

    fn collect_inheritance(&mut self, type_node: Node<'_>, type_id: &str, line: usize) {
        let mut cursor = type_node.walk();
        for child in type_node.children(&mut cursor) {
            match child.kind() {
                "base_clause" => {
                    let mut c = child.walk();
                    for item in child.children(&mut c) {
                        if item.is_named() {
                            let base_name = last_segment(node_text(item, self.source).trim());
                            if !base_name.is_empty() {
                                self.pending_edges.push(PendingEdge {
                                    source: type_id.to_string(),
                                    target_name: base_name,
                                    relation: "inherits",
                                    line,
                                });
                            }
                        }
                    }
                }
                "class_interface_clause" => {
                    let mut c = child.walk();
                    for item in child.children(&mut c) {
                        if item.is_named() {
                            let iface_name = last_segment(node_text(item, self.source).trim());
                            if !iface_name.is_empty() {
                                self.pending_edges.push(PendingEdge {
                                    source: type_id.to_string(),
                                    target_name: iface_name,
                                    relation: "implements",
                                    line,
                                });
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn collect_imports(&mut self, node: Node<'_>) {
        match node.kind() {
            "namespace_use_declaration" => {
                let line = node.start_position().row + 1;
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if child.kind() == "namespace_use_clause" {
                        let raw = node_text(child, self.source)
                            .split(" as ")
                            .next()
                            .unwrap_or("")
                            .trim();
                        let target_id = make_id(&[raw]);
                        if !target_id.is_empty() {
                            self.batch.push_edge(import_edge(
                                self.file_id.clone(),
                                target_id,
                                "imports",
                                self.source_file,
                                line,
                            ));
                        }
                    }
                }
                return;
            }
            "include_expression"
            | "include_once_expression"
            | "require_expression"
            | "require_once_expression" => {
                let line = node.start_position().row + 1;
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if matches!(child.kind(), "string" | "encapsed_string") {
                        let target = node_text(child, self.source)
                            .trim()
                            .trim_matches(|c| c == '\'' || c == '"');
                        let target_id = make_id(&[target]);
                        if !target_id.is_empty() {
                            self.batch.push_edge(import_edge(
                                self.file_id.clone(),
                                target_id,
                                "imports",
                                self.source_file,
                                line,
                            ));
                        }
                    }
                }
                return;
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_imports(child);
        }
    }

    fn collect_calls(&mut self, node: Node<'_>, current_scope: &str) {
        let next_scope = self
            .def_ids
            .get(&(node.start_byte(), node.end_byte()))
            .cloned()
            .unwrap_or_else(|| current_scope.to_string());

        match node.kind() {
            "function_call_expression" => {
                if let Some(callee_node) = node.child_by_field_name("function") {
                    let callee = node_text(callee_node, self.source).trim();
                    if !callee.is_empty() {
                        self.calls.push(PendingCall {
                            caller: next_scope.to_string(),
                            callee: callee.to_string(),
                            last_segment: last_segment(callee),
                            line: node.start_position().row + 1,
                        });
                    }
                }
            }
            "member_call_expression"
            | "nullsafe_member_call_expression"
            | "scoped_call_expression" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        self.calls.push(PendingCall {
                            caller: next_scope.to_string(),
                            callee: name.to_string(),
                            last_segment: last_segment(name),
                            line: node.start_position().row + 1,
                        });
                    }
                }
            }
            "object_creation_expression" => {
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if matches!(child.kind(), "name" | "qualified_name") {
                        let callee = node_text(child, self.source).trim();
                        if !callee.is_empty() {
                            self.calls.push(PendingCall {
                                caller: next_scope.to_string(),
                                callee: callee.to_string(),
                                last_segment: last_segment(callee),
                                line: node.start_position().row + 1,
                            });
                            break;
                        }
                    }
                }
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_calls(child, &next_scope);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extension() {
        let ext = PhpExtractor;
        assert_eq!(ext.name(), "php");
        assert_eq!(ext.extensions(), &["php"]);
    }

    #[test]
    fn extracts_php_nodes_edges_imports_and_spans() {
        let src = r#"<?php
namespace App\Services;

use App\Core\Logger;
require_once 'bootstrap.php';

interface Runnable {
    public function run();
}

class Worker extends BaseWorker implements Runnable {
    public function run() {
        $this->init();
        $helper = new Helper();
        helper_fn();
    }

    private function init() {}
}
"#;
        let batch = extract("src/Worker.php", src);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.id == "src_worker" && n.node_type.as_deref() == Some("file")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "Runnable" && n.node_type.as_deref() == Some("interface")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "Worker" && n.node_type.as_deref() == Some("class")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == ".run()" && n.node_type.as_deref() == Some("method")));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "app_core_logger"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "bootstrap_php"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "inherits" && e.target == "BaseWorker"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "implements" && e.target == "src_worker_runnable"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "src_worker_worker_init"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "Helper"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "helper_fn"));
    }
}
