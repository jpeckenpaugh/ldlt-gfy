//! Lightweight Markdown extractor.
//!
//! Parses ATX headings (`#`..`######`), fenced code blocks, reference link
//! definitions, inline/reference/wikilinks without pulling in an extra crate.
//! Emits a document node, section nodes nested by heading level, and
//! `references` edges for internal document/source links.

use std::collections::{BTreeMap, BTreeSet};

use graphify_core::ir::{ExtractionBatch, RawEdge, RawNode};

use super::{
    basename, code_edge, file_stem_id, line_span, make_id, resolve_relative, strip_extension,
};

/// Extractor for Markdown documents.
pub struct MarkdownExtractor;

impl super::Extractor for MarkdownExtractor {
    fn name(&self) -> &'static str {
        "markdown"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["md", "markdown", "mdx"]
    }

    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
        extract(source_file, source)
    }
}

#[derive(Debug, Clone, Copy)]
struct Fence {
    ch: char,
    len: usize,
}

/// Extract document/section nodes and internal link edges from Markdown.
pub fn extract(source_file: &str, source: &str) -> ExtractionBatch {
    let lines: Vec<&str> = source.lines().collect();
    let total_lines = lines.len().max(1);

    let mut batch = ExtractionBatch::new();
    let file_id = file_stem_id(source_file);
    let doc_node = RawNode::new(
        file_id.clone(),
        basename(source_file),
        "document",
        source_file,
    )
    .with_source_location(line_span(1, total_lines))
    .with_origin("ast")
    .with_type("document");
    batch.push_node(doc_node);

    let frontmatter_end = detect_frontmatter_end(&lines);
    let ref_defs = collect_reference_definitions(&lines, frontmatter_end);

    let mut used_ids = BTreeSet::new();
    used_ids.insert(file_id.clone());
    let mut heading_stack: Vec<(usize, String)> = Vec::new();
    // (level, start_line, batch.nodes index)
    let mut headings: Vec<(usize, usize, usize)> = Vec::new();
    let mut linked: BTreeSet<(String, String)> = BTreeSet::new();
    let mut edge_buffer: Vec<RawEdge> = Vec::new();

    let mut fence: Option<Fence> = None;
    for (idx, line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        if let Some(open) = fence {
            if fence_closes(line, open) {
                fence = None;
            }
            continue;
        }
        if let Some(open) = fence_open(line) {
            fence = Some(open);
            continue;
        }
        if idx < frontmatter_end {
            continue;
        }
        if parse_reference_definition(line).is_some() {
            continue;
        }

        let heading = parse_atx_heading(line);
        let owner_id = if let Some((level, title)) = heading {
            let mut id = make_id(&[&file_id, &title]);
            if !used_ids.insert(id.clone()) {
                id = make_id(&[&file_id, &title, &line_no.to_string()]);
                used_ids.insert(id.clone());
            }
            let node = RawNode::new(id.clone(), title.clone(), "document", source_file)
                .with_source_location(format!("L{line_no}"))
                .with_origin("ast")
                .with_type("section");
            let node_index = batch.nodes.len();
            batch.push_node(node);
            headings.push((level, line_no, node_index));

            while heading_stack
                .last()
                .map(|(stack_level, _)| *stack_level >= level)
                .unwrap_or(false)
            {
                heading_stack.pop();
            }
            let parent_id = heading_stack
                .last()
                .map(|(_, id)| id.clone())
                .unwrap_or_else(|| file_id.clone());
            edge_buffer.push(code_edge(
                parent_id,
                id.clone(),
                "contains",
                source_file,
                format!("L{line_no}"),
            ));
            heading_stack.push((level, id.clone()));
            id
        } else {
            heading_stack
                .last()
                .map(|(_, id)| id.clone())
                .unwrap_or_else(|| file_id.clone())
        };

        for link in scan_links(line, &ref_defs) {
            let Some(target_id) = resolve_link_target(source_file, &link.target) else {
                continue;
            };
            if target_id == file_id || target_id.is_empty() {
                continue;
            }
            if !linked.insert((owner_id.clone(), target_id.clone())) {
                continue;
            }
            edge_buffer.push(
                code_edge(
                    owner_id.clone(),
                    target_id,
                    "references",
                    source_file,
                    format!("L{line_no}"),
                )
                .with_context(if link.wikilink { "wikilink" } else { "link" }),
            );
        }
    }

    // Fill section spans: a section runs until the next heading at the same or
    // shallower level, or the end of the file.
    for i in 0..headings.len() {
        let (level, start_line, node_index) = headings[i];
        let end_line = headings[i + 1..]
            .iter()
            .find(|(next_level, _, _)| *next_level <= level)
            .map(|(_, next_line, _)| next_line.saturating_sub(1).max(start_line))
            .unwrap_or(total_lines);
        batch.nodes[node_index].source_location = Some(line_span(start_line, end_line));
    }

    for edge in edge_buffer {
        batch.push_edge(edge);
    }
    batch
}

