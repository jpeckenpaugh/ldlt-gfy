//! Deterministic Leiden/Louvain modularity optimization.
//!
//! Clustering is performed on a weighted undirected view of the arena graph.
//! A SplitMix64 PRNG seeded with an explicit `u64` shuffles node visit order
//! (Louvain local-moving phase); all community IDs are remapped densely in
//! deterministic node order, so identical graphs + seeds always produce the
//! same partition. Community names are derived from TF-IDF/frequency-weighted
//! tokens across labels and source paths.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::arena::{CommunityId, GraphArena};

/// Configuration for community detection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClusterConfig {
    /// Explicit PRNG seed stored in the graph metadata.
    pub seed: u64,
    /// Modularity resolution parameter (1.0 is standard modularity).
    pub resolution: f64,
    /// Maximum local-moving scans per Louvain level.
    pub max_passes: usize,
    /// Maximum graph aggregation levels.
    pub max_levels: usize,
}

impl ClusterConfig {
    /// Create a default configuration with the provided seed.
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            ..Self::default()
        }
    }
}

impl Default for ClusterConfig {
    fn default() -> Self {
        Self {
            seed: 0,
            resolution: 1.0,
            max_passes: 20,
            max_levels: 20,
        }
    }
}

/// Result of running community detection.
#[derive(Debug, Clone, PartialEq)]
pub struct ClusterResult {
    /// Seed used for the deterministic partition.
    pub seed: u64,
    /// Number of assigned communities.
    pub community_count: usize,
    /// Modularity before optimization (singleton partition).
    pub modularity_before: f64,
    /// Modularity after optimization.
    pub modularity_after: f64,
    /// Assignment for each dense node index.
    pub assignments: Vec<CommunityId>,
    /// Human-readable TF-IDF/frequency labels keyed by community.
    pub labels: BTreeMap<CommunityId, String>,
}

/// Run seeded Louvain modularity optimization with default parameters.
pub fn cluster(graph: &mut GraphArena, seed: u64) -> ClusterResult {
    cluster_with_config(graph, &ClusterConfig::new(seed))
}

/// Alias for [`cluster`].
pub fn louvain(graph: &mut GraphArena, seed: u64) -> ClusterResult {
    cluster(graph, seed)
}

/// Alias for [`cluster`] (the implementation provides deterministic seeded
/// Louvain/Leiden modularity optimization).
pub fn leiden(graph: &mut GraphArena, seed: u64) -> ClusterResult {
    cluster(graph, seed)
}

/// Alias for [`cluster`].
pub fn cluster_seeded(graph: &mut GraphArena, seed: u64) -> ClusterResult {
    cluster(graph, seed)
}

/// Run seeded community detection with explicit configuration.
pub fn cluster_with_config(graph: &mut GraphArena, config: &ClusterConfig) -> ClusterResult {
    let n = graph.nodes.len();
    let assignments = if n == 0 {
        Vec::new()
    } else {
        louvain_partition(graph, config)
    };

    let singleton: Vec<CommunityId> = (0..n).map(|i| CommunityId(i as u32)).collect();
    let modularity_before = modularity_of(graph, &singleton);
    let modularity_after = modularity_of(graph, &assignments);

    for (node, cid) in graph
        .nodes
        .as_mut_slice()
        .iter_mut()
        .zip(assignments.iter())
    {
        node.community = *cid;
    }
    graph.seed = config.seed;
    let labels = label_communities(graph);
    graph.community_labels = labels.clone();

    let community_count = assignments
        .iter()
        .map(|c| c.0)
        .collect::<BTreeSet<_>>()
        .len();

    ClusterResult {
        seed: config.seed,
        community_count,
        modularity_before,
        modularity_after,
        assignments,
        labels,
    }
}

/// Detect communities with explicit config (alias for [`cluster_with_config`]).
pub fn detect_communities(graph: &mut GraphArena, config: &ClusterConfig) -> ClusterResult {
    cluster_with_config(graph, config)
}

/// Standard modularity of the communities currently assigned on the graph.
pub fn modularity(graph: &GraphArena) -> f64 {
    let partition: Vec<CommunityId> = graph.nodes.iter().map(|n| n.community).collect();
    modularity_of(graph, &partition)
}

/// Modularity for an explicit partition indexed by dense node index.
pub fn modularity_of(graph: &GraphArena, partition: &[CommunityId]) -> f64 {
    modularity_with_resolution(graph, partition, 1.0)
}

