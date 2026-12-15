//! Neighborhood expansion, shortest paths, and node explanation.
//!
//! All traversals build a deterministic local adjacency view from the arena's
//! edge table (so they work even if callers have not rebuilt CSR caches yet).

use alloc::collections::{BTreeSet, BinaryHeap, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt;

use crate::arena::{
    CommunityId, EdgeId, EdgeKind, GraphArena, NodeId, NodeKind, Provenance,
};

/// Selector accepted by query helpers such as [`path`] and [`explain`].
///
/// Implemented for [`NodeId`], `u32`, `&str`, and [`String`], allowing callers
/// to address nodes either by dense ID or by key/label.
pub trait NodeSelector {
    /// Resolve this selector to an arena node, if present.
    fn select_node(&self, graph: &GraphArena) -> Option<NodeId>;
}

impl NodeSelector for NodeId {
    fn select_node(&self, graph: &GraphArena) -> Option<NodeId> {
        if self.index() < graph.nodes.len() {
            Some(*self)
        } else {
            None
        }
    }
}

impl NodeSelector for u32 {
    fn select_node(&self, graph: &GraphArena) -> Option<NodeId> {
        let id = NodeId(*self);
        if id.index() < graph.nodes.len() {
            Some(id)
        } else {
            None
        }
    }
}

impl NodeSelector for String {
    fn select_node(&self, graph: &GraphArena) -> Option<NodeId> {
        find_node_by_text(graph, self)
    }
}

impl NodeSelector for &String {
    fn select_node(&self, graph: &GraphArena) -> Option<NodeId> {
        find_node_by_text(graph, self)
    }
}

impl NodeSelector for &str {
    fn select_node(&self, graph: &GraphArena) -> Option<NodeId> {
        find_node_by_text(graph, self)
    }
}

fn find_node_by_text(graph: &GraphArena, text: &str) -> Option<NodeId> {
    let needle = text.trim();
    if needle.is_empty() {
        return None;
    }
    // Exact key match.
    if let Some(node) = graph
        .nodes
        .iter()
        .find(|n| graph.resolve(n.key) == Some(needle))
    {
        return Some(node.id);
    }
    // Exact label match (choose highest degree, then lowest ID).
    if let Some(node) = best_label_match(graph, needle, true) {
        return Some(node);
    }
    // Case-insensitive label/key match.
    if let Some(node) = best_label_match(graph, needle, false) {
        return Some(node);
    }
    // Key suffix `::symbol` or `#symbol`.
    if let Some(node) = graph.nodes.iter().find(|n| {
        graph
            .resolve(n.key)
            .map(|key| {
                key.rsplit_once("::")
                    .map(|(_, s)| s == needle)
                    .unwrap_or(false)
                    || key.rsplit_once('#')
                        .map(|(_, s)| s == needle)
                        .unwrap_or(false)
            })
            .unwrap_or(false)
    }) {
        return Some(node.id);
    }
    // Normalized key/label match.
    let norm_needle = normalize_text(needle);
    let mut matches: Vec<NodeId> = Vec::new();
    for node in graph.nodes.iter() {
        let key_ok = graph
            .resolve(node.key)
            .map(|k| normalize_text(k) == norm_needle)
            .unwrap_or(false);
        let label_ok = graph
            .resolve(node.label)
            .map(|l| normalize_text(l) == norm_needle)
            .unwrap_or(false);
        if key_ok || label_ok {
            matches.push(node.id);
        }
    }
    if matches.len() == 1 {
        return Some(matches[0]);
    }
    if matches.len() > 1 {
        return matches
            .into_iter()
            .max_by_key(|id| {
                let n = graph.node(*id).unwrap();
                (n.degree_in + n.degree_out, core::cmp::Reverse(id.0))
            });
    }
    // Substring fallback (label first, then key), preferring highest degree.
    let lower_needle = needle.to_lowercase();
    let mut candidates: Vec<(u32, NodeId)> = Vec::new();
    for node in graph.nodes.iter() {
        let label = graph.resolve(node.label).unwrap_or("").to_lowercase();
        let key = graph.resolve(node.key).unwrap_or("").to_lowercase();
        if label.contains(&lower_needle) || key.contains(&lower_needle) {
            candidates.push((node.degree_in + node.degree_out, node.id));
        }
    }
    candidates
        .into_iter()
        .max_by_key(|(degree, id)| (*degree, core::cmp::Reverse(id.0)))
        .map(|(_, id)| id)
}

fn best_label_match(
    graph: &GraphArena,
    needle: &str,
    case_sensitive: bool,
) -> Option<NodeId> {
    let mut matches: Vec<NodeId> = Vec::new();
    for node in graph.nodes.iter() {
        let label = graph.resolve(node.label).unwrap_or("");
        let ok = if case_sensitive {
            label == needle
        } else {
            label.to_lowercase() == needle.to_lowercase()
        };
        if ok {
            matches.push(node.id);
        }
    }
    matches
        .into_iter()
        .max_by_key(|id| {
            let n = graph.node(*id).unwrap();
            (n.degree_in + n.degree_out, core::cmp::Reverse(id.0))
        })
}

fn normalize_text(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        }
    }
    out
}

