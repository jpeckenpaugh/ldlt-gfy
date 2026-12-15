//! Cross-file import and call-target resolution.
//!
//! Merges an [`ExtractionBatch`] into a [`GraphArena`], interning raw node IDs
//! as canonical node keys and resolving raw edge endpoints against a
//! deterministic symbol/path/label index. Endpoint confidence is reflected in
//! the edge [`Provenance`] and normalized into [`EdgeRecord::weight`].

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::arena::{EdgeKind, GraphArena, NodeId, NodeKind, Provenance};
use crate::ir::{ExtractionBatch, RawEdge, RawNode};

/// Summary counters returned by [`resolve_into`] / [`resolve_batch`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResolveReport {
    /// Number of raw nodes inserted as new arena nodes.
    pub nodes_added: usize,
    /// Number of raw nodes that matched an existing node key.
    pub nodes_merged: usize,
    /// Number of edges appended to the arena.
    pub edges_added: usize,
    /// Number of duplicate `(src, dst, relation)` edges folded into an existing edge.
    pub edges_merged: usize,
    /// Number of raw edges whose endpoints could not be resolved.
    pub edges_skipped: usize,
    /// Number of emitted edges tagged [`Provenance::Extracted`].
    pub extracted_edges: usize,
    /// Number of emitted edges tagged [`Provenance::Inferred`].
    pub inferred_edges: usize,
    /// Number of emitted edges tagged [`Provenance::Ambiguous`].
    pub ambiguous_edges: usize,
    /// Number of raw hyperedges expanded into binary edges.
    pub hyperedges_expanded: usize,
}

/// Merge a single extraction batch into a fresh [`GraphArena`].
pub fn resolve_batch(batch: &ExtractionBatch) -> GraphArena {
    let mut graph = GraphArena::new();
    let _ = resolve_into(&mut graph, batch);
    graph
}

/// Alias for [`resolve_batch`].
pub fn merge_batch(batch: &ExtractionBatch) -> GraphArena {
    resolve_batch(batch)
}

