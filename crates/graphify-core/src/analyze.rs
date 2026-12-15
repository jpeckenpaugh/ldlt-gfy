//! God-node centrality, bridge detection, and surprise-edge scoring.
//!
//! All analyses operate on the arena's dense node/edge tables and are
//! deterministic: degree ties are broken by ascending [`NodeId`], edge ties by
//! ascending [`EdgeId`].

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::arena::{CommunityId, EdgeId, GraphArena, NodeId, NodeKind, Provenance};

/// A high-degree node (god node) ranked by total incident degree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GodNode {
    /// Dense node identifier.
    pub node: NodeId,
    /// Canonical node key.
    pub key: String,
    /// Human-readable label.
    pub label: String,
    /// Node category.
    pub kind: NodeKind,
    /// Total degree (`degree_in + degree_out`).
    pub degree: u32,
    /// Incoming edge count.
    pub degree_in: u32,
    /// Outgoing edge count.
    pub degree_out: u32,
}

/// A cross-community edge, optionally scored for "surprise" value.
#[derive(Debug, Clone, PartialEq)]
pub struct BridgeEdge {
    /// Edge identifier.
    pub edge: EdgeId,
    /// Source node.
    pub src: NodeId,
    /// Destination node.
    pub dst: NodeId,
    /// Community of the source endpoint.
    pub src_community: CommunityId,
    /// Community of the destination endpoint.
    pub dst_community: CommunityId,
    /// Edge relation category.
    pub relation: crate::arena::EdgeKind,
    /// Edge provenance/confidence class.
    pub provenance: Provenance,
    /// Structural confidence weight.
    pub weight: f32,
    /// Deterministic surprise score (higher = more surprising).
    pub surprise_score: f32,
}

/// A weakly connected component of the graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    /// Component index, sorted by descending component size then minimum node ID.
    pub id: usize,
    /// Node IDs in ascending order.
    pub nodes: Vec<NodeId>,
}

