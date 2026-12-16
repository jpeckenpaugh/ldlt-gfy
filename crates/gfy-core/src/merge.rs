//! Order-invariant multi-repository graph merging.
//!
//! Each input graph is merged into a single [`GraphArena`] by namespacing every
//! node key as `<repo>::<id>`. Inputs are sorted by repository name before any
//! node or edge is inserted, so the resulting arena (including dense node/edge
//! IDs, string interning order, and clustering) is byte-for-byte identical
//! regardless of the order in which inputs are supplied.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::analyze;
use crate::arena::{GraphArena, NodeId};
use crate::cluster;

/// Merge multiple repository graphs into one clustered arena.
///
/// * Every node key is rewritten to `<repo>::<original key>`.
/// * Node labels, kinds, file paths, and line ranges are preserved.
/// * Edges are preserved with their endpoints remapped to the merged node IDs.
/// * Inputs are sorted by repository name before merging, making the result
///   independent of the caller's input order.
/// * The merged arena's CSR adjacency tables are rebuilt and deterministic
///   clustering is run with seed `0`.
pub fn merge_graphs(inputs: &[(&str, &GraphArena)]) -> GraphArena {
    let mut order: Vec<usize> = (0..inputs.len()).collect();
    order.sort_by(|&a, &b| inputs[a].0.cmp(inputs[b].0));

    let total_nodes: usize = inputs.iter().map(|(_, g)| g.nodes.len()).sum();
    let total_edges: usize = inputs.iter().map(|(_, g)| g.edges.len()).sum();
    let mut merged = GraphArena::with_capacity(
        total_nodes,
        total_edges,
        inputs.iter().map(|(_, g)| g.strings.len()).sum(),
    );

    for idx in order {
        let (repo, graph) = inputs[idx];
        let mut remap: Vec<Option<NodeId>> = vec![None; graph.nodes.len()];

        for node in graph.nodes.iter() {
            let original_key = graph.resolve(node.key).unwrap_or("");
            let key: String = format!("{repo}::{original_key}");
            let label = graph.resolve(node.label).unwrap_or("");
            let file_path = graph.resolve(node.file_path).unwrap_or("");
            let new_id = merged.add_node(
                &key,
                label,
                node.kind,
                file_path,
                node.line_start,
                node.line_end,
            );
            if let Some(slot) = remap.get_mut(node.id.index()) {
                *slot = Some(new_id);
            }
        }

        for edge in graph.edges.iter() {
            let Some(Some(src)) = remap.get(edge.src.index()) else {
                continue;
            };
            let Some(Some(dst)) = remap.get(edge.dst.index()) else {
                continue;
            };
            merged.add_edge(*src, *dst, edge.relation, edge.provenance, edge.weight);
        }
    }

    merged.rebuild_csr();
    let _ = cluster::cluster(&mut merged, 0);
    // Analysis passes are read-only over the clustered arena; run the standard
    // summaries to keep merge validation consistent with the build pipeline.
    let _ = analyze::god_nodes(&merged, 10);
    let _ = analyze::all_bridge_edges(&merged);
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{EdgeKind, NodeKind, Provenance};
    use crate::codec;

    fn sample_graph(tag: &str) -> GraphArena {
        let mut g = GraphArena::new();
        let a = g.add_node(
            &format!("src/{tag}.rs::{tag}_alpha"),
            &format!("{tag}_alpha"),
            NodeKind::Function,
            &format!("src/{tag}.rs"),
            1,
            5,
        );
        let b = g.add_node(
            &format!("src/{tag}.rs::{tag}_beta"),
            &format!("{tag}_beta"),
            NodeKind::Function,
            &format!("src/{tag}.rs"),
            7,
            12,
        );
        let c = g.add_node(
            &format!("src/{tag}_util.rs::{tag}_helper"),
            &format!("{tag}_helper"),
            NodeKind::Function,
            &format!("src/{tag}_util.rs"),
            1,
            3,
        );
        g.add_edge(a, b, EdgeKind::Defines, Provenance::Extracted, 1.0);
        g.add_edge(a, c, EdgeKind::Calls, Provenance::Inferred, 0.5);
        g.add_edge(b, c, EdgeKind::References, Provenance::Ambiguous, 0.25);
        g.rebuild_csr();
        g
    }

    #[test]
    fn merge_namespaces_nodes_preserves_fields_and_remaps_edges() {
        let a = sample_graph("a");
        let b = sample_graph("b");
        let merged = merge_graphs(&[("repo_a", &a), ("repo_b", &b)]);

        assert_eq!(merged.nodes.len(), a.nodes.len() + b.nodes.len());
        assert_eq!(merged.edges.len(), a.edges.len() + b.edges.len());

        let keys: Vec<&str> = merged
            .nodes
            .iter()
            .filter_map(|n| merged.resolve(n.key))
            .collect();
        assert!(keys.contains(&"repo_a::src/a.rs::a_alpha"));
        assert!(keys.contains(&"repo_b::src/b.rs::b_alpha"));

        let first = merged
            .nodes
            .iter()
            .find(|n| merged.resolve(n.key) == Some("repo_a::src/a.rs::a_alpha"))
            .expect("namespaced node");
        assert_eq!(merged.resolve(first.label), Some("a_alpha"));
        assert_eq!(first.kind, NodeKind::Function);
        assert_eq!(merged.resolve(first.file_path), Some("src/a.rs"));
        assert_eq!(first.line_start, 1);
        assert_eq!(first.line_end, 5);

        // Every edge endpoint points at a merged node from the same namespace.
        for edge in merged.edges.iter() {
            let src = merged.node(edge.src).expect("src exists");
            let dst = merged.node(edge.dst).expect("dst exists");
            let src_key = merged.resolve(src.key).unwrap();
            let dst_key = merged.resolve(dst.key).unwrap();
            assert!(src_key.starts_with("repo_a::") || src_key.starts_with("repo_b::"));
            let src_prefix = src_key.split("::").next().unwrap();
            let dst_prefix = dst_key.split("::").next().unwrap();
            assert_eq!(src_prefix, dst_prefix);
        }
    }

    #[test]
    fn merge_is_order_invariant_byte_for_byte() {
        let a = sample_graph("a");
        let b = sample_graph("b");
        let c = sample_graph("c");

        let ab = merge_graphs(&[("repo_a", &a), ("repo_b", &b)]);
        let ba = merge_graphs(&[("repo_b", &b), ("repo_a", &a)]);
        assert_eq!(codec::encode(&ab), codec::encode(&ba));
        assert_eq!(codec::emit_graph_json(&ab), codec::emit_graph_json(&ba));

        let abc = merge_graphs(&[("repo_c", &c), ("repo_a", &a), ("repo_b", &b)]);
        let cba = merge_graphs(&[("repo_b", &b), ("repo_c", &c), ("repo_a", &a)]);
        let bac = merge_graphs(&[("repo_a", &a), ("repo_c", &c), ("repo_b", &b)]);
        assert_eq!(codec::encode(&abc), codec::encode(&cba));
        assert_eq!(codec::encode(&abc), codec::encode(&bac));
        assert_eq!(codec::emit_graph_json(&abc), codec::emit_graph_json(&cba));
    }
}