/// Resolve `batch` into an existing arena, preserving nodes/edges already present.
pub fn resolve_into(graph: &mut GraphArena, batch: &ExtractionBatch) -> ResolveReport {
    let mut report = ResolveReport::default();
    let mut index = ResolveIndex::from_graph(graph);

    // Pass 1: merge raw nodes, assigning dense NodeIds and populating indexes.
    for raw in &batch.nodes {
        if raw.id.is_empty() {
            continue;
        }
        if let Some(existing) = index.exact.get(&raw.id).copied() {
            report.nodes_merged += 1;
            let _ = existing;
            continue;
        }
        let (line_start, line_end) = parse_source_location(raw.source_location.as_deref());
        let kind = classify_node(raw);
        let id = graph.add_node(
            &raw.id,
            if raw.label.is_empty() {
                &raw.id
            } else {
                &raw.label
            },
            kind,
            &raw.source_file,
            line_start,
            line_end,
        );
        index.insert_graph_node(graph, id, &raw.id);
        report.nodes_added += 1;
    }

    // Build a per-source-file import context from import-like raw edges.
    let imports = build_import_context(graph, batch, &index);

    // Pass 2: synthesize edges with provenance/weight resolution.
    let mut edge_index: BTreeMap<(u32, u32, u8), u32> = BTreeMap::new();
    for existing in graph.edges.iter() {
        edge_index.insert(
            (
                existing.src.0,
                existing.dst.0,
                edge_kind_rank(existing.relation) as u8,
            ),
            existing.id.0,
        );
    }

    for raw_edge in &batch.edges {
        let source_file = if raw_edge.source_file.is_empty() {
            index
                .exact
                .get(&raw_edge.source)
                .and_then(|id| graph.node(*id))
                .and_then(|n| graph.resolve(n.file_path))
                .map(ToString::to_string)
                .unwrap_or_default()
        } else {
            raw_edge.source_file.clone()
        };

        let Some(src_res) = resolve_endpoint(
            graph,
            &index,
            &raw_edge.source,
            &source_file,
            None,
        ) else {
            report.edges_skipped += 1;
            continue;
        };

        let imported = imports.get(&source_file);
        let Some(dst_res) = resolve_endpoint(
            graph,
            &index,
            &raw_edge.target,
            &source_file,
            imported,
        ) else {
            report.edges_skipped += 1;
            continue;
        };

        let relation = map_relation(&raw_edge.relation);
        let declared = Provenance::from_str(raw_edge.confidence.trim());
        let provenance = decide_provenance(declared, &src_res, &dst_res);
        let weight = resolve_weight(raw_edge, provenance);

        let key = (
            src_res.node.0,
            dst_res.node.0,
            edge_kind_rank(relation) as u8,
        );
        if let Some(&existing_raw_id) = edge_index.get(&key) {
            let existing_id = crate::arena::EdgeId(existing_raw_id);
            if let Some(existing) = graph.edges.get_mut(existing_id) {
                let rank_new = provenance_rank(provenance);
                let rank_old = provenance_rank(existing.provenance);
                if rank_new > rank_old
                    || (rank_new == rank_old && weight > existing.weight)
                {
                    existing.provenance = provenance;
                    existing.weight = weight;
                    existing.relation = relation;
                }
            }
            report.edges_merged += 1;
            continue;
        }

        let edge_id = graph.add_edge(
            src_res.node,
            dst_res.node,
            relation,
            provenance,
            weight,
        );
        edge_index.insert(key, edge_id.0);
        report.edges_added += 1;
        match provenance {
            Provenance::Extracted => report.extracted_edges += 1,
            Provenance::Inferred => report.inferred_edges += 1,
            Provenance::Ambiguous => report.ambiguous_edges += 1,
        }
    }

    // Pass 3: expand hyperedges into a star of binary reference edges.
    for hyperedge in &batch.hyperedges {
        if hyperedge.nodes.len() < 2 {
            continue;
        }
        let mut resolved = Vec::new();
        for member in &hyperedge.nodes {
            if let Some(res) = resolve_endpoint(graph, &index, member, "", None) {
                resolved.push(res.node);
            }
        }
        if resolved.len() < 2 {
            report.edges_skipped += 1;
            continue;
        }
        let relation = hyperedge
            .relation
            .as_deref()
            .map(map_relation)
            .unwrap_or(EdgeKind::References);
        let declared = hyperedge
            .confidence
            .as_deref()
            .and_then(|c| Provenance::from_str(c.trim()));
        let provenance = declared.unwrap_or(Provenance::Inferred);
        let weight = weight_for_provenance(None, provenance);
        let anchor = resolved[0];
        for &other in &resolved[1..] {
            if other == anchor {
                continue;
            }
            let key = (anchor.0, other.0, edge_kind_rank(relation) as u8);
            if edge_index.contains_key(&key) {
                report.edges_merged += 1;
                continue;
            }
            let edge_id = graph.add_edge(anchor, other, relation, provenance, weight);
            edge_index.insert(key, edge_id.0);
            report.edges_added += 1;
            match provenance {
                Provenance::Extracted => report.extracted_edges += 1,
                Provenance::Inferred => report.inferred_edges += 1,
                Provenance::Ambiguous => report.ambiguous_edges += 1,
            }
        }
        report.hyperedges_expanded += 1;
    }

    graph.rebuild_csr();
    report
}

/// Alias for [`resolve_into`].
pub fn merge_into(graph: &mut GraphArena, batch: &ExtractionBatch) -> ResolveReport {
    resolve_into(graph, batch)
}

/// Alias for [`resolve_into`].
pub fn resolve_extraction(
    graph: &mut GraphArena,
    batch: &ExtractionBatch,
) -> ResolveReport {
    resolve_into(graph, batch)
}

/// Alias for [`resolve_into`].
pub fn resolve(graph: &mut GraphArena, batch: &ExtractionBatch) -> ResolveReport {
    resolve_into(graph, batch)
}

/// Alias for [`resolve_into`].
pub fn merge(graph: &mut GraphArena, batch: &ExtractionBatch) -> ResolveReport {
    resolve_into(graph, batch)
}

#[derive(Debug, Clone, Copy)]
struct EndpointResolution {
    node: NodeId,
    /// True only when the raw key matched exactly (or a unique same-file label).
    exact: bool,
    ambiguous: bool,
}

struct ResolveIndex {
    exact: BTreeMap<String, NodeId>,
    norm_key: BTreeMap<String, Vec<NodeId>>,
    labels: BTreeMap<String, Vec<NodeId>>,
    norm_labels: BTreeMap<String, Vec<NodeId>>,
    file_by_path: BTreeMap<String, NodeId>,
    file_by_norm: BTreeMap<String, Vec<NodeId>>,
    all_file_nodes: Vec<(String, NodeId)>,
}

