//! Pure-Rust browser-side repository ingestion helpers for `gfy-wasm`.
//!
//! Decodes length-prefixed binary file bundles packed by `web/ingest.js`,
//! runs lightweight pure-Rust structural extraction (no C tree-sitter
//! dependencies, 100% `wasm32-unknown-unknown` safe), resolves symbols into a
//! [`GraphArena`], runs deterministic seeded Louvain clustering, and encodes
//! the result into `graph.bin` bytes.

use std::collections::{BTreeMap, BTreeSet};

use gfy_core::arena::GraphArena;
use gfy_core::cluster;
use gfy_core::codec;
use gfy_core::ir::{ExtractionBatch, RawEdge, RawNode};
use gfy_core::resolve::{self, normalize_key};

/// Default deterministic seed for community clustering during browser ingestion.
pub const DEFAULT_CLUSTER_SEED: u64 = 42;

/// Maximum number of files accepted in a single binary bundle (defensive guard).
const MAX_BUNDLE_FILES: usize = 250_000;

/// Decode a length-prefixed binary file bundle into `(path, content)` pairs.
///
/// Binary layout (all integers little-endian `u32`):
/// - `file_count: u32`
/// - Repeated `file_count` times:
///   - `path_len: u32`
///   - `path_utf8: [u8; path_len]`
///   - `content_len: u32`
///   - `content_utf8: [u8; content_len]`
pub fn decode_file_bundle(bytes: &[u8]) -> Result<Vec<(String, String)>, String> {
    let mut cursor = 0usize;
    let file_count = read_u32(bytes, &mut cursor, "file_count")? as usize;
    if file_count > MAX_BUNDLE_FILES {
        return Err(format!(
            "file_count {file_count} exceeds maximum {MAX_BUNDLE_FILES}"
        ));
    }

    let mut files = Vec::with_capacity(file_count.min(4096));
    for idx in 0..file_count {
        let path_len = read_u32(bytes, &mut cursor, "path_len")? as usize;
        let path_bytes = read_slice(bytes, &mut cursor, path_len, "path")?;
        let path = core::str::from_utf8(path_bytes)
            .map_err(|e| format!("invalid UTF-8 in file[{idx}] path: {e}"))?
            .to_string();

        let content_len = read_u32(bytes, &mut cursor, "content_len")? as usize;
        let content_bytes = read_slice(bytes, &mut cursor, content_len, "content")?;
        let content = core::str::from_utf8(content_bytes)
            .map_err(|e| format!("invalid UTF-8 in file[{idx}] content: {e}"))?
            .to_string();

        files.push((path, content));
    }

    if cursor != bytes.len() {
        return Err(format!(
            "trailing {} byte(s) after {file_count} bundle entries",
            bytes.len() - cursor
        ));
    }

    Ok(files)
}

