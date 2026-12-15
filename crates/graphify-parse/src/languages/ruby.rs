//! Ruby AST extractor built on `tree-sitter-ruby`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall, PendingEdge,
};

/// Extractor for Ruby source files.
pub struct RubyExtractor;

impl super::Extractor for RubyExtractor {
    fn name(&self) -> &'static str {
        "ruby"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["rb"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract classes, modules, methods, requires, inheritance, and calls from a Ruby source file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_ruby::LANGUAGE.into())
        .is_err()
    {
        return ExtractionBatch::new();
    }
    let Some(tree) = parser.parse(source, None) else {
        return ExtractionBatch::new();
    };

    let mut batch = ExtractionBatch::new();
    // Keep the extension in the file id so same-stem siblings do not collide.
    let file_id = make_id(&[source_file]);
    batch.push_node(code_node(
        file_id.clone(),
        basename(source_file),
        source_file,
        "L1",
        "file",
    ));

    let mut ctx = RubyContext {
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

struct RubyContext<'a, 'b> {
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

impl RubyContext<'_, '_> {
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
            "class" | "module" => {
                let node_type = if node.kind() == "module" {
                    "module"
                } else {
                    "class"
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
                        if node.kind() == "class" {
                            if let Some(super_node) = node.child_by_field_name("superclass") {
                                let raw = node_text(super_node, self.source)
                                    .trim()
                                    .trim_start_matches('<')
                                    .trim();
                                let base_name = last_segment(raw);
                                if !base_name.is_empty() {
                                    self.pending_edges.push(PendingEdge {
                                        source: id.clone(),
                                        target_name: base_name,
                                        relation: "inherits",
                                        line,
                                    });
                                }
                            }
                        }
                        let mut cursor = node.walk();
                        for child in node.children(&mut cursor) {
                            self.collect_defs(child, &id, true);
                        }
                        return;
                    }
                }
            }
            "method" | "singleton_method" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let node_type = if in_type_body { "method" } else { "function" };
                        let label = if in_type_body {
                            format!(".{name}()")
                        } else {
                            format!("{name}()")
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

    fn collect_calls_and_imports(&mut self, node: Node<'_>, current_scope: &str) {
        let next_scope = self
            .def_ids
            .get(&(node.start_byte(), node.end_byte()))
            .cloned()
            .unwrap_or_else(|| current_scope.to_string());

        if node.kind() == "call" {
            let method_name = node
                .child_by_field_name("method")
                .map(|n| node_text(n, self.source).trim())
                .unwrap_or("");
            let line = node.start_position().row + 1;

            if matches!(method_name, "require" | "require_relative") {
                if let Some(args) = node.child_by_field_name("arguments") {
                    let mut arg_cursor = args.walk();
                    for arg in args.children(&mut arg_cursor) {
                        if arg.kind() == "string" {
                            let target = node_text(arg, self.source)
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
                }
            } else if !method_name.is_empty() {
                let callee = match node.child_by_field_name("receiver") {
                    Some(recv) => {
                        let recv_text = node_text(recv, self.source).trim();
                        if recv_text.is_empty() {
                            method_name.to_string()
                        } else {
                            format!("{recv_text}.{method_name}")
                        }
                    }
                    None => method_name.to_string(),
                };
                self.calls.push(PendingCall {
                    caller: next_scope.to_string(),
                    callee: callee.clone(),
                    last_segment: last_segment(&callee),
                    line,
                });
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
        let ext = RubyExtractor;
        assert_eq!(ext.name(), "ruby");
        assert_eq!(ext.extensions(), &["rb"]);
    }

    #[test]
    fn extracts_ruby_nodes_edges_imports_and_spans() {
        let src = r#"require "json"
require_relative "base_worker"

module Workers
  class Worker < BaseWorker
    def run
      prepare()
      helper.execute
    end

    def prepare
    end
  end
end
"#;
        let batch = extract("lib/worker.rb", src);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.id == "lib_worker_rb" && n.node_type.as_deref() == Some("file")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "Workers" && n.node_type.as_deref() == Some("module")));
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
            .any(|e| e.relation == "imports" && e.target == "json"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "inherits" && e.target == "BaseWorker"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "lib_worker_rb_workers_worker_prepare"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "helper.execute"));
    }
}
