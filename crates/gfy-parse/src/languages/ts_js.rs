//! JavaScript / TypeScript / JSX / TSX AST extractor.
//!
//! `.js`, `.jsx`, `.mjs` and `.cjs` use the JavaScript grammar; `.ts`, `.mts`
//! and `.cts` use the TypeScript grammar; `.tsx` uses the TSX grammar.

use std::collections::BTreeMap;

use gfy_core::ir::{ExtractionBatch, RawEdge};
use tree_sitter::{Language, Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, resolve_relative,
    strip_extension, PendingCall, PendingEdge,
};

/// Extractor for JavaScript and TypeScript source files.
pub struct TsJsExtractor;

impl super::Extractor for TsJsExtractor {
    fn name(&self) -> &'static str {
        "ts_js"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract classes, functions, arrow functions, methods, imports and calls
/// from a JS/TS source file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let Some(mut parser) = parser_for(source_file) else {
        return ExtractionBatch::new();
    };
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

    let mut ctx = TsJsContext {
        source_file,
        source,
        batch: &mut batch,
        file_id,
        symbols: BTreeMap::new(),
        def_ids: BTreeMap::new(),
        used_ids: std::collections::BTreeSet::new(),
        calls: Vec::new(),
        pending_edges: Vec::new(),
        dynamic_imports: Vec::new(),
    };
    ctx.used_ids.insert(ctx.file_id.clone());
    ctx.collect_defs(tree.root_node(), &ctx.file_id.clone(), false);
    ctx.collect_imports(tree.root_node());
    ctx.collect_calls(tree.root_node(), &ctx.file_id.clone(), source);
    let file_id = ctx.file_id.clone();
    let mut batch = std::mem::take(ctx.batch);
    let symbols = ctx.symbols;
    let calls = ctx.calls;
    let edges = ctx.pending_edges;
    let dynamic_imports = ctx.dynamic_imports;
    let _ = file_id;
    for edge in dynamic_imports {
        batch.push_edge(edge);
    }
    flush_pending(&mut batch, source_file, &symbols, calls, edges);
    batch
}

fn parser_for(source_file: &str) -> Option<Parser> {
    let ext = source_file.rsplit('.').next()?.to_ascii_lowercase();
    let language: Language = match ext.as_str() {
        "ts" | "mts" | "cts" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        "js" | "jsx" | "mjs" | "cjs" => tree_sitter_javascript::LANGUAGE.into(),
        _ => return None,
    };
    let mut parser = Parser::new();
    parser.set_language(&language).ok()?;
    Some(parser)
}

struct TsJsContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: std::collections::BTreeSet<String>,
    calls: Vec<PendingCall>,
    pending_edges: Vec<PendingEdge>,
    dynamic_imports: Vec<RawEdge>,
}

