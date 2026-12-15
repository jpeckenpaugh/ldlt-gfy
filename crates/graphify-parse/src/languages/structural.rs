//! Lightweight line-based structural extractors for languages without
//! dedicated tree-sitter grammars in `graphify-parse`.

use std::collections::BTreeSet;

use graphify_core::ir::ExtractionBatch;

use super::{add_contained_node, basename, code_node, file_stem_id, import_edge, make_id};

macro_rules! structural_extractor {
    ($struct_name:ident, $lang_name:literal, $exts:expr, $kind:expr, $doc:literal) => {
        #[doc = $doc]
        pub struct $struct_name;

        impl super::Extractor for $struct_name {
            fn name(&self) -> &'static str {
                $lang_name
            }

            fn extensions(&self) -> &'static [&'static str] {
                $exts
            }

            fn extract(&self, source_file: &str, source: &str) -> ExtractionBatch {
                extract_structural($kind, source_file, source)
            }
        }
    };
}

structural_extractor!(
    KotlinExtractor,
    "kotlin",
    &["kt", "kts"],
    StructuralKind::Kotlin,
    "Extractor for Kotlin source and script files."
);
structural_extractor!(
    DartExtractor,
    "dart",
    &["dart"],
    StructuralKind::Dart,
    "Extractor for Dart source files."
);
structural_extractor!(
    PowerShellExtractor,
    "powershell",
    &["ps1", "psm1"],
    StructuralKind::PowerShell,
    "Extractor for PowerShell scripts and modules."
);
structural_extractor!(
    PascalExtractor,
    "pascal",
    &["pas", "pp"],
    StructuralKind::Pascal,
    "Extractor for Pascal / FreePascal source files."
);
structural_extractor!(
    CobolExtractor,
    "cobol",
    &["cob", "cbl"],
    StructuralKind::Cobol,
    "Extractor for COBOL source files."
);
structural_extractor!(
    VbNetExtractor,
    "vbnet",
    &["vb"],
    StructuralKind::VbNet,
    "Extractor for Visual Basic .NET source files."
);
structural_extractor!(
    CommonLispExtractor,
    "commonlisp",
    &["lisp", "cl"],
    StructuralKind::CommonLisp,
    "Extractor for Common Lisp source files."
);
structural_extractor!(
    ApexExtractor,
    "apex",
    &["cls", "trigger"],
    StructuralKind::Apex,
    "Extractor for Salesforce Apex classes and triggers."
);
structural_extractor!(
    RobotExtractor,
    "robot",
    &["robot", "resource"],
    StructuralKind::Robot,
    "Extractor for Robot Framework test and resource files."
);
structural_extractor!(
    DmExtractor,
    "dm",
    &["dm"],
    StructuralKind::Dm,
    "Extractor for BYOND Dream Maker (`.dm`) files."
);
structural_extractor!(
    TemplatesExtractor,
    "templates",
    &["liquid", "razor", "cshtml"],
    StructuralKind::Templates,
    "Extractor for Liquid, Razor, and CSHTML template files."
);
structural_extractor!(
    SlnExtractor,
    "sln",
    &["sln"],
    StructuralKind::Sln,
    "Extractor for Visual Studio Solution (`.sln`) files."
);

#[derive(Clone, Copy)]
enum StructuralKind {
    Kotlin,
    Dart,
    PowerShell,
    Pascal,
    Cobol,
    VbNet,
    CommonLisp,
    Apex,
    Robot,
    Dm,
    Templates,
    Sln,
}

fn extract_structural(kind: StructuralKind, source_file: &str, source: &str) -> ExtractionBatch {
    let mut batch = ExtractionBatch::new();
    // Structural Kotlin keeps the extension in its file id so same-stem
    // siblings (e.g. sample.kt vs sample.java) do not collide.
    let file_id = if matches!(kind, StructuralKind::Kotlin) {
        make_id(&[source_file])
    } else {
        file_stem_id(source_file)
    };
    batch.push_node(code_node(
        file_id.clone(),
        basename(source_file),
        source_file,
        "L1",
        "file",
    ));

    let mut used_ids = BTreeSet::new();
    used_ids.insert(file_id.clone());
    let mut kotlin_state = KotlinState::default();

    for (idx, raw_line) in source.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let loc = format!("L{line_no}");

        match kind {
            StructuralKind::Kotlin => parse_kotlin(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch, &mut kotlin_state),
            StructuralKind::Dart => parse_dart(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch),
            StructuralKind::PowerShell => parse_powershell(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch),
            StructuralKind::Pascal => parse_pascal(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch),
            StructuralKind::Cobol => parse_cobol(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch),
            StructuralKind::VbNet => parse_vbnet(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch),
            StructuralKind::CommonLisp => parse_commonlisp(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch),
            StructuralKind::Apex => parse_apex(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch),
            StructuralKind::Robot => parse_robot(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch),
            StructuralKind::Dm => parse_dm(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch),
            StructuralKind::Templates => parse_templates(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch),
            StructuralKind::Sln => parse_sln(line, &file_id, source_file, &loc, line_no, &mut used_ids, &mut batch),
        }
    }

    batch
}