impl ResolveIndex {
    fn from_graph(graph: &GraphArena) -> Self {
        let mut index = Self {
            exact: BTreeMap::new(),
            norm_key: BTreeMap::new(),
            labels: BTreeMap::new(),
            norm_labels: BTreeMap::new(),
            file_by_path: BTreeMap::new(),
            file_by_norm: BTreeMap::new(),
            all_file_nodes: Vec::new(),
        };
        for node in graph.nodes.iter() {
            if let (Some(key), Some(label), Some(file)) = (
                graph.resolve(node.key),
                graph.resolve(node.label),
                graph.resolve(node.file_path),
            ) {
                let key_owned = key.to_string();
                index.exact.insert(key_owned.clone(), node.id);
                index
                    .norm_key
                    .entry(normalize_key(&key_owned))
                    .or_default()
                    .push(node.id);
                index
                    .labels
                    .entry(label.to_string())
                    .or_default()
                    .push(node.id);
                index
                    .norm_labels
                    .entry(normalize_key(label))
                    .or_default()
                    .push(node.id);
                let file_norm = normalize_path(file);
                if node.kind == NodeKind::File {
                    index
                        .file_by_path
                        .entry(file.to_string())
                        .or_insert(node.id);
                    index
                        .file_by_norm
                        .entry(file_norm.clone())
                        .or_default()
                        .push(node.id);
                    index
                        .all_file_nodes
                        .push((file_norm, node.id));
                }
            }
        }
        index
    }

    fn insert_graph_node(&mut self, graph: &GraphArena, id: NodeId, raw_key: &str) {
        let Some(node) = graph.node(id) else {
            return;
        };
        let key = graph.resolve(node.key).unwrap_or(raw_key).to_string();
        let label = graph.resolve(node.label).unwrap_or("").to_string();
        let file = graph.resolve(node.file_path).unwrap_or("").to_string();

        self.exact.insert(key.clone(), id);
        self.norm_key
            .entry(normalize_key(&key))
            .or_default()
            .push(id);
        self.labels.entry(label.clone()).or_default().push(id);
        self.norm_labels
            .entry(normalize_key(&label))
            .or_default()
            .push(id);
        if node.kind == NodeKind::File {
            self.file_by_path.entry(file.clone()).or_insert(id);
            let file_norm = normalize_path(&file);
            self.file_by_norm
                .entry(file_norm.clone())
                .or_default()
                .push(id);
            self.all_file_nodes.push((file_norm, id));
        }
    }
}

fn build_import_context(
    graph: &GraphArena,
    batch: &ExtractionBatch,
    index: &ResolveIndex,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut imports: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for edge in &batch.edges {
        let relation = edge.relation.to_ascii_lowercase();
        if !(relation == "imports"
            || relation == "imports_from"
            || relation == "dynamic_import"
            || relation == "use"
            || relation == "re_exports"
            || relation == "re_exports_from")
        {
            continue;
        }
        let source_file = if edge.source_file.is_empty() {
            index
                .exact
                .get(&edge.source)
                .and_then(|id| graph.node(*id))
                .and_then(|n| graph.resolve(n.file_path))
                .map(ToString::to_string)
                .unwrap_or_default()
        } else {
            edge.source_file.clone()
        };
        if source_file.is_empty() {
            continue;
        }
        let Some(target) = resolve_endpoint(graph, index, &edge.target, &source_file, None)
        else {
            continue;
        };
        let Some(target_node) = graph.node(target.node) else {
            continue;
        };
        let Some(target_file) = graph.resolve(target_node.file_path) else {
            continue;
        };
        let entry = imports.entry(source_file).or_default();
        entry.insert(normalize_path(target_file));
        entry.insert(normalize_path(target_file).to_ascii_lowercase());
        if let Some(stem) = file_stem(target_file) {
            entry.insert(normalize_key(stem));
        }
        if let Some(target_key) = graph.resolve(target_node.key) {
            entry.insert(normalize_key(target_key));
        }
        if let Some(label) = graph.resolve(target_node.label) {
            entry.insert(normalize_key(label));
        }
    }
    imports
}