impl TsJsContext<'_, '_> {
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
            "class_declaration"
            | "abstract_class_declaration"
            | "class"
            | "interface_declaration" => {
                let Some(name_node) = node.child_by_field_name("name") else {
                    for child in node.named_children(&mut node.walk()) {
                        self.collect_defs(child, parent_id, parent_is_class);
                    }
                    return;
                };
                let name = node_text(name_node, self.source).trim().to_string();
                if name.is_empty() {
                    return;
                }
                let line = node.start_position().row + 1;
                let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                let location = node_location(node);
                let is_interface = node.kind() == "interface_declaration";
                let raw = code_node(
                    id.clone(),
                    name.clone(),
                    self.source_file,
                    location.clone(),
                    if is_interface { "interface" } else { "class" },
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

                self.collect_heritage(node, &id, line);

                if let Some(body) = node.child_by_field_name("body") {
                    for child in body.named_children(&mut body.walk()) {
                        self.collect_defs(child, &id, true);
                    }
                } else {
                    for child in node.named_children(&mut node.walk()) {
                        if child.id() != name_node.id() {
                            self.collect_defs(child, &id, true);
                        }
                    }
                }
                return;
            }
            "method_definition" | "method_signature" | "abstract_method_signature" => {
                let name = node
                    .child_by_field_name("name")
                    .map(|n| node_text(n, self.source).trim().to_string())
                    .unwrap_or_default();
                if name.is_empty() {
                    return;
                }
                let line = node.start_position().row + 1;
                let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                let location = node_location(node);
                let raw = code_node(
                    id.clone(),
                    format!(".{name}()"),
                    self.source_file,
                    location.clone(),
                    "method",
                );
                add_contained_node(
                    self.batch,
                    raw,
                    parent_id,
                    "method",
                    self.source_file,
                    &location,
                );
                register_symbol(&mut self.symbols, &name, &id);
                self.def_ids
                    .insert((node.start_byte(), node.end_byte()), id.clone());

                for child in node.named_children(&mut node.walk()) {
                    self.collect_defs(child, &id, false);
                }
                return;
            }
            "function_declaration"
            | "generator_function_declaration"
            | "function_expression"
            | "function"
            | "generator_function" => {
                let name = node
                    .child_by_field_name("name")
                    .map(|n| node_text(n, self.source).trim().to_string())
                    .unwrap_or_default();
                if name.is_empty() {
                    for child in node.named_children(&mut node.walk()) {
                        self.collect_defs(child, parent_id, parent_is_class);
                    }
                    return;
                }
                let line = node.start_position().row + 1;
                let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                let location = node_location(node);
                let raw = code_node(
                    id.clone(),
                    format!("{name}()"),
                    self.source_file,
                    location.clone(),
                    "function",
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
                for child in node.named_children(&mut node.walk()) {
                    self.collect_defs(child, &id, false);
                }
                return;
            }
            "variable_declarator" => {
                let Some(value) = node.child_by_field_name("value") else {
                    return;
                };
                if matches!(
                    value.kind(),
                    "arrow_function" | "function_expression" | "function" | "generator_function"
                ) {
                    let name = node
                        .child_by_field_name("name")
                        .map(|n| node_text(n, self.source).trim().to_string())
                        .unwrap_or_default();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                        let location = node_location(node);
                        let raw = code_node(
                            id.clone(),
                            format!("{name}()"),
                            self.source_file,
                            location.clone(),
                            "function",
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
                        self.def_ids
                            .insert((value.start_byte(), value.end_byte()), id.clone());
                        for child in value.named_children(&mut value.walk()) {
                            self.collect_defs(child, &id, false);
                        }
                        return;
                    }
                }
                for child in node.named_children(&mut node.walk()) {
                    self.collect_defs(child, parent_id, parent_is_class);
                }
                return;
            }
            "public_field_definition" | "field_definition" => {
                let Some(value) = node.child_by_field_name("value") else {
                    for child in node.named_children(&mut node.walk()) {
                        self.collect_defs(child, parent_id, parent_is_class);
                    }
                    return;
                };
                if matches!(
                    value.kind(),
                    "arrow_function" | "function_expression" | "function"
                ) {
                    let name = node
                        .child_by_field_name("name")
                        .map(|n| node_text(n, self.source).trim().to_string())
                        .unwrap_or_default();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                        let location = node_location(node);
                        let raw = code_node(
                            id.clone(),
                            format!(".{name}()"),
                            self.source_file,
                            location.clone(),
                            "method",
                        );
                        add_contained_node(
                            self.batch,
                            raw,
                            parent_id,
                            "method",
                            self.source_file,
                            &location,
                        );
                        register_symbol(&mut self.symbols, &name, &id);
                        self.def_ids
                            .insert((node.start_byte(), node.end_byte()), id.clone());
                        self.def_ids
                            .insert((value.start_byte(), value.end_byte()), id.clone());
                        for child in value.named_children(&mut value.walk()) {
                            self.collect_defs(child, &id, false);
                        }
                        return;
                    }
                }
                for child in node.named_children(&mut node.walk()) {
                    self.collect_defs(child, parent_id, parent_is_class);
                }
                return;
            }
            "enum_declaration" => {
                let name = node
                    .child_by_field_name("name")
                    .map(|n| node_text(n, self.source).trim().to_string())
                    .unwrap_or_default();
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
                    "enum",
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

                if let Some(body) = node.child_by_field_name("body") {
                    for child in body.named_children(&mut body.walk()) {
                        let member_name = match child.kind() {
                            "property_identifier" => {
                                node_text(child, self.source).trim().to_string()
                            }
                            "enum_assignment" => child
                                .child_by_field_name("name")
                                .map(|n| node_text(n, self.source).trim().to_string())
                                .unwrap_or_default(),
                            _ => String::new(),
                        };
                        if member_name.is_empty() {
                            continue;
                        }
                        let m_line = child.start_position().row + 1;
                        let m_id = self.fresh_id(make_id(&[&id, &member_name]), m_line);
                        let m_loc = node_location(child);
                        let m_raw = code_node(
                            m_id.clone(),
                            member_name.clone(),
                            self.source_file,
                            m_loc.clone(),
                            "enum_member",
                        );
                        add_contained_node(
                            self.batch,
                            m_raw,
                            &id,
                            "contains",
                            self.source_file,
                            &m_loc,
                        );
                        register_symbol(&mut self.symbols, &member_name, &m_id);
                    }
                }
                return;
            }
            "type_alias_declaration" => {
                let name = node
                    .child_by_field_name("name")
                    .map(|n| node_text(n, self.source).trim().to_string())
                    .unwrap_or_default();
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
                    "type",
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
            "lexical_declaration" | "variable_declaration" if parent_id == self.file_id => {
                for child in node.named_children(&mut node.walk()) {
                    if child.kind() != "variable_declarator" {
                        continue;
                    }
                    let Some(value) = child.child_by_field_name("value") else {
                        continue;
                    };
                    if matches!(
                        value.kind(),
                        "arrow_function"
                            | "function_expression"
                            | "function"
                            | "generator_function"
                    ) {
                        self.collect_defs(child, parent_id, parent_is_class);
                        continue;
                    }
                    let Some(name_node) = child.child_by_field_name("name") else {
                        continue;
                    };
                    if name_node.kind() != "identifier" {
                        continue;
                    }
                    let name = node_text(name_node, self.source).trim().to_string();
                    if name.is_empty() {
                        continue;
                    }
                    let line = child.start_position().row + 1;
                    let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                    let location = node_location(child);
                    let raw = code_node(
                        id.clone(),
                        name.clone(),
                        self.source_file,
                        location.clone(),
                        "const",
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
                }
                return;
            }
            _ => {}
        }
        for child in node.named_children(&mut node.walk()) {
            self.collect_defs(child, parent_id, parent_is_class);
        }
    }

    fn collect_heritage(&mut self, node: Node<'_>, class_id: &str, line: usize) {
        let mut stack = vec![node];
        while let Some(current) = stack.pop() {
            if matches!(current.kind(), "extends_clause" | "implements_clause") {
                let relation = if current.kind() == "extends_clause" {
                    "inherits"
                } else {
                    "implements"
                };
                let text = node_text(current, self.source);
                let body = if let Some(rest) = text.trim().strip_prefix("extends") {
                    rest
                } else if let Some(rest) = text.trim().strip_prefix("implements") {
                    rest
                } else {
                    text
                };
                for base in split_type_list(body) {
                    let base_name = base.trim();
                    if base_name.is_empty() {
                        continue;
                    }
                    let last = last_segment(base_name);
                    if !last.is_empty() {
                        self.pending_edges.push(PendingEdge {
                            source: class_id.to_string(),
                            target_name: last,
                            relation,
                            line,
                        });
                    }
                }
                continue;
            }
            for child in current.named_children(&mut current.walk()) {
                // Only descend through the class header; method bodies are not heritage.
                if matches!(
                    child.kind(),
                    "class_body" | "statement_block" | "function_expression"
                ) {
                    continue;
                }
                stack.push(child);
            }
        }
    }

    fn collect_imports(&mut self, node: Node<'_>) {
        match node.kind() {
            "import_statement" => {
                if let Some(spec_node) = find_descendant_of_kind(node, "string") {
                    let spec = unquote(node_text(spec_node, self.source));
                    if !spec.is_empty() {
                        let target = js_specifier_id(self.source_file, &spec);
                        let line = node.start_position().row + 1;
                        let mut edge = import_edge(
                            self.file_id.clone(),
                            target,
                            "imports_from",
                            self.source_file,
                            line,
                        );
                        let text = node_text(node, self.source).trim_start();
                        if text.starts_with("import type") || text.starts_with("export type") {
                            edge.type_only = true;
                        }
                        self.batch.push_edge(edge);
                    }
                }
            }
            "export_statement" => {
                let text = node_text(node, self.source);
                if text.contains(" from ") {
                    if let Some(spec_node) = find_descendant_of_kind(node, "string") {
                        let spec = unquote(node_text(spec_node, self.source));
                        if !spec.is_empty() {
                            let target = js_specifier_id(self.source_file, &spec);
                            let line = node.start_position().row + 1;
                            let mut edge = import_edge(
                                self.file_id.clone(),
                                target,
                                "re_exports",
                                self.source_file,
                                line,
                            );
                            edge.context = Some("re-export".to_string());
                            if text.trim_start().starts_with("export type") {
                                edge.type_only = true;
                            }
                            self.batch.push_edge(edge);
                        }
                    }
                }
            }
            _ => {}
        }
        for child in node.named_children(&mut node.walk()) {
            self.collect_imports(child);
        }
    }

    fn collect_calls(&mut self, node: Node<'_>, current_caller: &str, source: &str) {
        let caller = self
            .def_ids
            .get(&(node.start_byte(), node.end_byte()))
            .cloned()
            .unwrap_or_else(|| current_caller.to_string());

        let line = node.start_position().row + 1;
        match node.kind() {
            "call_expression" => {
                if let Some(function) = node.child_by_field_name("function") {
                    let callee = js_callee(function, source);
                    if callee == "require" || callee == "import" {
                        if let Some(spec) = first_string_argument(node, source) {
                            let target = js_specifier_id(self.source_file, &spec);
                            let relation = if callee == "import" {
                                "dynamic_import"
                            } else {
                                "imports_from"
                            };
                            let edge = import_edge(
                                caller.clone(),
                                target,
                                relation,
                                self.source_file,
                                line,
                            );
                            self.dynamic_imports.push(edge);
                        }
                    } else if !callee.is_empty() {
                        self.calls.push(PendingCall {
                            caller: caller.clone(),
                            last_segment: last_segment(&callee),
                            callee,
                            line,
                        });
                    }
                }
            }
            "new_expression" => {
                if let Some(constructor) = node
                    .child_by_field_name("constructor")
                    .or_else(|| node.child_by_field_name("function"))
                {
                    let callee = js_callee(constructor, source);
                    if !callee.is_empty() {
                        self.calls.push(PendingCall {
                            caller: caller.clone(),
                            last_segment: last_segment(&callee),
                            callee,
                            line,
                        });
                    }
                }
            }
            "jsx_opening_element" | "jsx_self_closing_element" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let callee = node_text(name_node, source).trim().to_string();
                    if callee
                        .chars()
                        .next()
                        .map(|c| c.is_ascii_uppercase())
                        .unwrap_or(false)
                    {
                        self.calls.push(PendingCall {
                            caller: caller.clone(),
                            last_segment: last_segment(&callee),
                            callee,
                            line,
                        });
                    }
                }
            }
            _ => {}
        }
        for child in node.named_children(&mut node.walk()) {
            self.collect_calls(child, &caller, source);
        }
    }
}

