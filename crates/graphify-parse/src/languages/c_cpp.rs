//! C and C++ AST extractor built on `tree-sitter-c` and `tree-sitter-cpp`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall, PendingEdge,
};

/// Extractor for C and C++ source and header files.
pub struct CCppExtractor;

impl super::Extractor for CCppExtractor {
    fn name(&self) -> &'static str {
        "c_cpp"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["c", "h", "cpp", "cc", "cxx", "hpp", "hh", "hxx"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract namespaces, classes, structs, enums, functions, methods, `#include`s,
/// inheritance, and calls from a C or C++ source file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let ext = source_file
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let is_cpp_header = ext == "h" && looks_like_cpp_header(source);
    let is_c = ext == "c" || (ext == "h" && !is_cpp_header);
    // Match the oracle dispatch: plain C headers go through the C extractor,
    // which does not emit struct/class declarations.
    let allow_type_defs = !(ext == "h" && is_c);

    let mut parser = Parser::new();
    let language = if is_c {
        tree_sitter_c::LANGUAGE.into()
    } else {
        tree_sitter_cpp::LANGUAGE.into()
    };
    if parser.set_language(&language).is_err() {
        return ExtractionBatch::new();
    }
    let Some(tree) = parser.parse(source, None) else {
        return ExtractionBatch::new();
    };

    let mut batch = ExtractionBatch::new();
    // Keep the extension in the file id so same-stem siblings (e.g. a `.h`
    // and `.cpp` pair, or `sample.c` and `sample.go`) do not collide.
    let file_id = make_id(&[source_file]);
    batch.push_node(code_node(
        file_id.clone(),
        basename(source_file),
        source_file,
        "L1",
        "file",
    ));

    let mut ctx = CCppContext {
        source_file,
        source,
        batch: &mut batch,
        file_id: file_id.clone(),
        allow_type_defs,
        symbols: BTreeMap::new(),
        def_ids: BTreeMap::new(),
        used_ids: BTreeSet::new(),
        calls: Vec::new(),
        pending_edges: Vec::new(),
    };
    ctx.used_ids.insert(file_id.clone());
    ctx.collect_defs(tree.root_node(), &file_id, false);
    ctx.collect_includes(tree.root_node());
    ctx.collect_calls(tree.root_node(), &file_id);
    ctx.collect_string_tests();
    if source.contains("@interface") || source.contains("@implementation") || source.contains("@protocol") {
        ctx.collect_objc_declarations();
    }

    let mut batch = std::mem::take(ctx.batch);
    let symbols = ctx.symbols;
    let calls = ctx.calls;
    let edges = ctx.pending_edges;
    flush_pending(&mut batch, source_file, &symbols, calls, edges);
    batch
}

struct CCppContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    allow_type_defs: bool,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
    pending_edges: Vec<PendingEdge>,
}

