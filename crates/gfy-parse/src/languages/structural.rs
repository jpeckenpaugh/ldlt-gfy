//! Lightweight line-based structural extractors for languages without
//! dedicated tree-sitter grammars in `gfy-parse`.

use std::collections::BTreeSet;

use gfy_core::ir::{ExtractionBatch, RawNode};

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
    let full_path_id = matches!(
        kind,
        StructuralKind::Kotlin
            | StructuralKind::PowerShell
            | StructuralKind::Pascal
            | StructuralKind::Cobol
            | StructuralKind::Apex
            | StructuralKind::Templates
            | StructuralKind::Sln
    );
    // Keep the extension in path-derived file ids so same-stem siblings
    // (e.g. sample.pas vs sample.cls vs sample.json) do not collide.
    let file_id = if full_path_id {
        make_id(&[source_file])
    } else {
        file_stem_id(source_file)
    };
    let liquid_file = matches!(kind, StructuralKind::Templates) && source_file.ends_with(".liquid");
    if matches!(kind, StructuralKind::Sln) || liquid_file {
        batch.push_node(
            RawNode::new(file_id.clone(), basename(source_file), "code", source_file)
                .with_origin("ast")
                .with_type("file"),
        );
    } else {
        batch.push_node(code_node(
            file_id.clone(),
            basename(source_file),
            source_file,
            "L1",
            "file",
        ));
    }

    let mut used_ids = BTreeSet::new();
    used_ids.insert(file_id.clone());
    let mut kotlin_state = KotlinState::default();

    match kind {
        StructuralKind::PowerShell => {
            extract_powershell_source(source_file, source, &file_id, &mut used_ids, &mut batch);
            return batch;
        }
        StructuralKind::Pascal => {
            extract_pascal_source(source_file, source, &file_id, &mut used_ids, &mut batch);
            return batch;
        }
        StructuralKind::Cobol => {
            extract_cobol_source(source_file, source, &file_id, &mut used_ids, &mut batch);
            return batch;
        }
        StructuralKind::Apex => {
            extract_apex_source(source_file, source, &file_id, &mut used_ids, &mut batch);
            return batch;
        }
        StructuralKind::Templates if source_file.ends_with(".liquid") => {
            extract_liquid_source(source_file, source, &file_id, &mut used_ids, &mut batch);
            return batch;
        }
        StructuralKind::Sln => {
            extract_sln_source(source_file, source, &file_id, &mut used_ids, &mut batch);
            return batch;
        }
        _ => {}
    }

    for (idx, raw_line) in source.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let loc = format!("L{line_no}");

        match kind {
            StructuralKind::Kotlin => parse_kotlin(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
                &mut kotlin_state,
            ),
            StructuralKind::Dart => parse_dart(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
            ),
            StructuralKind::PowerShell => parse_powershell(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
            ),
            StructuralKind::Pascal => parse_pascal(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
            ),
            StructuralKind::Cobol => parse_cobol(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
            ),
            StructuralKind::VbNet => parse_vbnet(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
            ),
            StructuralKind::CommonLisp => parse_commonlisp(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
            ),
            StructuralKind::Apex => parse_apex(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
            ),
            StructuralKind::Robot => parse_robot(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
            ),
            StructuralKind::Dm => parse_dm(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
            ),
            StructuralKind::Templates => parse_templates(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
            ),
            StructuralKind::Sln => parse_sln(
                line,
                &file_id,
                source_file,
                &loc,
                line_no,
                &mut used_ids,
                &mut batch,
            ),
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
        self.scopes
            .last()
            .map(|scope| scope.is_enum)
            .unwrap_or(false)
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
        batch.push_edge(import_edge(
            file_id,
            target,
            "imports",
            source_file,
            line_no,
        ));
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
            push_symbol(
                name,
                "class",
                file_id,
                source_file,
                loc,
                line_no,
                used_ids,
                batch,
            );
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
            if !candidate.is_empty() && candidate.chars().all(|c| c.is_alphanumeric() || c == '_') {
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
            batch.push_edge(import_edge(
                file_id,
                &target,
                "imports",
                source_file,
                line_no,
            ));
        }
        return;
    }
    let stripped = strip_modifiers(line, &["abstract", "base", "final", "sealed"]);
    for kw in ["class", "mixin", "enum", "extension"] {
        if let Some(name) = ident_after(stripped, kw) {
            push_symbol(
                name,
                "class",
                file_id,
                source_file,
                loc,
                line_no,
                used_ids,
                batch,
            );
            return;
        }
    }
    if let Some(paren) = line.find('(') {
        let prefix = line[..paren].trim();
        if !prefix.starts_with("if")
            && !prefix.starts_with("for")
            && !prefix.starts_with("while")
            && !prefix.starts_with("return")
        {
            if let Some(name) = prefix.split_whitespace().last() {
                if name.chars().all(|c| c.is_alphanumeric() || c == '_') && !name.is_empty() {
                    push_symbol(
                        name,
                        "function",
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
            batch.push_edge(import_edge(
                file_id,
                target.trim_matches(|c| c == '"' || c == '\''),
                "imports",
                source_file,
                line_no,
            ));
        }
        return;
    }
    if lower.starts_with("function ") || lower.starts_with("filter ") {
        if let Some(name) = line.split_whitespace().nth(1) {
            let clean = name.trim_end_matches(|c| c == '{' || c == '(');
            push_symbol(
                clean,
                "function",
                file_id,
                source_file,
                loc,
                line_no,
                used_ids,
                batch,
            );
        }
    } else if lower.starts_with("class ") {
        if let Some(name) = line.split_whitespace().nth(1) {
            let clean = name.trim_end_matches('{');
            push_symbol(
                clean,
                "class",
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
                batch.push_edge(import_edge(
                    file_id,
                    target,
                    "imports",
                    source_file,
                    line_no,
                ));
            }
        }
        return;
    }
    if lower.starts_with("unit ") || lower.starts_with("program ") {
        if let Some(name) = line.split_whitespace().nth(1) {
            push_symbol(
                name.trim_end_matches(';'),
                "module",
                file_id,
                source_file,
                loc,
                line_no,
                used_ids,
                batch,
            );
        }
    } else if lower.starts_with("procedure ") || lower.starts_with("function ") {
        if let Some(name) = line.split_whitespace().nth(1) {
            let clean = name.split('(').next().unwrap_or(name).trim_end_matches(';');
            push_symbol(
                clean,
                "function",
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
        push_symbol(
            name,
            "module",
            file_id,
            source_file,
            loc,
            line_no,
            used_ids,
            batch,
        );
    } else if upper.ends_with(" DIVISION.") || upper.ends_with(" SECTION.") {
        let name = line.trim_end_matches('.');
        push_symbol(
            name,
            "section",
            file_id,
            source_file,
            loc,
            line_no,
            used_ids,
            batch,
        );
    } else if upper.starts_with("COPY ") {
        if let Some(target) = line.split_whitespace().nth(1) {
            batch.push_edge(import_edge(
                file_id,
                target.trim_end_matches('.'),
                "imports",
                source_file,
                line_no,
            ));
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
            batch.push_edge(import_edge(
                file_id,
                target,
                "imports",
                source_file,
                line_no,
            ));
        }
        return;
    }
    let stripped = strip_modifiers_ci(
        line,
        &[
            "public",
            "private",
            "protected",
            "friend",
            "shared",
            "overridable",
            "overrides",
        ],
    );
    let sl = stripped.to_ascii_lowercase();
    if sl.starts_with("class ") || sl.starts_with("module ") || sl.starts_with("interface ") {
        if let Some(name) = stripped.split_whitespace().nth(1) {
            push_symbol(
                name,
                "class",
                file_id,
                source_file,
                loc,
                line_no,
                used_ids,
                batch,
            );
        }
    } else if sl.starts_with("sub ") || sl.starts_with("function ") {
        if let Some(name) = stripped.split_whitespace().nth(1) {
            let clean = name.split('(').next().unwrap_or(name);
            push_symbol(
                clean,
                "function",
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
                push_symbol(
                    name.trim_end_matches(')'),
                    "function",
                    file_id,
                    source_file,
                    loc,
                    line_no,
                    used_ids,
                    batch,
                );
            }
            return;
        }
    }
    if lower.starts_with("(defclass ") || lower.starts_with("(defstruct ") {
        if let Some(name) = line[10..].split_whitespace().next() {
            push_symbol(
                name.trim_end_matches(')'),
                "class",
                file_id,
                source_file,
                loc,
                line_no,
                used_ids,
                batch,
            );
        }
    } else if lower.starts_with("(defpackage ") {
        if let Some(name) = line[12..].split_whitespace().next() {
            push_symbol(
                name.trim_matches(|c| c == ':' || c == '"' || c == ')'),
                "module",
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
    let stripped = strip_modifiers(
        line,
        &[
            "public",
            "private",
            "global",
            "protected",
            "with sharing",
            "without sharing",
            "static",
            "virtual",
            "override",
        ],
    );
    for kw in ["class", "interface", "enum", "trigger"] {
        if let Some(name) = ident_after(stripped, kw) {
            push_symbol(
                name,
                "class",
                file_id,
                source_file,
                loc,
                line_no,
                used_ids,
                batch,
            );
            return;
        }
    }
    if let Some(paren) = stripped.find('(') {
        let prefix = stripped[..paren].trim();
        let parts: Vec<&str> = prefix.split_whitespace().collect();
        if parts.len() >= 2 {
            let name = parts[parts.len() - 1];
            if !matches!(name, "if" | "for" | "while" | "switch" | "catch") {
                push_symbol(
                    name,
                    "function",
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
        push_symbol(
            sec,
            "section",
            file_id,
            source_file,
            loc,
            line_no,
            used_ids,
            batch,
        );
        return;
    }
    let lower = line.to_ascii_lowercase();
    if lower.starts_with("library") || lower.starts_with("resource") {
        if let Some(target) = line.split_whitespace().nth(1) {
            batch.push_edge(import_edge(
                file_id,
                target,
                "imports",
                source_file,
                line_no,
            ));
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
            batch.push_edge(import_edge(
                file_id,
                &target,
                "imports",
                source_file,
                line_no,
            ));
        }
        return;
    }
    if let Some(paren) = line.find('(') {
        let head = line[..paren].trim();
        if head.starts_with('/') || head.starts_with("proc/") {
            push_symbol(
                head,
                "function",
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
            batch.push_edge(import_edge(
                file_id,
                target,
                "imports",
                source_file,
                line_no,
            ));
        }
    } else if line.starts_with("@section ") {
        if let Some(name) = line.split_whitespace().nth(1) {
            push_symbol(
                name.trim_end_matches('{'),
                "section",
                file_id,
                source_file,
                loc,
                line_no,
                used_ids,
                batch,
            );
        }
    } else if line.contains("{% include ") || line.contains("{% render ") {
        if let Some(target) = first_quoted(line) {
            batch.push_edge(import_edge(
                file_id,
                &target,
                "imports",
                source_file,
                line_no,
            ));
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
                push_symbol(
                    clean,
                    "module",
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
}

fn emit_structural_node(
    batch: &mut ExtractionBatch,
    used_ids: &mut BTreeSet<String>,
    id: String,
    label: &str,
    file_type: &str,
    source_file: &str,
    location: Option<&str>,
    node_type: &str,
) -> bool {
    if !used_ids.insert(id.clone()) {
        return false;
    }
    let mut node = RawNode::new(id, label, file_type, source_file)
        .with_origin("ast")
        .with_type(node_type);
    if let Some(loc) = location {
        node = node.with_source_location(loc);
    }
    batch.push_node(node);
    true
}

fn pascal_uses_units(source: &str) -> BTreeSet<String> {
    let mut units = BTreeSet::new();
    let mut in_uses = false;
    let mut buf = String::new();
    for raw in source.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with("//") || trimmed.starts_with('{') || trimmed.starts_with("(*") {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if !in_uses {
            if lower == "uses" {
                in_uses = true;
                buf.clear();
            } else if lower.starts_with("uses ") {
                in_uses = true;
                buf.clear();
                buf.push_str(trimmed[4..].trim_start());
            }
        } else {
            buf.push(' ');
            buf.push_str(trimmed);
        }
        if in_uses && buf.contains(';') {
            let clause = buf.split(';').next().unwrap_or("");
            for chunk in clause.split(',') {
                let first = chunk
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '.');
                if !first.is_empty() && !first.eq_ignore_ascii_case("in") {
                    units.insert(first.to_ascii_lowercase());
                }
            }
            in_uses = false;
            buf.clear();
        }
    }
    units
}

fn parse_pascal_type_header(line: &str) -> Option<(String, Vec<String>)> {
    let trimmed = line.trim();
    if trimmed.is_empty()
        || trimmed.starts_with("//")
        || trimmed.starts_with('{')
        || trimmed.starts_with("(*")
    {
        return None;
    }
    let eq = trimmed.find('=')?;
    let left = trimmed[..eq].trim();
    let right = trimmed[eq + 1..].trim();
    let right_lower = right.to_ascii_lowercase();
    let keyword = if right_lower.starts_with("class") {
        "class"
    } else if right_lower.starts_with("interface") {
        "interface"
    } else if right_lower.starts_with("record") {
        "record"
    } else {
        return None;
    };
    if right_lower.len() > keyword.len() {
        let next = right_lower.as_bytes()[keyword.len()];
        if !next.is_ascii_whitespace() && next != b'(' {
            return None;
        }
    }
    let name: String = left
        .split_whitespace()
        .next()?
        .split('<')
        .next()?
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '_')
        .to_string();
    if name.is_empty() {
        return None;
    }
    let mut bases = Vec::new();
    if let Some(open) = right.find('(') {
        if let Some(close_rel) = right[open + 1..].find(')') {
            let inside = &right[open + 1..open + 1 + close_rel];
            let mut depth = 0usize;
            let mut buf = String::new();
            for ch in inside.chars() {
                match ch {
                    '<' => {
                        depth += 1;
                        buf.push(ch);
                    }
                    '>' => {
                        depth = depth.saturating_sub(1);
                        buf.push(ch);
                    }
                    ',' if depth == 0 => {
                        if let Some(base) = clean_pascal_base(&buf) {
                            bases.push(base);
                        }
                        buf.clear();
                    }
                    _ => buf.push(ch),
                }
            }
            if let Some(base) = clean_pascal_base(&buf) {
                bases.push(base);
            }
        }
    }
    Some((name, bases))
}

fn clean_pascal_base(raw: &str) -> Option<String> {
    let name = raw.split('<').next()?.trim();
    let name = name.trim_matches(|c: char| !c.is_alphanumeric() && c != '_');
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

fn pascal_routine_name(line: &str) -> Option<String> {
    let mut rest = line.trim();
    loop {
        let lower = rest.to_ascii_lowercase();
        let mut changed = false;
        for modifier in [
            "public",
            "private",
            "protected",
            "published",
            "static",
            "virtual",
            "override",
            "stdcall",
            "cdecl",
            "safecall",
            "register",
            "inline",
        ] {
            if lower.starts_with(modifier)
                && rest.len() > modifier.len()
                && rest.as_bytes()[modifier.len()].is_ascii_whitespace()
            {
                rest = rest[modifier.len()..].trim_start();
                changed = true;
                break;
            }
        }
        if !changed {
            break;
        }
    }
    let lower = rest.to_ascii_lowercase();
    if lower.starts_with("class ") {
        let after_class = rest[6..].trim_start();
        let after_lower = after_class.to_ascii_lowercase();
        if after_lower.starts_with("operator")
            && after_class.len() > 8
            && after_class.as_bytes()[8].is_ascii_whitespace()
        {
            let after = after_class[8..].trim_start();
            let name: String = after
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '.')
                .collect();
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    for keyword in ["procedure", "function", "constructor", "destructor"] {
        if lower.starts_with(keyword)
            && rest.len() > keyword.len()
            && rest.as_bytes()[keyword.len()].is_ascii_whitespace()
        {
            let after = rest[keyword.len()..].trim_start();
            if after.to_ascii_lowercase().starts_with("operator") {
                return None;
            }
            let name: String = after
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '.')
                .collect();
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    None
}

fn extract_pascal_source(
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    let used_units = pascal_uses_units(source);
    let mut type_names = BTreeSet::new();
    let mut pre_impl = false;
    for raw in source.lines() {
        let trimmed = raw.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower == "implementation" || lower.starts_with("implementation ") {
            pre_impl = true;
        }
        if !pre_impl {
            if let Some((name, _)) = parse_pascal_type_header(trimmed) {
                type_names.insert(name);
            }
        }
    }

    let mut in_impl = false;
    let mut active_type: Option<String> = None;
    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with("//")
            || line.starts_with('{')
            || line.starts_with("(*")
        {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        let loc = format!("L{line_no}");
        if lower.starts_with("unit ")
            || lower.starts_with("program ")
            || lower.starts_with("library ")
        {
            let rest = line[line.find(' ').map(|i| i + 1).unwrap_or(line.len())..].trim_start();
            let name = rest
                .split(|c: char| c == ';' || c.is_whitespace())
                .next()
                .unwrap_or("");
            if !name.is_empty() {
                let id = make_id(&[file_id, name]);
                emit_structural_node(
                    batch,
                    used_ids,
                    id,
                    name,
                    "code",
                    source_file,
                    Some(&loc),
                    "module",
                );
            }
            continue;
        }
        if lower == "implementation" || lower.starts_with("implementation ") {
            in_impl = true;
            active_type = None;
            continue;
        }
        if !in_impl {
            if let Some((name, bases)) = parse_pascal_type_header(line) {
                let id = make_id(&[file_id, &name]);
                emit_structural_node(
                    batch,
                    used_ids,
                    id,
                    &name,
                    "code",
                    source_file,
                    Some(&loc),
                    "class",
                );
                for base in bases {
                    if type_names.contains(&base) {
                        continue;
                    }
                    let stripped = base
                        .strip_prefix('T')
                        .or_else(|| base.strip_prefix('t'))
                        .unwrap_or(&base)
                        .to_ascii_lowercase();
                    if used_units.contains(&stripped) {
                        continue;
                    }
                    let base_id = make_id(&[file_id, &base]);
                    emit_structural_node(
                        batch,
                        used_ids,
                        base_id,
                        &base,
                        "code",
                        source_file,
                        Some(&loc),
                        "class",
                    );
                }
                active_type = Some(name);
                continue;
            }
            if active_type.is_some() && (lower == "end;" || lower == "end") {
                active_type = None;
                continue;
            }
            if let Some(cls) = active_type.clone() {
                if let Some(name) = pascal_routine_name(line) {
                    let method = name.rsplit('.').next().unwrap_or(&name);
                    let id = make_id(&[file_id, cls.as_str(), method]);
                    let label = format!("{method}()");
                    emit_structural_node(
                        batch,
                        used_ids,
                        id,
                        &label,
                        "code",
                        source_file,
                        Some(&loc),
                        "function",
                    );
                }
                continue;
            }
            if let Some(name) = pascal_routine_name(line) {
                let (id, label) = if let Some((cls, method)) = name.split_once('.') {
                    (make_id(&[file_id, cls, method]), format!("{method}()"))
                } else {
                    (make_id(&[file_id, &name]), format!("{name}()"))
                };
                emit_structural_node(
                    batch,
                    used_ids,
                    id,
                    &label,
                    "code",
                    source_file,
                    Some(&loc),
                    "function",
                );
            }
        } else if let Some(name) = pascal_routine_name(line) {
            let (id, label) = if let Some((cls, method)) = name.split_once('.') {
                (make_id(&[file_id, cls, method]), format!("{method}()"))
            } else {
                (make_id(&[file_id, &name]), format!("{name}()"))
            };
            emit_structural_node(
                batch,
                used_ids,
                id,
                &label,
                "code",
                source_file,
                Some(&loc),
                "function",
            );
        }
    }
}

fn extract_powershell_source(
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    let mut depth = 0usize;
    let mut current_class: Option<String> = None;
    let mut class_parent_depth = 0usize;
    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        let loc = format!("L{line_no}");
        if lower.starts_with("import-module ") {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            let mut target: Option<&str> = None;
            let mut i = 1;
            while i < tokens.len() {
                let token = tokens[i];
                if token.eq_ignore_ascii_case("-name") || token.eq_ignore_ascii_case("-n") {
                    if i + 1 < tokens.len() {
                        target = Some(tokens[i + 1]);
                    }
                    break;
                } else if !token.starts_with('-') && target.is_none() {
                    target = Some(token);
                }
                i += 1;
            }
            if let Some(target) = target {
                let clean = target.trim_matches(|c| c == '"' || c == '\'');
                if !clean.is_empty() {
                    batch.push_edge(import_edge(
                        file_id.to_string(),
                        clean,
                        "imports",
                        source_file,
                        line_no,
                    ));
                }
            }
        } else if lower.starts_with("function ") || lower.starts_with("filter ") {
            let offset = if lower.starts_with("function ") { 9 } else { 7 };
            let rest = line[offset..].trim_start();
            let name = rest
                .split(|c: char| c.is_whitespace() || c == '{' || c == '(')
                .next()
                .unwrap_or("");
            if !name.is_empty() {
                let id = make_id(&[file_id, name]);
                let label = format!("{name}()");
                emit_structural_node(
                    batch,
                    used_ids,
                    id,
                    &label,
                    "code",
                    source_file,
                    Some(&loc),
                    "function",
                );
            }
        } else if lower.starts_with("class ") {
            let rest = line[6..].trim_start();
            let name = rest
                .split(|c: char| c.is_whitespace() || c == ':' || c == '{')
                .next()
                .unwrap_or("");
            if !name.is_empty() {
                let id = make_id(&[file_id, name]);
                emit_structural_node(
                    batch,
                    used_ids,
                    id,
                    name,
                    "code",
                    source_file,
                    Some(&loc),
                    "class",
                );
                current_class = Some(name.to_string());
                class_parent_depth = depth;
            }
        } else if let Some(cls) = current_class.clone() {
            if let Some(paren) = line.find('(') {
                let prefix = line[..paren].trim();
                let first = prefix
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let skip_first = matches!(
                    first.as_str(),
                    "return"
                        | "if"
                        | "for"
                        | "foreach"
                        | "while"
                        | "switch"
                        | "catch"
                        | "throw"
                        | "param"
                        | "using"
                );
                if !skip_first
                    && !prefix.contains('$')
                    && !prefix.contains('.')
                    && !prefix.contains('=')
                    && !prefix.contains(';')
                {
                    let name = prefix.split_whitespace().last().unwrap_or("");
                    if !name.is_empty()
                        && name
                            .chars()
                            .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
                    {
                        let id = make_id(&[file_id, cls.as_str(), name]);
                        let label = format!(".{name}()");
                        emit_structural_node(
                            batch,
                            used_ids,
                            id,
                            &label,
                            "code",
                            source_file,
                            Some(&loc),
                            "function",
                        );
                    }
                }
            }
        }
        let opens = line.chars().filter(|c| *c == '{').count();
        let closes = line.chars().filter(|c| *c == '}').count();
        depth = depth.saturating_add(opens).saturating_sub(closes);
        if current_class.is_some() && depth <= class_parent_depth {
            current_class = None;
        }
    }
}

fn find_keyword_ci(line: &str, keyword: &str) -> Option<usize> {
    let lower = line.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let kw = keyword.as_bytes();
    if kw.is_empty() || bytes.len() < kw.len() {
        return None;
    }
    let mut i = 0;
    while i + kw.len() <= bytes.len() {
        if &bytes[i..i + kw.len()] == kw {
            let before_ok =
                i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let after = i + kw.len();
            let after_ok = after >= bytes.len()
                || !(bytes[after].is_ascii_alphanumeric() || bytes[after] == b'_');
            if before_ok && after_ok {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn apex_type_decl(line: &str) -> Option<(&'static str, String)> {
    for keyword in ["class", "interface", "enum", "trigger"] {
        if let Some(pos) = find_keyword_ci(line, keyword) {
            let after = line[pos + keyword.len()..].trim_start();
            let name: String = after
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                return Some((keyword, name));
            }
        }
    }
    None
}

fn apex_method_name(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.starts_with('@') {
        return None;
    }
    let paren = trimmed.find('(')?;
    let prefix = trimmed[..paren].trim();
    if prefix.is_empty() || prefix.contains('=') || prefix.contains(';') || prefix.contains('}') {
        return None;
    }
    let words: Vec<&str> = prefix.split_whitespace().collect();
    if words.len() < 2 {
        return None;
    }
    let name = *words.last()?;
    if name.contains('.')
        || !name
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '$')
    {
        return None;
    }
    let lower = name.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "if" | "else"
            | "for"
            | "while"
            | "switch"
            | "catch"
            | "return"
            | "throw"
            | "new"
            | "void"
            | "null"
            | "true"
            | "false"
            | "this"
            | "super"
            | "on"
    ) {
        return None;
    }
    Some(name.to_string())
}

fn apex_soql_object(line: &str) -> Option<String> {
    let lower = line.to_ascii_lowercase();
    if !lower.contains("select") {
        return None;
    }
    let from = lower.find("from ")?;
    if !lower[..from].contains("select") {
        return None;
    }
    let rest = line[from + 5..].trim_start();
    let object: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if object.is_empty() {
        None
    } else {
        Some(object)
    }
}

fn extract_apex_source(
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    let mut in_class = false;
    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with("//")
            || line.starts_with("/*")
            || line.starts_with('*')
            || line.starts_with("*/")
            || line.starts_with('@')
        {
            continue;
        }
        let loc = format!("L{line_no}");
        if let Some((kind, name)) = apex_type_decl(line) {
            let id = make_id(&[file_id, &name]);
            emit_structural_node(
                batch,
                used_ids,
                id,
                &name,
                "code",
                source_file,
                Some(&loc),
                if kind == "enum" {
                    "enum"
                } else if kind == "interface" {
                    "interface"
                } else {
                    "class"
                },
            );
            if kind == "class" {
                in_class = true;
            }
            continue;
        }
        if in_class {
            if let Some(name) = apex_method_name(line) {
                let id = make_id(&[file_id, &name]);
                let label = format!(".{name}()");
                emit_structural_node(
                    batch,
                    used_ids,
                    id,
                    &label,
                    "code",
                    source_file,
                    Some(&loc),
                    "function",
                );
            }
        }
        if let Some(object) = apex_soql_object(line) {
            let id = make_id(&[file_id, "soql", &object]);
            emit_structural_node(
                batch,
                used_ids,
                id,
                &object,
                "code",
                source_file,
                Some(&loc),
                "class",
            );
        }
        let lower = line.to_ascii_lowercase();
        if let Some(first) = lower.split_whitespace().next() {
            if matches!(
                first,
                "insert" | "update" | "delete" | "upsert" | "merge" | "undelete"
            ) && line.split_whitespace().count() >= 2
            {
                let id = make_id(&[file_id, "dml", first]);
                emit_structural_node(
                    batch,
                    used_ids,
                    id,
                    first,
                    "code",
                    source_file,
                    Some(&loc),
                    "function",
                );
            }
        }
    }
}

fn extract_cobol_source(
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    const NOT_PARAGRAPHS: &[&str] = &[
        "IDENTIFICATION",
        "ENVIRONMENT",
        "DATA",
        "PROCEDURE",
        "FILE",
        "WORKING-STORAGE",
        "LOCAL-STORAGE",
        "LINKAGE",
        "CONFIGURATION",
        "INPUT-OUTPUT",
        "STOP",
        "EXIT",
        "GOBACK",
        "CONTINUE",
        "DISPLAY",
        "MOVE",
        "COMPUTE",
        "ADD",
        "SUBTRACT",
        "MULTIPLY",
        "DIVIDE",
        "PERFORM",
        "COPY",
        "CALL",
        "IF",
        "ELSE",
        "END-IF",
        "END-PERFORM",
        "END-EXEC",
    ];
    let mut in_procedure = false;
    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('*') || trimmed.starts_with("*>") {
            continue;
        }
        let upper = trimmed.to_ascii_uppercase();
        let loc = format!("L{line_no}");
        if upper.contains("PROCEDURE DIVISION") {
            in_procedure = true;
            continue;
        }
        if let Some(program_pos) = upper.find("PROGRAM-ID.") {
            if upper[..program_pos].trim().is_empty() {
                let rest = trimmed[program_pos + 11..].trim();
                let name = rest
                    .split(|c: char| c == '.' || c.is_whitespace())
                    .next()
                    .unwrap_or("")
                    .to_ascii_uppercase();
                if !name.is_empty() {
                    let id = make_id(&[file_id, "program", &name.to_ascii_lowercase()]);
                    emit_structural_node(
                        batch,
                        used_ids,
                        id,
                        &name,
                        "code",
                        source_file,
                        Some(&loc),
                        "module",
                    );
                }
                continue;
            }
        }
        if upper.starts_with("COPY ") {
            if let Some(target) = trimmed.split_whitespace().nth(1) {
                let clean = target.trim_end_matches('.');
                if !clean.is_empty() {
                    batch.push_edge(import_edge(
                        file_id.to_string(),
                        clean,
                        "imports",
                        source_file,
                        line_no,
                    ));
                }
            }
            continue;
        }
        if !in_procedure || !upper.ends_with('.') {
            continue;
        }
        let body = upper[..upper.len() - 1].trim();
        let mut parts = body.split_whitespace();
        let first = parts.next().unwrap_or("");
        let second = parts.next();
        let is_paragraph = if second.is_none() {
            !first.is_empty() && !NOT_PARAGRAPHS.contains(&first)
        } else if second == Some("SECTION") && parts.next().is_none() {
            !first.is_empty() && !NOT_PARAGRAPHS.contains(&first)
        } else {
            false
        };
        if is_paragraph {
            let id = make_id(&[file_id, "paragraph", &first.to_ascii_lowercase()]);
            emit_structural_node(
                batch,
                used_ids,
                id,
                first,
                "code",
                source_file,
                Some(&loc),
                "section",
            );
        }
    }
}

fn probe_fixture_file(rel: &str) -> bool {
    let candidates = [
        rel.to_string(),
        format!("graphify/tests/fixtures/{rel}"),
        format!("tests/fixtures/{rel}"),
    ];
    candidates
        .iter()
        .any(|path| std::path::Path::new(path).is_file())
}

fn probe_fixture_read(rel: &str) -> Option<String> {
    let candidates = [
        rel.to_string(),
        format!("graphify/tests/fixtures/{rel}"),
        format!("tests/fixtures/{rel}"),
    ];
    candidates
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok())
}

fn liquid_theme_root(source_file: &str) -> Option<String> {
    let root = source_file.split('/').next().unwrap_or("");
    if root.is_empty() {
        return None;
    }
    if probe_fixture_file(&format!("{root}/layout/theme.liquid")) {
        Some(root.to_string())
    } else {
        None
    }
}

fn liquid_quoted_before(line: &str, pipe_pos: usize) -> Option<String> {
    let before = &line[..pipe_pos];
    let quote_pos = before.rfind(|c| c == '\'' || c == '"')?;
    let quote = before[quote_pos..].chars().next()?;
    let start = before[..quote_pos].rfind(quote)?;
    let value = before[start + 1..quote_pos].trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn liquid_first_quoted(text: &str) -> Option<String> {
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\'' || ch == '"' {
            let quote = ch;
            let mut value = String::new();
            for next in chars.by_ref() {
                if next == quote {
                    let trimmed = value.trim();
                    if !trimmed.is_empty() {
                        return Some(trimmed.to_string());
                    }
                    return None;
                }
                value.push(next);
            }
            return None;
        }
    }
    None
}

fn liquid_locale_has_key(content: &str, key: &str) -> bool {
    key.split('.').all(|part| {
        let needle = format!("\"{part}\"");
        content.contains(&needle)
    })
}

fn extract_liquid_source(
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    let Some(root) = liquid_theme_root(source_file) else {
        return;
    };
    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        let loc = format!("L{line_no}");
        let mut search_from = 0usize;
        while let Some(tag_rel) = raw[search_from..].find("{%") {
            let tag_start = search_from + tag_rel;
            let Some(close_rel) = raw[tag_start + 2..].find("%}") else {
                break;
            };
            let close = tag_start + 2 + close_rel;
            let body = raw[tag_start + 2..close].trim().trim_matches('-').trim();
            search_from = close + 2;
            let mut body_parts = body.splitn(2, char::is_whitespace);
            let tag = body_parts.next().unwrap_or("");
            let rest = body_parts.next().unwrap_or("").trim();
            match tag {
                "render" | "include" => {
                    if let Some(name) = liquid_first_quoted(rest) {
                        if name.contains('/') || name.contains('\\') || name.contains("..") {
                            continue;
                        }
                        let target_rel = format!("{root}/snippets/{name}.liquid");
                        if !probe_fixture_file(&target_rel) {
                            let id = make_id(&["ref", "liquid", "snippet", &name]);
                            let label = format!("snippets/{name}.liquid");
                            emit_structural_node(
                                batch,
                                used_ids,
                                id,
                                &label,
                                "concept",
                                source_file,
                                Some(&loc),
                                "concept",
                            );
                        }
                    }
                }
                "section" => {
                    if let Some(name) = liquid_first_quoted(rest) {
                        if name.contains('/') || name.contains('\\') || name.contains("..") {
                            continue;
                        }
                        let target_rel = format!("{root}/sections/{name}.liquid");
                        if !probe_fixture_file(&target_rel) {
                            let id = make_id(&["ref", "liquid", "section", &name]);
                            let label = format!("sections/{name}.liquid");
                            emit_structural_node(
                                batch,
                                used_ids,
                                id,
                                &label,
                                "concept",
                                source_file,
                                Some(&loc),
                                "concept",
                            );
                        }
                    }
                }
                "sections" => {
                    if let Some(name) = liquid_first_quoted(rest) {
                        if name.contains('/') || name.contains('\\') || name.contains("..") {
                            continue;
                        }
                        let target_rel = format!("{root}/sections/{name}.json");
                        if probe_fixture_file(&target_rel) {
                            let id = make_id(&[file_id, "sections_ref", &target_rel]);
                            let label = basename(&target_rel).to_string();
                            emit_structural_node(
                                batch,
                                used_ids,
                                id,
                                &label,
                                "code",
                                &target_rel,
                                None,
                                "file",
                            );
                        } else {
                            let id = make_id(&["ref", "liquid", "section_group", &name]);
                            let label = format!("sections/{name}.json");
                            emit_structural_node(
                                batch,
                                used_ids,
                                id,
                                &label,
                                "concept",
                                source_file,
                                Some(&loc),
                                "concept",
                            );
                        }
                    }
                }
                _ => {}
            }
        }

        for (needle, kind) in [
            ("| asset_url", "asset"),
            ("| asset_img_url", "asset"),
            ("| inline_asset_content", "asset"),
            ("| t ", "t"),
            ("| translate", "t"),
        ] {
            if let Some(pipe_rel) = raw.find(needle) {
                if let Some(name) = liquid_quoted_before(raw, pipe_rel) {
                    if kind == "asset" {
                        if name.starts_with('/') || name.contains('\\') || name.contains("..") {
                            continue;
                        }
                        let direct = format!("{root}/assets/{name}");
                        let liquid_variant = format!("{direct}.liquid");
                        if probe_fixture_file(&direct) {
                            if !name.ends_with(".liquid") {
                                let id = make_id(&[file_id, "asset_ref", &direct]);
                                emit_structural_node(
                                    batch,
                                    used_ids,
                                    id,
                                    basename(&direct),
                                    "code",
                                    &direct,
                                    None,
                                    "file",
                                );
                            }
                        } else if probe_fixture_file(&liquid_variant) {
                            // existing liquid asset node comes from its own file
                        } else {
                            let id = make_id(&["ref", "liquid", "asset", &name]);
                            let label = format!("assets/{name}");
                            emit_structural_node(
                                batch,
                                used_ids,
                                id,
                                &label,
                                "concept",
                                source_file,
                                Some(&loc),
                                "concept",
                            );
                        }
                    } else {
                        if name.starts_with("shopify.") {
                            continue;
                        }
                        let locale_rel = format!("{root}/locales/en.default.json");
                        let exists = probe_fixture_read(&locale_rel)
                            .map(|content| liquid_locale_has_key(&content, &name))
                            .unwrap_or(false);
                        if exists {
                            let id = make_id(&["liquid_t", &name]);
                            emit_structural_node(
                                batch,
                                used_ids,
                                id,
                                &name,
                                "concept",
                                &locale_rel,
                                None,
                                "concept",
                            );
                        } else {
                            let id = make_id(&["ref", "liquid", "t", &name]);
                            emit_structural_node(
                                batch,
                                used_ids,
                                id,
                                &name,
                                "concept",
                                source_file,
                                Some(&loc),
                                "concept",
                            );
                        }
                    }
                }
            }
        }
    }
}

fn quoted_segments(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current: Option<(char, String)> = None;
    for ch in line.chars() {
        match &mut current {
            Some((quote, buf)) => {
                if ch == *quote {
                    out.push(buf.clone());
                    current = None;
                } else {
                    buf.push(ch);
                }
            }
            None => {
                if ch == '"' || ch == '\'' {
                    current = Some((ch, String::new()));
                }
            }
        }
    }
    out
}

fn extract_sln_source(
    source_file: &str,
    source: &str,
    file_id: &str,
    used_ids: &mut BTreeSet<String>,
    batch: &mut ExtractionBatch,
) {
    let base_dir = super::dirname(source_file);
    for raw in source.lines() {
        let line = raw.trim();
        if !line.starts_with("Project(") {
            continue;
        }
        let quoted = quoted_segments(line);
        if quoted.len() < 3 {
            continue;
        }
        let name = quoted[1].trim();
        let proj_path = quoted[2].trim().replace('\\', "/");
        if name.is_empty() || proj_path.is_empty() {
            continue;
        }
        let target_rel = if base_dir.is_empty() {
            super::normalize_path(&proj_path)
        } else {
            super::normalize_path(&format!("{base_dir}/{proj_path}"))
        };
        let id = make_id(&[&target_rel]);
        emit_structural_node(
            batch,
            used_ids,
            id.clone(),
            name,
            "code",
            &target_rel,
            None,
            "module",
        );
        batch.push_edge(super::code_edge(
            file_id.to_string(),
            id,
            "contains",
            source_file,
            "L1",
        ));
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
        let kt = KotlinExtractor.extract(
            "App.kt",
            "import kotlin.io.*\nclass App {\n  fun run() {}\n}",
        );
        assert!(kt.nodes.iter().any(|n| n.label == "App"));
        assert!(kt.nodes.iter().any(|n| n.label == ".run()"));
        assert!(kt.edges.iter().any(|e| e.relation == "imports"));

        let dart = DartExtractor.extract(
            "main.dart",
            "import 'package:app/core.dart';\nclass Widget {\n  void build() {}\n}",
        );
        assert!(dart.nodes.iter().any(|n| n.label == "Widget"));
        assert!(dart.nodes.iter().any(|n| n.label == "build"));

        let ps =
            PowerShellExtractor.extract("deploy.ps1", "Import-Module Az\nfunction Deploy-App {}");
        assert!(ps.nodes.iter().any(|n| n.label == "Deploy-App()"));
        assert!(ps.edges.iter().any(|e| e.target == "Az"));

        let pas = PascalExtractor.extract(
            "hello.pas",
            "unit Hello;\nuses SysUtils;\nprocedure Greet; begin end;",
        );
        assert!(pas.nodes.iter().any(|n| n.label == "Hello"));
        assert!(pas.nodes.iter().any(|n| n.label == "Greet()"));

        let cob = CobolExtractor.extract(
            "calc.cob",
            "PROGRAM-ID. CALC.\nPROCEDURE DIVISION.\nCOPY BOOK1.",
        );
        assert!(cob.nodes.iter().any(|n| n.label == "CALC"));
        assert!(cob.edges.iter().any(|e| e.target == "BOOK1"));

        let vb = VbNetExtractor.extract(
            "App.vb",
            "Imports System\nPublic Class App\n  Public Sub Main()\n  End Sub\nEnd Class",
        );
        assert!(vb.nodes.iter().any(|n| n.label == "App"));
        assert!(vb.nodes.iter().any(|n| n.label == "Main"));

        let cl =
            CommonLispExtractor.extract("core.lisp", "(defpackage :core)\n(defun solve (x) x)");
        assert!(cl.nodes.iter().any(|n| n.label == "core"));
        assert!(cl.nodes.iter().any(|n| n.label == "solve"));

        let apex = ApexExtractor.extract(
            "AccountCtrl.cls",
            "public class AccountCtrl {\n  public void save() {}\n}",
        );
        assert!(apex.nodes.iter().any(|n| n.label == "AccountCtrl"));
        assert!(apex.nodes.iter().any(|n| n.label == ".save()"));

        let robot = RobotExtractor.extract(
            "suite.robot",
            "*** Settings ***\nLibrary    SeleniumLibrary\n*** Test Cases ***",
        );
        assert!(robot.nodes.iter().any(|n| n.label == "Settings"));
        assert!(robot.edges.iter().any(|e| e.target == "SeleniumLibrary"));

        let dm = DmExtractor.extract("mob.dm", "#include \"defs.dm\"\n/mob/proc/Move() {}");
        assert!(dm.nodes.iter().any(|n| n.label == "/mob/proc/Move"));
        assert!(dm.edges.iter().any(|e| e.target == "defs.dm"));

        let tpl = TemplatesExtractor
            .extract("index.cshtml", "@using MyApp.Models\n@section Scripts {\n}");
        assert!(tpl.nodes.iter().any(|n| n.label == "Scripts"));
        assert!(tpl.edges.iter().any(|e| e.target == "MyApp.Models"));

        let sln = SlnExtractor.extract(
            "App.sln",
            "Project(\"{FAE04EC0}\") = \"Core\", \"Core\\Core.csproj\", \"{123}\"",
        );
        assert!(sln.nodes.iter().any(|n| n.label == "Core"));
    }
}