/// Traversal strategy for neighborhood expansion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraversalMode {
    /// Breadth-first expansion.
    Bfs,
    /// Depth-first expansion.
    Dfs,
}

/// Result of [`query`] / [`query_with_mode`].
#[derive(Debug, Clone, PartialEq)]
pub struct QueryResult {
    /// Selected node IDs in traversal order.
    pub nodes: Vec<NodeId>,
    /// Induced edges between selected nodes, ordered by [`EdgeId`].
    pub edges: Vec<EdgeId>,
    /// Expansion depth at which each selected node was reached.
    pub depths: Vec<usize>,
    /// Relevance scores for each selected node (0 for expanded-only nodes).
    pub scores: Vec<i64>,
    /// Estimated token cost consumed by the selected nodes.
    pub tokens_used: usize,
    /// Number of nodes discovered before budget truncation.
    pub total_discovered: usize,
    /// True if the token budget prevented including all discovered nodes.
    pub truncated: bool,
    /// Traversal strategy used.
    pub mode: TraversalMode,
}

impl QueryResult {
    /// Number of nodes in the result.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether the result contains no nodes.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Whether a node is part of the result.
    pub fn contains(&self, node: NodeId) -> bool {
        self.nodes.contains(&node)
    }
}

/// Token-budgeted neighborhood expansion from nodes matching `term`.
///
/// Uses BFS by default. `budget` is an approximate token budget; each node
/// costs at least one token (more for multi-word labels).
pub fn query(
    graph: &GraphArena,
    term: &str,
    depth: usize,
    budget: usize,
) -> QueryResult {
    query_with_mode(graph, term, depth, budget, TraversalMode::Bfs)
}

/// BFS neighborhood expansion.
pub fn query_bfs(
    graph: &GraphArena,
    term: &str,
    depth: usize,
    budget: usize,
) -> QueryResult {
    query_with_mode(graph, term, depth, budget, TraversalMode::Bfs)
}

/// DFS neighborhood expansion.
pub fn query_dfs(
    graph: &GraphArena,
    term: &str,
    depth: usize,
    budget: usize,
) -> QueryResult {
    query_with_mode(graph, term, depth, budget, TraversalMode::Dfs)
}

