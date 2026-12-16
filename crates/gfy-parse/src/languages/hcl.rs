//! HCL / Terraform AST extractor built on `tree-sitter-hcl`.

use std::collections::BTreeSet;

use gfy_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, make_id, node_location, node_text,
};

/// Extractor for HCL and Terraform files.
pub struct HclExtractor;

impl super::Extractor for HclExtractor {
    fn name(&self) -> &'static str {
        "hcl"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["tf", "tfvars", "hcl"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract blocks (`resource`, `module`, `variable`, `output`, `data`, `locals`, etc.) from HCL.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_hcl::LANGUAGE.into())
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

    visit_hcl(
        tree.root_node(),
        source_file,
        source,
        &file_id,
        &mut used_ids,
        &mut batch,
    );

    batch
}

fn visit_hcl(
    node: Node<'_>,
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if node.kind() == "block" {
        let mut parts = Vec::new();
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            match child.kind() {
                "identifier" | "string_lit" => {
                    let txt = node_text(child, source).trim().trim_matches('"');
                    if !txt.is_empty() {
                        parts.push(txt.to_string());
                    }
                }
                _ => {}
            }
        }
        if !parts.is_empty() {
            let label = parts.join(" ");
            let line = node.start_position().row + 1;
            let loc = node_location(node);
            let base = make_id(&[file_id, &label]);
            let id = if used_ids.insert(base.clone()) {
                base
            } else {
                let salted = format!("{base}_l{line}");
                used_ids.insert(salted.clone());
                salted
            };
            add_contained_node(
                batch,
                code_node(id, &label, source_file, &loc, "section"),
                file_id,
                "contains",
                source_file,
                &loc,
            );
        }
        return;
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        visit_hcl(child, source_file, source, file_id, used_ids, batch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extensions() {
        assert_eq!(HclExtractor.name(), "hcl");
        assert_eq!(HclExtractor.extensions(), &["tf", "tfvars", "hcl"]);
    }

    #[test]
    fn extracts_terraform_blocks() {
        let src = r#"
variable "region" {
  default = "us-east-1"
}

resource "aws_s3_bucket" "data" {
  bucket = "my-bucket"
}
"#;
        let batch = extract("infra/main.tf", src);
        assert!(batch.nodes.iter().any(|n| n.label == "variable region"));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "resource aws_s3_bucket data"));
    }
}
