//! Swift AST extractor built on `tree-sitter-swift`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall, PendingEdge,
};

/// Extractor for Swift source files.
pub struct SwiftExtractor;

impl super::Extractor for SwiftExtractor {
    fn name(&self) -> &'static str {
        "swift"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["swift"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract types, protocols, functions, methods, imports, inheritance, and calls from a Swift file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_swift::LANGUAGE.into())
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

    let mut ctx = SwiftContext {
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
    ctx.collect_calls_and_imports(tree.root_node(), &file_id);

    let mut batch = std::mem::take(ctx.batch);
    let symbols = ctx.symbols;
    let calls = ctx.calls;
    let edges = ctx.pending_edges;
    flush_pending(&mut batch, source_file, &symbols, calls, edges);
    batch
}

struct SwiftContext<'a, 'b> {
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

impl SwiftContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str, in_type: bool) {
        match node.kind() {
            "class_declaration" | "protocol_declaration" => {
                let name = node
                    .child_by_field_name("name")
                    .map(|n| node_text(n, self.source).trim().to_string())
                    .filter(|s| !s.is_empty());
                if let Some(name) = name {
                    let line = node.start_position().row + 1;
                    let loc = node_location(node);
                    let id = self.fresh_id(make_id(&[&self.file_id, &name]), line);
                    register_symbol(&mut self.symbols, &name, &id);
                    self.def_ids
                        .insert((node.start_byte(), node.end_byte()), id.clone());
                    let node_type = if node.kind() == "protocol_declaration" {
                        "interface"
                    } else {
                        "class"
                    };
                    add_contained_node(
                        self.batch,
                        code_node(
                            id.clone(),
                            &name,
                            self.source_file,
                            &loc,
                            node_type,
                        ),
                        parent_id,
                        "contains",
                        self.source_file,
                        &loc,
                    );

                    // Collect inheritance / protocol conformances.
                    let mut cursor = node.walk();
                    for child in node.children(&mut cursor) {
                        if child.kind() == "inheritance_specifier" {
                            let base = node_text(child, self.source).trim();
                            if !base.is_empty() {
                                self.pending_edges.push(PendingEdge {
                                    source: id.clone(),
                                    target_name: last_segment(base).to_string(),
                                    relation: "inherits",
                                    line,
                                });
                            }
                        }
                    }

                    let mut body_cursor = node.walk();
                    for child in node.children(&mut body_cursor) {
                        self.collect_defs(child, &id, true);
                    }
                    return;
                }
            }
            "function_declaration" | "protocol_function_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[parent_id, name]), line);
                        register_symbol(&mut self.symbols, name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        let (label, node_type) = if in_type {
                            (format!(".{name}()"), "method")
                        } else {
                            (format!("{name}()"), "function")
                        };
                        add_contained_node(
                            self.batch,
                            code_node(
                                id.clone(),
                                label,
                                self.source_file,
                                &loc,
                                node_type,
                            ),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                        let mut cursor = node.walk();
                        for child in node.children(&mut cursor) {
                            self.collect_defs(child, &id, in_type);
                        }
                        return;
                    }
                }
            }
            "init_declaration" | "deinit_declaration" | "subscript_declaration" => {
                let name = match node.kind() {
                    "init_declaration" => "init",
                    "deinit_declaration" => "deinit",
                    _ => "subscript",
                };
                let line = node.start_position().row + 1;
                let loc = node_location(node);
                let id = self.fresh_id(make_id(&[parent_id, name]), line);
                register_symbol(&mut self.symbols, name, &id);
                self.def_ids
                    .insert((node.start_byte(), node.end_byte()), id.clone());
                add_contained_node(
                    self.batch,
                    code_node(
                        id.clone(),
                        format!(".{name}()"),
                        self.source_file,
                        &loc,
                        "method",
                    ),
                    parent_id,
                    "contains",
                    self.source_file,
                    &loc,
                );
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    self.collect_defs(child, &id, in_type);
                }
                return;
            }
            "enum_entry" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[parent_id, name]), line);
                        register_symbol(&mut self.symbols, name, &id);
                        add_contained_node(
                            self.batch,
                            code_node(id, name, self.source_file, &loc, "enum_variant"),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                        return;
                    }
                }
            }
            "typealias_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[parent_id, name]), line);
                        register_symbol(&mut self.symbols, name, &id);
                        add_contained_node(
                            self.batch,
                            code_node(id, name, self.source_file, &loc, "type"),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                        return;
                    }
                }
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_defs(child, parent_id, in_type);
        }
    }

    fn collect_calls_and_imports(&mut self, node: Node<'_>, scope_id: &str) {
        let next_scope = self
            .def_ids
            .get(&(node.start_byte(), node.end_byte()))
            .cloned()
            .unwrap_or_else(|| scope_id.to_string());

        match node.kind() {
            "import_declaration" => {
                let raw = node_text(node, self.source)
                    .trim()
                    .trim_start_matches("import")
                    .trim();
                let target = last_segment(raw);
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
            "call_expression" => {
                if let Some(callee) = node.child(0) {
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
        let extractor = SwiftExtractor;
        assert_eq!(extractor.name(), "swift");
        assert_eq!(extractor.extensions(), &["swift"]);
    }

    #[test]
    fn extracts_swift_classes_methods_imports_and_calls() {
        let src = r#"
import Foundation

protocol Greeter {
    func greet()
}

class Person: Greeter {
    func greet() {
        sayHello()
    }
}

func sayHello() {}
"#;
        let batch = extract("Sources/Person.swift", src);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.node_type.as_deref() == Some("file")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "Greeter" && n.node_type.as_deref() == Some("interface")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "Person" && n.node_type.as_deref() == Some("class")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == ".greet()" && n.node_type.as_deref() == Some("method")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "sayHello()" && n.node_type.as_deref() == Some("function")));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports_from" && e.target == "Foundation"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "inherits" && e.target.contains("greeter")));
        assert!(batch.edges.iter().any(|e| e.relation == "calls"));
    }
}