fn resolve_endpoint(
    graph: &GraphArena,
    index: &ResolveIndex,
    raw_key: &str,
    source_file: &str,
    imported: Option<&BTreeSet<String>>,
) -> Option<EndpointResolution> {
    let key = raw_key.trim();
    if key.is_empty() {
        return None;
    }

    // 1. Exact key match.
    if let Some(&node) = index.exact.get(key) {
        return Some(EndpointResolution {
            node,
            exact: true,
            ambiguous: false,
        });
    }

    // 2. File path/module key match.
    let norm_path = normalize_path(key);
    if let Some(&node) = index.file_by_path.get(key) {
        return Some(EndpointResolution {
            node,
            exact: true,
            ambiguous: false,
        });
    }
    if let Some(candidates) = index.file_by_norm.get(&norm_path) {
        if candidates.len() == 1 {
            return Some(EndpointResolution {
                node: candidates[0],
                exact: false,
                ambiguous: false,
            });
        }
    }

    // 3. Normalized raw-key match.
    let norm = normalize_key(key);
    if let Some(candidates) = index.norm_key.get(&norm) {
        if candidates.len() == 1 {
            return Some(EndpointResolution {
                node: candidates[0],
                exact: false,
                ambiguous: false,
            });
        }
    }

    // 4. Qualified symbol variants (`module.symbol`, `file::symbol`, `Class.method`).
    let mut symbol_hint: Option<&str> = None;
    if let Some((prefix, symbol)) = key.rsplit_once("::") {
        if !symbol.is_empty() {
            symbol_hint = Some(symbol);
            if let Some(res) = resolve_symbol_candidates(
                graph,
                index,
                symbol,
                Some(prefix),
                source_file,
                imported,
            ) {
                return Some(res);
            }
        }
    }
    if let Some((_, symbol)) = key.rsplit_once('.') {
        if !symbol.is_empty() {
            symbol_hint = Some(symbol);
        }
    }
    if let Some((_, symbol)) = key.rsplit_once('#') {
        if !symbol.is_empty() {
            symbol_hint = Some(symbol);
        }
    }

    // 5. Label-based symbol resolution.
    let candidates = index
        .labels
        .get(key)
        .or_else(|| symbol_hint.and_then(|s| index.labels.get(s)))
        .or_else(|| index.norm_labels.get(&normalize_key(key)))
        .or_else(|| {
            symbol_hint.and_then(|s| index.norm_labels.get(&normalize_key(s)))
        })
        .cloned()
        .unwrap_or_default();
    if !candidates.is_empty() {
        return resolve_candidate_list(
            graph,
            &candidates,
            source_file,
            imported,
        );
    }

    // 6. File-ish fallback: module path without extension or with '/' separators.
    if key.contains('/') || key.contains('.') {
        let mut matches: Vec<NodeId> = Vec::new();
        let key_stem = normalize_key(file_stem(key).unwrap_or(key));
        for (path_norm, id) in &index.all_file_nodes {
            if path_norm == &norm_path
                || path_norm.ends_with(&norm_path)
                || normalize_key(file_stem(path_norm).unwrap_or(path_norm)) == key_stem
            {
                matches.push(*id);
            }
        }
        if matches.len() == 1 {
            return Some(EndpointResolution {
                node: matches[0],
                exact: false,
                ambiguous: false,
            });
        }
    }

    None
}

fn resolve_symbol_candidates(
    graph: &GraphArena,
    index: &ResolveIndex,
    symbol: &str,
    prefix: Option<&str>,
    source_file: &str,
    imported: Option<&BTreeSet<String>>,
) -> Option<EndpointResolution> {
    let base = index
        .labels
        .get(symbol)
        .or_else(|| index.norm_labels.get(&normalize_key(symbol)))?;
    let mut filtered: Vec<NodeId> = Vec::new();
    if let Some(prefix) = prefix {
        let prefix_norm = normalize_path(prefix);
        let prefix_key = normalize_key(prefix);
        for &id in base {
            let Some(node) = graph.node(id) else { continue };
            let file = graph.resolve(node.file_path).unwrap_or("");
            let file_norm = normalize_path(file);
            let key_norm = graph
                .resolve(node.key)
                .map(normalize_key)
                .unwrap_or_default();
            if file_norm.ends_with(&prefix_norm)
                || file_norm.ends_with(&prefix_key)
                || normalize_key(file_stem(file).unwrap_or("")) == prefix_key
                || key_norm.starts_with(&format!("{prefix_key}_"))
                || key_norm.contains(&prefix_key)
            {
                filtered.push(id);
            }
        }
    }
    if filtered.is_empty() {
        filtered = base.clone();
    }
    resolve_candidate_list(graph, &filtered, source_file, imported)
}

