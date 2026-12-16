//! `gfy`: native host wrapper around `gfy-core` and `gfy-parse`.

mod config;
mod demo;
mod github;
mod host_std;
mod report;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use gfy_core::abi::HostAbi;
use gfy_core::analyze;
use gfy_core::arena::GraphArena;
use gfy_core::cluster;
use gfy_core::codec;
use gfy_core::ir::{ExtractionBatch, RawEdge, RawHyperedge, RawMetadata, RawNode, RawValue};
use gfy_core::merge;
use gfy_core::query;
use gfy_core::resolve;

fn main() -> ExitCode {
    let host = host_std::StdHost::new(".");
    let _ = host.now_ms();
    if let Err(err) = config::init() {
        eprintln!("configuration error: {err}");
        return ExitCode::from(2);
    }

    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("verify-oracle") => {
            if args.len() != 3 {
                eprintln!("usage: gfy verify-oracle <extractions.json> <graph.json>");
                return ExitCode::from(2);
            }
            match verify_oracle(&args[1], &args[2]) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("verify-oracle failed: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("build") => {
            let (repo_dir, out_dir) = match parse_repo_out_args("build", &args[1..]) {
                Ok(parsed) => parsed,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::from(2);
                }
            };
            match build(repo_dir, &out_dir) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("build failed: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("update") => {
            let (repo_dir, out_dir) = match parse_repo_out_args("update", &args[1..]) {
                Ok(parsed) => parsed,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::from(2);
                }
            };
            match update(repo_dir, &out_dir) {
                Ok(_) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("update failed: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("merge") => {
            let parsed = match parse_merge_args(&args[1..]) {
                Ok(parsed) => parsed,
                Err(err) => {
                    eprintln!("{err}\nusage: gfy merge <repo1>=<graph1.bin> [<repo2>=<graph2.bin> ...] --out <out_dir>");
                    return ExitCode::from(2);
                }
            };
            match cmd_merge(parsed) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("merge failed: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("build-github") => match github::cmd_build_github(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("build-github failed: {err}");
                ExitCode::FAILURE
            }
        },
        Some("github-refs") => match github::cmd_github_refs(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("github-refs failed: {err}");
                ExitCode::FAILURE
            }
        },
        Some("fetch-github") => match github::cmd_fetch_github(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("fetch-github failed: {err}");
                ExitCode::FAILURE
            }
        },
        Some("verify") => match github::cmd_verify(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("verify failed: {err}");
                ExitCode::FAILURE
            }
        },
        Some("traverse") => match github::cmd_traverse(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("traverse failed: {err}");
                ExitCode::FAILURE
            }
        },
        Some("demo") => match demo::cmd_demo(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("demo failed: {err}");
                ExitCode::FAILURE
            }
        },
        Some("query") => run_query_cli(&args[1..]),
        Some("path") => {
            if args.len() != 4 {
                eprintln!("usage: gfy path <graph.bin> <src> <dst>");
                return ExitCode::from(2);
            }
            match cmd_path(&args[1], &args[2], &args[3]) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("path failed: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("explain") => {
            if args.len() != 3 {
                eprintln!("usage: gfy explain <graph.bin> <node>");
                return ExitCode::from(2);
            }
            match cmd_explain(&args[1], &args[2]) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("explain failed: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("export") => {
            if args.len() != 3 {
                eprintln!("usage: gfy export <graph.bin> <out.json>");
                return ExitCode::from(2);
            }
            match cmd_export(&args[1], &args[2]) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("export failed: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        Some(other) => {
            eprintln!("unknown subcommand: {other}\n{}", usage_text());
            ExitCode::from(2)
        }
        None => {
            eprintln!("{}", usage_text());
            ExitCode::from(2)
        }
    }
}

// ---------------------------------------------------------------------------
// Extraction DTOs (serde lives in the CLI host; gfy-core stays no_std).
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize)]
struct ExtractionBatchDto {
    #[serde(default)]
    nodes: Vec<RawNodeDto>,
    #[serde(default)]
    edges: Vec<RawEdgeDto>,
    #[serde(default)]
    hyperedges: Vec<RawHyperedgeDto>,
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct RawNodeDto {
    #[serde(default)]
    id: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    file_type: String,
    #[serde(default)]
    source_file: String,
    #[serde(default)]
    source_location: Option<String>,
    #[serde(default, rename = "_origin")]
    origin: Option<String>,
    #[serde(default, rename = "type")]
    node_type: Option<String>,
    #[serde(default)]
    metadata: Option<BTreeMap<String, Value>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct RawEdgeDto {
    #[serde(default)]
    source: String,
    #[serde(default)]
    target: String,
    #[serde(default)]
    relation: String,
    #[serde(default)]
    confidence: String,
    #[serde(default)]
    source_file: String,
    #[serde(default)]
    source_location: Option<String>,
    #[serde(default, rename = "_origin")]
    origin: Option<String>,
    #[serde(default)]
    weight: Option<f32>,
    #[serde(default)]
    context: Option<String>,
    #[serde(default)]
    also_seen: Vec<Value>,
    #[serde(default)]
    confidence_score: Option<f32>,
    #[serde(default)]
    type_only: bool,
    #[serde(default)]
    deferred: bool,
    #[serde(default)]
    metadata: Option<BTreeMap<String, Value>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct RawHyperedgeDto {
    #[serde(default)]
    id: Option<String>,
    #[serde(default, alias = "members", alias = "node_ids")]
    nodes: Vec<String>,
    #[serde(default)]
    relation: Option<String>,
    #[serde(default)]
    confidence: Option<String>,
    #[serde(default)]
    source_file: Option<String>,
    #[serde(default)]
    source_location: Option<String>,
    #[serde(default, rename = "_origin")]
    origin: Option<String>,
    #[serde(default)]
    metadata: Option<BTreeMap<String, Value>>,
}

fn convert_value(value: Value) -> RawValue {
    match value {
        Value::Null => RawValue::Null,
        Value::Bool(v) => RawValue::Bool(v),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                RawValue::Int(i)
            } else if let Some(f) = n.as_f64() {
                RawValue::Float(f)
            } else {
                RawValue::Null
            }
        }
        Value::String(s) => RawValue::String(s),
        Value::Array(items) => RawValue::List(items.into_iter().map(convert_value).collect()),
        Value::Object(map) => RawValue::Object(
            map.into_iter()
                .map(|(k, v)| (k, convert_value(v)))
                .collect(),
        ),
    }
}

fn convert_metadata(metadata: Option<BTreeMap<String, Value>>) -> Option<RawMetadata> {
    metadata.map(|map| {
        map.into_iter()
            .map(|(k, v)| (k, convert_value(v)))
            .collect()
    })
}

fn raw_value_to_json(value: &RawValue) -> Value {
    match value {
        RawValue::Null => Value::Null,
        RawValue::Bool(v) => Value::Bool(*v),
        RawValue::Int(i) => Value::Number(serde_json::Number::from(*i)),
        RawValue::Float(f) => serde_json::Number::from_f64(*f)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        RawValue::String(s) => Value::String(s.clone()),
        RawValue::List(items) => Value::Array(items.iter().map(raw_value_to_json).collect()),
        RawValue::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), raw_value_to_json(v)))
                .collect(),
        ),
    }
}

fn raw_metadata_to_json(metadata: Option<&RawMetadata>) -> Option<BTreeMap<String, Value>> {
    metadata.map(|map| {
        map.iter()
            .map(|(k, v)| (k.clone(), raw_value_to_json(v)))
            .collect()
    })
}

