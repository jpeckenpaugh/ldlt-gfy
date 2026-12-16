//! SQL AST extractor built on `tree-sitter-sequel`.

use std::collections::BTreeSet;

use gfy_core::ir::ExtractionBatch;
use tree_sitter::{Node, Parser};

use super::{
    add_contained_node, basename, code_node, file_stem_id, make_id, node_location, node_text,
};

/// Extractor for SQL source files.
pub struct SqlExtractor;

impl super::Extractor for SqlExtractor {
    fn name(&self) -> &'static str {
        "sql"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["sql"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

/// Extract tables, views, functions, and indexes from a SQL file.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_sequel::LANGUAGE.into())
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
    collect_defs(
        tree.root_node(),
        source_file,
        source,
        &file_id,
        &mut used_ids,
        &mut batch,
    );
    batch
}

fn find_first_object_name<'a>(node: Node<'a>, source: &'a str) -> Option<&'a str> {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if matches!(child.kind(), "object_reference" | "identifier") {
            let text = node_text(child, source).trim();
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    None
}

fn collect_defs(
    node: Node<'_>,
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    let node_type = match node.kind() {
        "create_table" => Some("class"),
        "create_view" | "create_materialized_view" => Some("type"),
        "create_function" => Some("function"),
        _ => None,
    };

    if let Some(kind) = node_type {
        if let Some(name) = find_first_object_name(node, source) {
            let line = node.start_position().row + 1;
            let loc = node_location(node);
            let base = make_id(&[file_id, name]);
            let id = if used_ids.insert(base.clone()) {
                base
            } else {
                let salted = format!("{base}_l{line}");
                used_ids.insert(salted.clone());
                salted
            };
            add_contained_node(
                batch,
                code_node(id, name, source_file, &loc, kind),
                file_id,
                "contains",
                source_file,
                &loc,
            );
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_defs(child, source_file, source, file_id, used_ids, batch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;

    #[test]
    fn trait_dispatch_reports_extension() {
        let extractor = SqlExtractor;
        assert_eq!(extractor.name(), "sql");
        assert_eq!(extractor.extensions(), &["sql"]);
    }

    #[test]
    fn extracts_sql_tables_and_views() {
        let src = r#"
CREATE TABLE users (
    id INTEGER PRIMARY KEY,
    email TEXT NOT NULL
);

CREATE VIEW active_users AS
SELECT id, email FROM users;
"#;
        let batch = extract("db/schema.sql", src);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.node_type.as_deref() == Some("file")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "users" && n.node_type.as_deref() == Some("class")));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "active_users" && n.node_type.as_deref() == Some("type")));
    }
}
