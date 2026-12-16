//! YAML AST extractor built on `tree-sitter-yaml`.

use std::collections::BTreeSet;

use gfy_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, make_id, node_location, node_text,
};

/// Extractor for YAML files.
pub struct YamlExtractor;

impl super::Extractor for YamlExtractor {
    fn name(&self) -> &'static str {
        "yaml"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["yml", "yaml"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract the file node and top-level mapping keys from a YAML document.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_yaml::LANGUAGE.into())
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

    collect_top_level_mappings(
        tree.root_node(),
        source_file,
        source,
        &file_id,
        &mut used_ids,
        &mut batch,
    );

    batch
}

fn collect_top_level_mappings(
    node: Node<'_>,
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if node.kind() == "block_mapping" || node.kind() == "flow_mapping" {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "block_mapping_pair" || child.kind() == "flow_pair" {
                if let Some(key_node) = child.child_by_field_name("key") {
                    let key = node_text(key_node, source)
                        .trim()
                        .trim_matches(|c| c == '"' || c == '\'');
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
        return;
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_top_level_mappings(child, source_file, source, file_id, used_ids, batch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extensions() {
        assert_eq!(YamlExtractor.name(), "yaml");
        assert_eq!(YamlExtractor.extensions(), &["yml", "yaml"]);
    }

    #[test]
    fn extracts_yaml_top_level_keys() {
        let src = r#"
name: graphify
on:
  push:
    branches: [main]
jobs:
  build:
    runs-on: ubuntu-latest
"#;
        let batch = extract(".github/workflows/ci.yml", src);
        assert!(batch.nodes.iter().any(|n| n.label == "name"));
        assert!(batch.nodes.iter().any(|n| n.label == "on"));
        assert!(batch.nodes.iter().any(|n| n.label == "jobs"));
    }
}
