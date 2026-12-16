//! Language-specific extraction tables and shared AST helpers.
//!
//! Each language module exposes an [`Extractor`] implementation plus a
//! convenience `extract(source_file, source)` function. All extractors emit
//! [`ExtractionBatch`] records using the same node-ID and line-span
//! conventions so downstream resolution is language agnostic.

use gfy_core::ir::{ExtractionBatch, RawEdge, RawNode};
use gfy_core::resolve::normalize_key;

#[cfg(feature = "tree-sitter-grammars")]
pub mod bash;
#[cfg(feature = "tree-sitter-grammars")]
pub mod c_cpp;
#[cfg(feature = "tree-sitter-grammars")]
pub mod csharp;
#[cfg(feature = "tree-sitter-grammars")]
pub mod css;
#[cfg(feature = "tree-sitter-grammars")]
pub mod elixir;
#[cfg(feature = "tree-sitter-grammars")]
pub mod erlang;
#[cfg(feature = "tree-sitter-grammars")]
pub mod fortran;
#[cfg(feature = "tree-sitter-grammars")]
pub mod go;
#[cfg(feature = "tree-sitter-grammars")]
pub mod haskell;
#[cfg(feature = "tree-sitter-grammars")]
pub mod hcl;
#[cfg(feature = "tree-sitter-grammars")]
pub mod html;
#[cfg(feature = "tree-sitter-grammars")]
pub mod java;
#[cfg(feature = "tree-sitter-grammars")]
pub mod json;
#[cfg(feature = "tree-sitter-grammars")]
pub mod julia;
#[cfg(feature = "tree-sitter-grammars")]
pub mod lua;
pub mod markdown;
#[cfg(feature = "tree-sitter-grammars")]
pub mod objc;
#[cfg(feature = "tree-sitter-grammars")]
pub mod ocaml;
#[cfg(feature = "tree-sitter-grammars")]
pub mod php;
#[cfg(feature = "tree-sitter-grammars")]
pub mod python;
#[cfg(feature = "tree-sitter-grammars")]
pub mod r;
#[cfg(feature = "tree-sitter-grammars")]
pub mod ruby;
#[cfg(feature = "tree-sitter-grammars")]
pub mod rust;
#[cfg(feature = "tree-sitter-grammars")]
pub mod scala;
#[cfg(feature = "tree-sitter-grammars")]
pub mod solidity;
#[cfg(feature = "tree-sitter-grammars")]
pub mod sql;
pub mod structural;
#[cfg(feature = "tree-sitter-grammars")]
pub mod swift;
#[cfg(feature = "tree-sitter-grammars")]
pub mod ts_js;
#[cfg(feature = "tree-sitter-grammars")]
pub mod verilog;
#[cfg(feature = "tree-sitter-grammars")]
pub mod yaml;
#[cfg(feature = "tree-sitter-grammars")]
pub mod zig;