fn modularity_with_resolution(
    graph: &GraphArena,
    partition: &[CommunityId],
    resolution: f64,
) -> f64 {
    let n = graph.nodes.len();
    if n == 0 {
        return 0.0;
    }
    let mut degree = vec![0.0f64; n];
    let mut internal: BTreeMap<u32, f64> = BTreeMap::new();
    let mut total_weight = 0.0f64;

    for edge in graph.edges.iter() {
        let u = edge.src.index();
        let v = edge.dst.index();
        if u >= n || v >= n {
            continue;
        }
        let w = sanitize_weight_f64(edge.weight as f64);
        if w == 0.0 {
            continue;
        }
        total_weight += w;
        if u == v {
            degree[u] += 2.0 * w;
            let cu = partition.get(u).map(|c| c.0).unwrap_or(0);
            *internal.entry(cu).or_insert(0.0) += w;
        } else {
            degree[u] += w;
            degree[v] += w;
            let cu = partition.get(u).map(|c| c.0).unwrap_or(0);
            let cv = partition.get(v).map(|c| c.0).unwrap_or(0);
            if cu == cv {
                *internal.entry(cu).or_insert(0.0) += w;
            }
        }
    }
    if total_weight <= 0.0 {
        return 0.0;
    }

    let mut totals: BTreeMap<u32, f64> = BTreeMap::new();
    for (i, d) in degree.iter().enumerate() {
        let c = partition.get(i).map(|c| c.0).unwrap_or(0);
        *totals.entry(c).or_insert(0.0) += *d;
    }

    let two_m = 2.0 * total_weight;
    let mut sum = 0.0f64;
    for (c, tot) in &totals {
        let in_c = internal.get(c).copied().unwrap_or(0.0);
        let frac = tot / two_m;
        sum += in_c / total_weight - resolution * frac * frac;
    }
    sum
}

fn sanitize_weight_f64(weight: f64) -> f64 {
    if weight == weight && weight != f64::INFINITY && weight != f64::NEG_INFINITY && weight > 0.0 {
        weight
    } else if weight == 0.0 {
        0.0
    } else {
        1.0
    }
}

struct WeightedGraph {
    adj: Vec<Vec<(usize, f64)>>,
    self_loop: Vec<f64>,
    degree: Vec<f64>,
    m2: f64,
}

impl WeightedGraph {
    fn from_arena(graph: &GraphArena) -> Self {
        let n = graph.nodes.len();
        let mut maps: Vec<BTreeMap<usize, f64>> = vec![BTreeMap::new(); n];
        let mut self_loop = vec![0.0f64; n];

        for edge in graph.edges.iter() {
            let u = edge.src.index();
            let v = edge.dst.index();
            if u >= n || v >= n {
                continue;
            }
            let w = sanitize_weight_f64(edge.weight as f64);
            if w == 0.0 {
                continue;
            }
            if u == v {
                self_loop[u] += w;
            } else {
                *maps[u].entry(v).or_insert(0.0) += w;
                *maps[v].entry(u).or_insert(0.0) += w;
            }
        }

        let mut adj = Vec::with_capacity(n);
        for map in maps {
            adj.push(map.into_iter().collect());
        }
        Self::from_parts(adj, self_loop)
    }

    fn from_parts(adj: Vec<Vec<(usize, f64)>>, self_loop: Vec<f64>) -> Self {
        let n = adj.len();
        let mut degree = vec![0.0f64; n];
        for (i, neighbors) in adj.iter().enumerate() {
            let mut d = 2.0 * self_loop[i];
            for &(_, w) in neighbors {
                d += w;
            }
            degree[i] = d;
        }
        let m2 = degree.iter().sum();
        Self {
            adj,
            self_loop,
            degree,
            m2,
        }
    }
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn shuffle(&mut self, values: &mut [usize]) {
        if values.len() <= 1 {
            return;
        }
        for i in (1..values.len()).rev() {
            let j = (self.next_u64() % (i as u64 + 1)) as usize;
            values.swap(i, j);
        }
    }
}

const EPS: f64 = 1e-12;

