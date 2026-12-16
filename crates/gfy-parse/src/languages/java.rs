//! Java AST extractor built on `tree-sitter-java`.

use std::collections::{BTreeMap, BTreeSet};

use gfy_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, flush_pending, import_edge, last_segment, make_id,
    node_location, node_text, register_symbol, PendingCall, PendingEdge,
};

/// Extractor for Java source files.
pub struct JavaExtractor;

impl super::Extractor for JavaExtractor {
    fn name(&self) -> &'static str {
        "java"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["java"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract classes, interfaces, enums, records, methods, constructors, imports,
/// inheritance, and calls from a Java source file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_java::LANGUAGE.into())
        .is_err()
    {
        return ExtractionBatch::new();
    }
    let Some(tree) = parser.parse(source, None) else {
        return ExtractionBatch::new();
    };

    let mut batch = ExtractionBatch::new();
    // Include the extension in the file id so same-stem siblings (e.g.
    // `sample.java` and `sample.go`) do not collide in the graph arena.
    let file_id = make_id(&[source_file]);
    batch.push_node(code_node(
        file_id.clone(),
        basename(source_file),
        source_file,
        "L1",
        "file",
    ));

    let mut ctx = JavaContext {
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

struct JavaContext<'a, 'b> {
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

impl JavaContext<'_, '_> {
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
            | "enum_declaration"
            | "record_declaration" => {
                let node_type = match node.kind() {
                    "interface_declaration" => "interface",
                    "enum_declaration" => "enum",
                    "record_declaration" => "record",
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
                        self.collect_inheritance(node, &id);
                        if let Some(body) = node.child_by_field_name("body") {
                            self.collect_defs(body, &id, true);
                        }
                        return;
                    }
                }
            }
            "enum_constant" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[parent_id, name]), line);
                        add_contained_node(
                            self.batch,
                            code_node(id.clone(), name, self.source_file, &loc, "constant"),
                            parent_id,
                            "case_of",
                            self.source_file,
                            &loc,
                        );
                        let mut cursor = node.walk();
                        for child in node.named_children(&mut cursor) {
                            if child.kind() == "class_body" {
                                self.collect_defs(child, &id, true);
                            }
                        }
                    }
                }
                return;
            }
            "method_declaration" | "constructor_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let relation = if in_type_body {
                            "has_method"
                        } else {
                            "contains"
                        };
                        let id = self.fresh_id(make_id(&[parent_id, name]), line);
                        register_symbol(&mut self.symbols, name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        add_contained_node(
                            self.batch,
                            code_node(id, format!(".{name}()"), self.source_file, &loc, "method"),
                            parent_id,
                            relation,
                            self.source_file,
                            &loc,
                        );
                    }
                }
                return;
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_defs(child, parent_id, in_type_body);
        }
    }

    fn collect_inheritance(&mut self, type_node: Node<'_>, type_id: &str) {
        if let Some(superclass) = type_node.child_by_field_name("superclass") {
            self.push_type_list_edges(superclass, type_id, "inherits");
        }
        if let Some(interfaces) = type_node.child_by_field_name("interfaces") {
            let rel = if type_node.kind() == "interface_declaration" {
                "inherits"
            } else {
                "implements"
            };
            self.push_type_list_edges(interfaces, type_id, rel);
        }
        let mut cursor = type_node.walk();
        for child in type_node.children(&mut cursor) {
            if child.kind() == "super_interfaces" || child.kind() == "extends_interfaces" {
                let rel = if child.kind() == "extends_interfaces" {
                    "inherits"
                } else {
                    "implements"
                };
                self.push_type_list_edges(child, type_id, rel);
            }
        }
    }

    fn push_type_list_edges(&mut self, node: Node<'_>, source_id: &str, relation: &'static str) {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            match child.kind() {
                "type_identifier" | "scoped_type_identifier" => {
                    let name = last_segment(node_text(child, self.source));
                    if !name.is_empty() {
                        self.pending_edges.push(PendingEdge {
                            source: source_id.to_string(),
                            target_name: name,
                            relation,
                            line: child.start_position().row + 1,
                        });
                    }
                }
                "generic_type" | "type_list" => {
                    self.push_type_list_edges(child, source_id, relation);
                }
                _ => {}
            }
        }
    }

    fn collect_imports(&mut self, node: Node<'_>) {
        if node.kind() == "import_declaration" {
            let raw = node_text(node, self.source)
                .trim()
                .trim_start_matches("import")
                .trim()
                .trim_start_matches("static")
                .trim()
                .trim_end_matches(';')
                .trim();
            if !raw.is_empty() {
                let line = node.start_position().row + 1;
                self.batch.push_edge(import_edge(
                    &self.file_id,
                    raw,
                    "imports",
                    self.source_file,
                    line,
                ));
            }
            return;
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
            "method_invocation" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    let callee = if let Some(obj) = node.child_by_field_name("object") {
                        format!("{}.{name}", node_text(obj, self.source).trim())
                    } else {
                        name.to_string()
                    };
                    let last = last_segment(&callee);
                    if !last.is_empty() {
                        self.calls.push(PendingCall {
                            caller: next_scope.clone(),
                            callee,
                            last_segment: last,
                            line: node.start_position().row + 1,
                        });
                    }
                }
            }
            "object_creation_expression" => {
                if let Some(ty_node) = node.child_by_field_name("type") {
                    let callee = node_text(ty_node, self.source).trim().to_string();
                    let last = last_segment(&callee);
                    if !last.is_empty() {
                        self.calls.push(PendingCall {
                            caller: next_scope.clone(),
                            callee,
                            last_segment: last,
                            line: node.start_position().row + 1,
                        });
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
        let ext = JavaExtractor;
        assert_eq!(ext.name(), "java");
        assert_eq!(ext.extensions(), &["java"]);
    }

    #[test]
    fn extracts_java_nodes_edges_imports_and_spans() {
        let src = r#"package com.example;

import java.util.List;
import java.io.Serializable;

public interface Greeter {
    String greet();
}

public class BaseService {
    protected void init() {}
}

public class HelloService extends BaseService implements Greeter {
    public String greet() {
        init();
        return helper();
    }

    private String helper() {
        return "hi";
    }
}
"#;
        let batch = extract("src/com/example/HelloService.java", src);
        let node_by_label = |label: &str| {
            batch
                .nodes
                .iter()
                .find(|n| n.label == label)
                .unwrap_or_else(|| panic!("missing node {label}"))
        };

        assert_eq!(
            node_by_label("HelloService.java").node_type.as_deref(),
            Some("file")
        );
        assert_eq!(
            node_by_label("Greeter").node_type.as_deref(),
            Some("interface")
        );
        assert_eq!(
            node_by_label("Greeter").source_location.as_deref(),
            Some("L6-L8")
        );
        assert_eq!(
            node_by_label("HelloService").node_type.as_deref(),
            Some("class")
        );
        assert_eq!(
            node_by_label(".greet()").node_type.as_deref(),
            Some("method")
        );

        let greeter_id = &node_by_label("Greeter").id;
        let base_id = &node_by_label("BaseService").id;
        let hello_id = &node_by_label("HelloService").id;
        let greet_id = &batch
            .nodes
            .iter()
            .find(|n| n.label == ".greet()" && n.source_location.as_deref() == Some("L15-L18"))
            .expect("missing HelloService.greet()")
            .id;
        let init_id = &node_by_label(".init()").id;
        let helper_id = &node_by_label(".helper()").id;

        assert!(batch.edges.iter().any(|e| {
            e.source == *hello_id && e.target == *base_id && e.relation == "inherits"
        }));
        assert!(batch.edges.iter().any(|e| {
            e.source == *hello_id && e.target == *greeter_id && e.relation == "implements"
        }));
        assert!(batch.edges.iter().any(|e| {
            e.source == *hello_id && e.target == *greet_id && e.relation == "has_method"
        }));
        assert!(batch
            .edges
            .iter()
            .any(|e| { e.source == *greet_id && e.target == *init_id && e.relation == "calls" }));
        assert!(batch
            .edges
            .iter()
            .any(|e| { e.source == *greet_id && e.target == *helper_id && e.relation == "calls" }));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "java.util.List"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "java.io.Serializable"));
    }
}