fn detect_frontmatter_end(lines: &[&str]) -> usize {
    if lines.first().map(|line| line.trim()) != Some("---") {
        return 0;
    }
    for (idx, line) in lines.iter().enumerate().skip(1) {
        if matches!(line.trim(), "---" | "...") {
            return idx + 1;
        }
    }
    0
}

fn fence_open(line: &str) -> Option<Fence> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let trimmed = &line[indent..];
    let ch = trimmed.chars().next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let len = trimmed.chars().take_while(|c| *c == ch).count();
    if len < 3 {
        return None;
    }
    Some(Fence { ch, len })
}

fn fence_closes(line: &str, fence: Fence) -> bool {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return false;
    }
    let trimmed = &line[indent..];
    let run = trimmed.chars().take_while(|c| *c == fence.ch).count();
    if run < fence.len {
        return false;
    }
    trimmed[run..].trim().is_empty()
}

fn parse_atx_heading(line: &str) -> Option<(usize, String)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let trimmed = &line[indent..];
    let hashes = trimmed.chars().take_while(|c| *c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &trimmed[hashes..];
    if !rest.is_empty() && !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    let mut title = rest.trim();
    if title.ends_with('#') {
        let without = title.trim_end_matches('#');
        if without.is_empty() {
            title = "";
        } else if without.ends_with(' ') || without.ends_with('\t') {
            title = without.trim_end();
        }
    }
    let title = title.trim();
    if title.is_empty() {
        None
    } else {
        Some((hashes, title.to_string()))
    }
}

fn parse_reference_definition(line: &str) -> Option<(String, String)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let trimmed = &line[indent..];
    if !trimmed.starts_with('[') {
        return None;
    }
    let close = trimmed.find("]:")?;
    let label = trimmed[1..close].trim();
    if label.is_empty() {
        return None;
    }
    let rest = trimmed[close + 2..].trim();
    let target = extract_destination(rest)?;
    Some((label.to_ascii_lowercase(), target))
}

fn collect_reference_definitions(
    lines: &[&str],
    frontmatter_end: usize,
) -> BTreeMap<String, String> {
    let mut refs = BTreeMap::new();
    let mut fence: Option<Fence> = None;
    for (idx, line) in lines.iter().enumerate() {
        if let Some(open) = fence {
            if fence_closes(line, open) {
                fence = None;
            }
            continue;
        }
        if let Some(open) = fence_open(line) {
            fence = Some(open);
            continue;
        }
        if idx < frontmatter_end {
            continue;
        }
        if let Some((label, target)) = parse_reference_definition(line) {
            refs.entry(label).or_insert(target);
        }
    }
    refs
}

struct ScannedLink {
    target: String,
    wikilink: bool,
}