fn push_symbol(
    label: &str,
    kind: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    let clean = label.trim();
    if clean.is_empty() {
        return;
    }
    let base = make_id(&[file_id, clean]);
    let id = if used_ids.insert(base.clone()) {
        base
    } else {
        let salted = format!("{base}_l{line_no}");
        used_ids.insert(salted.clone());
        salted
    };
    add_contained_node(
        batch,
        code_node(id, clean, source_file, loc, kind),
        file_id,
        "contains",
        source_file,
        loc,
    );
}

fn ident_after<'a>(line: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(keyword)?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let token = rest
        .trim_start()
        .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '.')
        .next()
        .unwrap_or("");
    if token.is_empty() {
        None
    } else {
        Some(token)
    }
}

#[derive(Default)]
struct KotlinState {
    brace_depth: usize,
    scopes: Vec<KotlinScope>,
}

struct KotlinScope {
    depth: usize,
    is_enum: bool,
}

impl KotlinState {
    fn in_type(&self) -> bool {
        !self.scopes.is_empty()
    }

    fn in_enum(&self) -> bool {
        self.scopes.last().map(|scope| scope.is_enum).unwrap_or(false)
    }
}

fn parse_kotlin(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
    state: &mut KotlinState,
) {
    if line.starts_with("//") {
        return;
    }
    let mut opened_scope: Option<bool> = None;
    let in_type = state.in_type();
    let in_enum = state.in_enum();

    if let Some(target) = ident_after(line, "import") {
        batch.push_edge(import_edge(file_id, target, "imports", source_file, line_no));
    } else {
        let stripped = strip_modifiers(
            line,
            &[
                "public",
                "private",
                "internal",
                "protected",
                "open",
                "abstract",
                "data",
                "sealed",
                "suspend",
                "inline",
                "override",
            ],
        );
        let mut declared_type: Option<(&str, &str)> = None;
        for kw in ["class", "interface", "object", "enum class"] {
            if let Some(name) = ident_after(stripped, kw) {
                declared_type = Some((name, kw));
                break;
            }
        }
        if let Some((name, kw)) = declared_type {
            push_symbol(name, "class", file_id, source_file, loc, line_no, used_ids, batch);
            if line.contains('{') {
                opened_scope = Some(kw == "enum class");
            }
        } else if let Some(name) = ident_after(stripped, "fun") {
            let label = if in_type {
                format!(".{name}()")
            } else {
                format!("{name}()")
            };
            push_symbol(
                &label,
                "function",
                file_id,
                source_file,
                loc,
                line_no,
                used_ids,
                batch,
            );
        } else if in_enum {
            let candidate = line.trim_end_matches(|c| c == ',' || c == ';').trim();
            if !candidate.is_empty()
                && candidate.chars().all(|c| c.is_alphanumeric() || c == '_')
            {
                push_symbol(
                    candidate,
                    "constant",
                    file_id,
                    source_file,
                    loc,
                    line_no,
                    used_ids,
                    batch,
                );
            }
        }
    }

    for ch in line.chars() {
        match ch {
            '{' => {
                state.brace_depth += 1;
                if let Some(is_enum) = opened_scope.take() {
                    state.scopes.push(KotlinScope {
                        depth: state.brace_depth,
                        is_enum,
                    });
                }
            }
            '}' => {
                if state.brace_depth > 0 {
                    state.brace_depth -= 1;
                }
                while state
                    .scopes
                    .last()
                    .map(|scope| scope.depth > state.brace_depth)
                    .unwrap_or(false)
                {
                    state.scopes.pop();
                }
            }
            _ => {}
        }
    }
}