#[cfg(feature = "tree-sitter-grammars")]
pub use bash::{extract as extract_bash, BashExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use c_cpp::{extract as extract_c_cpp, CCppExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use csharp::{extract as extract_csharp, CSharpExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use css::{extract as extract_css, CssExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use elixir::{extract as extract_elixir, ElixirExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use erlang::{extract as extract_erlang, ErlangExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use fortran::{extract as extract_fortran, FortranExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use go::{extract as extract_go, GoExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use haskell::{extract as extract_haskell, HaskellExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use hcl::{extract as extract_hcl, HclExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use html::{extract as extract_html, HtmlExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use java::{extract as extract_java, JavaExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use json::{extract as extract_json, JsonExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use julia::{extract as extract_julia, JuliaExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use lua::{extract as extract_lua, LuaExtractor};
pub use markdown::{extract as extract_markdown, MarkdownExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use objc::{extract as extract_objc, ObjCExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use ocaml::{extract as extract_ocaml, OcamlExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use php::{extract as extract_php, PhpExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use python::{extract as extract_python, PythonExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use r::{extract as extract_r, RExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use ruby::{extract as extract_ruby, RubyExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use rust::{extract as extract_rust, RustExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use scala::{extract as extract_scala, ScalaExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use solidity::{extract as extract_solidity, SolidityExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use sql::{extract as extract_sql, SqlExtractor};
pub use structural::{
    ApexExtractor, CobolExtractor, CommonLispExtractor, DartExtractor, DmExtractor,
    KotlinExtractor, PascalExtractor, PowerShellExtractor, RobotExtractor, SlnExtractor,
    TemplatesExtractor, VbNetExtractor,
};
#[cfg(feature = "tree-sitter-grammars")]
pub use swift::{extract as extract_swift, SwiftExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use ts_js::{extract as extract_ts_js, TsJsExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use verilog::{extract as extract_verilog, VerilogExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use yaml::{extract as extract_yaml, YamlExtractor};
#[cfg(feature = "tree-sitter-grammars")]
pub use zig::{extract as extract_zig, ZigExtractor};

#[cfg(not(feature = "tree-sitter-grammars"))]
pub use fallback::{
    BashExtractor, CCppExtractor, CSharpExtractor, CssExtractor, GoExtractor, HtmlExtractor,
    JavaExtractor, JsonExtractor, PhpExtractor, PythonExtractor, RubyExtractor, RustExtractor,
    TsJsExtractor, YamlExtractor,
};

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
#[cfg(feature = "tree-sitter-grammars")]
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
#[cfg(feature = "tree-sitter-grammars")]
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

#[cfg(not(feature = "tree-sitter-grammars"))]
pub mod fallback {
    //! Lightweight pure-Rust fallback extractors for WASM and
    //! `--no-default-features` builds without C tree-sitter grammars.

    use std::collections::{BTreeMap, BTreeSet};

    use gfy_core::ir::ExtractionBatch;

    use super::{
        add_contained_node, basename, code_node, file_stem_id, flush_pending, import_edge,
        last_segment, line_span, make_id, register_symbol, resolve_relative, Extractor,
        PendingCall, PendingEdge,
    };

    macro_rules! fallback_extractor {
        ($struct_name:ident, $lang_name:literal, $exts:expr, $kind:expr, $doc:literal) => {
            #[doc = $doc]
            pub struct $struct_name;

            impl Extractor for $struct_name {
                fn name(&self) -> &'static str {
                    $lang_name
                }

                fn extensions(&self) -> &'static [&'static str] {
                    $exts
                }

                fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
                    extract_fallback($kind, source_file, source)
                }
            }
        };
    }

    fallback_extractor!(
        PythonExtractor,
        "python",
        &["py", "pyi"],
        FallbackKind::Python,
        "Pure-Rust fallback extractor for Python source files."
    );
    fallback_extractor!(
        TsJsExtractor,
        "ts_js",
        &["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"],
        FallbackKind::TsJs,
        "Pure-Rust fallback extractor for TypeScript and JavaScript source files."
    );
    fallback_extractor!(
        RustExtractor,
        "rust",
        &["rs"],
        FallbackKind::Rust,
        "Pure-Rust fallback extractor for Rust source files."
    );
    fallback_extractor!(
        GoExtractor,
        "go",
        &["go"],
        FallbackKind::Go,
        "Pure-Rust fallback extractor for Go source files."
    );
    fallback_extractor!(
        CCppExtractor,
        "c_cpp",
        &["c", "h", "cc", "cpp", "cxx", "hh", "hpp", "hxx"],
        FallbackKind::CCpp,
        "Pure-Rust fallback extractor for C and C++ source files."
    );
    fallback_extractor!(
        JavaExtractor,
        "java",
        &["java"],
        FallbackKind::Java,
        "Pure-Rust fallback extractor for Java source files."
    );
    fallback_extractor!(
        CSharpExtractor,
        "csharp",
        &["cs"],
        FallbackKind::CSharp,
        "Pure-Rust fallback extractor for C# source files."
    );
    fallback_extractor!(
        RubyExtractor,
        "ruby",
        &["rb"],
        FallbackKind::Ruby,
        "Pure-Rust fallback extractor for Ruby source files."
    );
    fallback_extractor!(
        PhpExtractor,
        "php",
        &["php"],
        FallbackKind::Php,
        "Pure-Rust fallback extractor for PHP source files."
    );
    fallback_extractor!(
        BashExtractor,
        "bash",
        &["sh", "bash", "zsh"],
        FallbackKind::Bash,
        "Pure-Rust fallback extractor for Bash/shell scripts."
    );
    fallback_extractor!(
        JsonExtractor,
        "json",
        &["json", "jsonc"],
        FallbackKind::Json,
        "Pure-Rust fallback extractor for JSON files."
    );
    fallback_extractor!(
        YamlExtractor,
        "yaml",
        &["yml", "yaml"],
        FallbackKind::Yaml,
        "Pure-Rust fallback extractor for YAML files."
    );
    fallback_extractor!(
        HtmlExtractor,
        "html",
        &["html", "htm"],
        FallbackKind::Html,
        "Pure-Rust fallback extractor for HTML files."
    );
    fallback_extractor!(
        CssExtractor,
        "css",
        &["css", "scss", "less"],
        FallbackKind::Css,
        "Pure-Rust fallback extractor for CSS/SCSS/LESS stylesheets."
    );

    #[derive(Clone, Copy)]
    enum FallbackKind {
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
        Json,
        Yaml,
        Html,
        Css,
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
        let start_idx = bytes.iter().position(|&b| b == b'"' || b == b'\'')?;
        let quote = bytes[start_idx];
        let rest = &s[start_idx + 1..];
        let end_idx = rest.as_bytes().iter().position(|&b| b == quote)?;
        Some(&rest[..end_idx])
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
                    if prev.is_ascii_alphanumeric() || prev == b'_' || prev == b'.' || prev == b':'
                    {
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

    fn strip_line_comment<'a>(line: &'a str, hash_comment: bool) -> &'a str {
        let trimmed = line.trim();
        if trimmed.starts_with("//") || (hash_comment && trimmed.starts_with('#')) {
            return "";
        }
        line
    }

    fn fresh_id(used: &mut BTreeSet<String>, base: String, line_no: usize) -> String {
        if used.insert(base.clone()) {
            return base;
        }
        let numbered = make_id(&[&base, &line_no.to_string()]);
        used.insert(numbered.clone());
        numbered
    }

    fn extract_fallback(kind: FallbackKind, source_file: &str, source: &str) -> ExtractionBatch {
        let mut batch = ExtractionBatch::new();
        let file_id = file_stem_id(source_file);
        let total_lines = source.lines().count().max(1);
        batch.push_node(code_node(
            file_id.clone(),
            basename(source_file),
            source_file,
            line_span(1, total_lines),
            "file",
        ));

        let mut used_ids = BTreeSet::new();
        used_ids.insert(file_id.clone());
        let mut symbols: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut calls: Vec<PendingCall> = Vec::new();
        let mut edges: Vec<PendingEdge> = Vec::new();

        match kind {
            FallbackKind::Json => {
                extract_json_keys(source_file, source, &file_id, &mut used_ids, &mut batch);
                return batch;
            }
            FallbackKind::Yaml => {
                extract_yaml_keys(source_file, source, &file_id, &mut used_ids, &mut batch);
                return batch;
            }
            FallbackKind::Html => {
                extract_html_items(source_file, source, &file_id, &mut used_ids, &mut batch);
                return batch;
            }
            FallbackKind::Css => {
                extract_css_items(source_file, source, &file_id, &mut used_ids, &mut batch);
                return batch;
            }
            _ => {}
        }

        let hash_comment = matches!(
            kind,
            FallbackKind::Python | FallbackKind::Ruby | FallbackKind::Bash
        );
        let mut current_owner = file_id.clone();

        for (idx, raw_line) in source.lines().enumerate() {
            let line_no = idx + 1;
            let line = strip_line_comment(raw_line, hash_comment);
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let loc = format!("L{line_no}");

            let mut declared = false;
            match kind {
                FallbackKind::Python => {
                    if let Some(rest) = trimmed.strip_prefix("from ") {
                        if let Some((module, _)) = rest.split_once(" import ") {
                            let target = module.trim().trim_start_matches('.');
                            if !target.is_empty() {
                                batch.push_edge(import_edge(
                                    file_id.clone(),
                                    target,
                                    "imports",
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
                                    "imports",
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
                                "contains",
                                source_file,
                                &loc,
                            );
                            register_symbol(&mut symbols, name, &id);
                            if let Some(base_start) = rest.find('(') {
                                if let Some(base_end) = rest[base_start + 1..].find(')') {
                                    for base in
                                        rest[base_start + 1..base_start + 1 + base_end].split(',')
                                    {
                                        let base = base.trim();
                                        if let Some(bname) = take_ident(base) {
                                            edges.push(PendingEdge {
                                                source: id.clone(),
                                                target_name: bname.to_string(),
                                                relation: "inherits",
                                                line: line_no,
                                            });
                                        }
                                    }
                                }
                            }
                            current_owner = id;
                            declared = true;
                        }
                    } else if let Some(rest) = trimmed
                        .strip_prefix("async def ")
                        .or_else(|| trimmed.strip_prefix("def "))
                    {
                        if let Some(name) = take_ident(rest) {
                            let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                            let label = format!("{name}()");
                            add_contained_node(
                                &mut batch,
                                code_node(id.clone(), label, source_file, &loc, "function"),
                                &file_id,
                                "contains",
                                source_file,
                                &loc,
                            );
                            register_symbol(&mut symbols, name, &id);
                            current_owner = id;
                            declared = true;
                        }
                    }
                }
                FallbackKind::TsJs => {
                    if trimmed.starts_with("import ")
                        || trimmed.starts_with("export ") && trimmed.contains(" from ")
                    {
                        if let Some(spec) = extract_quoted(trimmed) {
                            let target = if spec.starts_with('.') {
                                resolve_relative(source_file, spec)
                            } else {
                                spec.to_string()
                            };
                            batch.push_edge(import_edge(
                                file_id.clone(),
                                target,
                                "imports",
                                source_file,
                                line_no,
                            ));
                        }
                        continue;
                    }
                    if let Some(req_pos) = trimmed.find("require(") {
                        if let Some(spec) = extract_quoted(&trimmed[req_pos..]) {
                            let target = if spec.starts_with('.') {
                                resolve_relative(source_file, spec)
                            } else {
                                spec.to_string()
                            };
                            batch.push_edge(import_edge(
                                file_id.clone(),
                                target,
                                "imports",
                                source_file,
                                line_no,
                            ));
                        }
                    }
                    let stripped = trimmed
                        .strip_prefix("export default ")
                        .or_else(|| trimmed.strip_prefix("export "))
                        .unwrap_or(trimmed);
                    let stripped = stripped.strip_prefix("async ").unwrap_or(stripped);
                    if let Some(rest) = stripped
                        .strip_prefix("class ")
                        .or_else(|| stripped.strip_prefix("interface "))
                        .or_else(|| stripped.strip_prefix("type "))
                        .or_else(|| stripped.strip_prefix("enum "))
                    {
                        if let Some(name) = take_ident(rest) {
                            let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                            add_contained_node(
                                &mut batch,
                                code_node(id.clone(), name, source_file, &loc, "class"),
                                &file_id,
                                "contains",
                                source_file,
                                &loc,
                            );
                            register_symbol(&mut symbols, name, &id);
                            current_owner = id;
                            declared = true;
                        }
                    } else if let Some(rest) = stripped.strip_prefix("function ") {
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
                                "contains",
                                source_file,
                                &loc,
                            );
                            register_symbol(&mut symbols, name, &id);
                            current_owner = id;
                            declared = true;
                        }
                    } else if let Some(rest) = stripped
                        .strip_prefix("const ")
                        .or_else(|| stripped.strip_prefix("let "))
                        .or_else(|| stripped.strip_prefix("var "))
                    {
                        if trimmed.contains("=>")
                            || trimmed.contains("function(")
                            || trimmed.contains("function (")
                        {
                            if let Some(name) = take_ident(rest) {
                                let id =
                                    fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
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
                                    "contains",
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
                FallbackKind::Rust => {
                    if let Some(rest) = trimmed
                        .strip_prefix("use ")
                        .or_else(|| trimmed.strip_prefix("pub use "))
                    {
                        let target = rest.trim_end_matches(';').trim();
                        if !target.is_empty() {
                            batch.push_edge(import_edge(
                                file_id.clone(),
                                target,
                                "imports",
                                source_file,
                                line_no,
                            ));
                        }
                        continue;
                    }
                    let stripped = strip_rust_visibility(trimmed);
                    if let Some(rest) = stripped
                        .strip_prefix("struct ")
                        .or_else(|| stripped.strip_prefix("enum "))
                        .or_else(|| stripped.strip_prefix("trait "))
                        .or_else(|| stripped.strip_prefix("type "))
                    {
                        if let Some(name) = take_ident(rest) {
                            let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                            add_contained_node(
                                &mut batch,
                                code_node(id.clone(), name, source_file, &loc, "class"),
                                &file_id,
                                "contains",
                                source_file,
                                &loc,
                            );
                            register_symbol(&mut symbols, name, &id);
                            current_owner = id;
                            declared = true;
                        }
                    } else if let Some(rest) = stripped.strip_prefix("fn ") {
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
                                "contains",
                                source_file,
                                &loc,
                            );
                            register_symbol(&mut symbols, name, &id);
                            current_owner = id;
                            declared = true;
                        }
                    }
                }
                FallbackKind::Go => {
                    if trimmed.starts_with("import ")
                        || (trimmed.starts_with('"') && trimmed.ends_with('"'))
                    {
                        if let Some(spec) = extract_quoted(trimmed) {
                            batch.push_edge(import_edge(
                                file_id.clone(),
                                spec,
                                "imports",
                                source_file,
                                line_no,
                            ));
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
                                "contains",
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
                                "contains",
                                source_file,
                                &loc,
                            );
                            register_symbol(&mut symbols, name, &id);
                            current_owner = id;
                            declared = true;
                        }
                    }
                }
                FallbackKind::CCpp => {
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
                            batch.push_edge(import_edge(
                                file_id.clone(),
                                target,
                                "imports",
                                source_file,
                                line_no,
                            ));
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
                                "contains",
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
                            "contains",
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                }
                FallbackKind::Java | FallbackKind::CSharp => {
                    if let Some(rest) = trimmed
                        .strip_prefix("import ")
                        .or_else(|| trimmed.strip_prefix("using "))
                    {
                        let target = rest.trim_end_matches(';').trim();
                        if !target.is_empty() && !target.starts_with('(') {
                            batch.push_edge(import_edge(
                                file_id.clone(),
                                target,
                                "imports",
                                source_file,
                                line_no,
                            ));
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
                            "contains",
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
                            "contains",
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                }
                FallbackKind::Ruby => {
                    if trimmed.starts_with("require ") || trimmed.starts_with("require_relative ") {
                        if let Some(spec) = extract_quoted(trimmed) {
                            let target = if trimmed.starts_with("require_relative ") {
                                resolve_relative(source_file, spec)
                            } else {
                                spec.to_string()
                            };
                            batch.push_edge(import_edge(
                                file_id.clone(),
                                target,
                                "imports",
                                source_file,
                                line_no,
                            ));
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
                                "contains",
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
                                "contains",
                                source_file,
                                &loc,
                            );
                            register_symbol(&mut symbols, name, &id);
                            current_owner = id;
                            declared = true;
                        }
                    }
                }
                FallbackKind::Php => {
                    if let Some(rest) = trimmed.strip_prefix("use ") {
                        let target = rest.trim_end_matches(';').trim();
                        if !target.is_empty() {
                            batch.push_edge(import_edge(
                                file_id.clone(),
                                target,
                                "imports",
                                source_file,
                                line_no,
                            ));
                        }
                        continue;
                    }
                    if let Some(name) =
                        detect_type_decl(trimmed, &["class ", "interface ", "trait "])
                    {
                        let id = fresh_id(&mut used_ids, make_id(&[&file_id, name]), line_no);
                        add_contained_node(
                            &mut batch,
                            code_node(id.clone(), name, source_file, &loc, "class"),
                            &file_id,
                            "contains",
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
                                "contains",
                                source_file,
                                &loc,
                            );
                            register_symbol(&mut symbols, name, &id);
                            current_owner = id;
                            declared = true;
                        }
                    }
                }
                FallbackKind::Bash => {
                    if let Some(rest) = trimmed
                        .strip_prefix("source ")
                        .or_else(|| trimmed.strip_prefix(". "))
                    {
                        let target = rest.trim().trim_matches(|c| c == '"' || c == '\'');
                        if !target.is_empty() {
                            batch.push_edge(import_edge(
                                file_id.clone(),
                                resolve_relative(source_file, target),
                                "imports",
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
                        if take_ident(candidate) == Some(candidate) {
                            Some(candidate)
                        } else {
                            None
                        }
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
                            "contains",
                            source_file,
                            &loc,
                        );
                        register_symbol(&mut symbols, name, &id);
                        current_owner = id;
                        declared = true;
                    }
                }
                FallbackKind::Json
                | FallbackKind::Yaml
                | FallbackKind::Html
                | FallbackKind::Css => {}
            }

            if !declared {
                scan_calls(trimmed, &current_owner, line_no, &mut calls);
            }
        }

        flush_pending(&mut batch, source_file, &symbols, calls, edges);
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

    fn extract_json_keys(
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
                            "contains",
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

    fn extract_yaml_keys(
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
                        "contains",
                        source_file,
                        &loc,
                    );
                }
            }
        }
    }

    fn extract_html_items(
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
                                "imports",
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
                            "contains",
                            source_file,
                            &loc,
                        );
                    }
                }
            }
        }
    }

    fn extract_css_items(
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
                        "imports",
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
    use gfy_core::resolve::parse_source_location;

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
