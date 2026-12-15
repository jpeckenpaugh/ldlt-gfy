//! Bash AST extractor built on `tree-sitter-bash`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall,
};

/// Extractor for Bash shell scripts.
pub struct BashExtractor;

impl super::Extractor for BashExtractor {
    fn name(&self) -> &'static str {
        "bash"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["sh"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract function definitions, `source`/`.` imports, and command calls from a Bash script.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_bash::LANGUAGE.into())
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
    batch.push_node(code_node(
        format!("{file_id}__entry"),
        format!("{} script", basename(source_file)),
        source_file,
        "L1",
        "bash_entrypoint",
    ));

    let mut ctx = BashContext {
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

struct BashContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

impl BashContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str) {
        if node.kind() == "function_definition" {
            if let Some(name_node) = node.child_by_field_name("name") {
                let name = node_text(name_node, self.source).trim();
                if !name.is_empty() {
                    let line = node.start_position().row + 1;
                    let loc = node_location(node);
                    let id = self.fresh_id(make_id(&[parent_id, name]), line);
                    register_symbol(&mut self.symbols, name, &id);
                    self.def_ids
                        .insert((node.start_byte(), node.end_byte()), id.clone());
                    let label = format!("{name}()");
                    add_contained_node(
                        self.batch,
                        code_node(id.clone(), label, self.source_file, &loc, "function"),
                        parent_id,
                        "contains",
                        self.source_file,
                        &loc,
                    );
                    let mut cursor = node.walk();
                    for child in node.children(&mut cursor) {
                        self.collect_defs(child, &id);
                    }
                    return;
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_defs(child, parent_id);
        }
    }

    fn collect_calls_and_imports(&mut self, node: Node<'_>, current_scope: &str) {
        let next_scope = self
            .def_ids
            .get(&(node.start_byte(), node.end_byte()))
            .cloned()
            .unwrap_or_else(|| current_scope.to_string());

        if node.kind() == "declaration_command"
            && node
                .parent()
                .map(|parent| parent.kind() == "program")
                .unwrap_or(false)
        {
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() != "variable_assignment" {
                    continue;
                }
                if let Some(name_node) = child.child_by_field_name("name") {
                    let var = node_text(name_node, self.source).trim();
                    if !var.is_empty() {
                        let line = child.start_position().row + 1;
                        let loc = node_location(child);
                        let id = self.fresh_id(make_id(&[self.file_id.as_str(), var]), line);
                        add_contained_node(
                            self.batch,
                            code_node(id, var, self.source_file, &loc, "variable"),
                            &self.file_id,
                            "contains",
                            self.source_file,
                            &loc,
                        );
                    }
                }
            }
        }

        if node.kind() == "command" {
            if let Some(name_node) = node.child_by_field_name("name") {
                let cmd = node_text(name_node, self.source).trim();
                let line = node.start_position().row + 1;
                if matches!(cmd, "source" | ".") {
                    if let Some(arg_node) = node.child_by_field_name("argument") {
                        let target = node_text(arg_node, self.source)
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
                } else if !cmd.is_empty() {
                    self.calls.push(PendingCall {
                        caller: next_scope.to_string(),
                        callee: cmd.to_string(),
                        last_segment: last_segment(cmd),
                        line,
                    });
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
    fn trait_dispatch_reports_extension() {
        let ext = BashExtractor;
        assert_eq!(ext.name(), "bash");
        assert_eq!(ext.extensions(), &["sh"]);
    }

    #[test]
    fn extracts_bash_functions_imports_and_calls() {
        let src = r#"#!/usr/bin/env bash
source ./common.sh

setup() {
  echo "setting up"
}

run_build() {
  setup
  cargo test
}

run_build
"#;
        let batch = extract("scripts/build.sh", src);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.id == "scripts_build_sh" && n.node_type.as_deref() == Some("file")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "setup()" && n.node_type.as_deref() == Some("function")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "run_build()" && n.node_type.as_deref() == Some("function")));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "common_sh"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "scripts_build_sh_setup"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "calls" && e.target == "cargo"));
    }
}
