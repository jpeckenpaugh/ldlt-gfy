//! Tree-sitter grammar bindings and table-driven AST extractors.
//!
//! The public entry point is [`extract_file`], which dispatches by file
//! extension to a language [`Extractor`]. Individual extractors live in
//! [`languages`] and all produce a `graphify_core::ir::ExtractionBatch`.

pub mod languages;
pub mod wasm_alloc;

use graphify_core::ir::ExtractionBatch;
use languages::{
    ApexExtractor, BashExtractor, CCppExtractor, CSharpExtractor, CobolExtractor,
    CommonLispExtractor, CssExtractor, DartExtractor, DmExtractor, GoExtractor, HtmlExtractor,
    JavaExtractor, JsonExtractor, KotlinExtractor, MarkdownExtractor, PascalExtractor,
    PhpExtractor, PowerShellExtractor, PythonExtractor, RobotExtractor, RubyExtractor,
    RustExtractor, SlnExtractor, TemplatesExtractor, TsJsExtractor, VbNetExtractor, YamlExtractor,
};
#[cfg(feature = "tree-sitter-grammars")]
use languages::{
    ElixirExtractor, ErlangExtractor, FortranExtractor, HaskellExtractor, HclExtractor,
    JuliaExtractor, LuaExtractor, ObjCExtractor, OcamlExtractor, RExtractor, ScalaExtractor,
    SolidityExtractor, SqlExtractor, SwiftExtractor, VerilogExtractor, ZigExtractor,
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
#[cfg(feature = "tree-sitter-grammars")]
static SWIFT_EXTRACTOR: SwiftExtractor = SwiftExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static SCALA_EXTRACTOR: ScalaExtractor = ScalaExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static LUA_EXTRACTOR: LuaExtractor = LuaExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static ELIXIR_EXTRACTOR: ElixirExtractor = ElixirExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static HASKELL_EXTRACTOR: HaskellExtractor = HaskellExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static OCAML_EXTRACTOR: OcamlExtractor = OcamlExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static ZIG_EXTRACTOR: ZigExtractor = ZigExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static SQL_EXTRACTOR: SqlExtractor = SqlExtractor;
static JSON_EXTRACTOR: JsonExtractor = JsonExtractor;
static HTML_EXTRACTOR: HtmlExtractor = HtmlExtractor;
static CSS_EXTRACTOR: CssExtractor = CssExtractor;
static YAML_EXTRACTOR: YamlExtractor = YamlExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static HCL_EXTRACTOR: HclExtractor = HclExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static R_EXTRACTOR: RExtractor = RExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static JULIA_EXTRACTOR: JuliaExtractor = JuliaExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static ERLANG_EXTRACTOR: ErlangExtractor = ErlangExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static VERILOG_EXTRACTOR: VerilogExtractor = VerilogExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static SOLIDITY_EXTRACTOR: SolidityExtractor = SolidityExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static OBJC_EXTRACTOR: ObjCExtractor = ObjCExtractor;
#[cfg(feature = "tree-sitter-grammars")]
static FORTRAN_EXTRACTOR: FortranExtractor = FortranExtractor;
static KOTLIN_EXTRACTOR: KotlinExtractor = KotlinExtractor;
static DART_EXTRACTOR: DartExtractor = DartExtractor;
static POWERSHELL_EXTRACTOR: PowerShellExtractor = PowerShellExtractor;
static PASCAL_EXTRACTOR: PascalExtractor = PascalExtractor;
static COBOL_EXTRACTOR: CobolExtractor = CobolExtractor;
static VBNET_EXTRACTOR: VbNetExtractor = VbNetExtractor;
static COMMONLISP_EXTRACTOR: CommonLispExtractor = CommonLispExtractor;
static APEX_EXTRACTOR: ApexExtractor = ApexExtractor;
static ROBOT_EXTRACTOR: RobotExtractor = RobotExtractor;
static DM_EXTRACTOR: DmExtractor = DmExtractor;
static TEMPLATES_EXTRACTOR: TemplatesExtractor = TemplatesExtractor;
static SLN_EXTRACTOR: SlnExtractor = SlnExtractor;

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
    #[cfg(feature = "tree-sitter-grammars")]
    &SWIFT_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &SCALA_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &LUA_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &ELIXIR_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &HASKELL_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &OCAML_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &ZIG_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &SQL_EXTRACTOR,
    &JSON_EXTRACTOR,
    &HTML_EXTRACTOR,
    &CSS_EXTRACTOR,
    &YAML_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &HCL_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &R_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &JULIA_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &ERLANG_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &VERILOG_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &SOLIDITY_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &OBJC_EXTRACTOR,
    #[cfg(feature = "tree-sitter-grammars")]
    &FORTRAN_EXTRACTOR,
    &KOTLIN_EXTRACTOR,
    &DART_EXTRACTOR,
    &POWERSHELL_EXTRACTOR,
    &PASCAL_EXTRACTOR,
    &COBOL_EXTRACTOR,
    &VBNET_EXTRACTOR,
    &COMMONLISP_EXTRACTOR,
    &APEX_EXTRACTOR,
    &ROBOT_EXTRACTOR,
    &DM_EXTRACTOR,
    &TEMPLATES_EXTRACTOR,
    &SLN_EXTRACTOR,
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
        #[cfg(feature = "tree-sitter-grammars")]
        {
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
            assert_eq!(language_for_path("infra/main.tf"), Some("hcl"));
            assert_eq!(language_for_path("analysis/plot.R"), Some("r"));
            assert_eq!(language_for_path("src/geom.jl"), Some("julia"));
            assert_eq!(language_for_path("src/math.erl"), Some("erlang"));
            assert_eq!(language_for_path("rtl/counter.sv"), Some("verilog"));
            assert_eq!(language_for_path("contracts/Vault.sol"), Some("solidity"));
            assert_eq!(language_for_path("ios/AppDelegate.m"), Some("objc"));
            assert_eq!(language_for_path("src/solver.F90"), Some("fortran"));
        }
        assert_eq!(language_for_path("data.json"), Some("json"));
        assert_eq!(language_for_path("web/index.html"), Some("html"));
        assert_eq!(language_for_path("web/index.htm"), Some("html"));
        assert_eq!(language_for_path("web/app.css"), Some("css"));
        assert_eq!(language_for_path(".github/ci.yml"), Some("yaml"));
        assert_eq!(language_for_path("src/App.kt"), Some("kotlin"));
        assert_eq!(language_for_path("lib/main.dart"), Some("dart"));
        assert_eq!(language_for_path("scripts/deploy.ps1"), Some("powershell"));
        assert_eq!(language_for_path("src/hello.pas"), Some("pascal"));
        assert_eq!(language_for_path("src/calc.cob"), Some("cobol"));
        assert_eq!(language_for_path("src/App.vb"), Some("vbnet"));
        assert_eq!(language_for_path("src/core.lisp"), Some("commonlisp"));
        assert_eq!(language_for_path("classes/Account.cls"), Some("apex"));
        assert_eq!(language_for_path("tests/suite.robot"), Some("robot"));
        assert_eq!(language_for_path("code/mob.dm"), Some("dm"));
        assert_eq!(language_for_path("views/index.cshtml"), Some("templates"));
        assert_eq!(language_for_path("App.sln"), Some("sln"));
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