/// Neighborhood expansion with an explicit [`TraversalMode`].
pub fn query_with_mode(
    graph: &GraphArena,
    term: &str,
    depth: usize,
    budget: usize,
    mode: TraversalMode,
) -> QueryResult {
    let seeds = matching_seeds(graph, term);
    if seeds.is_empty() {
        return QueryResult {
            nodes: Vec::new(),
            edges: Vec::new(),
            depths: Vec::new(),
            scores: Vec::new(),
            tokens_used: 0,
            total_discovered: 0,
            truncated: false,
            mode,
        };
    }

    let n = graph.nodes.len();
    let adjacency = undirected_adjacency(graph);
    let mut visited = vec![false; n];
    let mut nodes: Vec<NodeId> = Vec::new();
    let mut depths: Vec<usize> = Vec::new();
    let mut scores: Vec<i64> = Vec::new();
    let mut tokens_used = 0usize;
    let mut truncated = false;
    let mut total_discovered = seeds.len();

    match mode {
        TraversalMode::Bfs => {
            let mut queue: VecDeque<(NodeId, usize, i64)> = VecDeque::new();
            for (seed, score) in seeds.iter().copied() {
                if visited[seed.index()] {
                    continue;
                }
                let cost = node_token_cost(graph, seed);
                if tokens_used + cost > budget {
                    truncated = true;
                    break;
                }
                visited[seed.index()] = true;
                tokens_used += cost;
                nodes.push(seed);
                depths.push(0);
                scores.push(score);
                queue.push_back((seed, 0, score));
            }
            while let Some((current, current_depth, _)) = queue.pop_front() {
                if current_depth >= depth {
                    continue;
                }
                for &(neighbor, _edge_id) in &adjacency[current.index()] {
                    if visited[neighbor.index()] {
                        continue;
                    }
                    let cost = node_token_cost(graph, neighbor);
                    if tokens_used + cost > budget {
                        truncated = true;
                        total_discovered += 1;
                        continue;
                    }
                    visited[neighbor.index()] = true;
                    tokens_used += cost;
                    nodes.push(neighbor);
                    depths.push(current_depth + 1);
                    scores.push(0);
                    total_discovered += 1;
                    queue.push_back((neighbor, current_depth + 1, 0));
                }
            }
        }
        TraversalMode::Dfs => {
            let mut stack: Vec<(NodeId, usize, i64, bool)> = Vec::new();
            for (seed, score) in seeds.iter().rev().copied() {
                stack.push((seed, 0, score, true));
            }
            while let Some((current, current_depth, score, _is_seed)) = stack.pop() {
                if visited[current.index()] {
                    continue;
                }
                let cost = node_token_cost(graph, current);
                if tokens_used + cost > budget {
                    truncated = true;
                    continue;
                }
                visited[current.index()] = true;
                tokens_used += cost;
                nodes.push(current);
                depths.push(current_depth);
                scores.push(score);
                if current_depth < depth {
                    let neighbors = &adjacency[current.index()];
                    for &(neighbor, _edge_id) in neighbors.iter().rev() {
                        if !visited[neighbor.index()] {
                            stack.push((neighbor, current_depth + 1, 0, false));
                        }
                    }
                }
            }
            total_discovered = nodes.len() + if truncated { 1 } else { 0 };
        }
    }

    // Include induced edges between selected nodes.
    let mut selected = vec![false; n];
    for node in &nodes {
        selected[node.index()] = true;
    }
    let mut edges = Vec::new();
    for edge in graph.edges.iter() {
        let u = edge.src.index();
        let v = edge.dst.index();
        if u < n && v < n && selected[u] && selected[v] {
            edges.push(edge.id);
        }
    }

    QueryResult {
        nodes,
        edges,
        depths,
        scores,
        tokens_used,
        total_discovered,
        truncated,
        mode,
    }
}

