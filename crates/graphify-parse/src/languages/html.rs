//! HTML AST extractor built on `tree-sitter-html`.

use std::collections::BTreeSet;

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, import_edge, last_segment, make_id,
    node_location, node_text,
};

/// Extractor for HTML files.
pub struct HtmlExtractor;

impl super::Extractor for HtmlExtractor {
    fn name(&self) -> &'static str {
        "html"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["html", "htm"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract headings, element IDs, and script/stylesheet imports from an HTML file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_html::LANGUAGE.into())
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
    collect_elements(
        tree.root_node(),
        source_file,
        source,
        &file_id,
        &mut used_ids,
        &mut batch,
    );
    batch
}

fn collect_elements(
    node: Node<'_>,
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if node.kind() == "element" {
        let mut tag_name = "";
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "start_tag" {
                let mut tag_cursor = child.walk();
                for tag_child in child.children(&mut tag_cursor) {
                    if tag_child.kind() == "tag_name" {
                        tag_name = node_text(tag_child, source).trim();
                    } else if tag_child.kind() == "attribute" {
                        let attr_text = node_text(tag_child, source).trim();
                        if let Some((k, v)) = attr_text.split_once('=') {
                            let key = k.trim();
                            let val = v.trim().trim_matches(|c| c == '"' || c == '\'');
                            if (tag_name == "script" && key == "src")
                                || (tag_name == "link" && key == "href")
                            {
                                let target = last_segment(val);
                                if !target.is_empty() {
                                    let line = node.start_position().row + 1;
                                    batch.push_edge(import_edge(
                                        file_id,
                                        target,
                                        "imports_from",
                                        source_file,
                                        line,
                                    ));
                                }
                            } else if key == "id" && !val.is_empty() {
                                let line = node.start_position().row + 1;
                                let loc = node_location(node);
                                let base = make_id(&[file_id, val]);
                                let id = if used_ids.insert(base.clone()) {
                                    base
                                } else {
                                    let salted = format!("{base}_l{line}");
                                    used_ids.insert(salted.clone());
                                    salted
                                };
                                add_contained_node(
                                    batch,
                                    code_node(id, val, source_file, &loc, "section"),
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
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_elements(child, source_file, source, file_id, used_ids, batch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extensions() {
        let extractor = HtmlExtractor;
        assert_eq!(extractor.name(), "html");
        assert_eq!(extractor.extensions(), &["html", "htm"]);
    }

    #[test]
    fn extracts_html_ids_and_asset_imports() {
        let src = r#"<!DOCTYPE html>
<html>
<head>
  <link rel="stylesheet" href="styles/main.css">
  <script src="js/app.js"></script>
</head>
<body>
  <main id="app-root"></main>
</body>
</html>
"#;
        let batch = extract("web/index.html", src);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.node_type.as_deref() == Some("file")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "app-root" && n.node_type.as_deref() == Some("section")));
        assert!(batch.edges.iter().any(|e| e.relation == "imports_from"));
    }
}