fn louvain_partition(graph: &GraphArena, config: &ClusterConfig) -> Vec<CommunityId> {
    let n = graph.nodes.len();
    if n == 0 {
        return Vec::new();
    }
    let mut current = WeightedGraph::from_arena(graph);
    let mut orig_to_cur: Vec<usize> = (0..n).collect();
    let resolution = if config.resolution.is_finite() && config.resolution > 0.0 {
        config.resolution
    } else {
        1.0
    };
    let max_passes = config.max_passes.max(1);
    let max_levels = config.max_levels.max(1);
    let mut rng = SplitMix64::new(config.seed);

    for _level in 0..max_levels {
        let cur_n = current.degree.len();
        if cur_n <= 1 {
            break;
        }
        let mut comm: Vec<usize> = (0..cur_n).collect();
        let mut tot: Vec<f64> = current.degree.clone();
        if current.m2 <= 0.0 {
            // No edges: leave every node in its own community.
            break;
        }

        for _pass in 0..max_passes {
            let mut order: Vec<usize> = (0..cur_n).collect();
            rng.shuffle(&mut order);
            let mut moved_any = false;

            for &i in &order {
                let old = comm[i];
                let ki = current.degree[i];
                tot[old] -= ki;

                let mut neighbor_weights: BTreeMap<usize, f64> = BTreeMap::new();
                for &(j, w) in &current.adj[i] {
                    let c = comm[j];
                    *neighbor_weights.entry(c).or_insert(0.0) += w;
                }

                let w_old = neighbor_weights.get(&old).copied().unwrap_or(0.0);
                let mut best_comm = old;
                let mut best_gain = w_old - resolution * tot[old] * ki / current.m2;

                // A fresh singleton community has gain 0 (tot = 0).
                if tot[old] > EPS && 0.0 > best_gain + EPS {
                    best_gain = 0.0;
                    best_comm = usize::MAX;
                }

                for (&c, &w) in &neighbor_weights {
                    if c == old {
                        continue;
                    }
                    let c_tot = tot.get(c).copied().unwrap_or(0.0);
                    let gain = w - resolution * c_tot * ki / current.m2;
                    if gain > best_gain + EPS
                        || ((gain - best_gain) <= EPS
                            && (best_gain - gain) <= EPS
                            && best_comm != usize::MAX
                            && c < best_comm)
                    {
                        best_gain = gain;
                        best_comm = c;
                    }
                }

                if best_comm == usize::MAX {
                    let fresh = tot.len();
                    tot.push(0.0);
                    comm[i] = fresh;
                    tot[fresh] += ki;
                    moved_any = true;
                } else {
                    comm[i] = best_comm;
                    if best_comm != old {
                        moved_any = true;
                    }
                    tot[best_comm] += ki;
                }
            }

            if !moved_any {
                break;
            }
        }

        // Densely relabel communities by first node index.
        let mut label_map: BTreeMap<usize, usize> = BTreeMap::new();
        let mut dense = vec![0usize; cur_n];
        for i in 0..cur_n {
            let c = comm[i];
            let next = label_map.len();
            let label = *label_map.entry(c).or_insert(next);
            dense[i] = label;
        }
        let num_comms = label_map.len();
        for slot in orig_to_cur.iter_mut() {
            *slot = dense[*slot];
        }
        if num_comms == cur_n || num_comms <= 1 {
            break;
        }

        // Aggregate into a supernode graph.
        let mut cross: BTreeMap<(usize, usize), f64> = BTreeMap::new();
        let mut new_self = vec![0.0f64; num_comms];
        for u in 0..cur_n {
            let cu = dense[u];
            new_self[cu] += current.self_loop[u];
            for &(v, w) in &current.adj[u] {
                if v > u {
                    let cv = dense[v];
                    if cu == cv {
                        new_self[cu] += w;
                    } else {
                        let key = if cu < cv { (cu, cv) } else { (cv, cu) };
                        *cross.entry(key).or_insert(0.0) += w;
                    }
                }
            }
        }
        let mut adj_maps: Vec<BTreeMap<usize, f64>> =
            (0..num_comms).map(|_| BTreeMap::new()).collect();
        for ((a, b), w) in cross {
            adj_maps[a].insert(b, w);
            adj_maps[b].insert(a, w);
        }
        let adj: Vec<Vec<(usize, f64)>> = adj_maps
            .into_iter()
            .map(|m| m.into_iter().collect())
            .collect();
        current = WeightedGraph::from_parts(adj, new_self);
    }

    // Final dense remap sorted by minimum original node index per community.
    let mut final_map: BTreeMap<usize, u32> = BTreeMap::new();
    for slot in &orig_to_cur {
        let next = final_map.len() as u32;
        final_map.entry(*slot).or_insert(next);
    }
    orig_to_cur
        .into_iter()
        .map(|c| CommunityId(final_map.get(&c).copied().unwrap_or(0)))
        .collect()
}