fn matching_seeds(graph: &GraphArena, term: &str) -> Vec<(NodeId, i64)> {
    let trimmed = term.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let needle = trimmed.to_lowercase();
    let tokens: Vec<String> = needle
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(String::from)
        .collect();
    let mut seeds: Vec<(NodeId, i64)> = Vec::new();
    for node in graph.nodes.iter() {
        let label = graph.resolve(node.label).unwrap_or("").to_lowercase();
        let key = graph.resolve(node.key).unwrap_or("").to_lowercase();
        let file = graph.resolve(node.file_path).unwrap_or("").to_lowercase();
        let mut score: i64 = 0;
        if label == needle {
            score += 1000;
        } else if label.contains(&needle) {
            score += 300;
        }
        if key == needle {
            score += 800;
        } else if key.contains(&needle) {
            score += 150;
        }
        if file.contains(&needle) {
            score += 50;
        }
        for token in &tokens {
            if label.contains(token) {
                score += 100;
            }
            if key.contains(token) {
                score += 40;
            }
            if file.contains(token) {
                score += 10;
            }
        }
        if score > 0 {
            seeds.push((node.id, score));
        }
    }
    seeds.sort_by(|a, b| {
        b.1.cmp(&a.1).then_with(|| {
            let da = graph
                .node(a.0)
                .map(|n| n.degree_in + n.degree_out)
                .unwrap_or(0);
            let db = graph
                .node(b.0)
                .map(|n| n.degree_in + n.degree_out)
                .unwrap_or(0);
            db.cmp(&da).then_with(|| a.0.cmp(&b.0))
        })
    });
    seeds
}

fn node_token_cost(graph: &GraphArena, node: NodeId) -> usize {
    let record = graph.node(node);
    let label = record
        .and_then(|n| graph.resolve(n.label))
        .unwrap_or("");
    label.split_whitespace().count().max(1)
}

fn undirected_adjacency(graph: &GraphArena) -> Vec<Vec<(NodeId, EdgeId)>> {
    let n = graph.nodes.len();
    let mut adjacency: Vec<Vec<(NodeId, EdgeId)>> = vec![Vec::new(); n];
    for edge in graph.edges.iter() {
        let u = edge.src.index();
        let v = edge.dst.index();
        if u >= n || v >= n {
            continue;
        }
        adjacency[u].push((edge.dst, edge.id));
        if u != v {
            adjacency[v].push((edge.src, edge.id));
        }
    }
    for row in &mut adjacency {
        row.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    }
    adjacency
}

/// A single hop in a resolved shortest path.
#[derive(Debug, Clone, PartialEq)]
pub struct PathHop {
    /// Edge used for this hop.
    pub edge: EdgeId,
    /// Node departed.
    pub from: NodeId,
    /// Node arrived at.
    pub to: NodeId,
    /// Edge provenance.
    pub provenance: Provenance,
    /// Edge structural weight.
    pub weight: f32,
}

/// Result of weighted shortest-path search.
#[derive(Debug, Clone, PartialEq)]
pub struct PathResult {
    /// Node sequence from source to destination.
    pub nodes: Vec<NodeId>,
    /// Edge IDs traversed in order.
    pub edges: Vec<EdgeId>,
    /// Number of hops.
    pub hops: usize,
    /// Total weighted cost (`sum 1 / weight`).
    pub cost: f32,
    /// Weakest provenance among the traversed edges.
    pub weakest_provenance: Provenance,
    /// Minimum edge weight along the path.
    pub min_weight: f32,
    /// Hop-level details.
    pub path: Vec<PathHop>,
}

/// Find a weighted shortest path between two nodes.
///
/// The search treats edges as undirected (matching the oracle graph view) and
/// uses confidence-aware cost `1 / weight`, so high-confidence edges are
/// preferred and equal-weight paths degrade to fewest hops.
pub fn path<S: NodeSelector, T: NodeSelector>(
    graph: &GraphArena,
    src: S,
    dst: T,
) -> Option<PathResult> {
    path_with_direction(graph, src, dst, false)
}

/// Alias for [`path`].
pub fn shortest_path<S: NodeSelector, T: NodeSelector>(
    graph: &GraphArena,
    src: S,
    dst: T,
) -> Option<PathResult> {
    path(graph, src, dst)
}

