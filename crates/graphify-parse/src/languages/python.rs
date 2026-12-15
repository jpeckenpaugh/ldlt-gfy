//! Python AST extractor built on `tree-sitter-python`.

use std::collections::BTreeMap;

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall, PendingEdge,
};

/// Extractor for Python source files.
pub struct PythonExtractor;

impl super::Extractor for PythonExtractor {
    fn name(&self) -> &'static str {
        "python"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["py", "pyi"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract classes, functions, methods, imports, inheritance and calls from a
/// Python source file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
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

    let mut ctx = PythonContext {
        source_file,
        source,
        batch: &mut batch,
        file_id,
        symbols: BTreeMap::new(),
        def_ids: BTreeMap::new(),
        used_ids: std::collections::BTreeSet::new(),
        calls: Vec::new(),
        pending_edges: Vec::new(),
    };
    ctx.used_ids.insert(ctx.file_id.clone());
    ctx.collect_defs(tree.root_node(), &ctx.file_id.clone(), false);
    ctx.collect_imports(tree.root_node());
    ctx.collect_calls(tree.root_node(), &ctx.file_id.clone());
    let file_id = ctx.file_id.clone();
    let mut batch = std::mem::take(ctx.batch);
    let symbols = ctx.symbols;
    let calls = ctx.calls;
    let edges = ctx.pending_edges;
    flush_pending(&mut batch, source_file, &symbols, calls, edges);
    let _ = file_id;
    batch
}

struct PythonContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: std::collections::BTreeSet<String>,
    calls: Vec<PendingCall>,
    pending_edges: Vec<PendingEdge>,
}

impl PythonContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str, parent_is_class: bool) {
        match node.kind() {
            "decorated_definition" => {
                if let Some(def) = node.named_children(&mut node.walk()).find(|child| {
                    matches!(child.kind(), "function_definition" | "class_definition")
                }) {
                    self.collect_defs(def, parent_id, parent_is_class);
                }
                return;
            }
            "class_definition" => {
                let Some(name_node) = node.child_by_field_name("name") else {
                    return;
                };
                let name = node_text(name_node, self.source).trim().to_string();
                if name.is_empty() {
                    return;
                }
                let line = node.start_position().row + 1;
                let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                let location = node_location(node);
                let raw = code_node(
                    id.clone(),
                    name.clone(),
                    self.source_file,
                    location.clone(),
                    "class",
                );
                add_contained_node(
                    self.batch,
                    raw,
                    parent_id,
                    "contains",
                    self.source_file,
                    &location,
                );
                register_symbol(&mut self.symbols, &name, &id);
                self.def_ids
                    .insert((node.start_byte(), node.end_byte()), id.clone());

                if let Some(supers) = node
                    .child_by_field_name("superclasses")
                    .or_else(|| find_named_child(node, "argument_list"))
                {
                    for arg in supers.named_children(&mut supers.walk()) {
                        if matches!(arg.kind(), "keyword_argument" | "comment") {
                            continue;
                        }
                        let raw_base = node_text(arg, self.source).trim();
                        if raw_base.is_empty() {
                            continue;
                        }
                        let base_name = last_segment(raw_base);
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

                if let Some(body) = node.child_by_field_name("body") {
                    for child in body.named_children(&mut body.walk()) {
                        self.collect_defs(child, &id, true);
                    }
                }
                return;
            }
            "function_definition" => {
                let Some(name_node) = node.child_by_field_name("name") else {
                    return;
                };
                let name = node_text(name_node, self.source).trim().to_string();
                if name.is_empty() {
                    return;
                }
                let line = node.start_position().row + 1;
                let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                let location = node_location(node);
                let (label, node_type, relation) = if parent_is_class {
                    (format!(".{name}()"), "method", "method")
                } else {
                    (format!("{name}()"), "function", "contains")
                };
                let raw = code_node(
                    id.clone(),
                    label,
                    self.source_file,
                    location.clone(),
                    node_type,
                );
                add_contained_node(
                    self.batch,
                    raw,
                    parent_id,
                    relation,
                    self.source_file,
                    &location,
                );
                register_symbol(&mut self.symbols, &name, &id);
                self.def_ids
                    .insert((node.start_byte(), node.end_byte()), id.clone());

                if let Some(body) = node.child_by_field_name("body") {
                    for child in body.named_children(&mut body.walk()) {
                        self.collect_defs(child, &id, false);
                    }
                }
                return;
            }
            _ => {}
        }
        for child in node.named_children(&mut node.walk()) {
            self.collect_defs(child, parent_id, parent_is_class);
        }
    }

    fn collect_imports(&mut self, node: Node<'_>) {
        match node.kind() {
            "import_statement" => {
                let text = node_text(node, self.source).trim();
                let body = text.strip_prefix("import").unwrap_or(text).trim();
                let line = node.start_position().row + 1;
                for item in split_top_level_commas(body) {
                    let item = item.trim();
                    if item.is_empty() {
                        continue;
                    }
                    let module = item
                        .split_once(" as ")
                        .map(|(module, _)| module)
                        .unwrap_or(item)
                        .trim();
                    if module.is_empty() {
                        continue;
                    }
                    let target = python_module_id(self.source_file, module);
                    self.batch.push_edge(import_edge(
                        self.file_id.clone(),
                        target,
                        "imports",
                        self.source_file,
                        line,
                    ));
                }
            }
            "import_from_statement" => {
                let text = node_text(node, self.source).trim();
                let body = text.strip_prefix("from").unwrap_or(text).trim();
                let module_part = body
                    .split_once(" import ")
                    .map(|(module, _)| module)
                    .unwrap_or(body)
                    .trim();
                if !module_part.is_empty() {
                    let target = python_module_id(self.source_file, module_part);
                    self.batch.push_edge(import_edge(
                        self.file_id.clone(),
                        target,
                        "imports_from",
                        self.source_file,
                        node.start_position().row + 1,
                    ));
                }
            }
            _ => {}
        }
        for child in node.named_children(&mut node.walk()) {
            self.collect_imports(child);
        }
    }

    fn collect_calls(&mut self, node: Node<'_>, current_caller: &str) {
        let caller = self
            .def_ids
            .get(&(node.start_byte(), node.end_byte()))
            .cloned()
            .unwrap_or_else(|| current_caller.to_string());

        if node.kind() == "call" {
            if let Some(function) = node.child_by_field_name("function") {
                let callee = python_callee(function, self.source);
                if !callee.is_empty() {
                    self.calls.push(PendingCall {
                        caller: caller.clone(),
                        last_segment: last_segment(&callee),
                        callee,
                        line: node.start_position().row + 1,
                    });
                }
            }
        }
        for child in node.named_children(&mut node.walk()) {
            self.collect_calls(child, &caller);
        }
    }
}

fn find_named_child<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let mut cursor = node.walk();
    let found = node
        .named_children(&mut cursor)
        .find(|child| child.kind() == kind);
    found
}

