//! JSON AST extractor built on `tree-sitter-json`.

use std::collections::BTreeSet;

use graphify_core::ir::{ExtractionBatch, RawNode};
use tree_sitter::{Node, Parser};

use super::{basename, code_edge, make_id, node_text};

const CONFIG_NAMES: &[&str] = &[
    "package.json",
    "tsconfig.json",
    "jsconfig.json",
    "composer.json",
    "deno.json",
    "deno.jsonc",
    "bower.json",
    "manifest.json",
    "app.json",
    "now.json",
    "vercel.json",
    "angular.json",
    "nest-cli.json",
    "biome.json",
    "biome.jsonc",
    "renovate.json",
    ".babelrc",
    ".babelrc.json",
    ".eslintrc.json",
    ".prettierrc.json",
    ".prettierrc",
    "babel.config.json",
];

const CONFIG_KEYS: &[&str] = &[
    "dependencies",
    "devDependencies",
    "peerDependencies",
    "optionalDependencies",
    "bundleDependencies",
    "bundledDependencies",
    "extends",
    "$schema",
    "compilerOptions",
];

const DEP_KEYS: &[&str] = &[
    "dependencies",
    "devDependencies",
    "peerDependencies",
    "optionalDependencies",
    "bundleDependencies",
    "bundledDependencies",
];

const SCHEMA_DEFINITION_KEYS: &[&str] = &["$defs", "definitions", "$id"];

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

/// Extract config/manifest JSON keys and dependency references.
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
    let file_id = make_id(&[source_file]);
    let no_location = source_file.ends_with(".json")
        && (source_file.contains("/sections/") || source_file.contains("/templates/"));
    let mut file_node =
        RawNode::new(file_id.clone(), basename(source_file), "code", source_file)
            .with_origin("ast")
            .with_type("file");
    if !no_location {
        file_node = file_node.with_source_location("L1");
    }
    batch.push_node(file_node);

    let mut used_ids = BTreeSet::new();
    used_ids.insert(file_id.clone());

    let root = tree.root_node();
    let object_node = if root.kind() == "object" {
        Some(root)
    } else {
        let mut cursor = root.walk();
        let found = root
            .children(&mut cursor)
            .find(|child| child.kind() == "object");
        found
    };
    if let Some(object_node) = object_node {
        if is_config_json(source_file, object_node, source) {
            let mut pair_count = 0usize;
            walk_object(
                object_node,
                &file_id,
                None,
                0,
                &mut pair_count,
                source_file,
                source,
                &file_id,
                &mut used_ids,
                &mut batch,
            );
        }
    }
    batch
}

fn is_config_json(source_file: &str, object_node: Node<'_>, source: &str) -> bool {
    let name = basename(source_file).to_ascii_lowercase();
    if CONFIG_NAMES.contains(&name.as_str())
        || name.ends_with(".eslintrc.json")
        || name.ends_with(".prettierrc.json")
        || name.ends_with(".babelrc.json")
        || name.ends_with("tsconfig.json")
        || name.ends_with("jsconfig.json")
    {
        return true;
    }
    let mut root_keys = BTreeSet::new();
    let mut cursor = object_node.walk();
    for child in object_node.children(&mut cursor) {
        if child.kind() != "pair" {
            continue;
        }
        if let Some(key_node) = child.child_by_field_name("key") {
            let key = node_text(key_node, source)
                .trim()
                .trim_matches(|c| c == '"' || c == '\'');
            root_keys.insert(key.to_string());
        }
    }
    if root_keys.contains("$schema")
        && SCHEMA_DEFINITION_KEYS
            .iter()
            .any(|key| root_keys.contains(*key))
    {
        return false;
    }
    CONFIG_KEYS.iter().any(|key| root_keys.contains(*key))
}