fn parse_dart(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if line.starts_with("//") {
        return;
    }
    if line.starts_with("import ") {
        if let Some(target) = first_quoted(line) {
            batch.push_edge(import_edge(file_id, &target, "imports", source_file, line_no));
        }
        return;
    }
    let stripped = strip_modifiers(line, &["abstract", "base", "final", "sealed"]);
    for kw in ["class", "mixin", "enum", "extension"] {
        if let Some(name) = ident_after(stripped, kw) {
            push_symbol(name, "class", file_id, source_file, loc, line_no, used_ids, batch);
            return;
        }
    }
    if let Some(paren) = line.find('(') {
        let prefix = line[..paren].trim();
        if !prefix.starts_with("if") && !prefix.starts_with("for") && !prefix.starts_with("while") && !prefix.starts_with("return") {
            if let Some(name) = prefix.split_whitespace().last() {
                if name.chars().all(|c| c.is_alphanumeric() || c == '_') && !name.is_empty() {
                    push_symbol(name, "function", file_id, source_file, loc, line_no, used_ids, batch);
                }
            }
        }
    }
}

fn parse_powershell(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if line.starts_with('#') {
        return;
    }
    let lower = line.to_ascii_lowercase();
    if lower.starts_with("import-module ") {
        if let Some(target) = line.split_whitespace().nth(1) {
            batch.push_edge(import_edge(file_id, target.trim_matches(|c| c == '"' || c == '\''), "imports", source_file, line_no));
        }
        return;
    }
    if lower.starts_with("function ") || lower.starts_with("filter ") {
        if let Some(name) = line.split_whitespace().nth(1) {
            let clean = name.trim_end_matches(|c| c == '{' || c == '(');
            push_symbol(clean, "function", file_id, source_file, loc, line_no, used_ids, batch);
        }
    } else if lower.starts_with("class ") {
        if let Some(name) = line.split_whitespace().nth(1) {
            let clean = name.trim_end_matches('{');
            push_symbol(clean, "class", file_id, source_file, loc, line_no, used_ids, batch);
        }
    }
}

fn parse_pascal(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if line.starts_with("//") || line.starts_with('{') {
        return;
    }
    let lower = line.to_ascii_lowercase();
    if lower.starts_with("uses ") {
        for part in line[5..].trim_end_matches(';').split(',') {
            let target = part.trim();
            if !target.is_empty() {
                batch.push_edge(import_edge(file_id, target, "imports", source_file, line_no));
            }
        }
        return;
    }
    if lower.starts_with("unit ") || lower.starts_with("program ") {
        if let Some(name) = line.split_whitespace().nth(1) {
            push_symbol(name.trim_end_matches(';'), "module", file_id, source_file, loc, line_no, used_ids, batch);
        }
    } else if lower.starts_with("procedure ") || lower.starts_with("function ") {
        if let Some(name) = line.split_whitespace().nth(1) {
            let clean = name.split('(').next().unwrap_or(name).trim_end_matches(';');
            push_symbol(clean, "function", file_id, source_file, loc, line_no, used_ids, batch);
        }
    }
}

fn parse_cobol(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if line.starts_with('*') || line.starts_with("*>") {
        return;
    }
    let upper = line.to_ascii_uppercase();
    if upper.starts_with("PROGRAM-ID.") {
        let name = line[11..].trim().trim_end_matches('.');
        push_symbol(name, "module", file_id, source_file, loc, line_no, used_ids, batch);
    } else if upper.ends_with(" DIVISION.") || upper.ends_with(" SECTION.") {
        let name = line.trim_end_matches('.');
        push_symbol(name, "section", file_id, source_file, loc, line_no, used_ids, batch);
    } else if upper.starts_with("COPY ") {
        if let Some(target) = line.split_whitespace().nth(1) {
            batch.push_edge(import_edge(file_id, target.trim_end_matches('.'), "imports", source_file, line_no));
        }
    }
}

fn parse_vbnet(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if line.starts_with('\'') {
        return;
    }
    let lower = line.to_ascii_lowercase();
    if lower.starts_with("imports ") {
        if let Some(target) = line.split_whitespace().nth(1) {
            batch.push_edge(import_edge(file_id, target, "imports", source_file, line_no));
        }
        return;
    }
    let stripped = strip_modifiers_ci(line, &["public", "private", "protected", "friend", "shared", "overridable", "overrides"]);
    let sl = stripped.to_ascii_lowercase();
    if sl.starts_with("class ") || sl.starts_with("module ") || sl.starts_with("interface ") {
        if let Some(name) = stripped.split_whitespace().nth(1) {
            push_symbol(name, "class", file_id, source_file, loc, line_no, used_ids, batch);
        }
    } else if sl.starts_with("sub ") || sl.starts_with("function ") {
        if let Some(name) = stripped.split_whitespace().nth(1) {
            let clean = name.split('(').next().unwrap_or(name);
            push_symbol(clean, "function", file_id, source_file, loc, line_no, used_ids, batch);
        }
    }
}

