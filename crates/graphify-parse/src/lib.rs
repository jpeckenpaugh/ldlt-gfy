//! Tree-sitter grammar bindings and table-driven AST extractors.
//!
//! The public entry point is [`extract_file`], which dispatches by file
//! extension to a language [`Extractor`]. Individual extractors live in
//! [`languages`] and all produce a `graphify_core::ir::ExtractionBatch`.

pub mod languages;

use graphify_core::ir::ExtractionBatch;
use languages::{
    BashExtractor, CCppExtractor, CSharpExtractor, ElixirExtractor, GoExtractor, HaskellExtractor,
    HtmlExtractor, JavaExtractor, JsonExtractor, LuaExtractor, MarkdownExtractor, OcamlExtractor,
    PhpExtractor, PythonExtractor, RubyExtractor, RustExtractor, ScalaExtractor, SqlExtractor,
    SwiftExtractor, TsJsExtractor, ZigExtractor,
};

pub use languages::Extractor;

static PYTHON_EXTRACTOR: PythonExtractor = PythonExtractor;
static TS_JS_EXTRACTOR: TsJsExtractor = TsJsExtractor;
static RUST_EXTRACTOR: RustExtractor = RustExtractor;
static GO_EXTRACTOR: GoExtractor = GoExtractor;
static C_CPP_EXTRACTOR: CCppExtractor = CCppExtractor;
static JAVA_EXTRACTOR: JavaExtractor = JavaExtractor;
static CSHARP_EXTRACTOR: CSharpExtractor = CSharpExtractor;
static RUBY_EXTRACTOR: RubyExtractor = RubyExtractor;
static PHP_EXTRACTOR: PhpExtractor = PhpExtractor;
static BASH_EXTRACTOR: BashExtractor = BashExtractor;
static MARKDOWN_EXTRACTOR: MarkdownExtractor = MarkdownExtractor;
static SWIFT_EXTRACTOR: SwiftExtractor = SwiftExtractor;
static SCALA_EXTRACTOR: ScalaExtractor = ScalaExtractor;
static LUA_EXTRACTOR: LuaExtractor = LuaExtractor;
static ELIXIR_EXTRACTOR: ElixirExtractor = ElixirExtractor;
static HASKELL_EXTRACTOR: HaskellExtractor = HaskellExtractor;
static OCAML_EXTRACTOR: OcamlExtractor = OcamlExtractor;
static ZIG_EXTRACTOR: ZigExtractor = ZigExtractor;
static SQL_EXTRACTOR: SqlExtractor = SqlExtractor;
static JSON_EXTRACTOR: JsonExtractor = JsonExtractor;
static HTML_EXTRACTOR: HtmlExtractor = HtmlExtractor;

/// Registered extractors in deterministic dispatch order.
pub static EXTRACTORS: &[&dyn Extractor] = &[
    &PYTHON_EXTRACTOR,
    &TS_JS_EXTRACTOR,
    &RUST_EXTRACTOR,
    &GO_EXTRACTOR,
    &C_CPP_EXTRACTOR,
    &JAVA_EXTRACTOR,
    &CSHARP_EXTRACTOR,
    &RUBY_EXTRACTOR,
    &PHP_EXTRACTOR,
    &BASH_EXTRACTOR,
    &MARKDOWN_EXTRACTOR,
    &SWIFT_EXTRACTOR,
    &SCALA_EXTRACTOR,
    &LUA_EXTRACTOR,
    &ELIXIR_EXTRACTOR,
    &HASKELL_EXTRACTOR,
    &OCAML_EXTRACTOR,
    &ZIG_EXTRACTOR,
    &SQL_EXTRACTOR,
    &JSON_EXTRACTOR,
    &HTML_EXTRACTOR,
];

/// Return the lowercase extension (without dot) of a POSIX path, if any.
fn extension_of(path: &str) -> Option<String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let (stem, ext) = name.rsplit_once('.')?;
    if stem.is_empty() || ext.is_empty() {
        return None;
    }
    Some(ext.to_ascii_lowercase())
}