/// Label communities using TF-IDF/frequency token scoring over node labels and
/// source-path segments. Deterministic tie-breaking uses lexicographic order.
pub fn label_communities(graph: &GraphArena) -> BTreeMap<CommunityId, String> {
    let mut communities: BTreeSet<CommunityId> = BTreeSet::new();
    for node in graph.nodes.iter() {
        communities.insert(node.community);
    }
    let community_count = communities.len();
    if community_count == 0 {
        return BTreeMap::new();
    }

    let mut tf: BTreeMap<CommunityId, BTreeMap<String, u32>> = BTreeMap::new();
    let mut df: BTreeMap<String, u32> = BTreeMap::new();
    for node in graph.nodes.iter() {
        let cid = node.community;
        let counts = tf.entry(cid).or_default();
        let label = graph.resolve(node.label).unwrap_or("");
        let file = graph.resolve(node.file_path).unwrap_or("");
        let mut tokens: Vec<String> = Vec::new();
        tokenize_into(label, &mut tokens);
        for segment in file.split('/') {
            let stem = segment.rsplit_once('.').map(|(s, _)| s).unwrap_or(segment);
            tokenize_into(stem, &mut tokens);
        }
        for token in tokens {
            if is_stopword(&token) {
                continue;
            }
            *counts.entry(token).or_insert(0) += 1;
        }
    }

    for counts in tf.values() {
        for token in counts.keys() {
            *df.entry(token.clone()).or_insert(0) += 1;
        }
    }

    let mut labels = BTreeMap::new();
    for cid in &communities {
        let Some(counts) = tf.get(cid) else {
            labels.insert(*cid, format!("Community {}", cid.0));
            continue;
        };
        let mut best: Option<(String, f64)> = None;
        for (token, &count) in counts.iter() {
            let doc_freq = df.get(token).copied().unwrap_or(1).max(1) as f64;
            let idf = community_count as f64 / doc_freq;
            let score = count as f64 * idf;
            let better = match &best {
                None => true,
                Some((best_tok, best_score)) => {
                    if score > *best_score + EPS {
                        true
                    } else if (score - *best_score) <= EPS && (*best_score - score) <= EPS {
                        token < best_tok
                    } else {
                        false
                    }
                }
            };
            if better {
                best = Some((token.clone(), score));
            }
        }
        let name = if let Some((token, _)) = best {
            token
        } else {
            // Fallback: label of the highest-degree node in this community.
            graph
                .nodes
                .iter()
                .filter(|n| n.community == *cid)
                .max_by_key(|n| (n.degree_in + n.degree_out, core::cmp::Reverse(n.id.0)))
                .and_then(|n| graph.resolve(n.label))
                .filter(|label| !label.trim().is_empty())
                .map(String::from)
                .unwrap_or_else(|| format!("Community {}", cid.0))
        };
        labels.insert(*cid, name);
    }
    labels
}

/// Alias for [`label_communities`].
pub fn label_communities_tfidf(graph: &GraphArena) -> BTreeMap<CommunityId, String> {
    label_communities(graph)
}

fn tokenize_into(text: &str, out: &mut Vec<String>) {
    let mut current = String::new();
    let mut prev_lower = false;
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            if ch.is_uppercase() && prev_lower && !current.is_empty() {
                out.push(core::mem::take(&mut current));
            }
            for lower in ch.to_lowercase() {
                current.push(lower);
            }
            prev_lower = ch.is_lowercase() || ch.is_numeric();
        } else if !current.is_empty() {
            out.push(core::mem::take(&mut current));
            prev_lower = false;
        } else {
            prev_lower = false;
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
}