fn python_callee(node: Node<'_>, source: &str) -> String {
    match node.kind() {
        "identifier" | "attribute" | "subscript" | "call" => {
            node_text(node, source).trim().to_string()
        }
        _ => node_text(node, source).trim().to_string(),
    }
}

fn split_top_level_commas(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (idx, ch) in text.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&text[start..idx]);
                start = idx + ch.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&text[start..]);
    out
}

fn python_module_id(source_file: &str, raw_module: &str) -> String {
    let module = raw_module.trim().trim_matches(|c| c == '(' || c == ')');
    let dots = module.chars().take_while(|c| *c == '.').count();
    let rest = &module[dots..];
    if dots == 0 {
        let path = rest.trim().replace('.', "/");
        return make_id(&[&path]);
    }

    let mut base = super::dirname(source_file).to_string();
    for _ in 1..dots {
        base = super::dirname(&base).to_string();
    }
    if rest.is_empty() {
        let package = if base.is_empty() {
            "__init__".to_string()
        } else {
            format!("{base}/__init__")
        };
        return make_id(&[&package]);
    }
    let module_path = rest.trim().replace('.', "/");
    let full = if base.is_empty() {
        module_path
    } else {
        format!("{base}/{module_path}")
    };
    make_id(&[&full])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;
    use graphify_core::resolve::parse_source_location;

    const SOURCE: &str = r#"import os
from . import utils

class Base:
    def run(self, x):
        return helper(x)

class Child(Base):
    def run(self, x):
        return self.other(x)
    def other(self, y):
        return y

def helper(v):
    return v + 1
"#;

    #[test]
    fn extracts_python_nodes_edges_and_spans() {
        let batch = extract("pkg/mod.py", SOURCE);
        let node = |id: &str| {
            batch
                .nodes
                .iter()
                .find(|n| n.id == id)
                .unwrap_or_else(|| panic!("missing node {id}"))
        };
        let edge = |source: &str, target: &str, relation: &str| {
            batch
                .edges
                .iter()
                .find(|e| e.source == source && e.target == target && e.relation == relation)
                .unwrap_or_else(|| panic!("missing edge {source} -{relation}-> {target}"))
        };

        assert_eq!(node("pkg_mod").node_type.as_deref(), Some("file"));
        assert_eq!(node("pkg_mod").label, "mod.py");

        let base = node("pkg_mod_base");
        assert_eq!(base.label, "Base");
        assert_eq!(base.node_type.as_deref(), Some("class"));
        assert_eq!(
            parse_source_location(base.source_location.as_deref()),
            (4, 6)
        );

        let child = node("pkg_mod_child");
        assert_eq!(child.label, "Child");
        assert_eq!(
            parse_source_location(child.source_location.as_deref()),
            (8, 12)
        );

        let run_base = node("pkg_mod_base_run");
        assert_eq!(run_base.label, ".run()");
        assert_eq!(run_base.node_type.as_deref(), Some("method"));
        assert_eq!(
            parse_source_location(run_base.source_location.as_deref()),
            (5, 6)
        );

        let helper = node("pkg_mod_helper");
        assert_eq!(helper.label, "helper()");
        assert_eq!(helper.node_type.as_deref(), Some("function"));
        assert_eq!(
            parse_source_location(helper.source_location.as_deref()),
            (14, 15)
        );

        edge("pkg_mod", "pkg_mod_base", "contains");
        edge("pkg_mod_base", "pkg_mod_base_run", "method");
        edge("pkg_mod_child", "pkg_mod_child_other", "method");
        edge("pkg_mod_child", "pkg_mod_base", "inherits");

        let import_os = edge("pkg_mod", "os", "imports");
        assert_eq!(import_os.source_location.as_deref(), Some("L1"));
        let import_utils = edge("pkg_mod", "pkg_init", "imports_from");
        assert_eq!(import_utils.source_location.as_deref(), Some("L2"));

        let call = edge("pkg_mod_base_run", "pkg_mod_helper", "calls");
        assert_eq!(call.source_location.as_deref(), Some("L6"));
        assert_eq!(call.context.as_deref(), Some("call"));
        edge("pkg_mod_child_run", "pkg_mod_child_other", "calls");
    }

    #[test]
    fn trait_dispatch_reports_extensions() {
        let extractor = PythonExtractor;
        assert_eq!(extractor.name(), "python");
        assert!(extractor.extensions().contains(&"py"));
        let batch = extractor.extract("a.py", "def f():\n    pass\n");
        assert!(batch.nodes.iter().any(|n| n.label == "f()"));
    }
}
