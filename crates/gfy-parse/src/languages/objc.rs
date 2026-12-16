//! Objective-C / Objective-C++ AST extractor built on `tree-sitter-objc`.

use std::collections::{BTreeMap, BTreeSet};

use gfy_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, flush_pending, import_edge, last_segment, make_id,
    node_location, node_text, register_symbol, PendingCall,
};

/// Extractor for Objective-C and Objective-C++ source files.
pub struct ObjCExtractor;

impl super::Extractor for ObjCExtractor {
    fn name(&self) -> &'static str {
        "objc"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["m", "mm"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract interfaces, implementations, methods, `#import`/`#include`, and calls from Objective-C.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_objc::LANGUAGE.into())
        .is_err()
    {
        return ExtractionBatch::new();
    }
    let Some(tree) = parser.parse(source, None) else {
        return ExtractionBatch::new();
    };

    let mut batch = ExtractionBatch::new();
    let file_id = make_id(&[source_file]);
    batch.push_node(code_node(
        file_id.clone(),
        basename(source_file),
        source_file,
        "L1",
        "file",
    ));

    let mut ctx = ObjCContext {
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
    ctx.collect_defs(tree.root_node(), &file_id);
    ctx.collect_calls_and_imports(tree.root_node(), &file_id);

    let mut batch = std::mem::take(ctx.batch);
    let symbols = ctx.symbols;
    let calls = ctx.calls;
    flush_pending(&mut batch, source_file, &symbols, calls, Vec::new());
    batch
}

struct ObjCContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

impl ObjCContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str) {
        let kind = node.kind();
        match kind {
            "class_interface" | "class_implementation" | "protocol_declaration" => {
                let identifiers: Vec<String> = direct_identifiers(node, self.source);
                if let Some(name) = identifiers.first() {
                    let loc = node_location(node);
                    let id = make_id(&[&self.file_id, name]);
                    if kind == "protocol_declaration" {
                        if self.used_ids.insert(id.clone()) {
                            let label = format!("<{name}>");
                            add_contained_node(
                                self.batch,
                                code_node(id.clone(), label, self.source_file, &loc, "class"),
                                parent_id,
                                "contains",
                                self.source_file,
                                &loc,
                            );
                        }
                    } else if self.used_ids.insert(id.clone()) {
                        add_contained_node(
                            self.batch,
                            code_node(id.clone(), name, self.source_file, &loc, "class"),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                    }
                    register_symbol(&mut self.symbols, name, &id);
                    self.def_ids
                        .insert((node.start_byte(), node.end_byte()), id.clone());
                    let mut cursor = node.walk();
                    for child in node.children(&mut cursor) {
                        self.collect_defs(child, &id);
                    }
                    return;
                }
            }
            "method_declaration" | "method_definition" => {
                let mut prefix = '-';
                let mut names = Vec::new();
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    match child.kind() {
                        "+" => prefix = '+',
                        "-" => prefix = '-',
                        "identifier" => {
                            names.push(node_text(child, self.source).trim().to_string())
                        }
                        _ => {}
                    }
                }
                let method_name = names.concat();
                if !method_name.is_empty() {
                    let loc = node_location(node);
                    let id = make_id(&[parent_id, &method_name]);
                    self.def_ids
                        .insert((node.start_byte(), node.end_byte()), id.clone());
                    if self.used_ids.insert(id.clone()) {
                        let label = format!("{prefix}{method_name}");
                        add_contained_node(
                            self.batch,
                            code_node(id.clone(), label, self.source_file, &loc, "function"),
                            parent_id,
                            "method",
                            self.source_file,
                            &loc,
                        );
                    }
                    register_symbol(&mut self.symbols, &method_name, &id);
                }
                return;
            }
            "function_definition" => {
                if let Some(name) = first_identifier(node, self.source) {
                    let loc = node_location(node);
                    let id = make_id(&[parent_id, &name]);
                    self.def_ids
                        .insert((node.start_byte(), node.end_byte()), id.clone());
                    if self.used_ids.insert(id.clone()) {
                        add_contained_node(
                            self.batch,
                            code_node(id.clone(), &name, self.source_file, &loc, "function"),
                            parent_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                    }
                    register_symbol(&mut self.symbols, &name, &id);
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

    fn collect_calls_and_imports(&mut self, node: Node<'_>, scope_id: &str) {
        let next_scope = self
            .def_ids
            .get(&(node.start_byte(), node.end_byte()))
            .cloned()
            .unwrap_or_else(|| scope_id.to_string());

        match node.kind() {
            "preproc_include" | "module_import" => {
                if let Some(path_node) = node.child_by_field_name("path") {
                    let target = node_text(path_node, self.source)
                        .trim()
                        .trim_matches(|c| c == '"' || c == '<' || c == '>');
                    if !target.is_empty() {
                        self.batch.push_edge(import_edge(
                            &self.file_id,
                            target,
                            "imports",
                            self.source_file,
                            node.start_position().row + 1,
                        ));
                    }
                }
            }
            "message_expression" => {
                if let Some(selector) = node.child_by_field_name("selector") {
                    let callee = node_text(selector, self.source).trim();
                    if !callee.is_empty() {
                        self.calls.push(PendingCall {
                            caller: next_scope.clone(),
                            callee: callee.to_string(),
                            last_segment: last_segment(callee).to_string(),
                            line: node.start_position().row + 1,
                        });
                    }
                }
            }
            "call_expression" => {
                if let Some(func) = node.child_by_field_name("function") {
                    let callee = node_text(func, self.source).trim();
                    if !callee.is_empty() {
                        self.calls.push(PendingCall {
                            caller: next_scope.clone(),
                            callee: callee.to_string(),
                            last_segment: last_segment(callee).to_string(),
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

fn direct_identifiers(node: Node<'_>, source: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "identifier" {
            let txt = node_text(child, source).trim();
            if !txt.is_empty() {
                out.push(txt.to_string());
            }
        }
    }
    out
}

fn first_identifier(node: Node<'_>, source: &str) -> Option<String> {
    if node.kind() == "identifier" {
        let txt = node_text(node, source).trim();
        if !txt.is_empty() {
            return Some(txt.to_string());
        }
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(id) = first_identifier(child, source) {
            return Some(id);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extensions() {
        assert_eq!(ObjCExtractor.name(), "objc");
        assert_eq!(ObjCExtractor.extensions(), &["m", "mm"]);
    }

    #[test]
    fn extracts_objc_classes_methods_and_imports() {
        let src = r#"
#import "AppDelegate.h"

@implementation AppDelegate
- (void)startApp {
    [self setup];
}
@end
"#;
        let batch = extract("ios/AppDelegate.m", src);
        assert!(batch.nodes.iter().any(|n| n.label == "AppDelegate"));
        assert!(batch.nodes.iter().any(|n| n.label == "-startApp"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "AppDelegate.h"));
    }
}
