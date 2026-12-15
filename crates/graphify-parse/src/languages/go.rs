//! Go AST extractor built on `tree-sitter-go`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, flush_pending, import_edge, last_segment, make_id,
    node_location, node_text, register_symbol, PendingCall, PendingEdge,
};

/// Extractor for Go source files.
pub struct GoExtractor;

impl super::Extractor for GoExtractor {
    fn name(&self) -> &'static str {
        "go"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["go"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract structs, interfaces, types, functions, methods, imports, and calls
/// from a Go source file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_go::LANGUAGE.into())
        .is_err()
    {
        return ExtractionBatch::new();
    }
    let Some(tree) = parser.parse(source, None) else {
        return ExtractionBatch::new();
    };

    let mut batch = ExtractionBatch::new();
    // Include the extension in the file id so same-stem siblings (e.g.
    // `sample.go` and `sample.java`) do not collide in the graph arena.
    let file_id = make_id(&[source_file]);
    batch.push_node(code_node(
        file_id.clone(),
        basename(source_file),
        source_file,
        "L1",
        "file",
    ));

    let mut ctx = GoContext {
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
    ctx.collect_defs(tree.root_node(), &file_id);
    ctx.collect_imports(tree.root_node());
    ctx.collect_calls(tree.root_node(), &file_id);

    let mut batch = std::mem::take(ctx.batch);
    let symbols = ctx.symbols;
    let calls = ctx.calls;
    let edges = ctx.pending_edges;
    flush_pending(&mut batch, source_file, &symbols, calls, edges);
    batch
}

struct GoContext<'a, 'b> {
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

impl GoContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str) {
        match node.kind() {
            "type_spec" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let type_node = node.child_by_field_name("type");
                        let node_type = match type_node.map(|t| t.kind()) {
                            Some("struct_type") => "struct",
                            Some("interface_type") => "interface",
                            _ => "type",
                        };
                        let id = self.fresh_id(make_id(&[&self.file_id, name]), line);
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
                        if let Some(type_node) = type_node {
                            if type_node.kind() == "interface_type" {
                                self.collect_interface_methods(type_node, &id);
                            }
                        }
                    }
                }
                return;
            }
            "function_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[&self.file_id, name]), line);
                        register_symbol(&mut self.symbols, name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        add_contained_node(
                            self.batch,
                            code_node(
                                id,
                                format!("{name}()"),
                                self.source_file,
                                &loc,
                                "function",
                            ),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                    }
                }
                return;
            }
            "method_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let recv_type = self.receiver_type(node);
                        let (container_id, relation, qualified_name) =
                            if let Some(ref recv) = recv_type {
                                if let Some(ids) = self.symbols.get(recv) {
                                    if ids.len() == 1 {
                                        (ids[0].clone(), "has_method", format!("{recv}.{name}"))
                                    } else {
                                        (
                                            parent_id.to_string(),
                                            "contains",
                                            format!("{recv}.{name}"),
                                        )
                                    }
                                } else {
                                    (
                                        parent_id.to_string(),
                                        "contains",
                                        format!("{recv}.{name}"),
                                    )
                                }
                            } else {
                                (parent_id.to_string(), "contains", name.to_string())
                            };
                        let base = if let Some(ref recv) = recv_type {
                            make_id(&[&self.file_id, recv, name])
                        } else {
                            make_id(&[&self.file_id, name])
                        };
                        let id = self.fresh_id(base, line);
                        register_symbol(&mut self.symbols, name, &id);
                        register_symbol(&mut self.symbols, &qualified_name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        add_contained_node(
                            self.batch,
                            code_node(id, format!(".{name}()"), self.source_file, &loc, "method"),
                            &container_id,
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
            self.collect_defs(child, parent_id);
        }
    }

    fn collect_interface_methods(&mut self, interface_node: Node<'_>, owner_id: &str) {
        let mut cursor = interface_node.walk();
        for elem in interface_node.named_children(&mut cursor) {
            if elem.kind() != "method_elem" {
                continue;
            }
            let name_node = elem.child_by_field_name("name").or_else(|| {
                let mut c = elem.walk();
                let found =
                    elem.named_children(&mut c)
                        .find(|n| matches!(n.kind(), "field_identifier" | "identifier"));
                found
            });
            let Some(name_node) = name_node else { continue };
            let m_name = node_text(name_node, self.source).trim();
            if m_name.is_empty() {
                continue;
            }
            let line = elem.start_position().row + 1;
            let loc = node_location(elem);
            let m_id = self.fresh_id(make_id(&[owner_id, m_name]), line);
            register_symbol(&mut self.symbols, m_name, &m_id);
            self.def_ids
                .insert((elem.start_byte(), elem.end_byte()), m_id.clone());
            add_contained_node(
                self.batch,
                code_node(
                    m_id,
                    format!(".{m_name}()"),
                    self.source_file,
                    &loc,
                    "method",
                ),
                owner_id,
                "has_method",
                self.source_file,
                &loc,
            );
        }
    }

    fn receiver_type(&self, method_node: Node<'_>) -> Option<String> {
        let recv = method_node.child_by_field_name("receiver")?;
        let mut cursor = recv.walk();
        for child in recv.children(&mut cursor) {
            if child.kind() == "parameter_declaration" {
                if let Some(ty) = child.child_by_field_name("type") {
                    let raw = node_text(ty, self.source).trim();
                    let stripped = raw.trim_start_matches('*').trim();
                    if !stripped.is_empty() {
                        return Some(stripped.to_string());
                    }
                }
            }
        }
        None
    }

    fn collect_imports(&mut self, node: Node<'_>) {
        if node.kind() == "import_spec" {
            if let Some(path_node) = node.child_by_field_name("path") {
                let raw = node_text(path_node, self.source)
                    .trim()
                    .trim_matches('"')
                    .trim_matches('`');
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

        if node.kind() == "call_expression" {
            if let Some(func_node) = node.child_by_field_name("function") {
                let callee = node_text(func_node, self.source).trim().to_string();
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
        let ext = GoExtractor;
        assert_eq!(ext.name(), "go");
        assert_eq!(ext.extensions(), &["go"]);
    }

    #[test]
    fn extracts_go_nodes_edges_imports_and_spans() {
        let src = r#"package main

import (
	"fmt"
	"net/http"
)

type Greeter interface {
	Greet() string
}

type Server struct {
	addr string
}

func (s *Server) Start() {
	helper()
	fmt.Println(s.addr)
}

func helper() {
	_ = http.StatusOK
}
"#;
        let batch = extract("cmd/server/main.go", src);
        let node_by_label = |label: &str| {
            batch
                .nodes
                .iter()
                .find(|n| n.label == label)
                .unwrap_or_else(|| panic!("missing node {label}"))
        };

        assert_eq!(node_by_label("main.go").node_type.as_deref(), Some("file"));
        assert_eq!(
            node_by_label("Greeter").node_type.as_deref(),
            Some("interface")
        );
        assert_eq!(node_by_label("Greeter").source_location.as_deref(), Some("L8-L10"));
        assert_eq!(node_by_label("Server").node_type.as_deref(), Some("struct"));
        assert_eq!(node_by_label(".Start()").node_type.as_deref(), Some("method"));
        assert_eq!(
            node_by_label("helper()").node_type.as_deref(),
            Some("function")
        );

        let server_id = &node_by_label("Server").id;
        let start_id = &node_by_label(".Start()").id;
        let helper_id = &node_by_label("helper()").id;

        assert!(batch.edges.iter().any(|e| {
            e.source == *server_id && e.target == *start_id && e.relation == "has_method"
        }));
        assert!(batch.edges.iter().any(|e| {
            e.source == *start_id && e.target == *helper_id && e.relation == "calls"
        }));
        assert!(batch.edges.iter().any(|e| {
            e.source == *start_id && e.target == "fmt.Println" && e.relation == "calls"
        }));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "fmt"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "net/http"));
    }
}