impl Component {
    /// Number of nodes in the component.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether the component is empty.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

/// Return the top-`top_k` nodes ordered by total incident degree.
pub fn god_nodes(graph: &GraphArena, top_k: usize) -> Vec<GodNode> {
    if top_k == 0 {
        return Vec::new();
    }
    let mut ranked: Vec<(NodeId, u32, u32, u32)> = graph
        .nodes
        .iter()
        .map(|n| (n.id, n.degree_in + n.degree_out, n.degree_in, n.degree_out))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    ranked.truncate(top_k);
    ranked
        .into_iter()
        .map(|(node, degree, degree_in, degree_out)| {
            let record = graph.node(node);
            GodNode {
                node,
                key: record
                    .and_then(|n| graph.resolve(n.key))
                    .unwrap_or("")
                    .into(),
                label: record
                    .and_then(|n| graph.resolve(n.label))
                    .unwrap_or("")
                    .into(),
                kind: record.map(|n| n.kind).unwrap_or(NodeKind::Function),
                degree,
                degree_in,
                degree_out,
            }
        })
        .collect()
}

/// Alias for [`god_nodes`].
pub fn top_degree_nodes(graph: &GraphArena, top_k: usize) -> Vec<GodNode> {
    god_nodes(graph, top_k)
}

/// Return cross-community edges sorted by descending surprise score.
///
/// The score boosts ambiguous/inferred and cross-file connections, which are
/// the edges most likely to reveal non-obvious architectural coupling.
pub fn bridge_edges(graph: &GraphArena, top_k: usize) -> Vec<BridgeEdge> {
    if top_k == 0 {
        return Vec::new();
    }
    let mut all = collect_bridge_edges(graph);
    sort_bridge_edges(&mut all);
    all.truncate(top_k);
    all
}

/// Return all cross-community edges sorted by descending surprise score.
pub fn all_bridge_edges(graph: &GraphArena) -> Vec<BridgeEdge> {
    let mut all = collect_bridge_edges(graph);
    sort_bridge_edges(&mut all);
    all
}

fn sort_bridge_edges(edges: &mut [BridgeEdge]) {
    edges.sort_by(|a, b| {
        provenance_surprise(b.provenance)
            .cmp(&provenance_surprise(a.provenance))
            .then_with(|| {
                b.surprise_score
                    .partial_cmp(&a.surprise_score)
                    .unwrap_or(core::cmp::Ordering::Equal)
            })
            .then_with(|| a.edge.cmp(&b.edge))
    });
}

fn provenance_surprise(provenance: Provenance) -> u8 {
    match provenance {
        Provenance::Extracted => 1,
        Provenance::Inferred => 2,
        Provenance::Ambiguous => 3,
    }
}

/// Alias for [`bridge_edges`] emphasizing the surprise scoring.
pub fn surprise_edges(graph: &GraphArena, top_k: usize) -> Vec<BridgeEdge> {
    bridge_edges(graph, top_k)
}

/// Alias for [`bridge_edges`].
pub fn bridges(graph: &GraphArena, top_k: usize) -> Vec<BridgeEdge> {
    bridge_edges(graph, top_k)
}

/// Alias for [`all_bridge_edges`].
pub fn cross_community_edges(graph: &GraphArena) -> Vec<BridgeEdge> {
    all_bridge_edges(graph)
}

fn collect_bridge_edges(graph: &GraphArena) -> Vec<BridgeEdge> {
    let mut community_sizes: BTreeMap<CommunityId, u32> = BTreeMap::new();
    for node in graph.nodes.iter() {
        *community_sizes.entry(node.community).or_insert(0) += 1;
    }

    let mut out = Vec::new();
    for edge in graph.edges.iter() {
        let Some(src) = graph.node(edge.src) else {
            continue;
        };
        let Some(dst) = graph.node(edge.dst) else {
            continue;
        };
        if src.community == dst.community {
            continue;
        }
        let weight = if edge.weight.is_finite() && edge.weight >= 0.0 {
            edge.weight
        } else {
            1.0
        };
        let provenance_factor = match edge.provenance {
            Provenance::Extracted => 1.0,
            Provenance::Inferred => 1.2,
            Provenance::Ambiguous => 1.5,
        };
        let cross_file = src.file_path != dst.file_path;
        let file_factor = if cross_file { 1.25 } else { 1.0 };
        let src_size = community_sizes
            .get(&src.community)
            .copied()
            .unwrap_or(1)
            .max(1);
        let dst_size = community_sizes
            .get(&dst.community)
            .copied()
            .unwrap_or(1)
            .max(1);
        let rarity = 1.0 + 1.0 / (src_size.min(dst_size) as f32);
        let surprise_score = weight.max(0.01) * provenance_factor * file_factor * rarity;
        out.push(BridgeEdge {
            edge: edge.id,
            src: edge.src,
            dst: edge.dst,
            src_community: src.community,
            dst_community: dst.community,
            relation: edge.relation,
            provenance: edge.provenance,
            weight,
            surprise_score,
        });
    }
    out
}

/// Find weakly connected components (edges traversed in either direction).
///
/// Components are sorted by descending size, then by their minimum node ID.
/// Nodes within each component are returned in ascending [`NodeId`] order.
pub fn connected_components(graph: &GraphArena) -> Vec<Component> {
    let n = graph.nodes.len();
    if n == 0 {
        return Vec::new();
    }
    let mut adjacency: Vec<Vec<usize>> = vec![Vec::new(); n];
    for edge in graph.edges.iter() {
        let u = edge.src.index();
        let v = edge.dst.index();
        if u >= n || v >= n || u == v {
            continue;
        }
        adjacency[u].push(v);
        adjacency[v].push(u);
    }
    for neighbors in &mut adjacency {
        neighbors.sort_unstable();
        neighbors.dedup();
    }

    let mut visited = vec![false; n];
    let mut components: Vec<Vec<NodeId>> = Vec::new();
    let mut queue: VecDeque<usize> = VecDeque::new();
    for start in 0..n {
        if visited[start] {
            continue;
        }
        visited[start] = true;
        queue.push_back(start);
        let mut members = Vec::new();
        while let Some(u) = queue.pop_front() {
            members.push(NodeId(u as u32));
            for &v in &adjacency[u] {
                if !visited[v] {
                    visited[v] = true;
                    queue.push_back(v);
                }
            }
        }
        members.sort_unstable();
        components.push(members);
    }

    components.sort_by(|a, b| {
        b.len().cmp(&a.len()).then_with(|| {
            let amin = a.first().copied().unwrap_or(NodeId(0));
            let bmin = b.first().copied().unwrap_or(NodeId(0));
            amin.cmp(&bmin)
        })
    });
    components
        .into_iter()
        .enumerate()
        .map(|(id, nodes)| Component { id, nodes })
        .collect()
}

/// Alias for [`connected_components`].
pub fn disconnected_components(graph: &GraphArena) -> Vec<Component> {
    connected_components(graph)
}

/// Return only components that are disconnected from the largest component.
pub fn isolated_components(graph: &GraphArena) -> Vec<Component> {
    let components = connected_components(graph);
    if components.len() <= 1 {
        Vec::new()
    } else {
        components.into_iter().skip(1).collect()
    }
}

/// Return component groups as plain node-ID vectors.
pub fn component_lists(graph: &GraphArena) -> Vec<Vec<NodeId>> {
    connected_components(graph)
        .into_iter()
        .map(|c| c.nodes)
        .collect()
}

/// Whether the graph has at most one weakly connected component.
pub fn is_connected(graph: &GraphArena) -> bool {
    graph.nodes.is_empty() || connected_components(graph).len() <= 1
}

/// Count of weakly connected components.
pub fn component_count(graph: &GraphArena) -> usize {
    if graph.nodes.is_empty() {
        0
    } else {
        connected_components(graph).len()
    }
}

/// Convenience helper used by tests: unique communities present on nodes.
pub fn community_ids(graph: &GraphArena) -> BTreeSet<CommunityId> {
    graph.nodes.iter().map(|n| n.community).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{EdgeKind, GraphArena, NodeKind, Provenance};

    fn build_graph() -> GraphArena {
        let mut g = GraphArena::new();
        let a = g.add_node("a", "alpha", NodeKind::Function, "a.rs", 1, 1);
        let b = g.add_node("b", "beta", NodeKind::Function, "a.rs", 1, 1);
        let c = g.add_node("c", "gamma", NodeKind::Function, "b.rs", 1, 1);
        let d = g.add_node("d", "delta", NodeKind::Function, "c.rs", 1, 1);
        let _e = g.add_node("e", "epsilon", NodeKind::Function, "d.rs", 1, 1);

        g.add_edge(a, b, EdgeKind::Calls, Provenance::Extracted, 1.0);
        g.add_edge(a, c, EdgeKind::References, Provenance::Inferred, 0.8);
        g.add_edge(b, c, EdgeKind::Calls, Provenance::Extracted, 1.0);
        g.add_edge(b, d, EdgeKind::Calls, Provenance::Ambiguous, 0.3);
        // e is isolated.
        g.nodes.as_mut_slice()[0].community = crate::arena::CommunityId(0);
        g.nodes.as_mut_slice()[1].community = crate::arena::CommunityId(0);
        g.nodes.as_mut_slice()[2].community = crate::arena::CommunityId(1);
        g.nodes.as_mut_slice()[3].community = crate::arena::CommunityId(1);
        g.nodes.as_mut_slice()[4].community = crate::arena::CommunityId(2);
        g.rebuild_csr();
        g
    }

    #[test]
    fn god_nodes_ranked_by_degree_with_deterministic_ties() {
        let g = build_graph();
        let gods = god_nodes(&g, 3);
        assert_eq!(gods.len(), 3);
        assert_eq!(gods[0].label, "beta");
        assert_eq!(gods[0].degree, 3);
        assert_eq!(gods[1].label, "alpha");
        assert_eq!(gods[1].degree, 2);
        assert_eq!(gods[2].label, "gamma");
        assert_eq!(gods[2].degree, 2);
        assert_eq!(god_nodes(&g, 0).len(), 0);
    }

    #[test]
    fn bridge_edges_only_cross_communities_and_rank_surprise() {
        let g = build_graph();
        let bridges = bridge_edges(&g, 10);
        assert_eq!(bridges.len(), 3); // a->c, b->c, b->d cross communities
        assert!(bridges.iter().all(|b| b.src_community != b.dst_community));
        assert_eq!(bridges.len(), all_bridge_edges(&g).len());
        assert_eq!(surprise_edges(&g, 1).len(), 1);
        // Ambiguous + cross-file edge should be ranked first.
        assert!(bridges.iter().any(|b| b.edge == EdgeId(3)));
        assert_eq!(bridges[0].edge, EdgeId(3));
    }

    #[test]
    fn connected_components_detects_disconnected_island() {
        let g = build_graph();
        let comps = connected_components(&g);
        assert_eq!(comps.len(), 2);
        assert_eq!(comps[0].len(), 4);
        assert_eq!(comps[1].len(), 1);
        assert_eq!(comps[1].nodes, vec![NodeId(4)]);
        assert!(!is_connected(&g));
        assert_eq!(isolated_components(&g).len(), 1);
        assert_eq!(component_count(&g), 2);
        assert_eq!(component_lists(&g)[0].len(), 4);
    }

    #[test]
    fn connected_detection_works_without_rebuilt_csr() {
        let mut g = GraphArena::new();
        let a = g.add_node("a", "a", NodeKind::Function, "a.rs", 1, 1);
        let b = g.add_node("b", "b", NodeKind::Function, "b.rs", 1, 1);
        g.add_edge(b, a, EdgeKind::Calls, Provenance::Extracted, 1.0);
        assert!(is_connected(&g));
        assert_eq!(connected_components(&g).len(), 1);
    }
}
