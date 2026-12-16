//! Markdown `GRAPH_REPORT.md` generator for `gfy`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use gfy_core::analyze;
use gfy_core::arena::{CommunityId, GraphArena, NodeId, Provenance};
use gfy_core::cluster;

const TOP_GOD_NODES: usize = 10;
const TOP_COMMUNITIES: usize = 20;
const TOP_BRIDGE_EDGES: usize = 20;

/// Generate a human-readable Markdown report (`GRAPH_REPORT.md`) summarizing
/// the resolved and clustered graph.
///
/// The report is deterministic: wall-clock timings are intentionally excluded
/// so repeated builds of the same repository produce byte-identical artifacts.
pub fn generate_report(repo_name: &str, graph: &GraphArena) -> String {
    let mut out = String::with_capacity(4096);

    let node_count = graph.nodes.len();
    let edge_count = graph.edges.len();

    // Group nodes by community and track each community's highest-degree hub.
    let mut community_members: BTreeMap<CommunityId, Vec<NodeId>> = BTreeMap::new();
    for node in graph.nodes.iter() {
        community_members
            .entry(node.community)
            .or_default()
            .push(node.id);
    }
    let community_count = community_members.len();
    let component_count = analyze::component_count(graph);

    let modularity = cluster::modularity(graph);
    let density = if node_count > 1 {
        let n = node_count as f64;
        edge_count as f64 / (n * (n - 1.0))
    } else {
        0.0
    };

    let mut extracted = 0usize;
    let mut inferred = 0usize;
    let mut ambiguous = 0usize;
    for edge in graph.edges.iter() {
        match edge.provenance {
            Provenance::Extracted => extracted += 1,
            Provenance::Inferred => inferred += 1,
            Provenance::Ambiguous => ambiguous += 1,
        }
    }

    let _ = writeln!(out, "# Graph Report - {}\n", repo_name);

    // -----------------------------------------------------------------------
    // Summary
    // -----------------------------------------------------------------------
    let _ = writeln!(out, "## Summary\n");
    let _ = writeln!(
        out,
        "- **Graph:** {} nodes · {} edges · {} communities · {} connected components",
        node_count, edge_count, community_count, component_count
    );
    let _ = writeln!(
        out,
        "- **Structure:** modularity `{:.4}` · density `{:.6}`",
        modularity, density
    );
    let _ = writeln!(
        out,
        "- **Provenance:** {} EXTRACTED ({:.1}%) · {} INFERRED ({:.1}%) · {} AMBIGUOUS ({:.1}%)",
        extracted,
        pct(extracted, edge_count),
        inferred,
        pct(inferred, edge_count),
        ambiguous,
        pct(ambiguous, edge_count),
    );
    let _ = writeln!(out);

    // -----------------------------------------------------------------------
    // Top God Nodes
    // -----------------------------------------------------------------------
    let god_nodes = analyze::god_nodes(graph, TOP_GOD_NODES);
    let _ = writeln!(out, "## Top God Nodes (Most Connected Core Abstractions)\n");
    if god_nodes.is_empty() {
        let _ = writeln!(out, "_No nodes in graph._\n");
    } else {
        let _ = writeln!(out, "| Rank | Node | Kind | Degree | In | Out | File |");
        let _ = writeln!(out, "| ---: | --- | --- | ---: | ---: | ---: | --- |");
        for (idx, god) in god_nodes.iter().enumerate() {
            let file_loc = graph
                .node(god.node)
                .map(|rec| {
                    let path = graph.resolve(rec.file_path).unwrap_or("");
                    if rec.line_start > 0 {
                        format!("{path}:{}", rec.line_start)
                    } else {
                        path.to_string()
                    }
                })
                .unwrap_or_default();
            let display_label = if god.label.is_empty() {
                &god.key
            } else {
                &god.label
            };
            let _ = writeln!(
                out,
                "| {} | `{}` | {} | {} | {} | {} | `{}` |",
                idx + 1,
                escape_md_cell(display_label),
                god.kind.as_str(),
                god.degree,
                god.degree_in,
                god.degree_out,
                escape_md_cell(&file_loc),
            );
        }
        let _ = writeln!(out);
    }

    // -----------------------------------------------------------------------
    // Community Breakdown (Top 20)
    // -----------------------------------------------------------------------
    let mut ranked_communities: Vec<(CommunityId, Vec<NodeId>)> =
        community_members.into_iter().collect();
    ranked_communities.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));

    let shown_communities = ranked_communities.len().min(TOP_COMMUNITIES);
    let _ = writeln!(
        out,
        "## Community Breakdown (Top {} of {})\n",
        shown_communities, community_count
    );
    if ranked_communities.is_empty() {
        let _ = writeln!(out, "_No communities detected._\n");
    } else {
        let _ = writeln!(out, "| Rank | Community | Label | Nodes | Top Hub |");
        let _ = writeln!(out, "| ---: | ---: | --- | ---: | --- |");
        for (idx, (cid, members)) in ranked_communities.iter().take(TOP_COMMUNITIES).enumerate() {
            let top_hub = members
                .iter()
                .filter_map(|&nid| graph.node(nid))
                .max_by(|a, b| {
                    (a.degree_in + a.degree_out)
                        .cmp(&(b.degree_in + b.degree_out))
                        .then_with(|| b.id.cmp(&a.id))
                });
            let hub_label = top_hub
                .and_then(|rec| {
                    let lbl = graph.resolve(rec.label).unwrap_or("");
                    if lbl.is_empty() {
                        graph.resolve(rec.key)
                    } else {
                        Some(lbl)
                    }
                })
                .unwrap_or("-");
            let label = graph
                .community_labels
                .get(cid)
                .map(String::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(hub_label);
            let _ = writeln!(
                out,
                "| {} | C{} | {} | {} | `{}` |",
                idx + 1,
                cid.0,
                escape_md_cell(label),
                members.len(),
                escape_md_cell(hub_label),
            );
        }
        let _ = writeln!(out);
    }

    // -----------------------------------------------------------------------
    // Surprising / Cross-Community Bridge Edges
    // -----------------------------------------------------------------------
    let all_bridges = analyze::all_bridge_edges(graph);
    let total_bridges = all_bridges.len();
    let shown_bridges = total_bridges.min(TOP_BRIDGE_EDGES);
    let _ = writeln!(
        out,
        "## Surprising / Cross-Community Bridge Edges (Top {} of {})\n",
        shown_bridges, total_bridges
    );
    if all_bridges.is_empty() {
        let _ = writeln!(out, "_No cross-community bridge edges detected._\n");
    } else {
        let _ = writeln!(
            out,
            "| Source | Relation | Target | Provenance | Communities | Score |"
        );
        let _ = writeln!(out, "| --- | --- | --- | --- | --- | ---: |");
        for bridge in all_bridges.iter().take(TOP_BRIDGE_EDGES) {
            let src_desc = format_node_endpoint(graph, bridge.src);
            let dst_desc = format_node_endpoint(graph, bridge.dst);
            let _ = writeln!(
                out,
                "| {} | `{}` | {} | {} | C{} -> C{} | {:.2} |",
                escape_md_cell(&src_desc),
                bridge.relation.as_str(),
                escape_md_cell(&dst_desc),
                bridge.provenance.as_str(),
                bridge.src_community.0,
                bridge.dst_community.0,
                bridge.surprise_score,
            );
        }
        let _ = writeln!(out);
    }

    out
}

