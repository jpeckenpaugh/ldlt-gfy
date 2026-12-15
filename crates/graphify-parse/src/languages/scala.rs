//! Scala AST extractor built on `tree-sitter-scala`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall, PendingEdge,
};

/// Extractor for Scala source files.
pub struct ScalaExtractor;

impl super::Extractor for ScalaExtractor {
    fn name(&self) -> &'static str {
        "scala"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["scala"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract classes, objects, traits, functions, imports, inheritance, and calls from a Scala file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_scala::LANGUAGE.into())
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

    let mut ctx = ScalaContext {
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

struct ScalaContext<'a, 'b> {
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

impl ScalaContext<'_, '_> {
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
            "class_definition" | "object_definition" | "trait_definition" | "enum_definition" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[&self.file_id, name]), line);
                        register_symbol(&mut self.symbols, name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        let node_type = match node.kind() {
                            "trait_definition" => "interface",
                            _ => "class",
                        };
                        add_contained_node(
                            self.batch,
                            code_node(
                                id.clone(),
                                name,
                                self.source_file,
                                &loc,
                                node_type,
                            ),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );

                        if let Some(ext) = node.child_by_field_name("extend") {
                            let raw = node_text(ext, self.source)
                                .trim()
                                .trim_start_matches("extends")
                                .trim();
                            let base = raw.split(['(', '[', ' ']).next().unwrap_or("");
                            if !base.is_empty() {
                                self.pending_edges.push(PendingEdge {
                                    source: id.clone(),
                                    target_name: last_segment(base).to_string(),
                                    relation: "inherits",
                                    line,
                                });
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
            "function_definition" | "function_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[parent_id, name]), line);
                        register_symbol(&mut self.symbols, name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        let node_type = if in_type { "method" } else { "function" };
                        let label = if in_type {
                            format!(".{name}()")
                        } else {
                            format!("{name}()")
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
                let target = last_segment(raw.split('{').next().unwrap_or(raw).trim_end_matches('.'));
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
        let extractor = ScalaExtractor;
        assert_eq!(extractor.name(), "scala");
        assert_eq!(extractor.extensions(), &["scala"]);
    }

    #[test]
    fn extracts_scala_classes_traits_methods_imports_and_calls() {
        let src = r#"
import scala.collection.mutable

trait Greeter {
  def greet(): Unit
}

class Person extends Greeter {
  def greet(): Unit = {
    helper()
  }
}

object Main {
  def helper(): Unit = {}
}
"#;
        let batch = extract("src/Main.scala", src);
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
            .edges
            .iter()
            .any(|e| e.relation == "imports_from" && e.target == "mutable"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "inherits" && e.target.contains("greeter")));
        assert!(batch.edges.iter().any(|e| e.relation == "calls"));
    }
}