fn resolve_candidate_list(
    graph: &GraphArena,
    candidates: &[NodeId],
    source_file: &str,
    imported: Option<&BTreeSet<String>>,
) -> Option<EndpointResolution> {
    if candidates.is_empty() {
        return None;
    }
    let mut sorted = candidates.to_vec();
    sorted.sort_unstable();
    sorted.dedup();

    if !source_file.is_empty() {
        let same_file: Vec<NodeId> = sorted
            .iter()
            .copied()
            .filter(|id| {
                graph
                    .node(*id)
                    .and_then(|n| graph.resolve(n.file_path))
                    .map(|f| f == source_file)
                    .unwrap_or(false)
            })
            .collect();
        if same_file.len() == 1 {
            return Some(EndpointResolution {
                node: same_file[0],
                exact: true,
                ambiguous: false,
            });
        }
        if same_file.len() > 1 {
            return Some(EndpointResolution {
                node: same_file[0],
                exact: false,
                ambiguous: true,
            });
        }
    }

    if let Some(imported) = imported {
        if !imported.is_empty() {
            let matching: Vec<NodeId> = sorted
                .iter()
                .copied()
                .filter(|id| {
                    let Some(node) = graph.node(*id) else { return false };
                    let file = graph.resolve(node.file_path).unwrap_or("");
                    let file_norm = normalize_path(file);
                    imported.contains(&file_norm)
                        || imported.contains(&file_norm.to_ascii_lowercase())
                        || file_stem(file)
                            .map(|s| imported.contains(&normalize_key(s)))
                            .unwrap_or(false)
                        || graph
                            .resolve(node.key)
                            .map(|k| imported.contains(&normalize_key(k)))
                            .unwrap_or(false)
                })
                .collect();
            if matching.len() == 1 {
                return Some(EndpointResolution {
                    node: matching[0],
                    exact: false,
                    ambiguous: false,
                });
            }
            if matching.len() > 1 {
                return Some(EndpointResolution {
                    node: matching[0],
                    exact: false,
                    ambiguous: true,
                });
            }
        }
    }

    if sorted.len() == 1 {
        Some(EndpointResolution {
            node: sorted[0],
            exact: false,
            ambiguous: false,
        })
    } else {
        Some(EndpointResolution {
            node: sorted[0],
            exact: false,
            ambiguous: true,
        })
    }
}

fn decide_provenance(
    declared: Option<Provenance>,
    src: &EndpointResolution,
    dst: &EndpointResolution,
) -> Provenance {
    match declared {
        Some(Provenance::Ambiguous) => Provenance::Ambiguous,
        _ if src.ambiguous || dst.ambiguous => Provenance::Ambiguous,
        Some(Provenance::Inferred) => Provenance::Inferred,
        Some(Provenance::Extracted) => {
            if src.exact && dst.exact {
                Provenance::Extracted
            } else {
                Provenance::Inferred
            }
        }
        None => {
            if src.exact && dst.exact {
                Provenance::Extracted
            } else {
                Provenance::Inferred
            }
        }
    }
}

fn provenance_rank(provenance: Provenance) -> u8 {
    match provenance {
        Provenance::Ambiguous => 1,
        Provenance::Inferred => 2,
        Provenance::Extracted => 3,
    }
}

fn resolve_weight(raw: &RawEdge, provenance: Provenance) -> f32 {
    weight_for_provenance(raw.confidence_score.or(raw.weight), provenance)
}

fn weight_for_provenance(raw_weight: Option<f32>, provenance: Provenance) -> f32 {
    let sanitized = raw_weight.filter(|w| is_finite_f32(*w) && *w >= 0.0);
    match provenance {
        Provenance::Extracted => match sanitized {
            Some(w) if w > 0.0 => w,
            _ => 1.0,
        },
        Provenance::Inferred => {
            let base = match sanitized {
                // Raw extractor edges carry weight=1.0 even when heuristic
                // confidence is lower; map that to the inferred default.
                Some(w) if w > 0.0 && w <= 0.85 => w,
                _ => 0.75,
            };
            clamp_f32(base, 0.5, 0.85)
        }
        Provenance::Ambiguous => {
            let base = match sanitized {
                Some(w) if w > 0.0 && w <= 0.5 => w,
                _ => 0.35,
            };
            clamp_f32(base, 0.2, 0.5)
        }
    }
}

