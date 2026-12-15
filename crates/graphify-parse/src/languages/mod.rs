//! Language-specific extraction tables and shared AST helpers.
//!
//! Each language module exposes an [`Extractor`] implementation plus a
//! convenience `extract(source_file, source)` function. All extractors emit
//! [`ExtractionBatch`] records using the same node-ID and line-span
//! conventions so downstream resolution is language agnostic.

use graphify_core::ir::{ExtractionBatch, RawEdge, RawNode};
use graphify_core::resolve::normalize_key;

pub mod bash;
pub mod c_cpp;
pub mod csharp;
pub mod css;
pub mod elixir;
pub mod erlang;
pub mod fortran;
pub mod go;
pub mod haskell;
pub mod hcl;
pub mod html;
pub mod java;
pub mod json;
pub mod julia;
pub mod lua;
pub mod markdown;
pub mod objc;
pub mod ocaml;
pub mod php;
pub mod python;
pub mod r;
pub mod ruby;
pub mod rust;
pub mod scala;
pub mod solidity;
pub mod sql;
pub mod structural;
pub mod swift;
pub mod ts_js;
pub mod verilog;
pub mod yaml;
pub mod zig;

pub use bash::{extract as extract_bash, BashExtractor};
pub use c_cpp::{extract as extract_c_cpp, CCppExtractor};
pub use csharp::{extract as extract_csharp, CSharpExtractor};
pub use css::{extract as extract_css, CssExtractor};
pub use elixir::{extract as extract_elixir, ElixirExtractor};
pub use erlang::{extract as extract_erlang, ErlangExtractor};
pub use fortran::{extract as extract_fortran, FortranExtractor};
pub use go::{extract as extract_go, GoExtractor};
pub use haskell::{extract as extract_haskell, HaskellExtractor};
pub use hcl::{extract as extract_hcl, HclExtractor};
pub use html::{extract as extract_html, HtmlExtractor};
pub use java::{extract as extract_java, JavaExtractor};
pub use json::{extract as extract_json, JsonExtractor};
pub use julia::{extract as extract_julia, JuliaExtractor};
pub use lua::{extract as extract_lua, LuaExtractor};
pub use markdown::{extract as extract_markdown, MarkdownExtractor};
pub use objc::{extract as extract_objc, ObjCExtractor};
pub use ocaml::{extract as extract_ocaml, OcamlExtractor};
pub use php::{extract as extract_php, PhpExtractor};
pub use python::{extract as extract_python, PythonExtractor};
pub use r::{extract as extract_r, RExtractor};
pub use ruby::{extract as extract_ruby, RubyExtractor};
pub use rust::{extract as extract_rust, RustExtractor};
pub use scala::{extract as extract_scala, ScalaExtractor};
pub use solidity::{extract as extract_solidity, SolidityExtractor};
pub use sql::{extract as extract_sql, SqlExtractor};
pub use structural::{
    ApexExtractor, CobolExtractor, CommonLispExtractor, DartExtractor, DmExtractor,
    KotlinExtractor, PascalExtractor, PowerShellExtractor, RobotExtractor, SlnExtractor,
    TemplatesExtractor, VbNetExtractor,
};
pub use swift::{extract as extract_swift, SwiftExtractor};
pub use ts_js::{extract as extract_ts_js, TsJsExtractor};
pub use verilog::{extract as extract_verilog, VerilogExtractor};
pub use yaml::{extract as extract_yaml, YamlExtractor};
pub use zig::{extract as extract_zig, ZigExtractor};

/// A source-language extractor turning one file into an [`ExtractionBatch`].
pub trait Extractor: Send + Sync {
    /// Stable language identifier (for diagnostics and dispatch).
    fn name(&self) -> &'static str;

    /// Lowercase file extensions handled by this extractor, without a dot.
    fn extensions(&self) -> &'static [&'static str];

    /// Extract a single source file.
    ///
    /// `source_file` is the repo-relative POSIX path and `source` is its UTF-8
    /// text. Extractors are pure functions of these two inputs.
    fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch;
}

/// Normalize an arbitrary identifier/path fragment into a canonical node ID.
///
/// Matches the oracle ID convention: lowercase alphanumerics separated by
/// single underscores, with leading/trailing underscores removed.
pub fn normalize_id(value: &str) -> String {
    normalize_key(value)
}

/// Join one or more parts into a canonical node ID.
pub(crate) fn make_id(parts: &[&str]) -> String {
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
    normalize_id(&joined)
}