fn fresh_json_id(
    base: String,
    line: usize,
    used_ids: &mut BTreeSet<String>,
) -> Option<String> {
    if base.is_empty() {
        return None;
    }
    if used_ids.insert(base.clone()) {
        return Some(base);
    }
    let salted = format!("{base}_l{line}");
    if used_ids.insert(salted.clone()) {
        Some(salted)
    } else {
        None
    }
}

fn push_json_node(
    batch: &mut ExtractionBatch,
    parent_id: &str,
    id: String,
    label: &str,
    file_type: &str,
    source_file: &str,
    loc: &str,
    node_type: &str,
) {
    batch.push_node(
        RawNode::new(id.clone(), label, file_type, source_file)
            .with_source_location(loc)
            .with_origin("ast")
            .with_type(node_type),
    );
    batch.push_edge(code_edge(
        parent_id.to_string(),
        id,
        "contains",
        source_file,
        loc,
    ));
}

#[allow(clippy::too_many_arguments)]
fn walk_object(
    object_node: Node<'_>,
    parent_id: &str,
    parent_key: Option<&str>,
    depth: usize,
    pair_count: &mut usize,
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if depth > 6 {
        return;
    }
    let mut cursor = object_node.walk();
    for child in object_node.children(&mut cursor) {
        if child.kind() != "pair" {
            continue;
        }
        if *pair_count >= 500 {
            return;
        }
        *pair_count += 1;
        let Some(key_node) = child.child_by_field_name("key") else {
            continue;
        };
        let raw_key = node_text(key_node, source).trim();
        let key = raw_key.trim_matches('"');
        if key.is_empty() || make_id(&[key]).is_empty() {
            continue;
        }
        let line = child.start_position().row + 1;
        let loc = format!("L{line}");
        let base = make_id(&[file_id, parent_key.unwrap_or(""), key]);
        let Some(key_id) = fresh_json_id(base, line, used_ids) else {
            continue;
        };
        let key_idx = batch.nodes.len();
        push_json_node(
            batch,
            parent_id,
            key_id.clone(),
            key,
            "code",
            source_file,
            &loc,
            "section",
        );
        let _ = key_idx;

        let Some(value_node) = child.child_by_field_name("value") else {
            continue;
        };
        match value_node.kind() {
            "object" => walk_object(
                value_node,
                &key_id,
                Some(key),
                depth + 1,
                pair_count,
                source_file,
                source,
                file_id,
                used_ids,
                batch,
            ),
            "string" => {
                let raw_val = node_text(value_node, source).trim();
                let value = raw_val.trim_matches(|c| c == '"' || c == '\'');
                if key == "extends" && !value.is_empty() {
                    let ref_id = make_id(&["ref", value]);
                    if let Some(ref_id) = fresh_json_id(ref_id, line, used_ids) {
                        push_json_node(
                            batch,
                            file_id,
                            ref_id,
                            value,
                            "concept",
                            source_file,
                            &loc,
                            "concept",
                        );
                    }
                } else if parent_key
                    .map(|parent| DEP_KEYS.contains(&parent))
                    .unwrap_or(false)
                    && !value.trim().is_empty()
                {
                    let ref_id = make_id(&["ref", key]);
                    if let Some(ref_id) = fresh_json_id(ref_id, line, used_ids) {
                        push_json_node(
                            batch,
                            file_id,
                            ref_id,
                            key,
                            "concept",
                            source_file,
                            &loc,
                            "concept",
                        );
                    }
                    let version = value.split_whitespace().collect::<Vec<_>>().join(" ");
                    let version = if version.chars().count() > 40 {
                        let prefix: String = version.chars().take(37).collect();
                        format!("{prefix}...")
                    } else {
                        version
                    };
                    if let Some(node) = batch.nodes.get_mut(key_idx) {
                        node.label = format!("{key}@{version}");
                    }
                }
            }
            _ => {}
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
        assert!(batch.nodes.iter().any(|n| n.label == "serde@1.0"));
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.label == "serde" && n.file_type == "concept"));
    }
}