fn scan_links(line: &str, refs: &BTreeMap<String, String>) -> Vec<ScannedLink> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == b'`' {
            let run = bytes[i..].iter().take_while(|b| **b == b'`').count();
            let marker = &line[i..i + run];
            if let Some(rel) = line[i + run..].find(marker) {
                i = i + run + rel + run;
            } else {
                i += run;
            }
            continue;
        }
        if bytes[i] == b'!' && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            // Skip images wholesale.
            if let Some(j) = find_matching(bytes, i + 1, b'[', b']') {
                if j + 1 < bytes.len() && bytes[j + 1] == b'(' {
                    if let Some(k) = find_matching(bytes, j + 1, b'(', b')') {
                        i = k + 1;
                        continue;
                    }
                }
                i = j + 1;
                continue;
            }
        }
        if bytes[i] == b'[' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'[' {
                if let Some(rel_end) = line[i + 2..].find("]]") {
                    let content = &line[i + 2..i + 2 + rel_end];
                    let target = content.split('|').next().unwrap_or(content).trim();
                    if !target.is_empty() {
                        out.push(ScannedLink {
                            target: target.to_string(),
                            wikilink: true,
                        });
                    }
                    i = i + 2 + rel_end + 2;
                    continue;
                }
            }
            if let Some(j) = find_matching(bytes, i, b'[', b']') {
                let text = &line[i + 1..j];
                if j + 1 < bytes.len() && bytes[j + 1] == b'(' {
                    if let Some(k) = find_matching(bytes, j + 1, b'(', b')') {
                        let inner = &line[j + 2..k];
                        if let Some(target) = extract_destination(inner) {
                            out.push(ScannedLink {
                                target,
                                wikilink: false,
                            });
                        }
                        i = k + 1;
                        continue;
                    }
                } else if j + 1 < bytes.len() && bytes[j + 1] == b'[' {
                    if let Some(k) = find_matching(bytes, j + 1, b'[', b']') {
                        let label = &line[j + 2..k];
                        let key = if label.trim().is_empty() { text } else { label };
                        if let Some(target) = refs.get(&key.trim().to_ascii_lowercase()) {
                            out.push(ScannedLink {
                                target: target.clone(),
                                wikilink: false,
                            });
                        }
                        i = k + 1;
                        continue;
                    }
                } else if let Some(target) = refs.get(&text.trim().to_ascii_lowercase()) {
                    out.push(ScannedLink {
                        target: target.clone(),
                        wikilink: false,
                    });
                }
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn find_matching(bytes: &[u8], open_idx: usize, open: u8, close: u8) -> Option<usize> {
    let mut depth = 0i32;
    let mut i = open_idx;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == open {
            depth += 1;
        } else if bytes[i] == close {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn extract_destination(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix('<') {
        let end = rest.find('>')?;
        let target = rest[..end].trim();
        return if target.is_empty() {
            None
        } else {
            Some(target.to_string())
        };
    }
    let token = trimmed.split_whitespace().next()?;
    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

fn resolve_link_target(source_file: &str, raw: &str) -> Option<String> {
    let mut target = raw.trim().trim_matches(|c| c == '<' || c == '>');
    if target.is_empty() || target.starts_with('#') {
        return None;
    }
    let lower = target.to_ascii_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || lower.starts_with("tel:")
        || lower.starts_with("data:")
        || lower.starts_with("javascript:")
        || target.contains("://")
    {
        return None;
    }
    if let Some(stripped) = target.strip_prefix("file://") {
        target = stripped;
    }
    let without_fragment = target.split('#').next().unwrap_or(target);
    let without_query = without_fragment
        .split('?')
        .next()
        .unwrap_or(without_fragment);
    let path = without_query.trim();
    if path.is_empty() {
        return None;
    }
    let decoded = path.replace("%20", " ");
    let resolved = if decoded.starts_with('/') {
        super::normalize_path(decoded.trim_start_matches('/'))
    } else {
        resolve_relative(source_file, &decoded)
    };
    let without_ext = strip_extension(&resolved);
    let id = make_id(&[&without_ext]);
    if id.is_empty() {
        None
    } else {
        Some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Extractor;
    use graphify_core::resolve::parse_source_location;

    const SOURCE: &str = r#"# Project Guide

Intro linking to [API](./api.md) and [[notes]].

## Setup
See [site](https://example.com) and [local](../src/lib.rs).

```md
# Not a heading
[bad](./bad.md)
```

### Details
Back to [Guide](./index.md).
"#;

    #[test]
    fn extracts_markdown_nodes_links_and_spans() {
        let batch = extract("docs/README.md", SOURCE);
        let node = |id: &str| {
            batch
                .nodes
                .iter()
                .find(|n| n.id == id)
                .unwrap_or_else(|| panic!("missing node {id}"))
        };
        let has_edge = |source: &str, target: &str, relation: &str| {
            batch
                .edges
                .iter()
                .any(|e| e.source == source && e.target == target && e.relation == relation)
        };

        let doc = node("docs_readme");
        assert_eq!(doc.label, "README.md");
        assert_eq!(doc.file_type, "document");
        assert_eq!(doc.node_type.as_deref(), Some("document"));
        assert_eq!(
            parse_source_location(doc.source_location.as_deref()),
            (1, 14)
        );

        let guide = node("docs_readme_project_guide");
        assert_eq!(guide.label, "Project Guide");
        assert_eq!(guide.node_type.as_deref(), Some("section"));
        assert_eq!(
            parse_source_location(guide.source_location.as_deref()),
            (1, 14)
        );

        let setup = node("docs_readme_setup");
        assert_eq!(
            parse_source_location(setup.source_location.as_deref()),
            (5, 14)
        );
        let details = node("docs_readme_details");
        assert_eq!(
            parse_source_location(details.source_location.as_deref()),
            (13, 14)
        );

        assert!(!batch.nodes.iter().any(|n| n.label == "Not a heading"));
        assert!(!batch.nodes.iter().any(|n| n.id == "docs_bad"));

        assert!(has_edge(
            "docs_readme",
            "docs_readme_project_guide",
            "contains"
        ));
        assert!(has_edge(
            "docs_readme_project_guide",
            "docs_readme_setup",
            "contains"
        ));
        assert!(has_edge(
            "docs_readme_setup",
            "docs_readme_details",
            "contains"
        ));

        let api = batch
            .edges
            .iter()
            .find(|e| e.source == "docs_readme_project_guide" && e.target == "docs_api")
            .unwrap();
        assert_eq!(api.relation, "references");
        assert_eq!(api.source_location.as_deref(), Some("L3"));
        assert!(has_edge(
            "docs_readme_project_guide",
            "docs_notes",
            "references"
        ));
        assert!(has_edge("docs_readme_setup", "src_lib", "references"));
        assert!(!batch
            .edges
            .iter()
            .any(|e| e.target == "https://example.com"));
        assert!(has_edge("docs_readme_details", "docs_index", "references"));
    }

    #[test]
    fn handles_reference_links_and_frontmatter() {
        let source = "---\ntitle: Demo\n---\n# Heading\n\nSee [the guide][g] and [other].\n\n[g]: ./guide.md\n[other]: ./other.md\n";
        let batch = extract("docs/page.md", source);
        assert!(batch
            .nodes
            .iter()
            .any(|n| n.id == "docs_page_heading" && n.source_location.as_deref() == Some("L4-L9")));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.target == "docs_guide" && e.relation == "references"));
        assert!(batch
            .edges
            .iter()
            .any(|e| e.target == "docs_other" && e.relation == "references"));
        // Frontmatter comment/hash is not a heading.
        assert_eq!(
            batch
                .nodes
                .iter()
                .filter(|n| n.node_type.as_deref() == Some("section"))
                .count(),
            1
        );
    }

    #[test]
    fn trait_dispatch_reports_extensions() {
        let extractor = MarkdownExtractor;
        assert_eq!(extractor.name(), "markdown");
        assert!(extractor.extensions().contains(&"md"));
        let batch = extractor.extract("README.md", "# Hi\n");
        assert!(batch.nodes.iter().any(|n| n.label == "Hi"));
    }
}
