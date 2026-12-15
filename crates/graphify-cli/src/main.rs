//! `graphify-cli`: native host wrapper around `graphify-core` and `graphify-parse`.

mod host_std;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::ExitCode;

use serde::Deserialize;
use serde_json::Value;

use graphify_core::abi::HostAbi;
use graphify_core::analyze;
use graphify_core::arena::GraphArena;
use graphify_core::cluster;
use graphify_core::ir::{
    ExtractionBatch, RawEdge, RawHyperedge, RawMetadata, RawNode, RawValue,
};
use graphify_core::resolve;

fn main() -> ExitCode {
    let host = host_std::StdHost::new(".");
    let _ = host.now_ms();

    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("verify-oracle") => {
            if args.len() != 3 {
                eprintln!(
                    "usage: graphify-cli verify-oracle <extractions.json> <graph.json>"
                );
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
        Some(other) => {
            eprintln!(
                "unknown subcommand: {other}\nusage: graphify-cli verify-oracle <extractions.json> <graph.json>"
            );
            ExitCode::from(2)
        }
        None => {
            eprintln!(
                "usage: graphify-cli verify-oracle <extractions.json> <graph.json>"
            );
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
                    Value::Object(map) => match map.get("source_location").and_then(Value::as_str) {
                        Some(location) => location.to_string(),
                        None => Value::Object(map).to_string(),
                    },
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
// verify-oracle command.
// ---------------------------------------------------------------------------

fn verify_oracle(extractions_path: &str, graph_path: &str) -> Result<(), String> {
    let extractions_bytes = fs::read(extractions_path)
        .map_err(|e| format!("failed to read {extractions_path}: {e}"))?;
    let batch_dto: ExtractionBatchDto = serde_json::from_slice(&extractions_bytes)
        .map_err(|e| format!("failed to parse {extractions_path}: {e}"))?;
    let batch: ExtractionBatch = batch_dto.into();

    let graph_bytes = fs::read(graph_path)
        .map_err(|e| format!("failed to read {graph_path}: {e}"))?;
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