/// Encode `(path, content)` pairs into the binary bundle format expected by
/// [`decode_file_bundle`].
pub fn encode_file_bundle(files: &[(String, String)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(files.len() as u32).to_le_bytes());
    for (path, content) in files {
        let path_bytes = path.as_bytes();
        let content_bytes = content.as_bytes();
        out.extend_from_slice(&(path_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(path_bytes);
        out.extend_from_slice(&(content_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(content_bytes);
    }
    out
}

/// Convenience helper: decode a binary file bundle and build `graph.bin` bytes.
pub fn ingest_file_bundle(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let files = decode_file_bundle(bytes)?;
    ingest_repo_files(&files)
}

/// Extract, resolve, cluster, and encode a repository's source files into
/// `graph.bin` bytes.
pub fn ingest_repo_files(files: &[(String, String)]) -> Result<Vec<u8>, String> {
    if files.is_empty() {
        let graph = GraphArena::new();
        return Ok(codec::encode(&graph));
    }

    let mut ordered: Vec<(String, &str)> = files
        .iter()
        .map(|(path, content)| (normalize_repo_path(path), content.as_str()))
        .filter(|(path, _)| !path.is_empty())
        .collect();
    ordered.sort_by(|a, b| a.0.cmp(&b.0));

    let mut combined = ExtractionBatch::new();
    for (path, content) in ordered {
        let batch = extract_pure_rust(&path, content);
        if !batch.is_empty() {
            combined.nodes.extend(batch.nodes);
            combined.edges.extend(batch.edges);
            combined.hyperedges.extend(batch.hyperedges);
        }
    }

    let mut graph = GraphArena::new();
    let _report = resolve::resolve_into(&mut graph, &combined);
    graph.rebuild_csr();
    let _clusters = cluster::cluster(&mut graph, DEFAULT_CLUSTER_SEED);
    graph.rebuild_csr();

    Ok(codec::encode(&graph))
}

fn read_u32(bytes: &[u8], cursor: &mut usize, field: &str) -> Result<u32, String> {
    let end = cursor
        .checked_add(4)
        .ok_or_else(|| format!("integer overflow reading {field}"))?;
    if end > bytes.len() {
        return Err(format!(
            "unexpected EOF reading {field} at offset {}",
            *cursor
        ));
    }
    let val = u32::from_le_bytes([
        bytes[*cursor],
        bytes[*cursor + 1],
        bytes[*cursor + 2],
        bytes[*cursor + 3],
    ]);
    *cursor = end;
    Ok(val)
}

fn read_slice<'a>(
    bytes: &'a [u8],
    cursor: &mut usize,
    len: usize,
    field: &str,
) -> Result<&'a [u8], String> {
    let end = cursor
        .checked_add(len)
        .ok_or_else(|| format!("length overflow reading {field}"))?;
    if end > bytes.len() {
        return Err(format!(
            "unexpected EOF reading {field} (need {len} bytes at offset {}, have {})",
            *cursor,
            bytes.len() - *cursor
        ));
    }
    let slice = &bytes[*cursor..end];
    *cursor = end;
    Ok(slice)
}

fn normalize_repo_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let normalized = path.replace('\\', "/");
    for segment in normalized.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn extension_of(path: &str) -> Option<String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let (stem, ext) = name.rsplit_once('.')?;
    if stem.is_empty() || ext.is_empty() {
        return None;
    }
    Some(ext.to_ascii_lowercase())
}

fn strip_extension(path: &str) -> String {
    let last = path.rsplit('/').next().unwrap_or(path);
    if let Some(dot) = last.rfind('.') {
        if dot > 0 {
            let cut = path.len() - (last.len() - dot);
            return path[..cut].to_string();
        }
    }
    path.to_string()
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn dirname(path: &str) -> &str {
    match path.rfind('/') {
        Some(idx) => &path[..idx],
        None => "",
    }
}

fn resolve_relative(source_file: &str, relative: &str) -> String {
    if let Some(stripped) = relative.strip_prefix('/') {
        return normalize_repo_path(stripped);
    }
    let base = dirname(source_file);
    if base.is_empty() {
        normalize_repo_path(relative)
    } else {
        normalize_repo_path(&format!("{base}/{relative}"))
    }
}

fn make_id(parts: &[&str]) -> String {
    let mut joined = String::new();
    for part in parts {
        let trimmed = part.trim_matches(|c| c == '_' || c == '.');
        if trimmed.is_empty() {
            continue;
        }
        if !joined.is_empty() {
            joined.push('_');
        }
        joined.push_str(trimmed);
    }
    normalize_key(&joined)
}

fn file_stem_id(path: &str) -> String {
    make_id(&[&strip_extension(path)])
}

fn line_span(start: usize, end: usize) -> String {
    if end > start {
        format!("L{start}-L{end}")
    } else {
        format!("L{start}")
    }
}

fn code_node(
    id: impl Into<String>,
    label: impl Into<String>,
    source_file: &str,
    location: impl Into<String>,
    node_type: &str,
) -> RawNode {
    RawNode::new(id, label, "code", source_file)
        .with_source_location(location)
        .with_origin("ast")
        .with_type(node_type)
}

fn code_edge(
    source: impl Into<String>,
    target: impl Into<String>,
    relation: &str,
    source_file: &str,
    location: impl Into<String>,
) -> RawEdge {
    RawEdge::new(source, target, relation, "EXTRACTED", source_file)
        .with_source_location(location)
        .with_origin("ast")
}

fn import_edge(
    source: impl Into<String>,
    target: impl Into<String>,
    source_file: &str,
    line: usize,
) -> RawEdge {
    code_edge(source, target, "imports", source_file, format!("L{line}")).with_context("import")
}

fn call_edge(
    source: impl Into<String>,
    target: impl Into<String>,
    source_file: &str,
    line: usize,
) -> RawEdge {
    code_edge(source, target, "calls", source_file, format!("L{line}")).with_context("call")
}

fn add_contained_node(
    batch: &mut ExtractionBatch,
    node: RawNode,
    parent_id: &str,
    source_file: &str,
    location: &str,
) {
    let id = node.id.clone();
    batch.push_node(node);
    batch.push_edge(code_edge(parent_id, id, "contains", source_file, location));
}

#[derive(Clone, Copy)]
enum LangKind {
    Python,
    TsJs,
    Rust,
    Go,
    CCpp,
    Java,
    CSharp,
    Ruby,
    Php,
    Bash,
    Markdown,
    Json,
    Yaml,
    Html,
    Css,
}

fn detect_lang(path: &str) -> Option<LangKind> {
    match extension_of(path)?.as_str() {
        "py" | "pyi" => Some(LangKind::Python),
        "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => Some(LangKind::TsJs),
        "rs" => Some(LangKind::Rust),
        "go" => Some(LangKind::Go),
        "c" | "h" | "cc" | "cpp" | "cxx" | "hh" | "hpp" | "hxx" => Some(LangKind::CCpp),
        "java" => Some(LangKind::Java),
        "cs" => Some(LangKind::CSharp),
        "rb" => Some(LangKind::Ruby),
        "php" => Some(LangKind::Php),
        "sh" | "bash" | "zsh" => Some(LangKind::Bash),
        "md" | "markdown" | "mdx" => Some(LangKind::Markdown),
        "json" | "jsonc" => Some(LangKind::Json),
        "yml" | "yaml" => Some(LangKind::Yaml),
        "html" | "htm" => Some(LangKind::Html),
        "css" | "scss" | "less" => Some(LangKind::Css),
        _ => None,
    }
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$'
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn take_ident(s: &str) -> Option<&str> {
    let s = s.trim_start();
    let mut chars = s.char_indices();
    let (_, first) = chars.next()?;
    if !is_ident_start(first) {
        return None;
    }
    let mut end = first.len_utf8();
    for (idx, ch) in chars {
        if is_ident_char(ch) {
            end = idx + ch.len_utf8();
        } else {
            break;
        }
    }
    Some(&s[..end])
}

fn extract_quoted(s: &str) -> Option<&str> {
    let bytes = s.as_bytes();
    let start = bytes.iter().position(|&b| b == b'"' || b == b'\'')?;
    let quote = bytes[start];
    let rest = &s[start + 1..];
    let end = rest.as_bytes().iter().position(|&b| b == quote)?;
    Some(&rest[..end])
}

fn last_segment(callee: &str) -> String {
    let trimmed = callee.trim().trim_end_matches("()");
    trimmed
        .rsplit(|c: char| matches!(c, '.' | ':' | '\\' | '/' | '#'))
        .next()
        .unwrap_or(trimmed)
        .trim()
        .to_string()
}

fn is_call_keyword(name: &str) -> bool {
    matches!(
        name,
        "if" | "for"
            | "while"
            | "switch"
            | "catch"
            | "return"
            | "match"
            | "sizeof"
            | "typeof"
            | "new"
            | "delete"
            | "fn"
            | "def"
            | "class"
            | "func"
            | "function"
            | "struct"
            | "enum"
            | "trait"
            | "impl"
            | "interface"
            | "else"
            | "elif"
            | "except"
            | "with"
            | "assert"
            | "yield"
            | "await"
            | "print"
            | "println"
            | "format"
            | "vec"
    )
}

struct PendingCall {
    caller: String,
    callee: String,
    last_segment: String,
    line: usize,
}

fn fresh_id(used: &mut BTreeSet<String>, base: String, line_no: usize) -> String {
    if used.insert(base.clone()) {
        return base;
    }
    let numbered = make_id(&[&base, &line_no.to_string()]);
    used.insert(numbered.clone());
    numbered
}

fn register_symbol(symbols: &mut BTreeMap<String, Vec<String>>, name: &str, id: &str) {
    if name.is_empty() {
        return;
    }
    let entry = symbols.entry(name.to_string()).or_default();
    if !entry.iter().any(|existing| existing == id) {
        entry.push(id.to_string());
    }
}

fn scan_calls(line: &str, caller: &str, line_no: usize, pending: &mut Vec<PendingCall>) {
    let bytes = line.as_bytes();
    let mut i = 0;
    let mut in_quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = in_quote {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == q {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if b == b'"' || b == b'\'' || b == b'`' {
            in_quote = Some(b);
            i += 1;
            continue;
        }
        if b == b'(' && i > 0 {
            let mut start = i;
            while start > 0 {
                let prev = bytes[start - 1];
                if prev.is_ascii_alphanumeric() || prev == b'_' || prev == b'.' || prev == b':' {
                    start -= 1;
                } else {
                    break;
                }
            }
            let raw = line[start..i].trim_matches(|c| c == '.' || c == ':');
            let seg = last_segment(raw);
            if !seg.is_empty()
                && !is_call_keyword(&seg)
                && seg.chars().next().is_some_and(is_ident_start)
            {
                pending.push(PendingCall {
                    caller: caller.to_string(),
                    callee: raw.to_string(),
                    last_segment: seg,
                    line: line_no,
                });
            }
        }
        i += 1;
    }
}

fn resolve_call_target(pending: &PendingCall, symbols: &BTreeMap<String, Vec<String>>) -> String {
    let callee = pending.callee.trim();
    if let Some(ids) = symbols.get(callee) {
        if ids.len() == 1 {
            return ids[0].clone();
        }
    }
    if let Some((prefix, _)) = callee.rsplit_once("::").or_else(|| callee.rsplit_once('.')) {
        let receiver = last_segment(prefix);
        let receiver_is_local = matches!(receiver.as_str(), "self" | "Self" | "this" | "super")
            || symbols.contains_key(&receiver);
        if receiver_is_local {
            if let Some(ids) = symbols.get(&pending.last_segment) {
                if ids.len() == 1 {
                    return ids[0].clone();
                }
            }
        }
        return callee.to_string();
    }
    if let Some(ids) = symbols.get(&pending.last_segment) {
        if ids.len() == 1 {
            return ids[0].clone();
        }
    }
    if callee.is_empty() {
        pending.last_segment.clone()
    } else {
        callee.to_string()
    }
}

fn extract_pure_rust(source_file: &str, source: &str) -> ExtractionBatch {
    let Some(kind) = detect_lang(source_file) else {
        return ExtractionBatch::new();
    };
    let mut batch = ExtractionBatch::new();
    let file_id = file_stem_id(source_file);
    let total_lines = source.lines().count().max(1);

    if matches!(kind, LangKind::Markdown) {
        extract_markdown(source_file, source, &file_id, total_lines, &mut batch);
        return batch;
    }

    batch.push_node(code_node(
        file_id.clone(),
        basename(source_file),
        source_file,
        line_span(1, total_lines),
        "file",
    ));

    let mut used_ids = BTreeSet::new();
    used_ids.insert(file_id.clone());

    match kind {
        LangKind::Json => {
            extract_json(source_file, source, &file_id, &mut used_ids, &mut batch);
            return batch;
        }
        LangKind::Yaml => {
            extract_yaml(source_file, source, &file_id, &mut used_ids, &mut batch);
            return batch;
        }
        LangKind::Html => {
            extract_html(source_file, source, &file_id, &mut used_ids, &mut batch);
            return batch;
        }
        LangKind::Css => {
            extract_css(source_file, source, &file_id, &mut used_ids, &mut batch);
            return batch;
        }
        _ => {}
    }

    let hash_comment = matches!(kind, LangKind::Python | LangKind::Ruby | LangKind::Bash);
    let mut symbols: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut calls: Vec<PendingCall> = Vec::new();
    let mut current_owner = file_id.clone();

    for (idx, raw_line) in source.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with("//")
            || (hash_comment && trimmed.starts_with('#'))
        {
            continue;
        }
        let loc = format!("L{line_no}");
        let mut declared = false;

        match kind {
            LangKind::Python => {
                if let Some(rest) = trimmed.strip_prefix("from ") {
                    if let Some((module, _)) = rest.split_once(" import ") {
                        let target = module.trim().trim_start_matches('.');
                        if !target.is_empty() {
                            batch.push_edge(import_edge(
                                file_id.clone(),
                                target,
                                source_file,
                                line_no,
                            ));
                        }
                    }
                    continue;
                } else if let Some(rest) = trimmed.strip_prefix("import ") {
                    for part in rest.split(',') {
                        let target = part.split_whitespace().next().unwrap_or("").trim();
                        if !target.is_empty() {
                            batch.push_edge(import_edge(
                                file_id.clone(),
                                target,
                                source_file,
                                line_no,
                            ));
                        }
                    }
                    continue;
                } else if let Some(rest) = trimmed.strip_prefix("class ") {
                    if let Some(name) = take_ident(rest) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(id.clone(), name, source_file, &loc, "class"),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                } else if let Some(rest) = trimmed
                    .strip_prefix("async def ")
                    .or_else(|| trimmed.strip_prefix("def "))
                {
                    if let Some(name) = take_ident(rest) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(
                                id.clone(),
                                format!("{name}()"),
                                source_file,
                                &loc,
                                "function",
                            ),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                }
            }
            LangKind::TsJs => {
                if trimmed.starts_with("import ")
                    || (trimmed.starts_with("export ") && trimmed.contains(" from "))
                {
                    if let Some(spec) = extract_quoted(trimmed) {
                        let target = if spec.starts_with('.') {
                            resolve_relative(source_file, spec)
                        } else {
                            spec.to_string()
                        };
                        batch.push_edge(import_edge(file_id.clone(), target, source_file, line_no));
                    }
                    continue;
                }
                if let Some(pos) = trimmed.find("require(") {
                    if let Some(spec) = extract_quoted(&trimmed[pos..]) {
                        let target = if spec.starts_with('.') {
                            resolve_relative(source_file, spec)
                        } else {
                            spec.to_string()
                        };
                        batch.push_edge(import_edge(file_id.clone(), target, source_file, line_no));
                    }
                }
                let s = trimmed
                    .strip_prefix("export default ")
                    .or_else(|| trimmed.strip_prefix("export "))
                    .unwrap_or(trimmed);
                let s = s.strip_prefix("async ").unwrap_or(s);
                if let Some(rest) = s
                    .strip_prefix("class ")
                    .or_else(|| s.strip_prefix("interface "))
                    .or_else(|| s.strip_prefix("type "))
                    .or_else(|| s.strip_prefix("enum "))
                {
                    if let Some(name) = take_ident(rest) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(id.clone(), name, source_file, &loc, "class"),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                } else if let Some(rest) = s.strip_prefix("function ") {
                    if let Some(name) = take_ident(rest) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(
                                id.clone(),
                                format!("{name}()"),
                                source_file,
                                &loc,
                                "function",
                            ),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                } else if let Some(rest) = s
                    .strip_prefix("const ")
                    .or_else(|| s.strip_prefix("let "))
                    .or_else(|| s.strip_prefix("var "))
                {
                    if trimmed.contains("=>")
                        || trimmed.contains("function(")
                        || trimmed.contains("function (")
                    {
                        if let Some(name) = take_ident(rest) {
                            let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                            add_contained_node(
                                &mut batch,
                                code_node(
                                    id.clone(),
                                    format!("{name}()"),
                                    source_file,
                                    &loc,
                                    "function",
                                ),
                                &file_id,
                                source_file,
                                &loc,
                            );
                            register_symbol(&mut symbols, name, &id);
                            current_owner = id;
                            declared = true;
                        }
                    }
                }
            }
            LangKind::Rust => {
                if let Some(rest) = trimmed
                    .strip_prefix("use ")
                    .or_else(|| trimmed.strip_prefix("pub use "))
                {
                    let target = rest.trim_end_matches(';').trim();
                    if !target.is_empty() {
                        batch.push_edge(import_edge(file_id.clone(), target, source_file, line_no));
                    }
                    continue;
                }
                let s = strip_rust_visibility(trimmed);
                if let Some(rest) = s
                    .strip_prefix("struct ")
                    .or_else(|| s.strip_prefix("enum "))
                    .or_else(|| s.strip_prefix("trait "))
                    .or_else(|| s.strip_prefix("type "))
                {
                    if let Some(name) = take_ident(rest) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(id.clone(), name, source_file, &loc, "class"),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                } else if let Some(rest) = s.strip_prefix("fn ") {
                    if let Some(name) = take_ident(rest) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(
                                id.clone(),
                                format!("{name}()"),
                                source_file,
                                &loc,
                                "function",
                            ),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                }
            }
            LangKind::Go => {
                if trimmed.starts_with("import ")
                    || (trimmed.starts_with('"') && trimmed.ends_with('"'))
                {
                    if let Some(spec) = extract_quoted(trimmed) {
                        batch.push_edge(import_edge(file_id.clone(), spec, source_file, line_no));
                        continue;
                    }
                }
                if let Some(rest) = trimmed.strip_prefix("type ") {
                    if let Some(name) = take_ident(rest) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(id.clone(), name, source_file, &loc, "class"),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                } else if let Some(rest) = trimmed.strip_prefix("func ") {
                    let after_recv = if rest.starts_with('(') {
                        rest.find(')')
                            .map(|p| rest[p + 1..].trim_start())
                            .unwrap_or(rest)
                    } else {
                        rest
                    };
                    if let Some(name) = take_ident(after_recv) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(
                                id.clone(),
                                format!("{name}()"),
                                source_file,
                                &loc,
                                "function",
                            ),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                }
            }
            LangKind::CCpp => {
                if let Some(rest) = trimmed.strip_prefix("#include") {
                    let inc = rest
                        .trim()
                        .trim_matches(|c| c == '"' || c == '<' || c == '>');
                    if !inc.is_empty() {
                        let target = if rest.trim().starts_with('"') {
                            resolve_relative(source_file, inc)
                        } else {
                            inc.to_string()
                        };
                        batch.push_edge(import_edge(file_id.clone(), target, source_file, line_no));
                    }
                    continue;
                }
                if let Some(rest) = trimmed
                    .strip_prefix("class ")
                    .or_else(|| trimmed.strip_prefix("struct "))
                    .or_else(|| trimmed.strip_prefix("enum "))
                    .or_else(|| trimmed.strip_prefix("namespace "))
                {
                    if let Some(name) = take_ident(rest) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(id.clone(), name, source_file, &loc, "class"),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                } else if let Some(name) = detect_c_like_fn(trimmed) {
                    let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                    add_contained_node(
                        &mut batch,
                        code_node(
                            id.clone(),
                            format!("{name}()"),
                            source_file,
                            &loc,
                            "function",
                        ),
                        &file_id,
                        source_file,
                        &loc,
                    );
                    register_symbol(&mut symbols, name, &id);
                    current_owner = id;
                    declared = true;
                }
            }
            LangKind::Java | LangKind::CSharp => {
                if let Some(rest) = trimmed
                    .strip_prefix("import ")
                    .or_else(|| trimmed.strip_prefix("using "))
                {
                    let target = rest.trim_end_matches(';').trim();
                    if !target.is_empty() && !target.starts_with('(') {
                        batch.push_edge(import_edge(file_id.clone(), target, source_file, line_no));
                        continue;
                    }
                }
                if let Some(name) = detect_type_decl(
                    trimmed,
                    &["class ", "interface ", "enum ", "struct ", "record "],
                ) {
                    let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                    add_contained_node(
                        &mut batch,
                        code_node(id.clone(), name, source_file, &loc, "class"),
                        &file_id,
                        source_file,
                        &loc,
                    );
                    register_symbol(&mut symbols, name, &id);
                    current_owner = id;
                    declared = true;
                } else if let Some(name) = detect_c_like_fn(trimmed) {
                    let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                    add_contained_node(
                        &mut batch,
                        code_node(
                            id.clone(),
                            format!("{name}()"),
                            source_file,
                            &loc,
                            "function",
                        ),
                        &file_id,
                        source_file,
                        &loc,
                    );
                    register_symbol(&mut symbols, name, &id);
                    current_owner = id;
                    declared = true;
                }
            }
            LangKind::Ruby => {
                if trimmed.starts_with("require ") || trimmed.starts_with("require_relative ") {
                    if let Some(spec) = extract_quoted(trimmed) {
                        let target = if trimmed.starts_with("require_relative ") {
                            resolve_relative(source_file, spec)
                        } else {
                            spec.to_string()
                        };
                        batch.push_edge(import_edge(file_id.clone(), target, source_file, line_no));
                    }
                    continue;
                }
                if let Some(rest) = trimmed
                    .strip_prefix("class ")
                    .or_else(|| trimmed.strip_prefix("module "))
                {
                    if let Some(name) = take_ident(rest) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(id.clone(), name, source_file, &loc, "class"),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                } else if let Some(rest) = trimmed.strip_prefix("def ") {
                    let rest = rest.strip_prefix("self.").unwrap_or(rest);
                    if let Some(name) = take_ident(rest) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(
                                id.clone(),
                                format!("{name}()"),
                                source_file,
                                &loc,
                                "function",
                            ),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                }
            }
            LangKind::Php => {
                if let Some(rest) = trimmed.strip_prefix("use ") {
                    let target = rest.trim_end_matches(';').trim();
                    if !target.is_empty() {
                        batch.push_edge(import_edge(file_id.clone(), target, source_file, line_no));
                    }
                    continue;
                }
                if let Some(name) = detect_type_decl(trimmed, &["class ", "interface ", "trait "]) {
                    let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                    add_contained_node(
                        &mut batch,
                        code_node(id.clone(), name, source_file, &loc, "class"),
                        &file_id,
                        source_file,
                        &loc,
                    );
                    register_symbol(&mut symbols, name, &id);
                    current_owner = id;
                    declared = true;
                } else if let Some(pos) = trimmed.find("function ") {
                    if let Some(name) = take_ident(&trimmed[pos + "function ".len()..]) {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(
                                id.clone(),
                                format!("{name}()"),
                                source_file,
                                &loc,
                                "function",
                            ),
                            &file_id,
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                }
            }
            LangKind::Bash => {
                if let Some(rest) = trimmed
                    .strip_prefix("source ")
                    .or_else(|| trimmed.strip_prefix(". "))
                {
                    let target = rest.trim().trim_matches(|c| c == '"' || c == '\'');
                    if !target.is_empty() {
                        batch.push_edge(import_edge(
                            file_id.clone(),
                            resolve_relative(source_file, target),
                            source_file,
                            line_no,
                        ));
                    }
                    continue;
                }
                let fn_name = if let Some(rest) = trimmed.strip_prefix("function ") {
                    take_ident(rest)
                } else if let Some((head, _)) = trimmed.split_once("()") {
                    let candidate = head.trim();
                    (take_ident(candidate) == Some(candidate)).then_some(candidate)
                } else {
                    None
                };
                if let Some(name) = fn_name {
                    let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                    add_contained_node(
                        &mut batch,
                        code_node(
                            id.clone(),
                            format!("{name}()"),
                            source_file,
                            &loc,
                            "function",
                        ),
                        &file_id,
                        source_file,
                        &loc,
                    );
                    register_symbol(&mut symbols, name, &id);
                    current_owner = id;
                    declared = true;
                }
            }
            LangKind::Markdown
            | LangKind::Json
            | LangKind::Yaml
            | LangKind::Html
            | LangKind::Css => {}
        }

        if !declared {
            scan_calls(trimmed, &current_owner, line_no, &mut calls);
        }
    }

    let mut seen_calls = BTreeSet::new();
    for pending in calls {
        if pending.callee.is_empty() && pending.last_segment.is_empty() {
            continue;
        }
        let target = resolve_call_target(&pending, &symbols);
        let key = (pending.caller.clone(), target.clone(), pending.line);
        if seen_calls.insert(key) {
            batch.push_edge(call_edge(pending.caller, target, source_file, pending.line));
        }
    }

    batch
}

fn strip_rust_visibility(mut s: &str) -> &str {
    if let Some(rest) = s.strip_prefix("pub(") {
        if let Some(end) = rest.find(')') {
            s = rest[end + 1..].trim_start();
        }
    } else if let Some(rest) = s.strip_prefix("pub ") {
        s = rest.trim_start();
    }
    for kw in ["async ", "unsafe ", "const ", "extern \"C\" ", "extern "] {
        if let Some(rest) = s.strip_prefix(kw) {
            s = rest.trim_start();
        }
    }
    s
}

fn detect_type_decl<'a>(trimmed: &'a str, keywords: &[&str]) -> Option<&'a str> {
    for kw in keywords {
        if let Some(pos) = trimmed.find(kw) {
            if pos == 0 || trimmed.as_bytes()[pos - 1].is_ascii_whitespace() {
                if let Some(name) = take_ident(&trimmed[pos + kw.len()..]) {
                    return Some(name);
                }
            }
        }
    }
    None
}

fn detect_c_like_fn(trimmed: &str) -> Option<&str> {
    if trimmed.ends_with(';') || trimmed.starts_with('#') {
        return None;
    }
    let paren = trimmed.find('(')?;
    let before = trimmed[..paren].trim_end();
    let name = before
        .rsplit(|c: char| !is_ident_char(c))
        .next()
        .filter(|s| !s.is_empty())?;
    if is_call_keyword(name) || !before.contains(' ') {
        return None;
    }
    if trimmed[paren..].contains('{') || trimmed.ends_with(')') {
        Some(name)
    } else {
        None
    }
}

fn extract_markdown(
    source_file: &str,
    source: &str,
    file_id: &str,
    total_lines: usize,
    batch: &mut ExtractionBatch,
) {
    batch.push_node(
        RawNode::new(file_id, basename(source_file), "document", source_file)
            .with_source_location(line_span(1, total_lines))
            .with_origin("ast")
            .with_type("document"),
    );
    let mut used_ids = BTreeSet::new();
    used_ids.insert(file_id.to_string());
    let mut in_fence = false;
    let mut current_owner = file_id.to_string();

    for (idx, line) in source.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if trimmed.starts_with('#') {
            let hashes = trimmed.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&hashes) {
                let rest = trimmed[hashes..].trim().trim_end_matches('#').trim();
                if !rest.is_empty() {
                    let id = fresh_id(&mut used_ids, make_id(&[file_id, rest]), line_no);
                    let loc = format!("L{line_no}");
                    batch.push_node(
                        RawNode::new(id.clone(), rest, "document", source_file)
                            .with_source_location(&loc)
                            .with_origin("ast")
                            .with_type("section"),
                    );
                    batch.push_edge(code_edge(
                        file_id,
                        id.clone(),
                        "contains",
                        source_file,
                        &loc,
                    ));
                    current_owner = id;
                }
            }
        }
        // Extract inline markdown links `[label](target)` referencing local files.
        let mut scan = trimmed;
        while let Some(open) = scan.find("](") {
            let rest = &scan[open + 2..];
            if let Some(close) = rest.find(')') {
                let target = rest[..close].split('#').next().unwrap_or("").trim();
                if !target.is_empty()
                    && !target.starts_with("http://")
                    && !target.starts_with("https://")
                    && !target.starts_with("mailto:")
                {
                    let resolved = resolve_relative(source_file, target);
                    batch.push_edge(code_edge(
                        current_owner.clone(),
                        file_stem_id(&resolved),
                        "references",
                        source_file,
                        format!("L{line_no}"),
                    ));
                }
                scan = &rest[close + 1..];
            } else {
                break;
            }
        }
    }
}