fn format_node_endpoint(graph: &GraphArena, id: NodeId) -> String {
    let Some(rec) = graph.node(id) else {
        return format!("#{}", id.0);
    };
    let label = graph
        .resolve(rec.label)
        .filter(|s| !s.is_empty())
        .or_else(|| graph.resolve(rec.key))
        .unwrap_or("?");
    let file = graph.resolve(rec.file_path).unwrap_or("");
    if file.is_empty() {
        format!("`{label}`")
    } else {
        format!("`{label}` ({file})")
    }
}

fn pct(part: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        part as f64 * 100.0 / total as f64
    }
}

fn escape_md_cell(text: &str) -> String {
    text.replace('|', "\\|")
        .replace('\r', " ")
        .replace('\n', " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfy_core::arena::{EdgeKind, NodeKind};

    fn make_sample_graph() -> GraphArena {
        let mut g = GraphArena::new();
        let a = g.add_node(
            "src/a.rs::alpha",
            "alpha",
            NodeKind::Function,
            "src/a.rs",
            1,
            10,
        );
        let b = g.add_node(
            "src/a.rs::beta",
            "beta",
            NodeKind::Function,
            "src/a.rs",
            12,
            20,
        );
        let c = g.add_node(
            "src/b.rs::gamma",
            "gamma",
            NodeKind::Class,
            "src/b.rs",
            1,
            30,
        );
        let d = g.add_node(
            "src/b.rs::delta",
            "delta",
            NodeKind::Method,
            "src/b.rs",
            5,
            15,
        );

        g.add_edge(a, b, EdgeKind::Calls, Provenance::Extracted, 1.0);
        g.add_edge(b, a, EdgeKind::Calls, Provenance::Extracted, 1.0);
        g.add_edge(c, d, EdgeKind::Defines, Provenance::Extracted, 1.0);
        g.add_edge(b, c, EdgeKind::References, Provenance::Inferred, 0.8);

        g.nodes.as_mut_slice()[0].community = CommunityId(0);
        g.nodes.as_mut_slice()[1].community = CommunityId(0);
        g.nodes.as_mut_slice()[2].community = CommunityId(1);
        g.nodes.as_mut_slice()[3].community = CommunityId(1);
        g.community_labels
            .insert(CommunityId(0), "core-alpha".into());
        g.community_labels
            .insert(CommunityId(1), "core-beta".into());
        g.rebuild_csr();
        g
    }

    #[test]
    fn generate_report_includes_all_sections_and_metrics() {
        let g = make_sample_graph();
        let md = generate_report("sample-repo", &g);

        assert!(md.contains("# Graph Report - sample-repo"));
        assert!(md.contains("## Summary"));
        assert!(md.contains("4 nodes · 4 edges · 2 communities"));
        assert!(md.contains("modularity"));
        assert!(md.contains("density"));
        assert!(!md.contains("Elapsed"));
        assert!(md.contains("## Top God Nodes"));
        assert!(md.contains("`beta`"));
        assert!(md.contains("## Community Breakdown (Top 2 of 2)"));
        assert!(md.contains("core-alpha"));
        assert!(md.contains("core-beta"));
        assert!(md.contains("## Surprising / Cross-Community Bridge Edges (Top 1 of 1)"));
        assert!(md.contains("C0 -> C1"));
        assert!(md.contains("INFERRED"));
    }

    #[test]
    fn generate_report_handles_empty_graph_gracefully() {
        let g = GraphArena::new();
        let md = generate_report("empty-repo", &g);

        assert!(md.contains("# Graph Report - empty-repo"));
        assert!(md.contains("0 nodes · 0 edges · 0 communities"));
        assert!(!md.contains("NaN"));
        assert!(md.contains("_No nodes in graph._"));
        assert!(md.contains("_No communities detected._"));
        assert!(md.contains("_No cross-community bridge edges detected._"));
    }

    #[test]
    fn generate_report_caps_communities_at_top_20() {
        let mut g = GraphArena::new();
        for i in 0..25u32 {
            let key = format!("src/f{i}.rs::fn_{i}");
            let label = format!("fn_{i}");
            let path = format!("src/f{i}.rs");
            let nid = g.add_node(&key, &label, NodeKind::Function, &path, 1, 2);
            g.nodes.as_mut_slice()[nid.index()].community = CommunityId(i);
            g.community_labels
                .insert(CommunityId(i), format!("comm-{i}"));
        }
        g.rebuild_csr();

        let md = generate_report("many-comms", &g);
        assert!(md.contains("## Community Breakdown (Top 20 of 25)"));
        assert!(md.contains("| 20 |"));
        assert!(!md.contains("| 21 |"));
    }
}