fn parse_commonlisp(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if line.starts_with(';') {
        return;
    }
    let lower = line.to_ascii_lowercase();
    for kw in ["(defun ", "(defmacro ", "(defgeneric ", "(defmethod "] {
        if lower.starts_with(kw) {
            if let Some(name) = line[kw.len()..].split_whitespace().next() {
                push_symbol(name.trim_end_matches(')'), "function", file_id, source_file, loc, line_no, used_ids, batch);
            }
            return;
        }
    }
    if lower.starts_with("(defclass ") || lower.starts_with("(defstruct ") {
        if let Some(name) = line[10..].split_whitespace().next() {
            push_symbol(name.trim_end_matches(')'), "class", file_id, source_file, loc, line_no, used_ids, batch);
        }
    } else if lower.starts_with("(defpackage ") {
        if let Some(name) = line[12..].split_whitespace().next() {
            push_symbol(name.trim_matches(|c| c == ':' || c == '"' || c == ')'), "module", file_id, source_file, loc, line_no, used_ids, batch);
        }
    }
}

fn parse_apex(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if line.starts_with("//") {
        return;
    }
    let stripped = strip_modifiers(line, &["public", "private", "global", "protected", "with sharing", "without sharing", "static", "virtual", "override"]);
    for kw in ["class", "interface", "enum", "trigger"] {
        if let Some(name) = ident_after(stripped, kw) {
            push_symbol(name, "class", file_id, source_file, loc, line_no, used_ids, batch);
            return;
        }
    }
    if let Some(paren) = stripped.find('(') {
        let prefix = stripped[..paren].trim();
        let parts: Vec<&str> = prefix.split_whitespace().collect();
        if parts.len() >= 2 {
            let name = parts[parts.len() - 1];
            if !matches!(name, "if" | "for" | "while" | "switch" | "catch") {
                push_symbol(name, "function", file_id, source_file, loc, line_no, used_ids, batch);
            }
        }
    }
}

fn parse_robot(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if line.starts_with('#') {
        return;
    }
    if line.starts_with("***") && line.ends_with("***") {
        let sec = line.trim_matches('*').trim();
        push_symbol(sec, "section", file_id, source_file, loc, line_no, used_ids, batch);
        return;
    }
    let lower = line.to_ascii_lowercase();
    if lower.starts_with("library") || lower.starts_with("resource") {
        if let Some(target) = line.split_whitespace().nth(1) {
            batch.push_edge(import_edge(file_id, target, "imports", source_file, line_no));
        }
    }
}

fn parse_dm(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if line.starts_with("//") {
        return;
    }
    if line.starts_with("#include") {
        if let Some(target) = first_quoted(line) {
            batch.push_edge(import_edge(file_id, &target, "imports", source_file, line_no));
        }
        return;
    }
    if let Some(paren) = line.find('(') {
        let head = line[..paren].trim();
        if head.starts_with('/') || head.starts_with("proc/") {
            push_symbol(head, "function", file_id, source_file, loc, line_no, used_ids, batch);
        }
    }
}

fn parse_templates(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if line.starts_with("@using ") {
        if let Some(target) = line.split_whitespace().nth(1) {
            batch.push_edge(import_edge(file_id, target, "imports", source_file, line_no));
        }
    } else if line.starts_with("@section ") {
        if let Some(name) = line.split_whitespace().nth(1) {
            push_symbol(name.trim_end_matches('{'), "section", file_id, source_file, loc, line_no, used_ids, batch);
        }
    } else if line.contains("{% include ") || line.contains("{% render ") {
        if let Some(target) = first_quoted(line) {
            batch.push_edge(import_edge(file_id, &target, "imports", source_file, line_no));
        }
    }
}

fn parse_sln(
    line: &str,
    file_id: &str,
    source_file: &str,
    loc: &str,
    line_no: usize,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    if line.starts_with("Project(") {
        if let Some(eq) = line.find('=') {
            let rhs = line[eq + 1..].trim();
            if let Some(name) = rhs.split(',').next() {
                let clean = name.trim().trim_matches('"');
                push_symbol(clean, "module", file_id, source_file, loc, line_no, used_ids, batch);
            }
        }
    }
}