/// Weighted shortest path with an explicit directedness flag.
pub fn path_with_direction<S: NodeSelector, T: NodeSelector>(
    graph: &GraphArena,
    src: S,
    dst: T,
    directed: bool,
) -> Option<PathResult> {
    let src = src.select_node(graph)?;
    let dst = dst.select_node(graph)?;
    if src == dst {
        return Some(PathResult {
            nodes: vec![src],
            edges: Vec::new(),
            hops: 0,
            cost: 0.0,
            weakest_provenance: Provenance::Extracted,
            min_weight: 1.0,
            path: Vec::new(),
        });
    }
    let n = graph.nodes.len();
    let mut adjacency: Vec<Vec<(NodeId, EdgeId, f32)>> = vec![Vec::new(); n];
    for edge in graph.edges.iter() {
        let u = edge.src.index();
        let v = edge.dst.index();
        if u >= n || v >= n || (u == v) {
            continue;
        }
        let weight = if edge.weight.is_finite() && edge.weight > 0.0 {
            edge.weight
        } else {
            1.0
        };
        let cost = 1.0 / weight;
        adjacency[u].push((edge.dst, edge.id, cost));
        if !directed {
            adjacency[v].push((edge.src, edge.id, cost));
        }
    }
    for row in &mut adjacency {
        row.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    }

    let mut dist = vec![f64::INFINITY; n];
    let mut prev_node: Vec<Option<NodeId>> = vec![None; n];
    let mut prev_edge: Vec<Option<EdgeId>> = vec![None; n];
    let mut heap: BinaryHeap<HeapItem> = BinaryHeap::new();
    dist[src.index()] = 0.0;
    heap.push(HeapItem {
        cost: 0.0,
        node: src,
    });

    while let Some(item) = heap.pop() {
        if item.cost > dist[item.node.index()] + 1e-12 {
            continue;
        }
        if item.node == dst {
            break;
        }
        for &(neighbor, edge_id, step_cost) in &adjacency[item.node.index()] {
            let next_cost = item.cost + step_cost as f64;
            let old = dist[neighbor.index()];
            let better = next_cost + 1e-12 < old
                || ((next_cost - old).abs_compat() <= 1e-12
                    && prev_edge[neighbor.index()]
                        .map(|existing| edge_id < existing)
                        .unwrap_or(old.is_infinite()));
            if better {
                dist[neighbor.index()] = next_cost;
                prev_node[neighbor.index()] = Some(item.node);
                prev_edge[neighbor.index()] = Some(edge_id);
                heap.push(HeapItem {
                    cost: next_cost,
                    node: neighbor,
                });
            }
        }
    }

    if !dist[dst.index()].is_finite() {
        return None;
    }

    let mut rev_nodes = Vec::new();
    let mut rev_edges = Vec::new();
    let mut cursor = dst;
    rev_nodes.push(cursor);
    while cursor != src {
        let prev = prev_node[cursor.index()]?;
        let edge = prev_edge[cursor.index()]?;
        rev_edges.push((edge, prev, cursor));
        rev_nodes.push(prev);
        cursor = prev;
    }
    rev_nodes.reverse();
    rev_edges.reverse();

    let mut hops = Vec::with_capacity(rev_edges.len());
    let mut edges = Vec::with_capacity(rev_edges.len());
    let mut weakest = Provenance::Extracted;
    let mut min_weight = f32::INFINITY;
    for (edge_id, from, to) in rev_edges {
        let record = graph.edge(edge_id)?;
        hops.push(PathHop {
            edge: edge_id,
            from,
            to,
            provenance: record.provenance,
            weight: record.weight,
        });
        edges.push(edge_id);
        if provenance_strength(record.provenance) < provenance_strength(weakest) {
            weakest = record.provenance;
        }
        if record.weight.is_finite() && record.weight < min_weight {
            min_weight = record.weight;
        }
    }
    if min_weight == f32::INFINITY {
        min_weight = 1.0;
    }

    Some(PathResult {
        nodes: rev_nodes,
        edges,
        hops: hops.len(),
        cost: dist[dst.index()] as f32,
        weakest_provenance: weakest,
        min_weight,
        path: hops,
    })
}

