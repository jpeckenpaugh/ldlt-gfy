//! Rust AST extractor built on `tree-sitter-rust`.

use std::collections::BTreeMap;

use gfy_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall, PendingEdge,
};

/// Extractor for Rust source files.
pub struct RustExtractor;

impl super::Extractor for RustExtractor {
    fn name(&self) -> &'static str {
        "rust"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["rs"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract structs, enums, traits, impls, functions, methods, `use` imports and
/// calls from a Rust source file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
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

    let mut ctx = RustContext {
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
    let mut batch = std::mem::take(ctx.batch);
    let symbols = ctx.symbols;
    let calls = ctx.calls;
    let edges = ctx.pending_edges;
    flush_pending(&mut batch, source_file, &symbols, calls, edges);
    batch
}

struct RustContext<'a, 'b> {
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

impl RustContext<'_, '_> {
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
            "struct_item" | "enum_item" | "trait_item" => {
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
                let node_type = match node.kind() {
                    "struct_item" => "struct",
                    "enum_item" => "enum",
                    _ => "trait",
                };
                let raw = code_node(
                    id.clone(),
                    name.clone(),
                    self.source_file,
                    location.clone(),
                    node_type,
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

                let child_in_type_body = node.kind() == "trait_item";
                if let Some(body) = node.child_by_field_name("body") {
                    for child in body.named_children(&mut body.walk()) {
                        self.collect_defs(child, &id, child_in_type_body);
                    }
                } else {
                    for child in node.named_children(&mut node.walk()) {
                        if child.id() != name_node.id() {
                            self.collect_defs(child, &id, false);
                        }
                    }
                }
                return;
            }
            "impl_item" => {
                let Some(type_node) = node.child_by_field_name("type") else {
                    return;
                };
                let type_name = rust_type_name(type_node, self.source);
                if type_name.is_empty() {
                    return;
                }
                let trait_name = node
                    .child_by_field_name("trait")
                    .map(|n| rust_type_name(n, self.source))
                    .filter(|name| !name.is_empty());
                let line = node.start_position().row + 1;
                let id = if let Some(trait_name) = &trait_name {
                    self.fresh_id(make_id(&[parent_id, "impl", trait_name, &type_name]), line)
                } else {
                    self.fresh_id(make_id(&[parent_id, "impl", &type_name]), line)
                };
                let location = node_location(node);
                let label = if let Some(trait_name) = &trait_name {
                    format!("impl {trait_name} for {type_name}")
                } else {
                    format!("impl {type_name}")
                };
                let raw = code_node(
                    id.clone(),
                    label,
                    self.source_file,
                    location.clone(),
                    "impl",
                );
                add_contained_node(
                    self.batch,
                    raw,
                    parent_id,
                    "contains",
                    self.source_file,
                    &location,
                );
                self.def_ids
                    .insert((node.start_byte(), node.end_byte()), id.clone());

                self.pending_edges.push(PendingEdge {
                    source: id.clone(),
                    target_name: type_name.clone(),
                    relation: "references",
                    line,
                });
                if let Some(trait_name) = trait_name {
                    self.pending_edges.push(PendingEdge {
                        source: id.clone(),
                        target_name: trait_name,
                        relation: "implements",
                        line,
                    });
                }

                if let Some(body) = node.child_by_field_name("body") {
                    for child in body.named_children(&mut body.walk()) {
                        self.collect_defs(child, &id, true);
                    }
                }
                return;
            }
            "function_item" | "function_signature_item" => {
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
                let (label, node_type, relation) = if in_type_body {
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

                for child in node.named_children(&mut node.walk()) {
                    if Some(child.id()) == Some(name_node.id()) {
                        continue;
                    }
                    self.collect_defs(child, &id, false);
                }
                return;
            }
            "const_item" | "static_item" | "type_item" => {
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
                let label = if in_type_body && node.kind() != "type_item" {
                    format!(".{name}")
                } else {
                    name.clone()
                };
                let node_type = match node.kind() {
                    "type_item" => "type",
                    _ => "const",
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
                    "contains",
                    self.source_file,
                    &location,
                );
                register_symbol(&mut self.symbols, &name, &id);
                return;
            }
            "enum_variant" => {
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
                    "enum_variant",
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
                return;
            }
            _ => {}
        }
        for child in node.named_children(&mut node.walk()) {
            self.collect_defs(child, parent_id, in_type_body);
        }
    }

    fn collect_imports(&mut self, node: Node<'_>) {
        if node.kind() == "use_declaration" {
            let argument = node
                .child_by_field_name("argument")
                .or_else(|| node.named_children(&mut node.walk()).next());
            let Some(argument) = argument else {
                return;
            };
            let text = node_text(argument, self.source);
            let line = node.start_position().row + 1;
            let mut seen = std::collections::BTreeSet::new();
            for leaf in parse_use_tree(text) {
                if leaf.is_empty() {
                    continue;
                }
                let target = make_id(&[&leaf]);
                if target.is_empty() || !seen.insert(target.clone()) {
                    continue;
                }
                self.batch.push_edge(import_edge(
                    self.file_id.clone(),
                    target,
                    "imports_from",
                    self.source_file,
                    line,
                ));
            }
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

        if node.kind() == "call_expression" {
            if let Some(function) = node.child_by_field_name("function") {
                let callee = rust_callee(function, self.source);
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

fn rust_type_name(node: Node<'_>, source: &str) -> String {
    match node.kind() {
        "type_identifier" | "identifier" => node_text(node, source).trim().to_string(),
        "generic_type" => node
            .child_by_field_name("type")
            .map(|inner| rust_type_name(inner, source))
            .unwrap_or_else(|| strip_generics(node_text(node, source))),
        "scoped_type_identifier" => last_segment(node_text(node, source)),
        "reference_type" | "pointer_type" | "array_type" | "tuple_type" | "slice_type" => node
            .named_children(&mut node.walk())
            .find_map(|child| {
                let name = rust_type_name(child, source);
                if name.is_empty() {
                    None
                } else {
                    Some(name)
                }
            })
            .unwrap_or_default(),
        _ => strip_generics(node_text(node, source)),
    }
}

fn strip_generics(text: &str) -> String {
    let cleaned = text
        .trim()
        .trim_start_matches('&')
        .trim_start_matches("mut ")
        .trim();
    let before = cleaned.split('<').next().unwrap_or(cleaned);
    last_segment(before.trim())
}

fn rust_callee(node: Node<'_>, source: &str) -> String {
    match node.kind() {
        "generic_function" => node
            .child_by_field_name("function")
            .map(|inner| rust_callee(inner, source))
            .unwrap_or_else(|| node_text(node, source).trim().to_string()),
        _ => node_text(node, source).trim().to_string(),
    }
}

fn parse_use_tree(text: &str) -> Vec<String> {
    parse_use_tree_inner(text, "")
}

fn parse_use_tree_inner(text: &str, parent_last: &str) -> Vec<String> {
    let mut tree = text.trim().trim_end_matches(';').trim();
    while let Some(rest) = tree.strip_prefix("::") {
        tree = rest.trim();
    }
    if tree.is_empty() {
        return Vec::new();
    }

    // Grouped use list: `path::{a, b::{c, self}}`.
    if let Some(open) = find_top_level_char(tree, '{') {
        let close = tree.rfind('}').unwrap_or(tree.len());
        let prefix = tree[..open].trim().trim_end_matches(':').trim();
        let prefix_last = last_segment(prefix);
        let content = &tree[open + 1..close];
        let mut out = Vec::new();
        for item in split_top_level_commas(content) {
            out.extend(parse_use_tree_inner(item, &prefix_last));
        }
        return out;
    }

    let before_alias = tree.split(" as ").next().unwrap_or(tree).trim();
    let path = before_alias.trim_end_matches("::*").trim();
    if path == "self" || path.is_empty() {
        if path == "self" && !parent_last.is_empty() {
            return vec![parent_last.to_string()];
        }
        return Vec::new();
    }
    if path == "*" {
        return if parent_last.is_empty() {
            Vec::new()
        } else {
            vec![parent_last.to_string()]
        };
    }
    let leaf = last_segment(path);
    if leaf.is_empty() {
        Vec::new()
    } else {
        vec![leaf]
    }
}

fn find_top_level_char(text: &str, needle: char) -> Option<usize> {
    let mut depth = 0i32;
    for (idx, ch) in text.char_indices() {
        match ch {
            '<' | '(' | '[' => depth += 1,
            '{' if depth == 0 && needle == '{' => return Some(idx),
            '>' | ')' | ']' => {
                if depth > 0 {
                    depth -= 1;
                }
            }
            _ => {}
        }
    }
    if needle != '{' {
        text.find(needle)
    } else {
        None
    }
}

fn split_top_level_commas(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (idx, ch) in text.char_indices() {
        match ch {
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' => depth -= 1,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;
    use gfy_core::resolve::parse_source_location;

    const SOURCE: &str = r#"use std::collections::HashMap;
use crate::util::helper;

pub struct Engine {
    cache: HashMap<String, usize>,
}

pub enum State {
    Idle,
    Running,
}

pub trait Runner {
    fn run(&self);
}

impl Runner for Engine {
    fn run(&self) {
        helper();
    }
}

impl Engine {
    fn new() -> Self {
        Engine { cache: HashMap::new() }
    }
}

pub fn boot() {
    let engine = Engine::new();
    engine.run();
}
"#;

    #[test]
    fn extracts_rust_nodes_edges_and_spans() {
        let batch = extract("src/engine.rs", SOURCE);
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

        assert_eq!(node("src_engine").node_type.as_deref(), Some("file"));

        let engine = node("src_engine_engine");
        assert_eq!(engine.label, "Engine");
        assert_eq!(engine.node_type.as_deref(), Some("struct"));
        assert_eq!(
            parse_source_location(engine.source_location.as_deref()),
            (4, 6)
        );

        let state = node("src_engine_state");
        assert_eq!(state.label, "State");
        assert_eq!(state.node_type.as_deref(), Some("enum"));
        assert_eq!(
            parse_source_location(state.source_location.as_deref()),
            (8, 11)
        );

        let runner = node("src_engine_runner");
        assert_eq!(runner.label, "Runner");
        assert_eq!(runner.node_type.as_deref(), Some("trait"));
        assert_eq!(
            parse_source_location(runner.source_location.as_deref()),
            (13, 15)
        );
        let trait_run = node("src_engine_runner_run");
        assert_eq!(trait_run.label, ".run()");
        assert_eq!(trait_run.node_type.as_deref(), Some("method"));
        assert_eq!(
            parse_source_location(trait_run.source_location.as_deref()),
            (14, 14)
        );

        let trait_impl = node("src_engine_impl_runner_engine");
        assert_eq!(trait_impl.label, "impl Runner for Engine");
        assert_eq!(trait_impl.node_type.as_deref(), Some("impl"));
        assert_eq!(
            parse_source_location(trait_impl.source_location.as_deref()),
            (17, 21)
        );
        let impl_run = node("src_engine_impl_runner_engine_run");
        assert_eq!(impl_run.label, ".run()");
        assert_eq!(
            parse_source_location(impl_run.source_location.as_deref()),
            (18, 20)
        );

        let inherent_impl = node("src_engine_impl_engine");
        assert_eq!(inherent_impl.label, "impl Engine");
        assert_eq!(
            parse_source_location(inherent_impl.source_location.as_deref()),
            (23, 27)
        );
        let new_method = node("src_engine_impl_engine_new");
        assert_eq!(new_method.label, ".new()");
        assert_eq!(
            parse_source_location(new_method.source_location.as_deref()),
            (24, 26)
        );

        let boot = node("src_engine_boot");
        assert_eq!(boot.label, "boot()");
        assert_eq!(boot.node_type.as_deref(), Some("function"));
        assert_eq!(
            parse_source_location(boot.source_location.as_deref()),
            (29, 32)
        );

        edge("src_engine", "src_engine_engine", "contains");
        edge("src_engine", "src_engine_state", "contains");
        edge("src_engine", "src_engine_runner", "contains");
        edge("src_engine", "src_engine_impl_runner_engine", "contains");
        edge(
            "src_engine_impl_runner_engine",
            "src_engine_runner",
            "implements",
        );
        edge(
            "src_engine_impl_runner_engine",
            "src_engine_engine",
            "references",
        );
        edge(
            "src_engine_impl_runner_engine",
            "src_engine_impl_runner_engine_run",
            "method",
        );

        let hashmap = edge("src_engine", "hashmap", "imports_from");
        assert_eq!(hashmap.source_location.as_deref(), Some("L1"));
        let helper = edge("src_engine", "helper", "imports_from");
        assert_eq!(helper.source_location.as_deref(), Some("L2"));

        let helper_call = edge("src_engine_impl_runner_engine_run", "helper", "calls");
        assert_eq!(helper_call.source_location.as_deref(), Some("L19"));
        let boot_call = edge("src_engine_boot", "src_engine_impl_engine_new", "calls");
        assert_eq!(boot_call.source_location.as_deref(), Some("L30"));
        // `HashMap::new()` must not resolve to the unrelated local `Engine::new`.
        assert!(batch.edges.iter().any(|e| {
            e.source == "src_engine_impl_engine_new"
                && e.target == "HashMap::new"
                && e.relation == "calls"
        }));
    }

    #[test]
    fn parses_grouped_use_trees() {
        assert_eq!(
            parse_use_tree("crate::auth::{self, Token as T, verify}"),
            vec!["auth", "Token", "verify"]
        );
        assert_eq!(parse_use_tree("std::io::*"), vec!["io"]);
    }

    #[test]
    fn trait_dispatch_reports_extension() {
        let extractor = RustExtractor;
        assert_eq!(extractor.name(), "rust");
        assert_eq!(extractor.extensions(), &["rs"]);
        let batch = extractor.extract("lib.rs", "fn main() {}\n");
        assert!(batch.nodes.iter().any(|n| n.label == "main()"));
    }
}