impl CCppContext<'_, '_> {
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
            "namespace_definition" => {
                let mut next_parent = parent_id.to_string();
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
                            code_node(id.clone(), name, self.source_file, &loc, "namespace"),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                        next_parent = id;
                    }
                }
                if let Some(body) = node.child_by_field_name("body") {
                    self.collect_defs(body, &next_parent, false);
                }
                return;
            }
            "class_specifier" | "struct_specifier" => {
                if !self.allow_type_defs {
                    return;
                }
                let Some(body) = node.child_by_field_name("body") else {
                    return;
                };
                if let Some(name_node) = node.child_by_field_name("name") {
                    let name = node_text(name_node, self.source).trim();
                    if !name.is_empty() {
                        let line = node.start_position().row + 1;
                        let loc = node_location(node);
                        let node_type = if node.kind() == "class_specifier" {
                            "class"
                        } else {
                            "struct"
                        };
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
                        self.collect_base_classes(node, &id);
                        self.collect_defs(body, &id, true);
                        return;
                    }
                }
                self.collect_defs(body, parent_id, false);
                return;
            }
            "enum_specifier" => {
                if !self.allow_type_defs {
                    return;
                }
                let Some(body) = node.child_by_field_name("body") else {
                    return;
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
                            code_node(id.clone(), name, self.source_file, &loc, "enum"),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                        let mut cursor = body.walk();
                        for child in body.named_children(&mut cursor) {
                            if child.kind() != "enumerator" {
                                continue;
                            }
                            let Some(ename_node) = child.child_by_field_name("name").or_else(|| {
                                let mut c = child.walk();
                                let found = child.named_children(&mut c).find(|n| {
                                    matches!(n.kind(), "identifier" | "type_identifier")
                                });
                                found
                            }) else {
                                continue;
                            };
                            let ename = node_text(ename_node, self.source).trim();
                            if ename.is_empty() {
                                continue;
                            }
                            let eline = child.start_position().row + 1;
                            let eloc = node_location(child);
                            let eid = self.fresh_id(make_id(&[&id, ename]), eline);
                            add_contained_node(
                                self.batch,
                                code_node(eid, ename, self.source_file, &eloc, "constant"),
                                &id,
                                "case_of",
                                self.source_file,
                                &eloc,
                            );
                        }
                    }
                }
                return;
            }
            "function_definition" => {
                if let Some((owner, name)) = self.extract_function_name(node) {
                    let line = node.start_position().row + 1;
                    let loc = node_location(node);
                    let is_method = in_type_body || owner.is_some();
                    let node_type = if is_method { "method" } else { "function" };
                    let (container_id, relation) = if let Some(ref owner_name) = owner {
                        if let Some(ids) = self.symbols.get(owner_name) {
                            if ids.len() == 1 {
                                (ids[0].clone(), "has_method")
                            } else {
                                (parent_id.to_string(), "contains")
                            }
                        } else {
                            (parent_id.to_string(), "contains")
                        }
                    } else if in_type_body {
                        (parent_id.to_string(), "has_method")
                    } else {
                        (parent_id.to_string(), "contains")
                    };
                    let label = if let Some(ref owner_name) = owner {
                        format!("{owner_name}::{name}()")
                    } else if in_type_body {
                        format!(".{name}()")
                    } else {
                        format!("{name}()")
                    };
                    let id = self.fresh_id(make_id(&[&container_id, &name]), line);
                    register_symbol(&mut self.symbols, &name, &id);
                    if let Some(ref owner_name) = owner {
                        register_symbol(&mut self.symbols, &format!("{owner_name}::{name}"), &id);
                    }
                    self.def_ids
                        .insert((node.start_byte(), node.end_byte()), id.clone());
                    add_contained_node(
                        self.batch,
                        code_node(id, label, self.source_file, &loc, node_type),
                        &container_id,
                        relation,
                        self.source_file,
                        &loc,
                    );
                }
                return;
            }
            "field_declaration" if in_type_body => {
                let mut declarators = Vec::new();
                {
                    let mut cursor = node.walk();
                    for (idx, child) in node.children(&mut cursor).enumerate() {
                        if node.field_name_for_child(idx as u32) == Some("declarator") {
                            declarators.push(child);
                        }
                    }
                }
                for decl in declarators {
                    if Self::is_function_declarator(decl) {
                        let Some((owner, name)) = self.extract_declarator_name(decl) else {
                            continue;
                        };
                        let line = decl.start_position().row + 1;
                        let loc = node_location(decl);
                        let label = if let Some(ref owner_name) = owner {
                            format!("{owner_name}::{name}()")
                        } else {
                            format!(".{name}()")
                        };
                        let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                        register_symbol(&mut self.symbols, &name, &id);
                        if let Some(ref owner_name) = owner {
                            register_symbol(
                                &mut self.symbols,
                                &format!("{owner_name}::{name}"),
                                &id,
                            );
                        }
                        self.def_ids
                            .insert((decl.start_byte(), decl.end_byte()), id.clone());
                        add_contained_node(
                            self.batch,
                            code_node(id, label, self.source_file, &loc, "method"),
                            parent_id,
                            "has_method",
                            self.source_file,
                            &loc,
                        );
                    } else if let Some(field_name) = self.declarator_name(decl) {
                        let line = decl.start_position().row + 1;
                        let loc = node_location(decl);
                        let id = self.fresh_id(make_id(&[parent_id, &field_name]), line);
                        add_contained_node(
                            self.batch,
                            code_node(
                                id,
                                field_name,
                                self.source_file,
                                &loc,
                                "field",
                            ),
                            parent_id,
                            "defines",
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

    fn collect_base_classes(&mut self, class_node: Node<'_>, class_id: &str) {
        let mut cursor = class_node.walk();
        for child in class_node.children(&mut cursor) {
            if child.kind() == "base_class_clause" {
                let mut bc_cursor = child.walk();
                for bc_child in child.children(&mut bc_cursor) {
                    if matches!(
                        bc_child.kind(),
                        "type_identifier" | "qualified_identifier" | "template_type"
                    ) {
                        let base_name = node_text(bc_child, self.source).trim().to_string();
                        if !base_name.is_empty() {
                            self.pending_edges.push(PendingEdge {
                                source: class_id.to_string(),
                                target_name: base_name,
                                relation: "inherits",
                                line: bc_child.start_position().row + 1,
                            });
                        }
                    }
                }
            }
        }
    }

    fn extract_function_name(&self, fn_node: Node<'_>) -> Option<(Option<String>, String)> {
        let decl = fn_node.child_by_field_name("declarator")?;
        self.extract_declarator_name(decl)
    }

    fn extract_declarator_name(&self, decl: Node<'_>) -> Option<(Option<String>, String)> {
        let mut decl = decl;
        loop {
            match decl.kind() {
                "function_declarator"
                | "pointer_declarator"
                | "reference_declarator"
                | "parenthesized_declarator"
                | "attributed_declarator" => {
                    decl = decl.child_by_field_name("declarator")?;
                }
                "qualified_identifier" => {
                    let full = node_text(decl, self.source).trim();
                    if let Some((owner, name)) = full.rsplit_once("::") {
                        let owner_clean = last_segment(owner);
                        return Some((
                            if owner_clean.is_empty() {
                                None
                            } else {
                                Some(owner_clean)
                            },
                            name.trim().to_string(),
                        ));
                    }
                    return Some((None, full.to_string()));
                }
                "identifier" | "field_identifier" | "destructor_name" | "operator_name" => {
                    let name = node_text(decl, self.source).trim();
                    if name.is_empty() {
                        return None;
                    }
                    return Some((None, name.to_string()));
                }
                _ => return None,
            }
        }
    }

    fn is_function_declarator(node: Node<'_>) -> bool {
        match node.kind() {
            "function_declarator" => true,
            "pointer_declarator"
            | "reference_declarator"
            | "parenthesized_declarator"
            | "attributed_declarator" => node
                .child_by_field_name("declarator")
                .is_some_and(Self::is_function_declarator),
            _ => false,
        }
    }

    fn declarator_name(&self, node: Node<'_>) -> Option<String> {
        match node.kind() {
            "identifier" | "field_identifier" => {
                let name = node_text(node, self.source).trim();
                (!name.is_empty()).then(|| name.to_string())
            }
            "init_declarator"
            | "pointer_declarator"
            | "reference_declarator"
            | "array_declarator"
            | "parenthesized_declarator"
            | "attributed_declarator" => {
                let child = node.child_by_field_name("declarator")?;
                self.declarator_name(child)
            }
            _ => None,
        }
    }

    fn collect_includes(&mut self, node: Node<'_>) {
        if node.kind() == "preproc_include" {
            if let Some(path_node) = node.child_by_field_name("path") {
                let raw = node_text(path_node, self.source)
                    .trim()
                    .trim_matches('"')
                    .trim_start_matches('<')
                    .trim_end_matches('>');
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
            self.collect_includes(child);
        }
    }

    fn collect_string_tests(&mut self) {
        let stem_id = file_stem_id(self.source_file);
        for (idx, line) in self.source.split('\n').enumerate() {
            let line_no = idx + 1;
            let trimmed = line.trim_start_matches([' ', '\t']);
            let mut matched = false;
            for macro_name in ["TEST_CASE_TEMPLATE", "TEST_CASE", "SCENARIO"] {
                let Some(rest) = trimmed.strip_prefix(macro_name) else {
                    continue;
                };
                if rest
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_')
                {
                    continue;
                }
                let after_macro = rest.trim_start();
                let Some(after_paren) = after_macro.strip_prefix('(') else {
                    continue;
                };
                let after_paren = after_paren.trim_start();
                let Some(after_quote) = after_paren.strip_prefix('"') else {
                    continue;
                };
                let mut inner = String::new();
                let mut chars = after_quote.chars();
                let mut closed = false;
                while let Some(ch) = chars.next() {
                    if ch == '\\' {
                        inner.push(ch);
                        if let Some(next) = chars.next() {
                            inner.push(next);
                        }
                    } else if ch == '"' {
                        closed = true;
                        break;
                    } else {
                        inner.push(ch);
                    }
                }
                if !closed || inner.is_empty() {
                    continue;
                }
                let test_id_base = make_id(&[&stem_id, &inner]);
                let test_id = self.fresh_id(test_id_base, line_no);
                let loc = format!("L{line_no}");
                add_contained_node(
                    self.batch,
                    code_node(
                        test_id,
                        format!("\"{inner}\""),
                        self.source_file,
                        &loc,
                        "test",
                    ),
                    &self.file_id,
                    "contains",
                    self.source_file,
                    &loc,
                );
                matched = true;
                break;
            }
            if matched {
                continue;
            }
        }
    }

    fn collect_objc_declarations(&mut self) {
        let mut current: Option<(String, String)> = None;
        for (idx, line) in self.source.split('\n').enumerate() {
            let line_no = idx + 1;
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("@interface") {
                let name: String = rest
                    .trim_start()
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    let loc = format!("L{line_no}");
                    let id = self.fresh_id(make_id(&[&self.file_id, &name]), line_no);
                    register_symbol(&mut self.symbols, &name, &id);
                    add_contained_node(
                        self.batch,
                        code_node(id.clone(), name.clone(), self.source_file, &loc, "class"),
                        &self.file_id,
                        "contains",
                        self.source_file,
                        &loc,
                    );
                    current = Some((name, id));
                }
                continue;
            }
            if trimmed.starts_with("@end") {
                current = None;
                continue;
            }
            let Some((_, owner_id)) = current.as_ref() else {
                continue;
            };
            let Some(sign) = trimmed.chars().next().filter(|c| *c == '-' || *c == '+') else {
                continue;
            };
            let mut rest = trimmed[sign.len_utf8()..].trim_start();
            if rest.starts_with('(') {
                let Some(close) = rest.find(')') else {
                    continue;
                };
                rest = rest[close + 1..].trim_start();
            }
            let method: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
                .collect();
            if method.is_empty() {
                continue;
            }
            let loc = format!("L{line_no}");
            let id = self.fresh_id(make_id(&[owner_id, &method]), line_no);
            add_contained_node(
                self.batch,
                code_node(
                    id,
                    format!("{sign}{method}"),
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

fn looks_like_cpp_header(source: &str) -> bool {
    [
        "class ",
        "namespace ",
        "template",
        "::",
        "public:",
        "private:",
        "protected:",
        "extern \"C\"",
    ]
    .iter()
    .any(|marker| source.contains(marker))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extensions() {
        let ext = CCppExtractor;
        assert_eq!(ext.name(), "c_cpp");
        assert!(ext.extensions().contains(&"c"));
        assert!(ext.extensions().contains(&"cpp"));
        assert!(ext.extensions().contains(&"hpp"));
    }

    #[test]
    fn extracts_c_nodes_edges_includes_and_spans() {
        let src = r#"#include <stdio.h>
#include "util.h"

struct Point {
    int x;
    int y;
};

int add(int a, int b) {
    return a + b;
}

int main(void) {
    printf("sum=%d\n", add(1, 2));
    return 0;
}
"#;
        let batch = extract("src/main.c", src);
        let node_by_label = |label: &str| {
            batch
                .nodes
                .iter()
                .find(|n| n.label == label)
                .unwrap_or_else(|| panic!("missing node {label}"))
        };

        assert_eq!(node_by_label("main.c").node_type.as_deref(), Some("file"));
        assert_eq!(node_by_label("Point").node_type.as_deref(), Some("struct"));
        assert_eq!(node_by_label("Point").source_location.as_deref(), Some("L4-L7"));
        assert_eq!(node_by_label("add()").node_type.as_deref(), Some("function"));
        assert_eq!(node_by_label("main()").node_type.as_deref(), Some("function"));

        let main_id = &node_by_label("main()").id;
        let add_id = &node_by_label("add()").id;

        assert!(batch
            .edges
            .iter()
            .any(|e| e.source == *main_id && e.target == *add_id && e.relation == "calls"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "stdio.h"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "util.h"));
    }

    #[test]
    fn extracts_cpp_classes_inheritance_methods_and_spans() {
        let src = r#"#include <string>

namespace app {
class Base {
public:
    virtual void run() {}
};

class Service : public Base {
public:
    void execute() {
        run();
    }
};
}
"#;
        let batch = extract("src/service.cpp", src);
        let node_by_label = |label: &str| {
            batch
                .nodes
                .iter()
                .find(|n| n.label == label)
                .unwrap_or_else(|| panic!("missing node {label}"))
        };

        assert_eq!(
            node_by_label("app").node_type.as_deref(),
            Some("namespace")
        );
        assert_eq!(node_by_label("Base").node_type.as_deref(), Some("class"));
        assert_eq!(node_by_label("Service").node_type.as_deref(), Some("class"));
        assert_eq!(
            node_by_label(".execute()").node_type.as_deref(),
            Some("method")
        );

        let base_id = &node_by_label("Base").id;
        let service_id = &node_by_label("Service").id;
        let execute_id = &node_by_label(".execute()").id;
        let run_id = &node_by_label(".run()").id;

        assert!(batch.edges.iter().any(|e| {
            e.source == *service_id && e.target == *base_id && e.relation == "inherits"
        }));
        assert!(batch.edges.iter().any(|e| {
            e.source == *service_id && e.target == *execute_id && e.relation == "has_method"
        }));
        assert!(batch.edges.iter().any(|e| {
            e.source == *execute_id && e.target == *run_id && e.relation == "calls"
        }));
    }
}