trait FloatCompat {
    fn abs_compat(self) -> f64;
}

impl FloatCompat for f64 {
    fn abs_compat(self) -> f64 {
        if self < 0.0 {
            -self
        } else {
            self
        }
    }
}

fn provenance_strength(provenance: Provenance) -> u8 {
    match provenance {
        Provenance::Ambiguous => 1,
        Provenance::Inferred => 2,
        Provenance::Extracted => 3,
    }
}

#[derive(Debug, Clone, Copy)]
struct HeapItem {
    cost: f64,
    node: NodeId,
}

impl PartialEq for HeapItem {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost && self.node == other.node
    }
}

impl Eq for HeapItem {}

impl PartialOrd for HeapItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HeapItem {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(Ordering::Equal)
            .then_with(|| other.node.cmp(&self.node))
    }
}

/// Direction of an edge relative to an explained node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionDirection {
    /// Node is the edge source.
    Outgoing,
    /// Node is the edge destination.
    Incoming,
}

/// A connection adjacent to an explained node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// Edge direction relative to the explained node.
    pub direction: ConnectionDirection,
    /// Edge identifier.
    pub edge: EdgeId,
    /// The neighboring node.
    pub neighbor: NodeId,
    /// Neighbor key.
    pub neighbor_key: String,
    /// Neighbor label.
    pub neighbor_label: String,
    /// Edge relation category.
    pub relation: EdgeKind,
    /// Edge provenance.
    pub provenance: Provenance,
}

/// Summary returned by [`explain`].
#[derive(Debug, Clone, PartialEq)]
pub struct ExplainResult {
    /// Node identifier.
    pub node: NodeId,
    /// Canonical key.
    pub key: String,
    /// Display label.
    pub label: String,
    /// Node category.
    pub kind: NodeKind,
    /// Repo-relative source path.
    pub file_path: String,
    /// Start line.
    pub line_start: u32,
    /// End line.
    pub line_end: u32,
    /// Assigned community.
    pub community: CommunityId,
    /// Human-readable community label if available.
    pub community_name: Option<String>,
    /// Incoming degree.
    pub degree_in: u32,
    /// Outgoing degree.
    pub degree_out: u32,
    /// Total degree.
    pub degree: u32,
    /// Adjacent edges in deterministic edge order.
    pub connections: Vec<Connection>,
    /// Human-readable architectural role summary.
    pub summary: String,
}

impl fmt::Display for ExplainResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.summary)
    }
}

/// Alias for [`explain`].
pub fn explain_node<S: NodeSelector>(
    graph: &GraphArena,
    selector: S,
) -> Option<ExplainResult> {
    explain(graph, selector)
}