fn strip_modifiers<'a>(mut line: &'a str, mods: &[&str]) -> &'a str {
    loop {
        let mut changed = false;
        for m in mods {
            if let Some(rest) = line.strip_prefix(m) {
                if rest.starts_with(char::is_whitespace) {
                    line = rest.trim_start();
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    line
}

fn strip_modifiers_ci<'a>(mut line: &'a str, mods: &[&str]) -> &'a str {
    loop {
        let mut changed = false;
        let lower = line.to_ascii_lowercase();
        for m in mods {
            if lower.starts_with(m) && line[m.len()..].starts_with(char::is_whitespace) {
                line = line[m.len()..].trim_start();
                changed = true;
                break;
            }
        }
        if !changed {
            break;
        }
    }
    line
}

fn first_quoted(line: &str) -> Option<String> {
    for quote in ['"', '\''] {
        if let Some(start) = line.find(quote) {
            if let Some(end) = line[start + 1..].find(quote) {
                let val = line[start + 1..start + 1 + end].trim();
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
    fn structural_extractors_handle_all_languages() {
        let kt = KotlinExtractor.extract("App.kt", "import kotlin.io.*\nclass App {\n  fun run() {}\n}");
        assert!(kt.nodes.iter().any(|n| n.label == "App"));
        assert!(kt.nodes.iter().any(|n| n.label == ".run()"));
        assert!(kt.edges.iter().any(|e| e.relation == "imports"));

        let dart = DartExtractor.extract("main.dart", "import 'package:app/core.dart';\nclass Widget {\n  void build() {}\n}");
        assert!(dart.nodes.iter().any(|n| n.label == "Widget"));
        assert!(dart.nodes.iter().any(|n| n.label == "build"));

        let ps = PowerShellExtractor.extract("deploy.ps1", "Import-Module Az\nfunction Deploy-App {}");
        assert!(ps.nodes.iter().any(|n| n.label == "Deploy-App"));
        assert!(ps.edges.iter().any(|e| e.target == "Az"));

        let pas = PascalExtractor.extract("hello.pas", "unit Hello;\nuses SysUtils;\nprocedure Greet; begin end;");
        assert!(pas.nodes.iter().any(|n| n.label == "Hello"));
        assert!(pas.nodes.iter().any(|n| n.label == "Greet"));

        let cob = CobolExtractor.extract("calc.cob", "PROGRAM-ID. CALC.\nPROCEDURE DIVISION.\nCOPY BOOK1.");
        assert!(cob.nodes.iter().any(|n| n.label == "CALC"));
        assert!(cob.edges.iter().any(|e| e.target == "BOOK1"));

        let vb = VbNetExtractor.extract("App.vb", "Imports System\nPublic Class App\n  Public Sub Main()\n  End Sub\nEnd Class");
        assert!(vb.nodes.iter().any(|n| n.label == "App"));
        assert!(vb.nodes.iter().any(|n| n.label == "Main"));

        let cl = CommonLispExtractor.extract("core.lisp", "(defpackage :core)\n(defun solve (x) x)");
        assert!(cl.nodes.iter().any(|n| n.label == "core"));
        assert!(cl.nodes.iter().any(|n| n.label == "solve"));

        let apex = ApexExtractor.extract("AccountCtrl.cls", "public class AccountCtrl {\n  public void save() {}\n}");
        assert!(apex.nodes.iter().any(|n| n.label == "AccountCtrl"));
        assert!(apex.nodes.iter().any(|n| n.label == "save"));

        let robot = RobotExtractor.extract("suite.robot", "*** Settings ***\nLibrary    SeleniumLibrary\n*** Test Cases ***");
        assert!(robot.nodes.iter().any(|n| n.label == "Settings"));
        assert!(robot.edges.iter().any(|e| e.target == "SeleniumLibrary"));

        let dm = DmExtractor.extract("mob.dm", "#include \"defs.dm\"\n/mob/proc/Move() {}");
        assert!(dm.nodes.iter().any(|n| n.label == "/mob/proc/Move"));
        assert!(dm.edges.iter().any(|e| e.target == "defs.dm"));

        let tpl = TemplatesExtractor.extract("index.cshtml", "@using MyApp.Models\n@section Scripts {\n}");
        assert!(tpl.nodes.iter().any(|n| n.label == "Scripts"));
        assert!(tpl.edges.iter().any(|e| e.target == "MyApp.Models"));

        let sln = SlnExtractor.extract("App.sln", "Project(\"{FAE04EC0}\") = \"Core\", \"Core\\Core.csproj\", \"{123}\"");
        assert!(sln.nodes.iter().any(|n| n.label == "Core"));
    }
}
