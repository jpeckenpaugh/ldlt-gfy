//! `graphify-cli`: native host wrapper around `graphify-core` and `graphify-parse`.

mod host_std;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use serde::Deserialize;
use serde_json::Value;

use graphify_core::abi::HostAbi;
use graphify_core::analyze;
use graphify_core::arena::GraphArena;
use graphify_core::cluster;
use graphify_core::codec;
use graphify_core::ir::{ExtractionBatch, RawEdge, RawHyperedge, RawMetadata, RawNode, RawValue};
use graphify_core::query;
use graphify_core::resolve;

fn main() -> ExitCode {
    let host = host_std::StdHost::new(".");
    let _ = host.now_ms();

    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("verify-oracle") => {
            if args.len() != 3 {
                eprintln!("usage: graphify-cli verify-oracle <extractions.json> <graph.json>");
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
            let rest = &args[1..];
            let mut repo_dir: Option<&str> = None;
            let mut out_dir: Option<&str> = None;
            let mut i = 0;
            while i < rest.len() {
                let arg = rest[i].as_str();
                if arg == "--out" {
                    if i + 1 >= rest.len() {
                        eprintln!("usage: graphify-cli build <repo_dir> [--out <out_dir>]");
                        return ExitCode::from(2);
                    }
                    if out_dir.is_some() {
                        eprintln!("duplicate --out option");
                        return ExitCode::from(2);
                    }
                    out_dir = Some(rest[i + 1].as_str());
                    i += 2;
                } else if arg.starts_with("--") {
                    eprintln!("unknown option: {arg}");
                    return ExitCode::from(2);
                } else if repo_dir.is_none() {
                    repo_dir = Some(arg);
                    i += 1;
                } else {
                    eprintln!("usage: graphify-cli build <repo_dir> [--out <out_dir>]");
                    return ExitCode::from(2);
                }
            }
            let Some(repo_dir) = repo_dir else {
                eprintln!("usage: graphify-cli build <repo_dir> [--out <out_dir>]");
                return ExitCode::from(2);
            };
            let out_dir = out_dir.unwrap_or("graphify-out");
            match build(repo_dir, out_dir) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("build failed: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("query") => run_query_cli(&args[1..]),
        Some("path") => {
            if args.len() != 4 {
                eprintln!("usage: graphify-cli path <graph.bin> <src> <dst>");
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
                eprintln!("usage: graphify-cli explain <graph.bin> <node>");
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
                eprintln!("usage: graphify-cli export <graph.bin> <out.json>");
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
// Extraction DTOs (serde lives in the CLI host; graphify-core stays no_std).
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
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

#[derive(Debug, Deserialize)]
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

#[derive(Debug, Deserialize)]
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

#[derive(Debug, Deserialize)]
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
// build command.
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

fn build(repo_dir: &str, out_dir: &str) -> Result<(), String> {
    let started = Instant::now();
    let repo_path = Path::new(repo_dir);
    if !repo_path.is_dir() {
        return Err(format!("{repo_dir} is not a directory"));
    }

    let mut files: Vec<(String, PathBuf)> = Vec::new();
    walk_dir(repo_path, repo_path, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut batch = ExtractionBatch::new();
    let mut file_count = 0usize;
    for (rel_path, path) in &files {
        let source = fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let extracted = graphify_parse::extract_file(rel_path, &source);
        batch.nodes.extend(extracted.nodes);
        batch.edges.extend(extracted.edges);
        batch.hyperedges.extend(extracted.hyperedges);
        batch.input_tokens += extracted.input_tokens;
        batch.output_tokens += extracted.output_tokens;
        file_count += 1;
    }

    let mut arena = GraphArena::new();
    let resolve_report = resolve::resolve_into(&mut arena, &batch);
    let cluster_result = cluster::cluster(&mut arena, 0);
    let god_nodes = analyze::god_nodes(&arena, 10);
    let bridge_count = analyze::all_bridge_edges(&arena).len();

    fs::create_dir_all(out_dir).map_err(|e| format!("failed to create {out_dir}: {e}"))?;
    let bin_path = Path::new(out_dir).join("graph.bin");
    let json_path = Path::new(out_dir).join("graph.json");
    fs::write(&bin_path, codec::encode(&arena))
        .map_err(|e| format!("failed to write {}: {e}", bin_path.display()))?;
    fs::write(&json_path, codec::emit_graph_json(&arena))
        .map_err(|e| format!("failed to write {}: {e}", json_path.display()))?;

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
        "Output:     {} and {}",
        bin_path.display(),
        json_path.display()
    );
    println!(
        "Nodes: {}  Edges: {}  Communities: {}  Elapsed: {:.3}s",
        arena.nodes.len(),
        arena.edges.len(),
        cluster_result.community_count,
        elapsed.as_secs_f64()
    );
    Ok(())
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
            if graphify_parse::supports_path(&rel) {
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
    "usage: graphify-cli verify-oracle <extractions.json> <graph.json>\n\
            graphify-cli build <repo_dir> [--out <out_dir>]\n\
            graphify-cli query <graph.bin> <term> [--depth N] [--budget N]\n\
            graphify-cli path <graph.bin> <src> <dst>\n\
            graphify-cli explain <graph.bin> <node>\n\
            graphify-cli export <graph.bin> <out.json>"
}

fn load_graph(graph_path: &str) -> Result<GraphArena, String> {
    let bytes = fs::read(graph_path)
        .map_err(|err| format!("failed to read '{graph_path}': {err}"))?;
    codec::decode(&bytes)
        .map_err(|err| format!("failed to decode '{graph_path}': {err:?}"))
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
            eprintln!("{err}\nusage: graphify-cli query <graph.bin> <term> [--depth N] [--budget N]");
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
    let res = query::explain(&graph, node)
        .ok_or_else(|| format!("node not found: {node}"))?;
    println!("{res}");
    Ok(())
}

fn cmd_export(graph_path: &str, out_path: &str) -> Result<(), String> {
    let graph = load_graph(graph_path)?;
    let json = codec::emit_graph_json(&graph);
    fs::write(out_path, json)
        .map_err(|err| format!("failed to write '{out_path}': {err}"))?;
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
}