impl From<&RawNode> for RawNodeDto {
    fn from(node: &RawNode) -> Self {
        RawNodeDto {
            id: node.id.clone(),
            label: node.label.clone(),
            file_type: node.file_type.clone(),
            source_file: node.source_file.clone(),
            source_location: node.source_location.clone(),
            origin: node.origin.clone(),
            node_type: node.node_type.clone(),
            metadata: raw_metadata_to_json(node.metadata.as_ref()),
        }
    }
}

impl From<&RawEdge> for RawEdgeDto {
    fn from(edge: &RawEdge) -> Self {
        RawEdgeDto {
            source: edge.source.clone(),
            target: edge.target.clone(),
            relation: edge.relation.clone(),
            confidence: edge.confidence.clone(),
            source_file: edge.source_file.clone(),
            source_location: edge.source_location.clone(),
            origin: edge.origin.clone(),
            weight: edge.weight,
            context: edge.context.clone(),
            also_seen: edge.also_seen.iter().cloned().map(Value::String).collect(),
            confidence_score: edge.confidence_score,
            type_only: edge.type_only,
            deferred: edge.deferred,
            metadata: raw_metadata_to_json(edge.metadata.as_ref()),
        }
    }
}

impl From<&RawHyperedge> for RawHyperedgeDto {
    fn from(hyperedge: &RawHyperedge) -> Self {
        RawHyperedgeDto {
            id: hyperedge.id.clone(),
            nodes: hyperedge.nodes.clone(),
            relation: hyperedge.relation.clone(),
            confidence: hyperedge.confidence.clone(),
            source_file: hyperedge.source_file.clone(),
            source_location: hyperedge.source_location.clone(),
            origin: hyperedge.origin.clone(),
            metadata: raw_metadata_to_json(hyperedge.metadata.as_ref()),
        }
    }
}

impl From<&ExtractionBatch> for ExtractionBatchDto {
    fn from(batch: &ExtractionBatch) -> Self {
        ExtractionBatchDto {
            nodes: batch.nodes.iter().map(RawNodeDto::from).collect(),
            edges: batch.edges.iter().map(RawEdgeDto::from).collect(),
            hyperedges: batch.hyperedges.iter().map(RawHyperedgeDto::from).collect(),
            input_tokens: batch.input_tokens,
            output_tokens: batch.output_tokens,
        }
    }
}

impl From<RawNodeDto> for RawNode {
    fn from(dto: RawNodeDto) -> Self {
        RawNode {
            id: dto.id,
            label: dto.label,
            file_type: dto.file_type,
            source_file: dto.source_file,
            source_location: dto.source_location,
            origin: dto.origin,
            node_type: dto.node_type,
            metadata: convert_metadata(dto.metadata),
        }
    }
}

impl From<RawEdgeDto> for RawEdge {
    fn from(dto: RawEdgeDto) -> Self {
        RawEdge {
            source: dto.source,
            target: dto.target,
            relation: dto.relation,
            confidence: dto.confidence,
            source_file: dto.source_file,
            source_location: dto.source_location,
            origin: dto.origin,
            weight: dto.weight,
            context: dto.context,
            also_seen: dto
                .also_seen
                .into_iter()
                .map(|value| match value {
                    Value::String(s) => s,
                    Value::Object(map) => {
                        match map.get("source_location").and_then(Value::as_str) {
                            Some(location) => location.to_string(),
                            None => Value::Object(map).to_string(),
                        }
                    }
                    other => other.to_string(),
                })
                .collect(),
            confidence_score: dto.confidence_score,
            type_only: dto.type_only,
            deferred: dto.deferred,
            metadata: convert_metadata(dto.metadata),
        }
    }
}

impl From<RawHyperedgeDto> for RawHyperedge {
    fn from(dto: RawHyperedgeDto) -> Self {
        RawHyperedge {
            id: dto.id,
            nodes: dto.nodes,
            relation: dto.relation,
            confidence: dto.confidence,
            source_file: dto.source_file,
            source_location: dto.source_location,
            origin: dto.origin,
            metadata: convert_metadata(dto.metadata),
        }
    }
}

impl From<ExtractionBatchDto> for ExtractionBatch {
    fn from(dto: ExtractionBatchDto) -> Self {
        ExtractionBatch {
            nodes: dto.nodes.into_iter().map(RawNode::from).collect(),
            edges: dto.edges.into_iter().map(RawEdge::from).collect(),
            hyperedges: dto.hyperedges.into_iter().map(RawHyperedge::from).collect(),
            input_tokens: dto.input_tokens,
            output_tokens: dto.output_tokens,
        }
    }
}

// ---------------------------------------------------------------------------
// Oracle graph DTOs.
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct OracleGraphDto {
    #[serde(default)]
    nodes: Vec<OracleNodeDto>,
    #[serde(default)]
    links: Vec<OracleLinkDto>,
}

#[derive(Debug, Deserialize)]
struct OracleNodeDto {
    #[serde(default)]
    id: String,
}

#[derive(Debug, Deserialize)]
struct OracleLinkDto {
    #[serde(default)]
    source: String,
    #[serde(default)]
    target: String,
    #[serde(default)]
    relation: String,
}

// ---------------------------------------------------------------------------
// build & update commands.
// ---------------------------------------------------------------------------

const SKIP_DIRS: &[&str] = &[
    ".git",
    "target",
    ".venv",
    "node_modules",
    "__pycache__",
    "dist",
    "build",
];

fn parse_repo_out_args<'a>(subcmd: &str, rest: &'a [String]) -> Result<(&'a str, String), String> {
    let usage = format!("usage: gfy {subcmd} <repo_dir> [--out <out_dir>]");
    let mut repo_dir: Option<&str> = None;
    let mut out_dir: Option<&str> = None;
    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].as_str();
        if arg == "--out" {
            if i + 1 >= rest.len() {
                return Err(usage);
            }
            if out_dir.is_some() {
                return Err("duplicate --out option".to_string());
            }
            out_dir = Some(rest[i + 1].as_str());
            i += 2;
        } else if arg.starts_with("--") {
            return Err(format!("unknown option: {arg}"));
        } else if repo_dir.is_none() {
            repo_dir = Some(arg);
            i += 1;
        } else {
            return Err(usage);
        }
    }
    let repo_dir = repo_dir.ok_or(usage)?;
    let out_dir = out_dir
        .map(str::to_string)
        .unwrap_or_else(|| config::get().build_out_dir.clone());
    Ok((repo_dir, out_dir))
}

fn hash_content(bytes: &[u8]) -> String {
    const FNV_OFFSET_BASIS: u128 = 0x6c62272e07bb014262b821756295c58d;
    const FNV_PRIME: u128 = 0x0000000001000000000000000000013b;
    let mut hash = FNV_OFFSET_BASIS;
    for &b in bytes {
        hash ^= b as u128;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    format!("fnv1a128:{hash:032x}")
}

fn merge_batches(cache: &BTreeMap<String, ExtractionBatch>) -> ExtractionBatch {
    let mut merged = ExtractionBatch::new();
    for extracted in cache.values() {
        merged.nodes.extend(extracted.nodes.iter().cloned());
        merged.edges.extend(extracted.edges.iter().cloned());
        merged
            .hyperedges
            .extend(extracted.hyperedges.iter().cloned());
        merged.input_tokens += extracted.input_tokens;
        merged.output_tokens += extracted.output_tokens;
    }
    merged
}

struct OutputPaths {
    bin_path: PathBuf,
    json_path: PathBuf,
    manifest_path: PathBuf,
    cache_path: PathBuf,
    report_path: PathBuf,
}

fn repo_display_name(repo_dir: &str) -> String {
    let path = Path::new(repo_dir);
    if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
        if !name.is_empty() && name != "." && name != ".." {
            return name.to_string();
        }
    }
    if let Ok(canon) = fs::canonicalize(path) {
        if let Some(name) = canon.file_name().and_then(|s| s.to_str()) {
            if !name.is_empty() {
                return name.to_string();
            }
        }
    }
    repo_dir.to_string()
}