/// Repo-relative path with the final extension removed.
pub(crate) fn strip_extension(path: &str) -> String {
    let last_segment = path.rsplit('/').next().unwrap_or(path);
    if let Some(dot) = last_segment.rfind('.') {
        // Keep dotfiles such as `.gitignore` intact.
        if dot > 0 {
            let cut = path.len() - (last_segment.len() - dot);
            return path[..cut].to_string();
        }
    }
    path.to_string()
}

/// Canonical file-node ID for a source path (path without extension).
pub(crate) fn file_stem_id(path: &str) -> String {
    make_id(&[&strip_extension(path)])
}

/// Basename of a POSIX path.
pub(crate) fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Directory portion of a POSIX path (`""` for top-level files).
pub(crate) fn dirname(path: &str) -> &str {
    match path.rfind('/') {
        Some(idx) => &path[..idx],
        None => "",
    }
}

/// Lexically normalize `.` and `..` components in a POSIX path.
pub(crate) fn normalize_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let normalized = path.replace('\\', "/");
    for component in normalized.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                if !parts.is_empty() {
                    parts.pop();
                }
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

/// Resolve `relative` against the directory containing `source_file`.
pub(crate) fn resolve_relative(source_file: &str, relative: &str) -> String {
    if let Some(stripped) = relative.strip_prefix('/') {
        return normalize_path(stripped);
    }
    let base = dirname(source_file);
    if base.is_empty() {
        normalize_path(relative)
    } else {
        normalize_path(&format!("{base}/{relative}"))
    }
}

/// Format a tree-sitter source range as an `L<start>` / `L<start>-L<end>`
/// location string (1-based, inclusive-looking start/end lines).
pub(crate) fn node_location(node: tree_sitter::Node<'_>) -> String {
    let start = node.start_position().row + 1;
    let end = node.end_position().row + 1;
    line_span(start, end)
}

/// Format a 1-based line span.
pub(crate) fn line_span(start: usize, end: usize) -> String {
    if end > start {
        format!("L{start}-L{end}")
    } else {
        format!("L{start}")
    }
}

