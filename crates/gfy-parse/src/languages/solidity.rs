//! Solidity AST extractor built on `tree-sitter-solidity`.

use std::collections::{BTreeMap, BTreeSet};

use gfy_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
    last_segment, make_id, node_location, node_text, register_symbol, PendingCall,
};

/// Extractor for Solidity smart contract files.
pub struct SolidityExtractor;

impl super::Extractor for SolidityExtractor {
    fn name(&self) -> &'static str {
        "solidity"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["sol"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract contracts, interfaces, libraries, functions, `import` directives, and calls from Solidity.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_solidity::LANGUAGE.into())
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

    let mut ctx = SolidityContext {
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

struct SolidityContext<'a, 'b> {
    source_file: &'a str,
    source: &'a str,
    batch: &'b mut ExtractionBatch,
    file_id: String,
    symbols: BTreeMap<String, Vec<String>>,
    def_ids: BTreeMap<(usize, usize), String>,
    used_ids: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

impl SolidityContext<'_, '_> {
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
            "contract_declaration" | "interface_declaration" | "library_declaration" => {
                Some("class")
            }
            "function_definition" | "modifier_definition" => Some("function"),
            _ => None,
        };

        if let Some(node_kind) = kind {
            if let Some(name_node) = node.child_by_field_name("name") {
                let name = node_text(name_node, self.source).trim();
                if !name.is_empty() {
                    let line = node.start_position().row + 1;
                    let loc = node_location(node);
                    let id = self.fresh_id(make_id(&[parent_id, name]), line);
                    add_contained_node(
                        self.batch,
                        code_node(id.clone(), name, self.source_file, &loc, node_kind),
                        parent_id,
                        "contains",
                        self.source_file,
                        &loc,
                    );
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
            "import_directive" => {
                let text = node_text(node, self.source);
                for quote in ['"', '\''] {
                    if let Some(start) = text.find(quote) {
                        if let Some(end) = text[start + 1..].find(quote) {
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
                            break;
                        }
                    }
                }
            }
            "call_expression" => {
                if let Some(func_node) = node
                    .child_by_field_name("function")
                    .or_else(|| node.child(0))
                {
                    let callee = node_text(func_node, self.source).trim();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extension() {
        assert_eq!(SolidityExtractor.name(), "solidity");
        assert_eq!(SolidityExtractor.extensions(), &["sol"]);
    }

    #[test]
    fn extracts_solidity_contracts_functions_and_imports() {
        let src = r#"
pragma solidity ^0.8.0;
import "./IERC20.sol";

contract Vault {
    function deposit() public {
        emitLog();
    }
}
"#;
        let batch = extract("contracts/Vault.sol", src);
        assert!(batch.nodes.iter().any(|n| n.label == "Vault"));
        assert!(batch.nodes.iter().any(|n| n.label == "deposit"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target == "./IERC20.sol"));
    }
}