fn extract_json(
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    let mut depth: i32 = 0;
    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if depth == 1 && trimmed.starts_with('"') {
            if let Some(key) = extract_quoted(trimmed) {
                if trimmed[key.len() + 2..].trim_start().starts_with(':') {
                    let id = fresh_id(used_ids, make_id(&[file_id, key]), line_no);
                    let loc = format!("L{line_no}");
                    add_contained_node(
                        batch,
                        code_node(id, key, source_file, &loc, "field"),
                        file_id,
                        source_file,
                        &loc,
                    );
                }
            }
        }
        for ch in trimmed.chars() {
            match ch {
                '{' => depth += 1,
                '}' => depth = (depth - 1).max(0),
                _ => {}
            }
        }
    }
}

fn extract_yaml(
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        if raw.starts_with(' ') || raw.starts_with('\t') || raw.starts_with('#') {
            continue;
        }
        let trimmed = raw.trim();
        if let Some((key, _)) = trimmed.split_once(':') {
            let key = key.trim().trim_matches(|c| c == '"' || c == '\'');
            if !key.is_empty() && !key.starts_with('-') {
                let id = fresh_id(used_ids, make_id(&[file_id, key]), line_no);
                let loc = format!("L{line_no}");
                add_contained_node(
                    batch,
                    code_node(id, key, source_file, &loc, "field"),
                    file_id,
                    source_file,
                    &loc,
                );
            }
        }
    }
}