fn is_stopword(token: &str) -> bool {
    matches!(
        token,
        "a" | "an"
            | "and"
            | "as"
            | "at"
            | "be"
            | "by"
            | "const"
            | "def"
            | "enum"
            | "fn"
            | "for"
            | "from"
            | "get"
            | "go"
            | "impl"
            | "in"
            | "index"
            | "is"
            | "it"
            | "js"
            | "let"
            | "lib"
            | "main"
            | "mod"
            | "new"
            | "of"
            | "on"
            | "or"
            | "pub"
            | "py"
            | "rs"
            | "self"
            | "set"
            | "src"
            | "struct"
            | "that"
            | "the"
            | "this"
            | "to"
            | "trait"
            | "ts"
            | "var"
            | "with"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{EdgeKind, GraphArena, NodeKind, Provenance};

    fn build_two_cliques() -> GraphArena {
        let mut g = GraphArena::new();
        let a1 = g.add_node(
            "auth_login",
            "auth_login",
            NodeKind::Function,
            "src/auth/login.rs",
            1,
            5,
        );
        let a2 = g.add_node(
            "auth_logout",
            "auth_logout",
            NodeKind::Function,
            "src/auth/logout.rs",
            1,
            5,
        );
        let a3 = g.add_node(
            "auth_verify",
            "auth_verify",
            NodeKind::Function,
            "src/auth/verify.rs",
            1,
            5,
        );
        let u1 = g.add_node(
            "ui_render",
            "ui_render",
            NodeKind::Function,
            "src/ui/render.rs",
            1,
            5,
        );
        let u2 = g.add_node(
            "ui_click",
            "ui_click",
            NodeKind::Function,
            "src/ui/click.rs",
            1,
            5,
        );
        let u3 = g.add_node(
            "ui_layout",
            "ui_layout",
            NodeKind::Function,
            "src/ui/layout.rs",
            1,
            5,
        );

        for (x, y) in [(a1, a2), (a2, a3), (a1, a3), (u1, u2), (u2, u3), (u1, u3)] {
            g.add_edge(x, y, EdgeKind::Calls, Provenance::Extracted, 1.0);
        }
        // Weak bridge between the two clusters.
        g.add_edge(a3, u3, EdgeKind::References, Provenance::Inferred, 0.05);
        g.rebuild_csr();
        g
    }

    #[test]
    fn seeded_clustering_splits_two_dense_cliques() {
        let mut g = build_two_cliques();
        let result = cluster(&mut g, 42);
        assert_eq!(result.seed, 42);
        assert_eq!(g.seed, 42);
        assert_eq!(result.community_count, 2);
        assert!(result.modularity_after > result.modularity_before);
        assert!(result.modularity_after > 0.4);

        let auth_comm = g
            .node(NodeIdForTest::find(&g, "auth_login"))
            .unwrap()
            .community;
        let auth_comm2 = g
            .node(NodeIdForTest::find(&g, "auth_verify"))
            .unwrap()
            .community;
        let ui_comm = g
            .node(NodeIdForTest::find(&g, "ui_render"))
            .unwrap()
            .community;
        assert_eq!(auth_comm, auth_comm2);
        assert_ne!(auth_comm, ui_comm);
        assert!(!result.labels.is_empty());
        assert_eq!(g.community_labels, result.labels);
    }

    struct NodeIdForTest;
    impl NodeIdForTest {
        fn find(g: &GraphArena, key: &str) -> crate::arena::NodeId {
            g.nodes
                .iter()
                .find(|n| g.resolve(n.key) == Some(key))
                .unwrap()
                .id
        }
    }

    #[test]
    fn clustering_is_deterministic_for_same_seed() {
        let mut g1 = build_two_cliques();
        let mut g2 = build_two_cliques();
        let r1 = cluster(&mut g1, 123456789);
        let r2 = cluster(&mut g2, 123456789);
        assert_eq!(r1.assignments, r2.assignments);
        assert_eq!(r1.modularity_after, r2.modularity_after);
        assert_eq!(r1.labels, r2.labels);
    }

    #[test]
    fn labels_use_tfidf_frequency_tokens() {
        let mut g = GraphArena::new();
        let a = g.add_node(
            "auth_a",
            "auth_a",
            NodeKind::Function,
            "src/auth/a.rs",
            1,
            1,
        );
        let b = g.add_node(
            "auth_b",
            "auth_b",
            NodeKind::Function,
            "src/auth/b.rs",
            1,
            1,
        );
        let c = g.add_node("ui_a", "ui_a", NodeKind::Function, "src/ui/a.rs", 1, 1);
        let d = g.add_node("ui_b", "ui_b", NodeKind::Function, "src/ui/b.rs", 1, 1);
        g.add_edge(a, b, EdgeKind::Calls, Provenance::Extracted, 1.0);
        g.add_edge(c, d, EdgeKind::Calls, Provenance::Extracted, 1.0);
        let result = cluster(&mut g, 7);
        let labels: Vec<&str> = result.labels.values().map(String::as_str).collect();
        assert!(labels.contains(&"auth"));
        assert!(labels.contains(&"ui"));
    }

    #[test]
    fn isolated_nodes_get_distinct_communities_and_zero_modularity() {
        let mut g = GraphArena::new();
        g.add_node("a", "alpha", NodeKind::Function, "a.rs", 1, 1);
        g.add_node("b", "beta", NodeKind::Function, "b.rs", 1, 1);
        let result = cluster(&mut g, 1);
        assert_eq!(result.community_count, 2);
        assert_eq!(result.modularity_after, 0.0);
        assert_ne!(
            g.nodes.as_slice()[0].community,
            g.nodes.as_slice()[1].community
        );
    }
}
