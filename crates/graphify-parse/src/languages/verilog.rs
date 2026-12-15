//! Verilog / SystemVerilog AST extractor built on `tree-sitter-verilog`.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall,
};

/// Extractor for Verilog and SystemVerilog files.
pub struct VerilogExtractor;

impl super::Extractor for VerilogExtractor {
    fn name(&self) -> &'static str {
        "verilog"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["v", "sv"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract modules, functions, tasks, `` `include `` directives, and calls from Verilog/SV.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_verilog::LANGUAGE.into())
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

    let mut ctx = VerilogContext {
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

struct VerilogContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

impl VerilogContext<'_, '_> {
    fn fresh_id(&mut self, base: String, line: usize) -> String {
        if self.used_ids.insert(base.clone()) {
            return base;
        }
        let salted = format!("{base}_l{line}");
        self.used_ids.insert(salted.clone());
        salted
    }

    fn collect_defs(&mut self, node: Node<'_>, parent_id: &str) {
        let kind = match node.kind() {
            "module_declaration" | "interface_declaration" | "package_declaration" => {
                Some("module")
            }
            "function_declaration" | "task_declaration" => Some("function"),
            _ => None,
        };

        if let Some(node_kind) = kind {
            if let Some(name) = first_identifier(node, self.source) {
                let line = node.start_position().row + 1;
                let loc = node_location(node);
                let id = self.fresh_id(make_id(&[parent_id, &name]), line);
                add_contained_node(
                    self.batch,
                    code_node(id.clone(), &name, self.source_file, &loc, node_kind),
                    parent_id,
                    "contains",
                    self.source_file,
                    &loc,
                );
                register_symbol(&mut self.symbols, &name, &id);
                self.def_ids.insert((node.start_byte(), node.end_byte()), id.clone());
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    self.collect_defs(child, &id);
                }
                return;
            }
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

        if node.kind() == "include_compiler_directive" {
            let text = node_text(node, self.source);
            if let Some(start) = text.find('"') {
                if let Some(end) = text[start + 1..].find('"') {
                    let target = text[start + 1..start + 1 + end].trim();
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
        } else if node.kind() == "subroutine_call" {
            if let Some(name) = first_identifier(node, self.source) {
                let last = last_segment(&name).to_string();
                self.calls.push(PendingCall {
                    caller: next_scope.clone(),
                    callee: name,
                    last_segment: last,
                    line: node.start_position().row + 1,
                });
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_calls_and_imports(child, &next_scope);
        }
    }
}

fn first_identifier(node: Node<'_>, source: &str) -> Option<String> {
    if node.kind() == "simple_identifier" || node.kind() == "identifier" {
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
        assert_eq!(VerilogExtractor.name(), "verilog");
        assert_eq!(VerilogExtractor.extensions(), &["v", "sv"]);
    }

    #[test]
    fn extracts_verilog_modules_and_includes() {
        let src = r#"
`include "defs.vh"

module counter(input logic clk);
  function int next_val(int x);
    return x + 1;
  endfunction
endmodule
"#;
        let batch = extract("rtl/counter.sv", src);
        assert!(batch.nodes.iter().any(|n| n.label == "counter"));
        assert!(batch.nodes.iter().any(|n| n.label == "next_val"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target.contains("defs")));
    }
}
