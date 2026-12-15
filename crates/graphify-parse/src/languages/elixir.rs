//! Elixir AST extractor built on `tree-sitter-elixir`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall,
};

/// Extractor for Elixir source files.
pub struct ElixirExtractor;

impl super::Extractor for ElixirExtractor {
    fn name(&self) -> &'static str {
        "elixir"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["ex", "exs"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract modules, functions, imports/aliases, and calls from an Elixir file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_elixir::LANGUAGE.into())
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

    let mut ctx = ElixirContext {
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
    ctx.collect_defs(tree.root_node(), &file_id, false);
    ctx.collect_calls_and_imports(tree.root_node(), &file_id);

    let mut batch = std::mem::take(ctx.batch);
    let symbols = ctx.symbols;
    let calls = ctx.calls;
    flush_pending(&mut batch, source_file, &symbols, calls, Vec::new());
    batch
}

struct ElixirContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

impl ElixirContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn call_target(&self, node: Node<'_>) -> Option<&str> {
        node.child_by_field_name("target")
            .map(|n| node_text(n, self.source).trim())
    }

    fn first_arg_text(&self, node: Node<'_>) -> Option<String> {
        let args = node.child_by_field_name("arguments").or_else(|| {
            let mut cursor = node.walk();
            let found = node
                .children(&mut cursor)
                .find(|c| c.kind() == "arguments");
            found
        })?;
        let mut cursor = args.walk();
        for child in args.children(&mut cursor) {
            if child.is_named() {
                let text = node_text(child, self.source).trim();
                let name = text.split('(').next().unwrap_or(text).trim();
                if !name.is_empty() {
                    return Some(name.to_string());
                }
            }
        }
        None
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str, in_module: bool) {
        if node.kind() == "call" {
            if let Some(target) = self.call_target(node) {
                if target == "defmodule" {
                    if let Some(name) = self.first_arg_text(node) {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[&self.file_id, &name]), line);
                        register_symbol(&mut self.symbols, &name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        add_contained_node(
                            self.batch,
                            code_node(
                                id.clone(),
                                &name,
                                self.source_file,
                                &loc,
                                "class",
                            ),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                        let mut cursor = node.walk();
                        for child in node.children(&mut cursor) {
                            self.collect_defs(child, &id, true);
                        }
                        return;
                    }
                } else if matches!(target, "def" | "defp" | "defmacro" | "defmacrop") {
                    if let Some(name) = self.first_arg_text(node) {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                        register_symbol(&mut self.symbols, &name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        let node_type = if in_module { "method" } else { "function" };
                        let label = format!("{name}()");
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
                            self.collect_defs(child, &id, in_module);
                        }
                        return;
                    }
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_defs(child, parent_id, in_module);
        }
    }

    fn collect_calls_and_imports(&mut self, node: Node<'_>, scope_id: &str) {
        let next_scope = self
            .def_ids
            .get(&(node.start_byte(), node.end_byte()))
            .cloned()
            .unwrap_or_else(|| scope_id.to_string());

        if node.kind() == "call" {
            if let Some(target) = self.call_target(node) {
                if matches!(target, "alias" | "import" | "use" | "require") {
                    if let Some(mod_name) = self.first_arg_text(node) {
                        let line = node.start_position().row + 1;
                        self.batch.push_edge(import_edge(
                            &self.file_id,
                            last_segment(&mod_name),
                            "imports_from",
                            self.source_file,
                            line,
                        ));
                    }
                } else if !matches!(target, "defmodule" | "def" | "defp" | "defmacro" | "defmacrop") {
                    let callee = last_segment(target);
                    if !callee.is_empty() {
                        self.calls.push(PendingCall {
                            caller: next_scope.to_string(),
                            callee: callee.to_string(),
                            last_segment: callee.to_string(),
                            line: node.start_position().row + 1,
                        });
                    }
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
    fn trait_dispatch_reports_extensions() {
        let extractor = ElixirExtractor;
        assert_eq!(extractor.name(), "elixir");
        assert_eq!(extractor.extensions(), &["ex", "exs"]);
    }

    #[test]
    fn extracts_elixir_modules_functions_imports_and_calls() {
        let src = r#"
defmodule MyApp.Greeter do
  alias MyApp.Helper

  def greet(name) do
    Helper.format(name)
  end

  defp helper_fn do
    :ok
  end
end
"#;
        let batch = extract("lib/greeter.ex", src);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.node_type.as_deref() == Some("file")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label.contains("Greeter") && n.node_type.as_deref() == Some("class")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "greet()" && n.node_type.as_deref() == Some("method")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "helper_fn()" && n.node_type.as_deref() == Some("method")));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports_from" && e.target == "Helper"));
        assert!(batch.edges.iter().any(|e| e.relation == "calls"));
    }
}