/// Select the extractor for a source path based on its extension.
pub fn extractor_for_path(path: &str) -> Option<&'static dyn Extractor> {
    let ext = extension_of(path)?;
    EXTRACTORS
        .iter()
        .copied()
        .find(|extractor| extractor.extensions().contains(&ext.as_str()))
}

/// Return the language name that will handle `path`, if supported.
pub fn language_for_path(path: &str) -> Option<&'static str> {
    extractor_for_path(path).map(|extractor| extractor.name())
}

/// Whether `path` has a registered extractor.
pub fn supports_path(path: &str) -> bool {
    extractor_for_path(path).is_some()
}

/// Extract a single file using the extractor registered for its extension.
///
/// Unknown extensions return an empty [`ExtractionBatch`].
pub fn extract_file(path: &str, source: &str) -> ExtractionBatch {
    match extractor_for_path(path) {
        Some(extractor) => extractor.extract(path, source),
        None => ExtractionBatch::new(),
    }
}

/// Alias for [`extract_file`].
pub fn extract(path: &str, source: &str) -> ExtractionBatch {
    extract_file(path, source)
}

/// Alias for [`extract_file`].
pub fn extract_source(path: &str, source: &str) -> ExtractionBatch {
    extract_file(path, source)
}

/// Extract and report `None` for unsupported extensions.
pub fn try_extract_file(path: &str, source: &str) -> Option<ExtractionBatch> {
    extractor_for_path(path).map(|extractor| extractor.extract(path, source))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatches_by_extension() {
        assert_eq!(language_for_path("src/main.py"), Some("python"));
        assert_eq!(language_for_path("web/app.tsx"), Some("ts_js"));
        assert_eq!(language_for_path("web/app.jsx"), Some("ts_js"));
        assert_eq!(language_for_path("web/app.js"), Some("ts_js"));
        assert_eq!(language_for_path("web/app.ts"), Some("ts_js"));
        assert_eq!(language_for_path("crates/lib.rs"), Some("rust"));
        assert_eq!(language_for_path("cmd/main.go"), Some("go"));
        assert_eq!(language_for_path("src/main.c"), Some("c_cpp"));
        assert_eq!(language_for_path("src/main.cpp"), Some("c_cpp"));
        assert_eq!(language_for_path("src/App.java"), Some("java"));
        assert_eq!(language_for_path("docs/README.md"), Some("markdown"));
        assert_eq!(language_for_path("Sources/App.swift"), Some("swift"));
        assert_eq!(language_for_path("src/Main.scala"), Some("scala"));
        assert_eq!(language_for_path("scripts/app.lua"), Some("lua"));
        assert_eq!(language_for_path("lib/app.ex"), Some("elixir"));
        assert_eq!(language_for_path("test/app_test.exs"), Some("elixir"));
        assert_eq!(language_for_path("src/Main.hs"), Some("haskell"));
        assert_eq!(language_for_path("lib/main.ml"), Some("ocaml"));
        assert_eq!(language_for_path("lib/main.mli"), Some("ocaml"));
        assert_eq!(language_for_path("src/main.zig"), Some("zig"));
        assert_eq!(language_for_path("db/schema.sql"), Some("sql"));
        assert_eq!(language_for_path("data.json"), Some("json"));
        assert_eq!(language_for_path("web/index.html"), Some("html"));
        assert_eq!(language_for_path("web/index.htm"), Some("html"));
        assert_eq!(language_for_path("README"), None);
        assert_eq!(language_for_path("data.unknown"), None);
        assert!(!supports_path("data.unknown"));
        assert!(try_extract_file("data.unknown", "{}").is_none());
    }

    #[test]
    fn extract_file_produces_batch_and_unknown_is_empty() {
        let batch = extract_file("pkg/sample.py", "def hi():\n    return 1\n");
        assert!(batch.nodes.iter().any(|n| n.label == "hi()"));
        assert!(batch.nodes.iter().any(|n| n.label == "sample.py"));
        assert!(extract_file("notes.txt", "hello").is_empty());
    }
}