/// Construct a code node tagged with AST provenance.
pub(crate) fn code_node(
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

/// Construct an extracted code edge.
pub(crate) fn code_edge(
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

/// Construct an extracted call edge.
pub(crate) fn call_edge(
    source: impl Into<String>,
    target: impl Into<String>,
    source_file: &str,
    line: usize,
) -> RawEdge {
    code_edge(source, target, "calls", source_file, format!("L{line}")).with_context("call")
}

/// Construct an extracted import edge.
pub(crate) fn import_edge(
    source: impl Into<String>,
    target: impl Into<String>,
    relation: &str,
    source_file: &str,
    line: usize,
) -> RawEdge {
    code_edge(source, target, relation, source_file, format!("L{line}")).with_context("import")
}

/// Shared source text helper for a tree-sitter node.
pub(crate) fn node_text<'a>(node: tree_sitter::Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or("")
}

/// Push a node and its containment edge in one step.
pub(crate) fn add_contained_node(
    batch: &mut ExtractionBatch,
    node: RawNode,
    parent_id: &str,
    relation: &str,
    source_file: &str,
    location: &str,
) {
    let id = node.id.clone();
    batch.push_node(node);
    batch.push_edge(code_edge(parent_id, id, relation, source_file, location));
}

/// A deferred call edge target to resolve after all symbols are collected.
#[derive(Debug, Clone)]
pub(crate) struct PendingCall {
    pub caller: String,
    pub callee: String,
    pub last_segment: String,
    pub line: usize,
}

/// A deferred structural edge (inheritance/implements/references) whose target
/// may be a symbol declared later in the file.
#[derive(Debug, Clone)]
pub(crate) struct PendingEdge {
    pub source: String,
    pub target_name: String,
    pub relation: &'static str,
    pub line: usize,
}

/// Resolve a call target against the completed per-file symbol table.
pub(crate) fn resolve_call_target(
    pending: &PendingCall,
    symbols: &std::collections::BTreeMap<String, Vec<String>>,
) -> String {
    let callee = pending.callee.trim();
    if let Some(ids) = symbols.get(callee) {
        if ids.len() == 1 {
            return ids[0].clone();
        }
    }

    // For `self.method`, `this.method`, ``Type::assoc`` or `self.field`, only
    // fold to a local symbol when the receiver is a known local type or the
    // language's implicit self receiver. Otherwise keep the qualified spelling
    // for cross-file/label resolution during the graph build.
    let qualified = callee.rsplit_once("::").or_else(|| callee.rsplit_once('.'));
    if let Some((prefix, _)) = qualified {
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
    if pending.callee.is_empty() {
        pending.last_segment.clone()
    } else {
        pending.callee.clone()
    }
}

/// Resolve a structural target (base class, trait) against local symbols or
/// leave the written name for cross-file label resolution.
pub(crate) fn resolve_named_target(
    name: &str,
    symbols: &std::collections::BTreeMap<String, Vec<String>>,
) -> String {
    if let Some(ids) = symbols.get(name) {
        if ids.len() == 1 {
            return ids[0].clone();
        }
    }
    name.to_string()
}

/// Record a symbol name in the per-file symbol table.
pub(crate) fn register_symbol(
    symbols: &mut std::collections::BTreeMap<String, Vec<String>>,
    name: &str,
    id: &str,
) {
    if name.is_empty() {
        return;
    }
    let entry = symbols.entry(name.to_string()).or_default();
    if !entry.iter().any(|existing| existing == id) {
        entry.push(id.to_string());
    }
}

/// Last identifier segment of a dotted/qualified callee expression.
pub(crate) fn last_segment(callee: &str) -> String {
    let trimmed = callee.trim().trim_end_matches("()");
    let seg = trimmed
        .rsplit(|c: char| c == '.' || c == ':' || c == '\\' || c == '/' || c == '#')
        .next()
        .unwrap_or(trimmed);
    seg.trim().to_string()
}

/// Emit deferred calls and structural edges.
pub(crate) fn flush_pending(
    batch: &mut ExtractionBatch,
    source_file: &str,
    symbols: &std::collections::BTreeMap<String, Vec<String>>,
    calls: Vec<PendingCall>,
    edges: Vec<PendingEdge>,
) {
    let mut seen_calls = std::collections::BTreeSet::new();
    for pending in calls {
        let target = resolve_call_target(&pending, symbols);
        if target.is_empty() || target == pending.caller {
            // Self-recursion is still meaningful; keep it. Only empty targets
            // are dropped here. (The dedupe key below handles repeats.)
        }
        if pending.callee.is_empty() && pending.last_segment.is_empty() {
            continue;
        }
        let key = (pending.caller.clone(), target.clone(), pending.line);
        if !seen_calls.insert(key) {
            continue;
        }
        batch.push_edge(call_edge(pending.caller, target, source_file, pending.line));
    }
    for pending in edges {
        if pending.target_name.is_empty() || pending.source == pending.target_name {
            continue;
        }
        let target = resolve_named_target(&pending.target_name, symbols);
        batch.push_edge(code_edge(
            pending.source,
            target,
            pending.relation,
            source_file,
            format!("L{}", pending.line),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use graphify_core::resolve::parse_source_location;

    #[test]
    fn id_and_path_helpers_match_contract() {
        assert_eq!(make_id(&["graphify/__init__.py"]), "graphify_init_py");
        assert_eq!(file_stem_id("graphify/__init__.py"), "graphify_init");
        assert_eq!(file_stem_id("src/auth.rs"), "src_auth");
        assert_eq!(strip_extension("foo/bar.d.ts"), "foo/bar.d");
        assert_eq!(strip_extension(".gitignore"), ".gitignore");
        assert_eq!(basename("pkg/mod.rs"), "mod.rs");
        assert_eq!(dirname("pkg/mod.rs"), "pkg");
        assert_eq!(normalize_path("a/./b/../c"), "a/c");
        assert_eq!(
            resolve_relative("docs/guide.md", "./other.md"),
            "docs/other.md"
        );
        assert_eq!(
            resolve_relative("docs/guide.md", "../README.md"),
            "README.md"
        );
        assert_eq!(line_span(4, 4), "L4");
        assert_eq!(line_span(4, 9), "L4-L9");
        assert_eq!(parse_source_location(Some("L4-L9")), (4, 9));
    }

    #[test]
    fn pending_calls_resolve_local_symbols_before_raw_names() {
        let mut symbols = std::collections::BTreeMap::new();
        register_symbol(&mut symbols, "helper", "src_lib_helper");
        let pending = PendingCall {
            caller: "src_lib_main".to_string(),
            callee: "self.helper".to_string(),
            last_segment: "helper".to_string(),
            line: 3,
        };
        assert_eq!(resolve_call_target(&pending, &symbols), "src_lib_helper");
        let external = PendingCall {
            caller: "src_lib_main".to_string(),
            callee: "remote.call".to_string(),
            last_segment: "call".to_string(),
            line: 4,
        };
        assert_eq!(resolve_call_target(&external, &symbols), "remote.call");
    }
}