fn default_worker_threads() -> usize {
    thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

fn extract_files_parallel(
    files: &[(String, PathBuf)],
) -> Result<Vec<(String, String, ExtractionBatch)>, String> {
    extract_files_parallel_with_threads(files, default_worker_threads())
}

fn extract_files_parallel_with_threads(
    files: &[(String, PathBuf)],
    threads: usize,
) -> Result<Vec<(String, String, ExtractionBatch)>, String> {
    if files.is_empty() {
        return Ok(Vec::new());
    }

    let worker_count = threads.max(1).min(files.len());
    if worker_count == 1 {
        let mut results = Vec::with_capacity(files.len());
        for (rel_path, path) in files {
            let source = fs::read_to_string(path)
                .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
            let hash = hash_content(source.as_bytes());
            let extracted = gfy_parse::extract_file(rel_path, &source);
            results.push((rel_path.clone(), hash, extracted));
        }
        results.sort_by(|a, b| a.0.cmp(&b.0));
        return Ok(results);
    }

    let chunk_size = files.len().div_ceil(worker_count);
    let mut results = Vec::with_capacity(files.len());

    thread::scope(|scope| -> Result<(), String> {
        let mut handles = Vec::with_capacity(worker_count);
        for chunk in files.chunks(chunk_size) {
            handles.push(scope.spawn(
                move || -> Result<Vec<(String, String, ExtractionBatch)>, String> {
                    let mut local = Vec::with_capacity(chunk.len());
                    for (rel_path, path) in chunk {
                        let source = fs::read_to_string(path)
                            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
                        let hash = hash_content(source.as_bytes());
                        let extracted = gfy_parse::extract_file(rel_path, &source);
                        local.push((rel_path.clone(), hash, extracted));
                    }
                    Ok(local)
                },
            ));
        }

        for handle in handles {
            let chunk_res = handle
                .join()
                .map_err(|_| "extraction worker thread panicked".to_string())??;
            results.extend(chunk_res);
        }
        Ok(())
    })?;

    results.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(results)
}

fn extract_sources_parallel(
    items: &[(String, String, String)],
    threads: usize,
) -> Result<Vec<(String, String, ExtractionBatch)>, String> {
    if items.is_empty() {
        return Ok(Vec::new());
    }

    let worker_count = threads.max(1).min(items.len());
    if worker_count == 1 {
        let mut results = Vec::with_capacity(items.len());
        for (rel_path, hash, source) in items {
            let extracted = gfy_parse::extract_file(rel_path, source);
            results.push((rel_path.clone(), hash.clone(), extracted));
        }
        results.sort_by(|a, b| a.0.cmp(&b.0));
        return Ok(results);
    }

    let chunk_size = items.len().div_ceil(worker_count);
    let mut results = Vec::with_capacity(items.len());

    thread::scope(|scope| -> Result<(), String> {
        let mut handles = Vec::with_capacity(worker_count);
        for chunk in items.chunks(chunk_size) {
            handles.push(scope.spawn(move || {
                let mut local = Vec::with_capacity(chunk.len());
                for (rel_path, hash, source) in chunk {
                    let extracted = gfy_parse::extract_file(rel_path, source);
                    local.push((rel_path.clone(), hash.clone(), extracted));
                }
                local
            }));
        }

        for handle in handles {
            let chunk_res = handle
                .join()
                .map_err(|_| "extraction worker thread panicked".to_string())?;
            results.extend(chunk_res);
        }
        Ok(())
    })?;

    results.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(results)
}

fn write_outputs(
    out_dir: &str,
    repo_name: &str,
    arena: &GraphArena,
    manifest: &BTreeMap<String, String>,
    cache: &BTreeMap<String, ExtractionBatch>,
) -> Result<OutputPaths, String> {
    fs::create_dir_all(out_dir).map_err(|e| format!("failed to create {out_dir}: {e}"))?;
    let out_path = Path::new(out_dir);
    let bin_path = out_path.join("graph.bin");
    let json_path = out_path.join("graph.json");
    let manifest_path = out_path.join("manifest.json");
    let cache_path = out_path.join("extractions-cache.json");
    let report_path = out_path.join("GRAPH_REPORT.md");

    fs::write(&bin_path, codec::encode(arena))
        .map_err(|e| format!("failed to write {}: {e}", bin_path.display()))?;
    fs::write(&json_path, codec::emit_graph_json(arena))
        .map_err(|e| format!("failed to write {}: {e}", json_path.display()))?;

    let manifest_json = serde_json::to_string_pretty(manifest)
        .map_err(|e| format!("failed to serialize manifest: {e}"))?;
    fs::write(&manifest_path, manifest_json)
        .map_err(|e| format!("failed to write {}: {e}", manifest_path.display()))?;

    let cache_dto: BTreeMap<&String, ExtractionBatchDto> = cache
        .iter()
        .map(|(k, v)| (k, ExtractionBatchDto::from(v)))
        .collect();
    let cache_json = serde_json::to_string_pretty(&cache_dto)
        .map_err(|e| format!("failed to serialize extractions cache: {e}"))?;
    fs::write(&cache_path, cache_json)
        .map_err(|e| format!("failed to write {}: {e}", cache_path.display()))?;

    let report_md = report::generate_report(repo_name, arena);
    fs::write(&report_path, report_md)
        .map_err(|e| format!("failed to write {}: {e}", report_path.display()))?;

    Ok(OutputPaths {
        bin_path,
        json_path,
        manifest_path,
        cache_path,
        report_path,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UpdateStats {
    total_files: usize,
    reused_files: usize,
    reparsed_files: usize,
    removed_files: usize,
    nodes: usize,
    edges: usize,
    communities: usize,
}

fn build(repo_dir: &str, out_dir: &str) -> Result<(), String> {
    build_named(repo_dir, out_dir, None, true)
}

fn build_named(
    repo_dir: &str,
    out_dir: &str,
    repo_name_override: Option<&str>,
    announce: bool,
) -> Result<(), String> {
    let started = Instant::now();
    let repo_path = Path::new(repo_dir);
    if !repo_path.is_dir() {
        return Err(format!("{repo_dir} is not a directory"));
    }

    let mut files: Vec<(String, PathBuf)> = Vec::new();
    walk_dir(repo_path, repo_path, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let extracted_files = extract_files_parallel(&files)?;
    let mut manifest: BTreeMap<String, String> = BTreeMap::new();
    let mut cache: BTreeMap<String, ExtractionBatch> = BTreeMap::new();
    for (rel_path, hash, extracted) in extracted_files {
        manifest.insert(rel_path.clone(), hash);
        cache.insert(rel_path, extracted);
    }
    let file_count = files.len();
    let batch = merge_batches(&cache);

    let mut arena = GraphArena::new();
    let resolve_report = resolve::resolve_into(&mut arena, &batch);
    let cluster_result = cluster::cluster(&mut arena, 0);
    let god_nodes = analyze::god_nodes(&arena, 10);
    let bridge_count = analyze::all_bridge_edges(&arena).len();

    let repo_name = repo_name_override
        .map(str::to_string)
        .unwrap_or_else(|| repo_display_name(repo_dir));
    let outputs = write_outputs(out_dir, &repo_name, &arena, &manifest, &cache)?;

    if announce {
        let elapsed = started.elapsed();
        println!("Graphify build complete");
        println!("========================");
        println!("Repository: {repo_dir}");
        println!("Files:      {file_count}");
        println!(
            "Extracted:  {} nodes, {} edges, {} hyperedges",
            batch.nodes.len(),
            batch.edges.len(),
            batch.hyperedges.len()
        );
        println!(
            "Resolved:   +{} nodes, {} merged, +{} edges ({} merged, {} skipped)",
            resolve_report.nodes_added,
            resolve_report.nodes_merged,
            resolve_report.edges_added,
            resolve_report.edges_merged,
            resolve_report.edges_skipped
        );
        println!(
            "Clustered:  {} communities (modularity {:.4}); {} bridge edges; top god node: {}",
            cluster_result.community_count,
            cluster_result.modularity_after,
            bridge_count,
            god_nodes
                .first()
                .map(|g| format!("{} ({})", g.key, g.degree))
                .unwrap_or_else(|| "none".to_string())
        );
        println!(
            "Output:     {}, {}, {}, {}, {}",
            outputs.bin_path.display(),
            outputs.json_path.display(),
            outputs.manifest_path.display(),
            outputs.cache_path.display(),
            outputs.report_path.display()
        );
        println!(
            "Nodes: {}  Edges: {}  Communities: {}  Elapsed: {:.3}s",
            arena.nodes.len(),
            arena.edges.len(),
            cluster_result.community_count,
            elapsed.as_secs_f64()
        );
    }
    Ok(())
}

fn update(repo_dir: &str, out_dir: &str) -> Result<UpdateStats, String> {
    let started = Instant::now();
    let repo_path = Path::new(repo_dir);
    if !repo_path.is_dir() {
        return Err(format!("{repo_dir} is not a directory"));
    }

    let manifest_path = Path::new(out_dir).join("manifest.json");
    let cache_path = Path::new(out_dir).join("extractions-cache.json");

    let (old_manifest, mut old_cache): (
        BTreeMap<String, String>,
        BTreeMap<String, ExtractionBatch>,
    ) = if manifest_path.exists() && cache_path.exists() {
        let manifest_bytes = fs::read(&manifest_path)
            .map_err(|e| format!("failed to read {}: {e}", manifest_path.display()))?;
        let manifest: BTreeMap<String, String> = serde_json::from_slice(&manifest_bytes)
            .map_err(|e| format!("failed to parse {}: {e}", manifest_path.display()))?;

        let cache_bytes = fs::read(&cache_path)
            .map_err(|e| format!("failed to read {}: {e}", cache_path.display()))?;
        let cache_dto: BTreeMap<String, ExtractionBatchDto> = serde_json::from_slice(&cache_bytes)
            .map_err(|e| format!("failed to parse {}: {e}", cache_path.display()))?;
        let cache = cache_dto
            .into_iter()
            .map(|(k, v)| (k, ExtractionBatch::from(v)))
            .collect();
        (manifest, cache)
    } else {
        println!("Cache missing in {out_dir}; falling back to full build.");
        (BTreeMap::new(), BTreeMap::new())
    };

    let mut files: Vec<(String, PathBuf)> = Vec::new();
    walk_dir(repo_path, repo_path, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut new_manifest: BTreeMap<String, String> = BTreeMap::new();
    let mut new_cache: BTreeMap<String, ExtractionBatch> = BTreeMap::new();
    let mut to_reparse: Vec<(String, String, String)> = Vec::new();
    let mut reused_files = 0usize;

    for (rel_path, path) in &files {
        let source = fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let hash = hash_content(source.as_bytes());
        if old_manifest.get(rel_path) == Some(&hash) {
            if let Some(cached) = old_cache.remove(rel_path) {
                new_manifest.insert(rel_path.clone(), hash);
                new_cache.insert(rel_path.clone(), cached);
                reused_files += 1;
                continue;
            }
        }
        to_reparse.push((rel_path.clone(), hash, source));
    }

    let reparsed_files = to_reparse.len();
    let reparsed = extract_sources_parallel(&to_reparse, default_worker_threads())?;
    for (rel_path, hash, extracted) in reparsed {
        new_manifest.insert(rel_path.clone(), hash);
        new_cache.insert(rel_path, extracted);
    }

    let removed_files = old_manifest
        .keys()
        .filter(|path| !new_manifest.contains_key(*path))
        .count();

    let batch = merge_batches(&new_cache);

    let mut arena = GraphArena::new();
    let resolve_report = resolve::resolve_into(&mut arena, &batch);
    let cluster_result = cluster::cluster(&mut arena, 0);
    let god_nodes = analyze::god_nodes(&arena, 10);
    let bridge_count = analyze::all_bridge_edges(&arena).len();

    let repo_name = repo_display_name(repo_dir);
    let outputs = write_outputs(out_dir, &repo_name, &arena, &new_manifest, &new_cache)?;

    let elapsed = started.elapsed();
    println!("Graphify update complete");
    println!("========================");
    println!("Repository: {repo_dir}");
    println!(
        "Files:      {} ({} reused from cache, {} re-parsed, {} removed)",
        files.len(),
        reused_files,
        reparsed_files,
        removed_files
    );
    println!(
        "Extracted:  {} nodes, {} edges, {} hyperedges",
        batch.nodes.len(),
        batch.edges.len(),
        batch.hyperedges.len()
    );
    println!(
        "Resolved:   +{} nodes, {} merged, +{} edges ({} merged, {} skipped)",
        resolve_report.nodes_added,
        resolve_report.nodes_merged,
        resolve_report.edges_added,
        resolve_report.edges_merged,
        resolve_report.edges_skipped
    );
    println!(
        "Clustered:  {} communities (modularity {:.4}); {} bridge edges; top god node: {}",
        cluster_result.community_count,
        cluster_result.modularity_after,
        bridge_count,
        god_nodes
            .first()
            .map(|g| format!("{} ({})", g.key, g.degree))
            .unwrap_or_else(|| "none".to_string())
    );
    println!(
        "Output:     {}, {}, {}, {}, {}",
        outputs.bin_path.display(),
        outputs.json_path.display(),
        outputs.manifest_path.display(),
        outputs.cache_path.display(),
        outputs.report_path.display()
    );
    println!(
        "Nodes: {}  Edges: {}  Communities: {}  Elapsed: {:.3}s",
        arena.nodes.len(),
        arena.edges.len(),
        cluster_result.community_count,
        elapsed.as_secs_f64()
    );

    Ok(UpdateStats {
        total_files: files.len(),
        reused_files,
        reparsed_files,
        removed_files,
        nodes: arena.nodes.len(),
        edges: arena.edges.len(),
        communities: cluster_result.community_count,
    })
}

fn walk_dir(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("failed to read directory {}: {e}", dir.display()))?;
    let mut entries: Vec<_> = entries
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("failed to read directory {}: {e}", dir.display()))?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|e| format!("failed to stat {}: {e}", path.display()))?;
        if file_type.is_dir() {
            let name = entry.file_name();
            if SKIP_DIRS
                .iter()
                .any(|skip| name == std::ffi::OsStr::new(skip))
            {
                continue;
            }
            walk_dir(root, &path, out)?;
        } else if file_type.is_file() {
            let rel_path = path
                .strip_prefix(root)
                .map_err(|e| format!("failed to relativize {}: {e}", path.display()))?;
            let rel = rel_path
                .components()
                .map(|component| component.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            if gfy_parse::supports_path(&rel) {
                out.push((rel, path));
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// verify-oracle command.
// ---------------------------------------------------------------------------

fn verify_oracle(extractions_path: &str, graph_path: &str) -> Result<(), String> {
    let extractions_bytes = fs::read(extractions_path)
        .map_err(|e| format!("failed to read {extractions_path}: {e}"))?;
    let batch_dto: ExtractionBatchDto = serde_json::from_slice(&extractions_bytes)
        .map_err(|e| format!("failed to parse {extractions_path}: {e}"))?;
    let batch: ExtractionBatch = batch_dto.into();

    let graph_bytes =
        fs::read(graph_path).map_err(|e| format!("failed to read {graph_path}: {e}"))?;
    let oracle: OracleGraphDto = serde_json::from_slice(&graph_bytes)
        .map_err(|e| format!("failed to parse {graph_path}: {e}"))?;

    // Run the core pipeline: resolve -> cluster -> analyze.
    let mut arena = GraphArena::new();
    let resolve_report = resolve::resolve_into(&mut arena, &batch);
    let cluster_result = cluster::cluster(&mut arena, 0);
    let our_gods = analyze::god_nodes(&arena, 10);

    // Node sets.
    let mut our_nodes: BTreeSet<String> = BTreeSet::new();
    for node in arena.nodes.iter() {
        if let Some(key) = arena.resolve(node.key) {
            our_nodes.insert(key.to_string());
        }
    }
    let oracle_nodes: BTreeSet<String> = oracle
        .nodes
        .iter()
        .map(|n| n.id.clone())
        .filter(|id| !id.is_empty())
        .collect();

    let node_matched = our_nodes.intersection(&oracle_nodes).count();
    let node_missing = oracle_nodes.difference(&our_nodes).count();
    let node_extra = our_nodes.difference(&oracle_nodes).count();

    // Edge sets. Canonicalize relation names so e.g. `contains` and `defines`
    // compare equal after the arena's semantic relation mapping.
    let mut our_edges: BTreeSet<(String, String, String)> = BTreeSet::new();
    for edge in arena.edges.iter() {
        let (Some(src), Some(dst)) = (arena.node(edge.src), arena.node(edge.dst)) else {
            continue;
        };
        let (Some(src_key), Some(dst_key)) = (arena.resolve(src.key), arena.resolve(dst.key))
        else {
            continue;
        };
        our_edges.insert((
            src_key.to_string(),
            dst_key.to_string(),
            edge.relation.as_str().to_string(),
        ));
    }
    let oracle_edges: BTreeSet<(String, String, String)> = oracle
        .links
        .iter()
        .map(|e| {
            (
                e.source.clone(),
                e.target.clone(),
                resolve::map_relation(&e.relation).as_str().to_string(),
            )
        })
        .collect();

    let edge_matched = our_edges.intersection(&oracle_edges).count();
    let edge_missing = oracle_edges.difference(&our_edges).count();
    let edge_extra = our_edges.difference(&oracle_edges).count();

    // Oracle top-10 god nodes by total incident degree from link endpoints.
    let mut oracle_degree: BTreeMap<&str, usize> = BTreeMap::new();
    for link in &oracle.links {
        *oracle_degree.entry(link.source.as_str()).or_insert(0) += 1;
        *oracle_degree.entry(link.target.as_str()).or_insert(0) += 1;
    }
    let mut oracle_ranked: Vec<(&str, usize)> = oracle_degree.into_iter().collect();
    oracle_ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    let oracle_gods: Vec<&str> = oracle_ranked
        .into_iter()
        .take(10)
        .map(|(key, _)| key)
        .collect();

    let our_god_keys: BTreeSet<&str> = our_gods.iter().map(|g| g.key.as_str()).collect();
    let oracle_god_set: BTreeSet<&str> = oracle_gods.iter().copied().collect();
    let god_overlap = our_god_keys.intersection(&oracle_god_set).count();

    // Report.
    println!("Graphify Oracle Parity Report");
    println!("=============================");
    println!(
        "Extractions: {} raw nodes, {} raw edges, {} hyperedges",
        batch.nodes.len(),
        batch.edges.len(),
        batch.hyperedges.len()
    );
    println!(
        "Pipeline:    resolve (+{} nodes, {} edges, {} skipped) -> cluster ({} communities, modularity {:.4}) -> analyze",
        resolve_report.nodes_added,
        resolve_report.edges_added,
        resolve_report.edges_skipped,
        cluster_result.community_count,
        cluster_result.modularity_after
    );
    println!();
    println!("Nodes");
    println!("  oracle:  {}", oracle_nodes.len());
    println!("  produced: {}", our_nodes.len());
    println!(
        "  matched: {} ({:.2}%)",
        node_matched,
        percent(node_matched, oracle_nodes.len())
    );
    println!("  missing: {} (in oracle, not produced)", node_missing);
    println!("  extra:   {} (produced, not in oracle)", node_extra);
    println!();
    println!("Edges (canonical relations)");
    println!("  oracle:  {}", oracle_edges.len());
    println!("  produced: {}", our_edges.len());
    println!(
        "  matched: {} ({:.2}%)",
        edge_matched,
        percent(edge_matched, oracle_edges.len())
    );
    println!("  missing: {} (in oracle, not produced)", edge_missing);
    println!("  extra:   {} (produced, not in oracle)", edge_extra);
    println!();
    println!("God nodes (top 10)");
    println!(
        "  overlap: {}/10 ({:.2}%)",
        god_overlap,
        percent(god_overlap, oracle_gods.len().min(10))
    );
    println!("  oracle:   {}", oracle_gods.join(", "));
    println!(
        "  produced: {}",
        our_gods
            .iter()
            .map(|g| format!("{} ({})", g.key, g.degree))
            .collect::<Vec<_>>()
            .join(", ")
    );

    Ok(())
}

fn percent(matched: usize, total: usize) -> f64 {
    if total == 0 {
        100.0
    } else {
        matched as f64 * 100.0 / total as f64
    }
}

fn usage_text() -> &'static str {
    "usage: gfy verify-oracle <extractions.json> <graph.json>\n\
            gfy build <repo_dir> [--out <out_dir>]\n\
            gfy update <repo_dir> [--out <out_dir>]\n\
            gfy merge <repo1>=<graph1.bin> [<repo2>=<graph2.bin> ...] --out <out_dir>\n\
            gfy build-github <owner/repo|url> [ref] [--ref|--branch|--tag|--release|--commit <value>] [--out <out_dir>]\n\
            gfy github-refs <owner/repo|url> [--kind branches|tags|releases|commits|all] [--limit N] [--json]\n\
            gfy fetch-github <owner/repo|url> [--release <tag|latest>] [--out <dir>] [--fallback]\n\
            gfy verify <owner/repo|url> --commit <sha> --graph <pulled.bin>\n\
            gfy traverse <owner/repo|url> [--depth N] [--out <out_dir>]\n\
            gfy demo [--host ADDR] [--port N] [--graph <graph.bin>] [--no-open]\n\
            gfy query <graph.bin> <term> [--depth N] [--budget N]\n\
            gfy path <graph.bin> <src> <dst>\n\
            gfy explain <graph.bin> <node>\n\
            gfy export <graph.bin> <out.json>"
}

struct MergeArgs {
    inputs: Vec<(String, String)>,
    out_dir: String,
}

fn parse_merge_args(rest: &[String]) -> Result<MergeArgs, String> {
    const USAGE: &str =
        "usage: gfy merge <repo1>=<graph1.bin> [<repo2>=<graph2.bin> ...] --out <out_dir>";
    let mut inputs: Vec<(String, String)> = Vec::new();
    let mut seen_repos: BTreeSet<String> = BTreeSet::new();
    let mut out_dir: Option<String> = None;
    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].as_str();
        if arg == "--out" {
            let value = rest
                .get(i + 1)
                .ok_or_else(|| format!("missing value for --out\n{USAGE}"))?;
            if out_dir.is_some() {
                return Err("duplicate --out option".to_string());
            }
            out_dir = Some(value.clone());
            i += 2;
        } else if arg.starts_with("--") {
            return Err(format!("unknown option: {arg}"));
        } else {
            let (repo, graph_path) = arg
                .split_once('=')
                .ok_or_else(|| format!("expected <repo>=<graph.bin>, got '{arg}'\n{USAGE}"))?;
            if repo.is_empty() {
                return Err("repository name must not be empty".to_string());
            }
            if graph_path.is_empty() {
                return Err(format!("graph path for '{repo}' must not be empty"));
            }
            if !seen_repos.insert(repo.to_string()) {
                return Err(format!("duplicate repository name: {repo}"));
            }
            inputs.push((repo.to_string(), graph_path.to_string()));
            i += 1;
        }
    }
    if inputs.is_empty() {
        return Err(format!(
            "at least one <repo>=<graph.bin> input is required\n{USAGE}"
        ));
    }
    let out_dir = out_dir.ok_or_else(|| format!("missing required --out <out_dir>\n{USAGE}"))?;
    Ok(MergeArgs { inputs, out_dir })
}

fn cmd_merge(args: MergeArgs) -> Result<(), String> {
    let mut loaded: Vec<(String, GraphArena)> = Vec::with_capacity(args.inputs.len());
    for (repo, graph_path) in &args.inputs {
        let arena = load_graph(graph_path)?;
        loaded.push((repo.clone(), arena));
    }

    let inputs: Vec<(&str, &GraphArena)> = loaded
        .iter()
        .map(|(repo, arena)| (repo.as_str(), arena))
        .collect();
    let merged = merge::merge_graphs(&inputs);

    fs::create_dir_all(&args.out_dir)
        .map_err(|e| format!("failed to create {}: {e}", args.out_dir))?;
    let out_path = Path::new(&args.out_dir);
    let bin_path = out_path.join("graph.bin");
    let json_path = out_path.join("graph.json");
    let report_path = out_path.join("GRAPH_REPORT.md");

    fs::write(&bin_path, codec::encode(&merged))
        .map_err(|e| format!("failed to write {}: {e}", bin_path.display()))?;
    fs::write(&json_path, codec::emit_graph_json(&merged))
        .map_err(|e| format!("failed to write {}: {e}", json_path.display()))?;

    let mut repo_names: Vec<&str> = args.inputs.iter().map(|(repo, _)| repo.as_str()).collect();
    repo_names.sort_unstable();
    let report_name = repo_names.join("+");
    let report_md = report::generate_report(&report_name, &merged);
    fs::write(&report_path, report_md)
        .map_err(|e| format!("failed to write {}: {e}", report_path.display()))?;

    println!(
        "merged {} repositories: {} nodes, {} edges",
        repo_names.len(),
        merged.nodes.len(),
        merged.edges.len()
    );
    println!(
        "Output:     {}, {}, {}",
        bin_path.display(),
        json_path.display(),
        report_path.display()
    );
    Ok(())
}

fn load_graph(graph_path: &str) -> Result<GraphArena, String> {
    let bytes =
        fs::read(graph_path).map_err(|err| format!("failed to read '{graph_path}': {err}"))?;
    codec::decode(&bytes).map_err(|err| format!("failed to decode '{graph_path}': {err:?}"))
}

fn parse_query_args(rest: &[String]) -> Result<(&str, &str, usize, usize), String> {
    let mut graph_path: Option<&str> = None;
    let mut term: Option<&str> = None;
    let mut depth: usize = 2;
    let mut budget: usize = 2000;
    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].as_str();
        if arg == "--depth" {
            let val = rest
                .get(i + 1)
                .ok_or_else(|| "missing value for --depth".to_string())?;
            depth = val
                .parse::<usize>()
                .map_err(|_| format!("invalid --depth value: {val}"))?;
            i += 2;
        } else if arg == "--budget" {
            let val = rest
                .get(i + 1)
                .ok_or_else(|| "missing value for --budget".to_string())?;
            budget = val
                .parse::<usize>()
                .map_err(|_| format!("invalid --budget value: {val}"))?;
            i += 2;
        } else if arg.starts_with("--") {
            return Err(format!("unknown option: {arg}"));
        } else if graph_path.is_none() {
            graph_path = Some(arg);
            i += 1;
        } else if term.is_none() {
            term = Some(arg);
            i += 1;
        } else {
            return Err(format!("unexpected argument: {arg}"));
        }
    }
    let graph_path = graph_path.ok_or_else(|| "missing <graph.bin>".to_string())?;
    let term = term.ok_or_else(|| "missing <term>".to_string())?;
    Ok((graph_path, term, depth, budget))
}

fn run_query_cli(rest: &[String]) -> ExitCode {
    let (graph_path, term, depth, budget) = match parse_query_args(rest) {
        Ok(parsed) => parsed,
        Err(err) => {
            eprintln!("{err}\nusage: gfy query <graph.bin> <term> [--depth N] [--budget N]");
            return ExitCode::from(2);
        }
    };
    match cmd_query(graph_path, term, depth, budget) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("query failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_query(graph_path: &str, term: &str, depth: usize, budget: usize) -> Result<(), String> {
    let graph = load_graph(graph_path)?;
    let res = query::query(&graph, term, depth, budget);
    println!(
        "query: \"{term}\" (depth={depth}, budget={budget}, nodes={}, edges={}, tokens={}, truncated={})",
        res.nodes.len(),
        res.edges.len(),
        res.tokens_used,
        res.truncated
    );
    if res.nodes.is_empty() {
        println!("  (no matches)");
        return Ok(());
    }
    for (idx, &node_id) in res.nodes.iter().enumerate() {
        if let Some(node) = graph.node(node_id) {
            let key = graph.resolve(node.key).unwrap_or("");
            let label = graph.resolve(node.label).unwrap_or("");
            let file_path = graph.resolve(node.file_path).unwrap_or("");
            let d = res.depths[idx];
            let score = res.scores[idx];
            println!("  [{d}] {label} ({key}) [{file_path}] score={score}");
        }
    }
    Ok(())
}

fn cmd_path(graph_path: &str, src: &str, dst: &str) -> Result<(), String> {
    let graph = load_graph(graph_path)?;
    match query::path(&graph, src, dst) {
        Some(res) => {
            println!(
                "path: {src} -> {dst} (hops={}, cost={:.3}, weakest={:?})",
                res.hops, res.cost, res.weakest_provenance
            );
            if res.path.is_empty() {
                println!("  (same node)");
            } else {
                for hop in &res.path {
                    let from_label = graph
                        .node(hop.from)
                        .and_then(|n| graph.resolve(n.label))
                        .unwrap_or("?");
                    let to_label = graph
                        .node(hop.to)
                        .and_then(|n| graph.resolve(n.label))
                        .unwrap_or("?");
                    println!(
                        "  {from_label} -> {to_label} (weight={:.2}, provenance={:?})",
                        hop.weight, hop.provenance
                    );
                }
            }
            Ok(())
        }
        None => {
            println!("no path found between '{src}' and '{dst}'");
            Ok(())
        }
    }
}

fn cmd_explain(graph_path: &str, node: &str) -> Result<(), String> {
    let graph = load_graph(graph_path)?;
    let res = query::explain(&graph, node).ok_or_else(|| format!("node not found: {node}"))?;
    println!("{res}");
    Ok(())
}

fn cmd_export(graph_path: &str, out_path: &str) -> Result<(), String> {
    let graph = load_graph(graph_path)?;
    let json = codec::emit_graph_json(&graph);
    fs::write(out_path, json).map_err(|err| format!("failed to write '{out_path}': {err}"))?;
    println!(
        "exported {} nodes, {} edges to {out_path}",
        graph.nodes.len(),
        graph.edges.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_graph_bin(dir: &Path) -> PathBuf {
        let mut batch = ExtractionBatch::default();
        batch.nodes.push(RawNode {
            id: "a".into(),
            label: "extract_tokens".into(),
            file_type: "code".into(),
            source_file: "src/extract.rs".into(),
            source_location: Some("L1".into()),
            ..Default::default()
        });
        batch.nodes.push(RawNode {
            id: "b".into(),
            label: "parse_ast".into(),
            file_type: "code".into(),
            source_file: "src/parse.rs".into(),
            source_location: Some("L5".into()),
            ..Default::default()
        });
        batch.edges.push(RawEdge {
            source: "a".into(),
            target: "b".into(),
            relation: "calls".into(),
            confidence: "EXTRACTED".into(),
            weight: Some(1.0),
            ..Default::default()
        });

        let mut arena = resolve::resolve_batch(&batch);
        let _ = cluster::cluster_seeded(&mut arena, 42);
        let bytes = codec::encode(&arena);
        let bin_path = dir.join("graph.bin");
        fs::write(&bin_path, bytes).expect("write graph.bin");
        bin_path
    }

    #[test]
    fn parse_query_args_defaults_and_flags() {
        let args: Vec<String> = vec!["g.bin".into(), "extract".into()];
        let (g, t, d, b) = parse_query_args(&args).unwrap();
        assert_eq!(g, "g.bin");
        assert_eq!(t, "extract");
        assert_eq!(d, 2);
        assert_eq!(b, 2000);

        let args: Vec<String> = vec![
            "g.bin".into(),
            "extract".into(),
            "--depth".into(),
            "1".into(),
            "--budget".into(),
            "10".into(),
        ];
        let (_, _, d, b) = parse_query_args(&args).unwrap();
        assert_eq!(d, 1);
        assert_eq!(b, 10);

        let bad: Vec<String> = vec!["g.bin".into(), "extract".into(), "--unknown".into()];
        assert!(parse_query_args(&bad).is_err());
    }

    #[test]
    fn cli_query_path_explain_export_roundtrip() {
        let tmp = std::env::temp_dir().join("graphify_cli_subcommand_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).expect("create temp dir");
        let bin_path = make_test_graph_bin(&tmp);
        let bin_str = bin_path.to_str().unwrap();

        cmd_query(bin_str, "extract", 1, 10).expect("cmd_query");
        cmd_path(bin_str, "a", "b").expect("cmd_path");
        cmd_explain(bin_str, "a").expect("cmd_explain");
        assert!(cmd_explain(bin_str, "nonexistent").is_err());

        let out_json = tmp.join("out.json");
        cmd_export(bin_str, out_json.to_str().unwrap()).expect("cmd_export");
        let exported = fs::read_to_string(&out_json).expect("read out.json");
        let parsed: Value = serde_json::from_str(&exported).expect("valid json");
        assert!(parsed.get("nodes").is_some());
        assert!(parsed.get("links").is_some() || parsed.get("edges").is_some());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn incremental_update_reuses_unchanged_and_reparses_modified() {
        let tmp = std::env::temp_dir().join("graphify_cli_incremental_update_test");
        let _ = fs::remove_dir_all(&tmp);
        let repo = tmp.join("repo");
        let out = tmp.join("out");
        fs::create_dir_all(repo.join("src")).expect("create repo dir");

        fs::write(repo.join("src/a.py"), "def alpha():\n    return 1\n").expect("write a.py");
        fs::write(repo.join("src/b.py"), "def beta():\n    return 2\n").expect("write b.py");
        fs::write(repo.join("src/c.py"), "def gamma():\n    return 3\n").expect("write c.py");

        let repo_str = repo.to_str().unwrap();
        let out_str = out.to_str().unwrap();

        // 1. Initial full build writes graph.bin, graph.json, manifest.json, extractions-cache.json, GRAPH_REPORT.md.
        build(repo_str, out_str).expect("initial build");
        assert!(out.join("graph.bin").exists());
        assert!(out.join("graph.json").exists());
        assert!(out.join("manifest.json").exists());
        assert!(out.join("extractions-cache.json").exists());
        assert!(out.join("GRAPH_REPORT.md").exists());
        let initial_report = fs::read_to_string(out.join("GRAPH_REPORT.md")).expect("read report");
        assert!(initial_report.contains("# Graph Report - repo"));
        assert!(initial_report.contains("## Summary"));
        assert!(initial_report.contains("## Top God Nodes"));
        assert!(initial_report.contains("## Community Breakdown"));
        assert!(initial_report.contains("## Surprising / Cross-Community Bridge Edges"));

        let initial_graph =
            load_graph(out.join("graph.bin").to_str().unwrap()).expect("load graph");
        let initial_labels: BTreeSet<String> = initial_graph
            .nodes
            .iter()
            .filter_map(|n| initial_graph.resolve(n.label).map(str::to_string))
            .collect();
        assert!(initial_labels.iter().any(|l| l.contains("alpha")));
        assert!(initial_labels.iter().any(|l| l.contains("beta")));
        assert!(initial_labels.iter().any(|l| l.contains("gamma")));

        // 2. Modify only src/b.py -> update should reuse 2 files and re-parse 1 file.
        fs::write(
            repo.join("src/b.py"),
            "def beta_v2():\n    return alpha()\n",
        )
        .expect("modify b.py");

        let stats = update(repo_str, out_str).expect("incremental update");
        assert_eq!(stats.total_files, 3);
        assert_eq!(stats.reused_files, 2);
        assert_eq!(stats.reparsed_files, 1);
        assert_eq!(stats.removed_files, 0);

        let updated_graph =
            load_graph(out.join("graph.bin").to_str().unwrap()).expect("load updated graph");
        let updated_labels: BTreeSet<String> = updated_graph
            .nodes
            .iter()
            .filter_map(|n| updated_graph.resolve(n.label).map(str::to_string))
            .collect();
        assert!(updated_labels.iter().any(|l| l.contains("alpha")));
        assert!(updated_labels.iter().any(|l| l.contains("beta_v2")));
        assert!(!updated_labels.iter().any(|l| l == "beta()" || l == "beta"));
        assert!(updated_labels.iter().any(|l| l.contains("gamma")));

        // 3. Remove src/c.py -> update should reuse 2 files, re-parse 0, remove 1.
        fs::remove_file(repo.join("src/c.py")).expect("remove c.py");
        let stats_rm = update(repo_str, out_str).expect("update after remove");
        assert_eq!(stats_rm.total_files, 2);
        assert_eq!(stats_rm.reused_files, 2);
        assert_eq!(stats_rm.reparsed_files, 0);
        assert_eq!(stats_rm.removed_files, 1);

        let cache_text =
            fs::read_to_string(out.join("extractions-cache.json")).expect("read cache");
        let cache_map: BTreeMap<String, ExtractionBatchDto> =
            serde_json::from_str(&cache_text).expect("parse cache");
        assert!(!cache_map.contains_key("src/c.py"));
        assert_eq!(cache_map.len(), 2);

        // 4. Fallback to full build when manifest/cache is missing.
        fs::remove_file(out.join("manifest.json")).expect("remove manifest");
        let stats_fallback = update(repo_str, out_str).expect("update fallback");
        assert_eq!(stats_fallback.total_files, 2);
        assert_eq!(stats_fallback.reused_files, 0);
        assert_eq!(stats_fallback.reparsed_files, 2);
        assert!(out.join("manifest.json").exists());
        assert!(out.join("GRAPH_REPORT.md").exists());
        let updated_report = fs::read_to_string(out.join("GRAPH_REPORT.md")).expect("read report");
        assert!(updated_report.contains("beta_v2"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn parallel_extraction_is_deterministic_across_thread_counts() {
        let tmp = std::env::temp_dir().join("graphify_cli_parallel_determinism_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("pkg")).expect("create pkg dir");

        for i in 0..12 {
            let py_src = format!(
                "def func_{i}(x):\n    return helper_{i}(x)\n\ndef helper_{i}(y):\n    return y + {i}\n"
            );
            fs::write(tmp.join(format!("pkg/mod_{i:02}.py")), py_src).expect("write py file");
        }
        fs::write(
            tmp.join("pkg/lib.rs"),
            "pub fn rust_entry() { rust_helper(); }\nfn rust_helper() {}\n",
        )
        .expect("write rs file");
        fs::write(
            tmp.join("pkg/app.ts"),
            "export function greet(name: string) { return formatName(name); }\nfunction formatName(n: string) { return n; }\n",
        )
        .expect("write ts file");

        let mut files: Vec<(String, PathBuf)> = Vec::new();
        walk_dir(&tmp, &tmp, &mut files).expect("walk_dir");
        files.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(files.len(), 14);

        let single = extract_files_parallel_with_threads(&files, 1).expect("1-thread extract");
        let multi = extract_files_parallel_with_threads(&files, 4).expect("4-thread extract");

        assert_eq!(single.len(), multi.len());
        let mut cache_single = BTreeMap::new();
        let mut cache_multi = BTreeMap::new();
        for ((p1, h1, b1), (p2, h2, b2)) in single.into_iter().zip(multi.into_iter()) {
            assert_eq!(p1, p2);
            assert_eq!(h1, h2);
            assert_eq!(b1.nodes.len(), b2.nodes.len());
            assert_eq!(b1.edges.len(), b2.edges.len());
            cache_single.insert(p1, b1);
            cache_multi.insert(p2, b2);
        }

        let mut arena_single = GraphArena::new();
        resolve::resolve_into(&mut arena_single, &merge_batches(&cache_single));
        cluster::cluster(&mut arena_single, 0);

        let mut arena_multi = GraphArena::new();
        resolve::resolve_into(&mut arena_multi, &merge_batches(&cache_multi));
        cluster::cluster(&mut arena_multi, 0);

        assert_eq!(codec::encode(&arena_single), codec::encode(&arena_multi));
        assert_eq!(
            codec::emit_graph_json(&arena_single),
            codec::emit_graph_json(&arena_multi)
        );

        let _ = fs::remove_dir_all(&tmp);
    }

    fn make_repo_graph_bin(dir: &Path, repo_tag: &str) -> PathBuf {
        let mut batch = ExtractionBatch::default();
        batch.nodes.push(RawNode {
            id: format!("{repo_tag}_a"),
            label: format!("{repo_tag}_extract"),
            file_type: "code".into(),
            source_file: format!("src/{repo_tag}.rs"),
            source_location: Some("L1".into()),
            ..Default::default()
        });
        batch.nodes.push(RawNode {
            id: format!("{repo_tag}_b"),
            label: format!("{repo_tag}_parse"),
            file_type: "code".into(),
            source_file: format!("src/{repo_tag}.rs"),
            source_location: Some("L5".into()),
            ..Default::default()
        });
        batch.edges.push(RawEdge {
            source: format!("{repo_tag}_a"),
            target: format!("{repo_tag}_b"),
            relation: "calls".into(),
            confidence: "EXTRACTED".into(),
            weight: Some(1.0),
            ..Default::default()
        });

        let mut arena = resolve::resolve_batch(&batch);
        let _ = cluster::cluster_seeded(&mut arena, 42);
        let path = dir.join(format!("{repo_tag}.bin"));
        fs::write(&path, codec::encode(&arena)).expect("write graph bin");
        path
    }

    #[test]
    fn parse_merge_args_accepts_inputs_and_out() {
        let args: Vec<String> = vec![
            "a=a.bin".into(),
            "b=b.bin".into(),
            "--out".into(),
            "out".into(),
        ];
        let parsed = parse_merge_args(&args).expect("valid merge args");
        assert_eq!(
            parsed.inputs,
            vec![("a".into(), "a.bin".into()), ("b".into(), "b.bin".into())]
        );
        assert_eq!(parsed.out_dir, "out");

        assert!(parse_merge_args(&["a=a.bin".into()]).is_err());
        assert!(parse_merge_args(&["--out".into(), "out".into()]).is_err());
        assert!(parse_merge_args(&["bad".into(), "--out".into(), "out".into()]).is_err());
        assert!(parse_merge_args(&[
            "a=a.bin".into(),
            "a=b.bin".into(),
            "--out".into(),
            "out".into()
        ])
        .is_err());
    }

    #[test]
    fn cli_merge_is_order_invariant_byte_for_byte() {
        let tmp = std::env::temp_dir().join("graphify_cli_merge_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).expect("create temp dir");

        let a_bin = make_repo_graph_bin(&tmp, "repo_a");
        let b_bin = make_repo_graph_bin(&tmp, "repo_b");
        let a_arg = format!("repo_a={}", a_bin.display());
        let b_arg = format!("repo_b={}", b_bin.display());

        let out_ab = tmp.join("out_ab");
        let out_ba = tmp.join("out_ba");
        cmd_merge(
            parse_merge_args(&[
                a_arg.clone(),
                b_arg.clone(),
                "--out".into(),
                out_ab.to_string_lossy().to_string(),
            ])
            .expect("parse ab"),
        )
        .expect("merge ab");
        cmd_merge(
            parse_merge_args(&[
                b_arg,
                a_arg,
                "--out".into(),
                out_ba.to_string_lossy().to_string(),
            ])
            .expect("parse ba"),
        )
        .expect("merge ba");

        for file in ["graph.bin", "graph.json", "GRAPH_REPORT.md"] {
            let ab = fs::read(out_ab.join(file)).expect("read ab output");
            let ba = fs::read(out_ba.join(file)).expect("read ba output");
            assert_eq!(ab, ba, "{file} differs between A+B and B+A");
        }

        let merged = load_graph(out_ab.join("graph.bin").to_str().unwrap()).expect("load merged");
        let keys: BTreeSet<String> = merged
            .nodes
            .iter()
            .filter_map(|n| merged.resolve(n.key).map(str::to_string))
            .collect();
        assert!(keys.contains("repo_a::repo_a_a"));
        assert!(keys.contains("repo_b::repo_b_a"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
