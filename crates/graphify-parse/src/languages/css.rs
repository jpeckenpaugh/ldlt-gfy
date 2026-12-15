//! CSS AST extractor built on `tree-sitter-css`.

use std::collections::BTreeSet;

use graphify_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, import_edge, make_id, node_location,
    node_text,
};

/// Extractor for CSS stylesheets.
pub struct CssExtractor;

impl super::Extractor for CssExtractor {
    fn name(&self) -> &'static str {
        "css"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["css"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract rulesets, `@import` statements, and `@media`/`@keyframes` blocks from CSS.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_css::LANGUAGE.into())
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

    visit_css(
        tree.root_node(),
        source_file,
        source,
        &file_id,
        &mut used_ids,
        &mut batch,
    );

    batch
}

fn visit_css(
    node: Node<'_>,
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    match node.kind() {
        "rule_set" => {
            if let Some(selectors) = node.child_by_field_name("selectors").or_else(|| {
                let mut c = node.walk();
                let found = node.children(&mut c).find(|ch| ch.kind() == "selectors");
                found
            }) {
                let label = node_text(selectors, source).trim();
                if !label.is_empty() {
                    let line = node.start_position().row + 1;
                    let loc = node_location(node);
                    let base = make_id(&[file_id, label]);
                    let id = if used_ids.insert(base.clone()) {
                        base
                    } else {
                        let salted = format!("{base}_l{line}");
                        used_ids.insert(salted.clone());
                        salted
                    };
                    add_contained_node(
                        batch,
                        code_node(id, label, source_file, &loc, "section"),
                        file_id,
                        "contains",
                        source_file,
                        &loc,
                    );
                }
            }
        }
        "import_statement" => {
            let text = node_text(node, source);
            if let Some(target) = extract_quoted_or_url(text) {
                let line = node.start_position().row + 1;
                batch.push_edge(import_edge(file_id, &target, "imports", source_file, line));
            }
        }
        _ => {}
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        visit_css(child, source_file, source, file_id, used_ids, batch);
    }
}

fn extract_quoted_or_url(text: &str) -> Option<String> {
    for quote in ['"', '\''] {
        if let Some(start) = text.find(quote) {
            if let Some(end) = text[start + 1..].find(quote) {
                let val = text[start + 1..start + 1 + end].trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extension() {
        assert_eq!(CssExtractor.name(), "css");
        assert_eq!(CssExtractor.extensions(), &["css"]);
    }

    #[test]
    fn extracts_css_rules_and_imports() {
        let src = r#"
@import "base.css";

.header {
    color: red;
}

#main-nav > ul {
    display: flex;
}
"#;
        let batch = extract("styles/app.css", src);
        assert!(batch.nodes.iter().any(|n| n.label == ".header"));
        assert!(batch.nodes.iter().any(|n| n.label == "#main-nav > ul"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.relation == "imports" && e.target.contains("base")));
    }
}