fn clamp_f32(value: f32, min: f32, max: f32) -> f32 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

fn is_finite_f32(value: f32) -> bool {
    value == value && value != f32::INFINITY && value != f32::NEG_INFINITY
}

fn edge_kind_rank(kind: EdgeKind) -> u8 {
    match kind {
        EdgeKind::Defines => 0,
        EdgeKind::Imports => 1,
        EdgeKind::Calls => 2,
        EdgeKind::Inherits => 3,
        EdgeKind::Implements => 4,
        EdgeKind::References => 5,
        EdgeKind::Documents => 6,
    }
}

/// Map an extractor relation string onto the canonical [`EdgeKind`] set.
pub fn map_relation(relation: &str) -> EdgeKind {
    if let Some(kind) = EdgeKind::from_str(relation.trim()) {
        return kind;
    }
    match relation.trim().to_ascii_lowercase().as_str() {
        "contains" | "defines" | "declares" | "method" | "has" | "member"
        | "field" | "property" => EdgeKind::Defines,
        "imports" | "imports_from" | "dynamic_import" | "re_exports"
        | "re_exports_from" | "use" | "uses_module" | "include" => EdgeKind::Imports,
        "calls" | "call" | "indirect_call" | "invokes" | "dispatches_to"
        | "instantiates" | "constructs" => EdgeKind::Calls,
        "inherits" | "extends" | "mixes_in" | "embeds" => EdgeKind::Inherits,
        "implements" | "implements_interface" | "implements_trait" => {
            EdgeKind::Implements
        }
        "documents" | "rationale_for" | "documented_by" | "doc_ref" => {
            EdgeKind::Documents
        }
        _ => EdgeKind::References,
    }
}

/// Classify a raw extraction node into a canonical [`NodeKind`].
pub fn classify_node(raw: &RawNode) -> NodeKind {
    if let Some(kind) = raw.node_type.as_deref().and_then(parse_node_type) {
        return kind;
    }
    let file_type = raw.file_type.to_ascii_lowercase();
    if file_type == "concept" || file_type == "conceptual" {
        return NodeKind::Concept;
    }
    if file_type == "rationale" || file_type == "reasoning" {
        return NodeKind::Document;
    }
    if file_type == "document" || file_type == "doc" || file_type == "markdown" {
        return NodeKind::Document;
    }
    let source_base = basename(&raw.source_file);
    if !source_base.is_empty()
        && (raw.label == source_base
            || raw.label == raw.source_file
            || normalize_key(&raw.id)
                == normalize_key(&raw.source_file))
    {
        return NodeKind::File;
    }
    if file_type == "code" || file_type.is_empty() {
        return NodeKind::Function;
    }
    NodeKind::Concept
}

fn parse_node_type(raw: &str) -> Option<NodeKind> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "file" | "source_file" => Some(NodeKind::File),
        "module" | "package" | "namespace" | "mod" => Some(NodeKind::Module),
        "class" | "enum" | "object" | "record" | "impl" => Some(NodeKind::Class),
        "struct" | "union" => Some(NodeKind::Struct),
        "trait" | "interface" | "protocol" => Some(NodeKind::Trait),
        "function" | "func" | "fn" | "callable" | "constructor" | "method"
        | "arrow_function" => Some(NodeKind::Function),
        "method_def" | "member_function" => Some(NodeKind::Method),
        "variable" | "var" | "constant" | "const" | "field" | "property"
        | "parameter" | "local" => Some(NodeKind::Variable),
        "document" | "doc" | "markdown" | "heading" | "section" | "rationale" => {
            Some(NodeKind::Document)
        }
        "concept" | "topic" | "idea" | "note" => Some(NodeKind::Concept),
        _ => None,
    }
}

/// Parse a `L12` or `L12-L20` source location into a 1-based line span.
pub fn parse_source_location(location: Option<&str>) -> (u32, u32) {
    let Some(raw) = location else {
        return (0, 0);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (0, 0);
    }
    let body = trimmed
        .strip_prefix('L')
        .or_else(|| trimmed.strip_prefix('l'))
        .unwrap_or(trimmed);
    if let Some((start, end)) = body.split_once('-') {
        let start = start.trim().parse::<u32>().unwrap_or(0);
        let end = end
            .trim()
            .strip_prefix('L')
            .or_else(|| end.trim().strip_prefix('l'))
            .unwrap_or(end.trim())
            .parse::<u32>()
            .unwrap_or(start);
        (start, if end == 0 { start } else { end })
    } else if let Some((start, end)) = body.split_once("..") {
        let start = start.trim().parse::<u32>().unwrap_or(0);
        let end = end.trim().parse::<u32>().unwrap_or(start);
        (start, if end == 0 { start } else { end })
    } else {
        let line = body.trim().parse::<u32>().unwrap_or(0);
        (line, line)
    }
}

