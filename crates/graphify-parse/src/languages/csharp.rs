//! C# AST extractor built on `tree-sitter-c-sharp`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall, PendingEdge,
};

/// Extractor for C# source files.
pub struct CSharpExtractor;

impl super::Extractor for CSharpExtractor {
    fn name(&self) -> &'static str {
        "csharp"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["cs"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract classes, interfaces, structs, enums, records, methods, usings,
/// inheritance, and calls from a C# source file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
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

    let mut ctx = CSharpContext {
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

struct CSharpContext<'a, 'b> {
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

impl CSharpContext<'_, '_> {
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
            | "struct_declaration"
            | "enum_declaration"
            | "record_declaration" => {
                let node_type = match node.kind() {
                    "interface_declaration" => "interface",
                    "struct_declaration" => "struct",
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
                        self.collect_base_list(node, &id, line);

                        let mut cursor = node.walk();
                        for child in node.children(&mut cursor) {
                            self.collect_defs(child, &id, true);
                        }
                        return;
                    }
                }
            }
            "method_declaration" | "constructor_declaration" | "local_function_statement" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let (label, node_type) =
                            if in_type_body && node.kind() != "local_function_statement" {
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
            "namespace_declaration" | "file_scoped_namespace_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[parent_id, name]), line);
                        register_symbol(&mut self.symbols, name, &id);
                        add_contained_node(
                            self.batch,
                            code_node(id.clone(), name, self.source_file, &loc, "namespace"),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                        let mut cursor = node.walk();
                        for child in node.children(&mut cursor) {
                            self.collect_defs(child, &id, false);
                        }
                        return;
                    }
                }
            }
            "property_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[parent_id, name]), line);
                        register_symbol(&mut self.symbols, name, &id);
                        add_contained_node(
                            self.batch,
                            code_node(id.clone(), name, self.source_file, &loc, "property"),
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
            self.collect_defs(child, parent_id, in_type_body);
        }
    }

    fn collect_base_list(&mut self, type_node: Node<'_>, type_id: &str, line: usize) {
        let mut cursor = type_node.walk();
        for child in type_node.children(&mut cursor) {
            if child.kind() == "base_list" {
                let mut base_cursor = child.walk();
                for base_child in child.children(&mut base_cursor) {
                    if !base_child.is_named() {
                        continue;
                    }
                    let raw = node_text(base_child, self.source).trim();
                    let base_name = raw.split('<').next().unwrap_or(raw).trim();
                    let base_name = last_segment(base_name);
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
    }

    fn collect_imports(&mut self, node: Node<'_>) {
        if node.kind() == "using_directive" {
            let line = node.start_position().row + 1;
            let raw = node_text(node, self.source)
                .trim()
                .trim_start_matches("using")
                .trim_start_matches("static")
                .trim_end_matches(';')
                .trim();
            let target = raw
                .split('=')
                .next_back()
                .unwrap_or(raw)
                .trim();
            if !target.is_empty() {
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
            "invocation_expression" => {
                if let Some(callee_node) = node.child_by_field_name("function") {
                    let raw = node_text(callee_node, self.source).trim();
                    let callee = raw.split('<').next().unwrap_or(raw).trim();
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
            "object_creation_expression" => {
                if let Some(type_node) = node.child_by_field_name("type") {
                    let raw = node_text(type_node, self.source).trim();
                    let callee = raw.split('<').next().unwrap_or(raw).trim();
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
        let ext = CSharpExtractor;
        assert_eq!(ext.name(), "csharp");
        assert_eq!(ext.extensions(), &["cs"]);
    }

    #[test]
    fn extracts_csharp_nodes_edges_imports_and_spans() {
        let src = r#"using System;
using MyApp.Core;

namespace MyApp.Services
{
    public interface IService
    {
        void Run();
    }

    public class Worker : BaseWorker, IService
    {
        public Worker()
        {
            Init();
        }

        public void Run()
        {
            var helper = new Helper();
            helper.Execute();
        }

        private void Init() {}
    }
}
"#;
        let batch = extract("src/Services/Worker.cs", src);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.id == "src_services_worker" && n.node_type.as_deref() == Some("file")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "IService" && n.node_type.as_deref() == Some("interface")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "Worker" && n.node_type.as_deref() == Some("class")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == ".Run()" && n.node_type.as_deref() == Some("method")));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "system"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "inherits" && e.target == "BaseWorker"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target.ends_with("_worker_init")));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "Helper"));
    }
}