/// Summarize a node's identity, community, degree, and immediate connections.
pub fn explain<S: NodeSelector>(
    graph: &GraphArena,
    selector: S,
) -> Option<ExplainResult> {
    let node_id = selector.select_node(graph)?;
    let node = graph.node(node_id)?;
    let key = graph.resolve(node.key).unwrap_or("").into();
    let label = graph.resolve(node.label).unwrap_or("").into();
    let file_path: String = graph.resolve(node.file_path).unwrap_or("").into();
    let community_name = graph
        .community_labels
        .get(&node.community)
        .cloned();

    let mut connections = Vec::new();
    for edge in graph.edges.iter() {
        if edge.src == node_id {
            let neighbor = edge.dst;
            let neighbor_node = graph.node(neighbor);
            connections.push(Connection {
                direction: ConnectionDirection::Outgoing,
                edge: edge.id,
                neighbor,
                neighbor_key: neighbor_node
                    .and_then(|n| graph.resolve(n.key))
                    .unwrap_or("")
                    .into(),
                neighbor_label: neighbor_node
                    .and_then(|n| graph.resolve(n.label))
                    .unwrap_or("")
                    .into(),
                relation: edge.relation,
                provenance: edge.provenance,
            });
        }
        if edge.dst == node_id && edge.src != node_id {
            let neighbor = edge.src;
            let neighbor_node = graph.node(neighbor);
            connections.push(Connection {
                direction: ConnectionDirection::Incoming,
                edge: edge.id,
                neighbor,
                neighbor_key: neighbor_node
                    .and_then(|n| graph.resolve(n.key))
                    .unwrap_or("")
                    .into(),
                neighbor_label: neighbor_node
                    .and_then(|n| graph.resolve(n.label))
                    .unwrap_or("")
                    .into(),
                relation: edge.relation,
                provenance: edge.provenance,
            });
        }
    }

    let mut neighbors: BTreeSet<NodeId> = BTreeSet::new();
    let mut files: BTreeSet<String> = BTreeSet::new();
    for conn in &connections {
        neighbors.insert(conn.neighbor);
        if let Some(n) = graph.node(conn.neighbor) {
            if let Some(path) = graph.resolve(n.file_path) {
                files.insert(path.into());
            }
        }
    }

    let degree_in = node.degree_in;
    let degree_out = node.degree_out;
    let degree = degree_in.saturating_add(degree_out);
    let community_text = match &community_name {
        Some(name) => format!("community {} ({})", node.community.0, name),
        None => format!("community {}", node.community.0),
    };
    let location = if node.line_start > 0 {
        format!("{}:L{}", file_path, node.line_start)
    } else {
        file_path.clone()
    };
    let summary = format!(
        "Node: {} [key={}] kind={} at {} in {}\nDegree: {} (in={}, out={}) across {} neighbors / {} connections touching {} file(s)",
        label,
        key,
        node.kind.as_str(),
        location,
        community_text,
        degree,
        degree_in,
        degree_out,
        neighbors.len(),
        connections.len(),
        files.len(),
    );

    Some(ExplainResult {
        node: node_id,
        key,
        label,
        kind: node.kind,
        file_path,
        line_start: node.line_start,
        line_end: node.line_end,
        community: node.community,
        community_name,
        degree_in,
        degree_out,
        degree,
        connections,
        summary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{CommunityId, EdgeKind, GraphArena, NodeKind, Provenance};

    fn build_graph() -> (GraphArena, NodeId, NodeId, NodeId, NodeId) {
        let mut g = GraphArena::new();
        let auth = g.add_node(
            "src_auth_login",
            "auth_login",
            NodeKind::Function,
            "src/auth.rs",
            1,
            10,
        );
        let mw = g.add_node(
            "src_auth_middleware",
            "auth_middleware",
            NodeKind::Function,
            "src/auth.rs",
            12,
            20,
        );
        let api = g.add_node(
            "src_api_handler",
            "api_handler",
            NodeKind::Function,
            "src/api.rs",
            1,
            8,
        );
        let db = g.add_node(
            "src_db_query",
            "db_query",
            NodeKind::Function,
            "src/db.rs",
            1,
            8,
        );
        g.add_edge(auth, mw, EdgeKind::Calls, Provenance::Extracted, 1.0);
        g.add_edge(mw, api, EdgeKind::Calls, Provenance::Extracted, 1.0);
        g.add_edge(api, db, EdgeKind::Calls, Provenance::Inferred, 0.8);
        g.add_edge(auth, db, EdgeKind::Calls, Provenance::Ambiguous, 0.1);
        g.nodes.as_mut_slice()[0].community = CommunityId(1);
        g.nodes.as_mut_slice()[1].community = CommunityId(1);
        g.nodes.as_mut_slice()[2].community = CommunityId(2);
        g.nodes.as_mut_slice()[3].community = CommunityId(2);
        g.community_labels
            .insert(CommunityId(1), "auth".into());
        g.community_labels
            .insert(CommunityId(2), "data".into());
        (g, auth, mw, api, db)
    }

    #[test]
    fn query_finds_seeds_and_expands_bfs_within_depth() {
        let (g, auth, mw, api, _db) = build_graph();
        let res = query(&g, "auth", 1, 100);
        assert_eq!(res.mode, TraversalMode::Bfs);
        assert!(res.contains(auth));
        assert!(res.contains(mw));
        assert!(res.contains(api)); // depth 1 from mw? mw is depth0 seed as well in auth file/label? mw label auth_middleware yes seed
        assert!(!res.truncated);
        assert!(!res.edges.is_empty());
        assert_eq!(res.nodes.len(), res.depths.len());
        assert_eq!(res.nodes.len(), res.scores.len());

        let depth0 = query(&g, "auth", 0, 100);
        assert!(depth0.contains(auth));
        assert!(depth0.contains(mw));
        assert!(!depth0.contains(api));
    }

    #[test]
    fn query_respects_token_budget_and_truncates() {
        let (g, _auth, _mw, _api, _db) = build_graph();
        let res = query(&g, "auth", 3, 1);
        assert!(res.truncated);
        assert_eq!(res.nodes.len(), 1);
        assert_eq!(res.tokens_used, 1);
        let empty = query(&g, "nonexistent_term_zzz", 2, 100);
        assert!(empty.is_empty());
    }

    #[test]
    fn query_dfs_uses_dfs_mode() {
        let (g, _auth, _mw, api, _db) = build_graph();
        let res = query_dfs(&g, "api", 2, 100);
        assert_eq!(res.mode, TraversalMode::Dfs);
        assert!(res.contains(api));
        assert!(res.len() >= 2);
    }

    #[test]
    fn weighted_path_prefers_high_confidence_edges() {
        let (g, auth, _mw, _api, db) = build_graph();
        // auth -> mw -> api -> db has cost 1 + 1 + 1.25 = 3.25
        // direct auth -> db has cost 10 (weight 0.1)
        let result = path(&g, auth, db).unwrap();
        assert_eq!(result.hops, 3);
        assert_eq!(result.nodes.first().copied(), Some(auth));
        assert_eq!(result.nodes.last().copied(), Some(db));
        assert_eq!(result.weakest_provenance, Provenance::Inferred);
        assert_eq!(result.edges.len(), 3);
        assert!(result.cost < 5.0);

        // String selectors work too.
        let by_text = path(&g, "auth_login", "db_query").unwrap();
        assert_eq!(by_text.nodes, result.nodes);
    }

    #[test]
    fn path_handles_same_node_and_missing_path() {
        let (g, auth, _mw, _api, _db) = build_graph();
        let same = path(&g, auth, auth).unwrap();
        assert_eq!(same.hops, 0);
        assert_eq!(same.nodes, vec![auth]);
        assert!(path(&g, NodeId(99), auth).is_none());
    }

    #[test]
    fn explain_summarizes_node_and_connections() {
        let (g, auth, mw, api, _db) = build_graph();
        let info = explain(&g, auth).unwrap();
        assert_eq!(info.node, auth);
        assert_eq!(info.label, "auth_login");
        assert_eq!(info.kind, NodeKind::Function);
        assert_eq!(info.community, CommunityId(1));
        assert_eq!(info.community_name.as_deref(), Some("auth"));
        assert_eq!(info.connections.len(), 2);
        assert!(info.connections.iter().any(|c| c.neighbor == mw && c.direction == ConnectionDirection::Outgoing));
        assert!(info.summary.contains("auth_login"));
        assert!(info.summary.contains("Degree: 2"));
        let by_key = explain(&g, "src_api_handler").unwrap();
        assert_eq!(by_key.node, api);
    }
}