fn extract_html(
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        for attr in ["src=", "href="] {
            if let Some(pos) = trimmed.find(attr) {
                if let Some(val) = extract_quoted(&trimmed[pos + attr.len()..]) {
                    if !val.starts_with("http://")
                        && !val.starts_with("https://")
                        && !val.starts_with('#')
                        && !val.is_empty()
                    {
                        batch.push_edge(import_edge(
                            file_id.to_string(),
                            resolve_relative(source_file, val),
                            source_file,
                            line_no,
                        ));
                    }
                }
            }
        }
        if let Some(pos) = trimmed.find("id=") {
            if let Some(val) = extract_quoted(&trimmed[pos + 3..]) {
                if !val.is_empty() {
                    let id = fresh_id(used_ids, make_id(&[file_id, val]), line_no);
                    let loc = format!("L{line_no}");
                    add_contained_node(
                        batch,
                        code_node(id, format!("#{val}"), source_file, &loc, "symbol"),
                        file_id,
                        source_file,
                        &loc,
                    );
                }
            }
        }
    }
}

fn extract_css(
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if trimmed.starts_with("@import") {
            if let Some(val) = extract_quoted(trimmed) {
                batch.push_edge(import_edge(
                    file_id.to_string(),
                    resolve_relative(source_file, val),
                    source_file,
                    line_no,
                ));
            }
            continue;
        }
        if let Some(sel) = trimmed.strip_suffix('{') {
            let sel = sel.trim();
            if !sel.is_empty() && !sel.starts_with('@') {
                let id = fresh_id(used_ids, make_id(&[file_id, sel]), line_no);
                let loc = format!("L{line_no}");
                add_contained_node(
                    batch,
                    code_node(id, sel, source_file, &loc, "symbol"),
                    file_id,
                    source_file,
                    &loc,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_roundtrip_and_error_handling() {
        let files = vec![
            ("src/lib.rs".to_string(), "pub fn hello() {}\n".to_string()),
            ("README.md".to_string(), "# Demo\n".to_string()),
        ];
        let encoded = encode_file_bundle(&files);
        let decoded = decode_file_bundle(&encoded).expect("valid bundle should decode");
        assert_eq!(decoded, files);

        // Truncated bundle fails cleanly.
        assert!(decode_file_bundle(&encoded[..encoded.len() - 2]).is_err());
        // Trailing bytes fail cleanly.
        let mut with_trailing = encoded.clone();
        with_trailing.push(0xFF);
        assert!(decode_file_bundle(&with_trailing).is_err());
    }

    #[test]
    fn ingest_repo_files_builds_valid_graph_bin() {
        let files = vec![
            (
                "src/math.py".to_string(),
                "def add(a, b):\n    return a + b\n".to_string(),
            ),
            (
                "src/app.py".to_string(),
                "from math import add\n\ndef main():\n    return add(1, 2)\n".to_string(),
            ),
            (
                "docs/README.md".to_string(),
                "# Overview\nSee [app](../src/app.py).\n".to_string(),
            ),
        ];

        let bin = ingest_repo_files(&files).expect("ingestion should succeed");
        let graph = codec::decode(&bin).expect("output should be valid graph.bin");
        assert!(graph.nodes.len() >= 5, "expected file + symbol nodes");
        assert!(
            graph.edges.len() >= 3,
            "expected contains/call/import edges"
        );
    }
}