/// Normalize an identifier/path fragment for case-insensitive comparison.
pub fn normalize_key(value: &str) -> String {
    let mut out = String::new();
    let mut last_sep = false;
    for ch in value.chars() {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
            last_sep = false;
        } else if !out.is_empty() && !last_sep {
            out.push('_');
            last_sep = true;
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    out
}

fn normalize_path(value: &str) -> String {
    let mut out = String::new();
    let mut last_slash = false;
    for ch in value.replace('\\', "/").chars() {
        if ch == '/' {
            if !out.is_empty() && !last_slash {
                out.push('/');
                last_slash = true;
            }
        } else {
            out.push(ch);
            last_slash = false;
        }
    }
    while out.starts_with("./") {
        out.drain(..2);
    }
    out
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn file_stem(path: &str) -> Option<&str> {
    let base = basename(path);
    base.rsplit_once('.').map(|(stem, _)| stem)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use crate::arena::{EdgeKind, NodeKind, Provenance};
    use crate::ir::{ExtractionBatch, RawEdge, RawHyperedge, RawNode};

    fn sample_batch() -> ExtractionBatch {
        let mut batch = ExtractionBatch::new();
        batch.push_node(
            RawNode::new(
                "src_auth_rs_src_auth_rs",
                "auth.rs",
                "code",
                "src/auth.rs",
            )
            .with_source_location("L1")
            .with_type("file"),
        );
        batch.push_node(
            RawNode::new("src_auth_verify_token", "verify_token", "code", "src/auth.rs")
                .with_source_location("L10-L20")
                .with_type("function"),
        );
        batch.push_node(
            RawNode::new("src_api_handle", "handle", "code", "src/api.rs")
                .with_source_location("L5")
                .with_type("function"),
        );
        batch.push_node(
            RawNode::new("src_api_rs", "api.rs", "code", "src/api.rs")
                .with_source_location("L1")
                .with_type("file"),
        );
        batch.push_edge(
            RawEdge::new(
                "src_api_rs",
                "src_auth_rs_src_auth_rs",
                "imports",
                "EXTRACTED",
                "src/api.rs",
            )
            .with_source_location("L1"),
        );
        batch.push_edge(
            RawEdge::new("src_api_handle", "verify_token", "calls", "EXTRACTED", "src/api.rs")
                .with_source_location("L8"),
        );
        batch.push_edge(
            RawEdge::new(
                "src_api_handle",
                "src_auth_verify_token",
                "calls",
                "EXTRACTED",
                "src/api.rs",
            )
            .with_source_location("L9"),
        );
        batch
    }

    #[test]
    fn resolves_nodes_keys_lines_and_relation_aliases() {
        let batch = sample_batch();
        let graph = resolve_batch(&batch);
        assert_eq!(graph.nodes.len(), 4);
        let verify = graph
            .nodes
            .iter()
            .find(|n| graph.resolve(n.key) == Some("src_auth_verify_token"))
            .expect("verify node");
        assert_eq!(verify.kind, NodeKind::Function);
        assert_eq!(verify.line_start, 10);
        assert_eq!(verify.line_end, 20);
        assert_eq!(graph.resolve(verify.label), Some("verify_token"));
        assert_eq!(graph.resolve(verify.file_path), Some("src/auth.rs"));

        let file = graph
            .nodes
            .iter()
            .find(|n| graph.resolve(n.key) == Some("src_auth_rs_src_auth_rs"))
            .unwrap();
        assert_eq!(file.kind, NodeKind::File);

        let import = graph
            .edges
            .iter()
            .find(|e| e.relation == EdgeKind::Imports)
            .unwrap();
        assert_eq!(import.provenance, Provenance::Extracted);
        assert_eq!(import.weight, 1.0);
    }

    #[test]
    fn cross_file_label_resolution_is_inferred_and_ambiguous_is_tagged() {
        let mut batch = ExtractionBatch::new();
        batch.push_node(RawNode::new("a_file", "a.rs", "code", "a.rs").with_type("file"));
        batch.push_node(RawNode::new("a_fn", "helper", "code", "a.rs").with_type("function"));
        batch.push_node(RawNode::new("b_file", "b.rs", "code", "b.rs").with_type("file"));
        batch.push_node(RawNode::new("b_fn", "run", "code", "b.rs").with_type("function"));
        batch.push_node(RawNode::new("c_fn1", "dup", "code", "c.rs").with_type("function"));
        batch.push_node(RawNode::new("c_fn2", "dup", "code", "d.rs").with_type("function"));
        batch.push_edge(
            RawEdge::new("b_file", "a_file", "imports", "EXTRACTED", "b.rs"),
        );
        batch.push_edge(
            RawEdge::new("b_fn", "helper", "calls", "EXTRACTED", "b.rs"),
        );
        batch.push_edge(
            RawEdge::new("b_fn", "dup", "calls", "EXTRACTED", "b.rs"),
        );

        let graph = resolve_batch(&batch);
        let b_fn = graph
            .nodes
            .iter()
            .find(|n| graph.resolve(n.key) == Some("b_fn"))
            .unwrap()
            .id;
        let calls: Vec<_> = graph
            .edges
            .iter()
            .filter(|e| e.src == b_fn && e.relation == EdgeKind::Calls)
            .collect();
        assert_eq!(calls.len(), 2);

        let helper_edge = calls
            .iter()
            .find(|e| {
                graph
                    .node(e.dst)
                    .and_then(|n| graph.resolve(n.label))
                    == Some("helper")
            })
            .unwrap();
        assert_eq!(helper_edge.provenance, Provenance::Inferred);
        assert!(helper_edge.weight >= 0.5 && helper_edge.weight <= 0.85);

        let dup_edge = calls
            .iter()
            .find(|e| {
                graph
                    .node(e.dst)
                    .and_then(|n| graph.resolve(n.label))
                    == Some("dup")
            })
            .unwrap();
        assert_eq!(dup_edge.provenance, Provenance::Ambiguous);
        assert!(dup_edge.weight >= 0.2 && dup_edge.weight <= 0.5);
    }

    #[test]
    fn duplicate_edges_fold_and_hyperedges_expand() {
        let mut batch = ExtractionBatch::new();
        batch.push_node(RawNode::new("a", "a", "code", "a.rs"));
        batch.push_node(RawNode::new("b", "b", "code", "b.rs"));
        batch.push_node(RawNode::new("c", "c", "code", "c.rs"));
        batch.push_edge(RawEdge::new("a", "b", "calls", "INFERRED", "a.rs").with_weight(0.6));
        batch.push_edge(RawEdge::new("a", "b", "calls", "EXTRACTED", "a.rs").with_weight(1.0));
        let mut hyper = RawHyperedge::default();
        hyper.nodes = vec!["b".to_string(), "c".to_string()];
        hyper.relation = Some("references".to_string());
        hyper.confidence = Some("INFERRED".to_string());
        batch.push_hyperedge(hyper);

        let mut graph = GraphArena::new();
        let report = resolve_into(&mut graph, &batch);
        assert_eq!(report.nodes_added, 3);
        assert_eq!(report.edges_added, 2);
        assert_eq!(report.edges_merged, 1);
        assert_eq!(report.hyperedges_expanded, 1);
        let a_to_b = graph
            .edges
            .iter()
            .find(|e| e.relation == EdgeKind::Calls)
            .unwrap();
        assert_eq!(a_to_b.provenance, Provenance::Extracted);
        assert_eq!(a_to_b.weight, 1.0);
    }

    #[test]
    fn relation_mapping_and_location_parsing() {
        assert_eq!(map_relation("contains"), EdgeKind::Defines);
        assert_eq!(map_relation("imports_from"), EdgeKind::Imports);
        assert_eq!(map_relation("indirect_call"), EdgeKind::Calls);
        assert_eq!(map_relation("rationale_for"), EdgeKind::Documents);
        assert_eq!(map_relation("weird_relation"), EdgeKind::References);
        assert_eq!(parse_source_location(Some("L12")), (12, 12));
        assert_eq!(parse_source_location(Some("L12-L18")), (12, 18));
        assert_eq!(parse_source_location(None), (0, 0));
        assert_eq!(normalize_key("Src/Auth::Verify-Token"), "src_auth_verify_token");
    }
}
