//! JSON AST extractor built on `tree-sitter-json`.

use std::collections::BTreeSet;

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{add_contained_node, basename, code_node, file_stem_id, make_id, node_location, node_text};

/// Extractor for JSON files.
pub struct JsonExtractor;

impl super::Extractor for JsonExtractor {
    fn name(&self) -> &'static str {
        "json"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["json"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract the file node and top-level object keys from a JSON document.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_json::LANGUAGE.into())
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

    let mut used_ids = BTreeSet::new();
    used_ids.insert(file_id.clone());

    let root = tree.root_node();
    let mut cursor = root.walk();
    for child in root.children(&mut cursor) {
        if child.kind() == "object" {
            collect_top_level_pairs(child, source_file, source, &file_id, &mut used_ids, &mut batch);
        }
    }

    batch
}

fn collect_top_level_pairs(
    object_node: Node<'_>,
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    let mut cursor = object_node.walk();
    for child in object_node.children(&mut cursor) {
        if child.kind() == "pair" {
            if let Some(key_node) = child.child_by_field_name("key") {
                let raw = node_text(key_node, source).trim();
                let key = raw.trim_matches('"');
                if !key.is_empty() {
                    let line = child.start_position().row + 1;
                    let loc = node_location(child);
                    let base = make_id(&[file_id, key]);
                    let id = if used_ids.insert(base.clone()) {
                        base
                    } else {
                        let salted = format!("{base}_l{line}");
                        used_ids.insert(salted.clone());
                        salted
                    };
                    add_contained_node(
                        batch,
                        code_node(id, key, source_file, &loc, "section"),
                        file_id,
                        "contains",
                        source_file,
                        &loc,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extension() {
        let extractor = JsonExtractor;
        assert_eq!(extractor.name(), "json");
        assert_eq!(extractor.extensions(), &["json"]);
    }

    #[test]
    fn extracts_json_top_level_keys() {
        let src = r#"{
  "name": "graphify",
  "version": "0.1.0",
  "dependencies": {
    "serde": "1.0"
  }
}"#;
        let batch = extract("package.json", src);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.node_type.as_deref() == Some("file")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "name" && n.node_type.as_deref() == Some("section")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "dependencies" && n.node_type.as_deref() == Some("section")));
    }
}