fn find_descendant_of_kind<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == kind {
            return Some(child);
        }
        if let Some(found) = find_descendant_of_kind(child, kind) {
            return Some(found);
        }
    }
    None
}

fn unquote(text: &str) -> String {
    text.trim()
        .trim_matches(|c| c == '"' || c == '\'' || c == '`')
        .to_string()
}

fn js_callee(node: Node<'_>, source: &str) -> String {
    let cleaned = node_text(node, source).trim();
    cleaned
        .strip_prefix("await ")
        .unwrap_or(cleaned)
        .trim()
        .to_string()
}

fn first_string_argument(node: Node<'_>, source: &str) -> Option<String> {
    let args = node.child_by_field_name("arguments")?;
    let mut cursor = args.walk();
    for child in args.named_children(&mut cursor) {
        if child.kind() == "string" || child.kind() == "template_string" {
            return Some(unquote(node_text(child, source)));
        }
        break;
    }
    None
}

fn split_type_list(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut angle = 0i32;
    for ch in body.chars() {
        match ch {
            '<' => {
                angle += 1;
                current.push(ch);
            }
            '>' => {
                if angle > 0 {
                    angle -= 1;
                }
                current.push(ch);
            }
            ',' if angle == 0 => {
                out.push(strip_type_args(current.trim()));
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    if !current.trim().is_empty() {
        out.push(strip_type_args(current.trim()));
    }
    out
}

fn strip_type_args(text: &str) -> String {
    let end = text.find('<').unwrap_or(text.len());
    text[..end].trim().to_string()
}

fn js_specifier_id(source_file: &str, specifier: &str) -> String {
    let spec = specifier.trim();
    if spec.starts_with('.') {
        let resolved = resolve_relative(source_file, spec);
        let without_ext = strip_extension(&resolved);
        make_id(&[&without_ext])
    } else if spec.starts_with('/') {
        let without_ext = strip_extension(spec.trim_start_matches('/'));
        make_id(&[&without_ext])
    } else {
        make_id(&["ref", spec])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;
    use gfy_core::resolve::parse_source_location;

    const TS_SOURCE: &str = r#"import { helper } from "./utils";
import React from "react";

export class Service {
  constructor(private n: number) {}
  run(x: number): number {
    return helper(x);
  }
  stop(): void {}
}

export const compute = (x: number): number => helper(x);

function helper(x: number): number {
  return x + 1;
}
"#;

    #[test]
    fn extracts_ts_nodes_edges_and_spans() {
        let batch = extract("src/app.ts", TS_SOURCE);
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

        assert_eq!(node("src_app").node_type.as_deref(), Some("file"));
        let service = node("src_app_service");
        assert_eq!(service.label, "Service");
        assert_eq!(service.node_type.as_deref(), Some("class"));
        assert_eq!(
            parse_source_location(service.source_location.as_deref()),
            (4, 10)
        );

        let run = node("src_app_service_run");
        assert_eq!(run.label, ".run()");
        assert_eq!(run.node_type.as_deref(), Some("method"));
        assert_eq!(
            parse_source_location(run.source_location.as_deref()),
            (6, 8)
        );
        let constructor = node("src_app_service_constructor");
        assert_eq!(constructor.label, ".constructor()");
        assert_eq!(
            parse_source_location(constructor.source_location.as_deref()),
            (5, 5)
        );

        let compute = node("src_app_compute");
        assert_eq!(compute.label, "compute()");
        assert_eq!(compute.node_type.as_deref(), Some("function"));
        assert_eq!(
            parse_source_location(compute.source_location.as_deref()),
            (12, 12)
        );
        let helper = node("src_app_helper");
        assert_eq!(helper.label, "helper()");
        assert_eq!(
            parse_source_location(helper.source_location.as_deref()),
            (14, 16)
        );

        edge("src_app", "src_app_service", "contains");
        edge("src_app_service", "src_app_service_run", "method");
        edge("src_app_service", "src_app_service_constructor", "method");
        edge("src_app_service", "src_app_service_stop", "method");

        let utils = edge("src_app", "src_utils", "imports_from");
        assert_eq!(utils.source_location.as_deref(), Some("L1"));
        let react = edge("src_app", "ref_react", "imports_from");
        assert_eq!(react.source_location.as_deref(), Some("L2"));

        let run_call = edge("src_app_service_run", "src_app_helper", "calls");
        assert_eq!(run_call.source_location.as_deref(), Some("L7"));
        let compute_call = edge("src_app_compute", "src_app_helper", "calls");
        assert_eq!(compute_call.source_location.as_deref(), Some("L12"));
    }

    #[test]
    fn extracts_js_require_and_class_methods() {
        let source = r#"const { helper } = require('./util');
class Box {
  open() {
    return helper();
  }
}
"#;
        let batch = extract("src/box.js", source);
        let box_node = batch.nodes.iter().find(|n| n.id == "src_box_box").unwrap();
        assert_eq!(box_node.label, "Box");
        assert_eq!(
            parse_source_location(box_node.source_location.as_deref()),
            (2, 6)
        );
        let open = batch
            .nodes
            .iter()
            .find(|n| n.id == "src_box_box_open")
            .unwrap();
        assert_eq!(open.label, ".open()");
        assert_eq!(
            parse_source_location(open.source_location.as_deref()),
            (3, 5)
        );
        assert!(batch.edges.iter().any(|e| {
            e.source == "src_box" && e.target == "src_util" && e.relation == "imports_from"
        }));
        assert!(batch.edges.iter().any(|e| {
            e.source == "src_box_box_open" && e.target == "helper" && e.relation == "calls"
        }));
    }

    #[test]
    fn dispatches_all_js_ts_extensions() {
        let extractor = TsJsExtractor;
        for ext in ["js", "jsx", "ts", "tsx"] {
            assert!(extractor.extensions().contains(&ext));
        }
        let tsx = extract("src/App.tsx", "export function App() { return <div />; }\n");
        assert!(tsx.nodes.iter().any(|n| n.id == "src_app_app"));
        let jsx = extract("src/App.jsx", "export function App() { return <div />; }\n");
        assert!(jsx.nodes.iter().any(|n| n.id == "src_app_app"));
    }
}
