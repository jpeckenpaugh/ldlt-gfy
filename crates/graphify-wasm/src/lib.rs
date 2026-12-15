//! `graphify-wasm`: pure C-ABI WebAssembly exports for the browser appliance.
//!
//! There are no `wasm-bindgen` or JavaScript dependencies. The host allocates
//! input buffers with [`wasm_alloc`], copies `graph.bin` bytes into linear
//! memory, calls [`graph_load_bin`], then queries/layouts/renders through the
//! remaining exports. All state lives in a single module-global instance; the
//! WASM target is single-threaded, and a mutex keeps native tests safe.

pub mod render;

use std::alloc::{alloc, dealloc, Layout as AllocLayout};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::ptr;
use std::slice;
use std::sync::{Mutex, MutexGuard};

use graphify_core::analyze;
use graphify_core::arena::{GraphArena, NodeId};
use graphify_core::codec;
use graphify_core::query;

use render::{ActiveSubset, Layout, Renderer};

struct WasmState {
    graph: Option<GraphArena>,
    active: ActiveSubset,
    layout: Layout,
    renderer: Renderer,
    selected: Option<NodeId>,
}

impl Default for WasmState {
    fn default() -> Self {
        Self {
            graph: None,
            active: ActiveSubset::default(),
            layout: Layout::new(0),
            renderer: Renderer::new(),
            selected: None,
        }
    }
}

static STATE: Mutex<Option<WasmState>> = Mutex::new(None);

fn with_state<R>(f: impl FnOnce(&mut WasmState) -> R) -> R {
    let mut guard: MutexGuard<'static, Option<WasmState>> = STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let state = guard.get_or_insert_with(WasmState::default);
    f(state)
}

fn alloc_bytes(bytes: &[u8]) -> *mut u8 {
    let size = bytes.len().max(1);
    let Ok(layout) = AllocLayout::from_size_align(size, 1) else {
        return ptr::null_mut();
    };
    // SAFETY: `size` is non-zero and layout is valid.
    let out = unsafe { alloc(layout) };
    if out.is_null() {
        return out;
    }
    if !bytes.is_empty() {
        // SAFETY: `out` points to `bytes.len()` writable bytes and source/dest
        // do not overlap (source is a Rust slice, dest is a fresh allocation).
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
        }
    }
    out
}

fn free_bytes(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let size = len.max(1);
    if let Ok(layout) = AllocLayout::from_size_align(size, 1) {
        // SAFETY: callers must pass a pointer/size pair from `wasm_alloc` or
        // an exported query result allocation.
        unsafe {
            dealloc(ptr, layout);
        }
    }
}

/// Allocate `len` bytes of linear memory and return a pointer to them.
///
/// Free with [`wasm_free`] using the same `len`.
#[no_mangle]
pub extern "C" fn wasm_alloc(len: usize) -> *mut u8 {
    let size = len.max(1);
    let Ok(layout) = AllocLayout::from_size_align(size, 1) else {
        return ptr::null_mut();
    };
    // SAFETY: `layout` has non-zero size.
    unsafe { alloc(layout) }
}

/// Free a buffer previously returned by [`wasm_alloc`] or `graph_query_json`.
#[no_mangle]
pub extern "C" fn wasm_free(ptr: *mut u8, len: usize) {
    free_bytes(ptr, len);
}

/// Load a `graph.bin` snapshot from WASM linear memory.
///
/// Returns `0` on success and a negative value on invalid input or decode
/// error.
#[no_mangle]
pub extern "C" fn graph_load_bin(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() && len != 0 {
        return -1;
    }
    let bytes: &[u8] = if len == 0 {
        &[]
    } else {
        // SAFETY: the host guarantees `ptr..ptr+len` is readable for the call.
        unsafe { slice::from_raw_parts(ptr, len) }
    };
    let decoded = match codec::decode(bytes) {
        Ok(graph) => graph,
        Err(_) => return -2,
    };
    let node_count = decoded.nodes.len();
    let active = ActiveSubset::compute(&decoded, None);
    with_state(|state| {
        state.graph = Some(decoded);
        state.active = active;
        state.layout.reset(node_count);
        state.renderer = Renderer::new();
        state.selected = None;
    });
    0
}

/// Number of nodes in the currently loaded graph.
#[no_mangle]
pub extern "C" fn graph_node_count() -> u32 {
    with_state(|state| {
        state
            .graph
            .as_ref()
            .map(|graph| graph.nodes.len() as u32)
            .unwrap_or(0)
    })
}

/// Number of edges in the currently loaded graph.
#[no_mangle]
pub extern "C" fn graph_edge_count() -> u32 {
    with_state(|state| {
        state
            .graph
            .as_ref()
            .map(|graph| graph.edges.len() as u32)
            .unwrap_or(0)
    })
}

/// Number of distinct communities assigned to nodes in the loaded graph.
#[no_mangle]
pub extern "C" fn graph_community_count() -> u32 {
    with_state(|state| {
        let Some(graph) = state.graph.as_ref() else {
            return 0;
        };
        let communities: BTreeSet<u32> = graph.nodes.iter().map(|node| node.community.0).collect();
        communities.len() as u32
    })
}

/// Advance the force-directed layout by `steps` iterations.
#[no_mangle]
pub extern "C" fn graph_step_layout(steps: u32) {
    let steps = steps.min(10_000);
    with_state(|state| {
        let Some(graph) = state.graph.as_ref() else {
            return;
        };
        let node_count = graph.nodes.len();
        if state.active.nodes().is_empty() && node_count > 0 {
            state.active = ActiveSubset::compute(graph, state.selected);
        }
        state.layout.ensure_size(node_count);
        state
            .layout
            .step_subset(state.active.nodes(), state.active.edges(), steps);
    });
}

/// Select a node (dense index) for highlight rendering; negative clears it.
///
/// Returns `0` if the selection changed and `-1` for an out-of-range node.
#[no_mangle]
pub extern "C" fn graph_select_node(node: i32) -> i32 {
    with_state(|state| {
        if node < 0 {
            state.selected = None;
            state.active = state
                .graph
                .as_ref()
                .map(|graph| ActiveSubset::compute(graph, None))
                .unwrap_or_default();
            return 0;
        }
        let Some(graph) = state.graph.as_ref() else {
            return -1;
        };
        let id = NodeId(node as u32);
        if id.index() >= graph.nodes.len() {
            return -1;
        }
        state.selected = Some(id);
        state.active = ActiveSubset::compute(graph, state.selected);
        0
    })
}

/// Render the graph to an internal rgba8888 framebuffer.
///
/// Returns a pointer to `width * height * 4` bytes valid until the next render
/// or graph load, or null for invalid dimensions / no loaded graph.
#[no_mangle]
pub extern "C" fn graph_render_rgba(
    width: u32,
    height: u32,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
) -> *const u8 {
    if width == 0 || height == 0 {
        return ptr::null();
    }
    with_state(|state| {
        let Some(graph) = state.graph.as_ref() else {
            return ptr::null();
        };
        let selected = state.selected;
        let pixels = state.renderer.render_active(
            graph,
            &state.layout,
            &state.active,
            width,
            height,
            zoom,
            pan_x,
            pan_y,
            selected,
        );
        if pixels.is_empty() {
            ptr::null()
        } else {
            state.renderer.as_ptr()
        }
    })
}

/// Hit-test a device-pixel coordinate, select the node under it, and return
/// its dense node id (`-1` when no active node was hit).
///
/// The projection matches [`graph_render_rgba`] so UI clicks line up with the
/// rendered framebuffer.
#[no_mangle]
pub extern "C" fn graph_pick_node(
    px: f32,
    py: f32,
    width: u32,
    height: u32,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
) -> i32 {
    with_state(|state| {
        let picked = {
            let Some(graph) = state.graph.as_ref() else {
                return -1;
            };
            render::pick_node(
                graph,
                &state.layout,
                &state.active,
                px,
                py,
                width,
                height,
                zoom,
                pan_x,
                pan_y,
            )
        };
        let Some(id) = picked else {
            return -1;
        };
        state.selected = Some(id);
        state.active = state
            .graph
            .as_ref()
            .map(|graph| ActiveSubset::compute(graph, Some(id)))
            .unwrap_or_default();
        id.0 as i32
    })
}

/// Query the graph and return a JSON string packed as `(ptr << 32) | len`.
///
/// The returned allocation must be released with [`wasm_free`] using the low
/// 32 bits of the packed value as `len`. Returns `0` on failure or missing
/// graph.
#[no_mangle]
pub extern "C" fn graph_query_json(ptr: *const u8, len: usize, depth: u32, budget: u32) -> u64 {
    if ptr.is_null() && len != 0 {
        return 0;
    }
    let bytes: &[u8] = if len == 0 {
        &[]
    } else {
        // SAFETY: the host guarantees `ptr..ptr+len` is readable for the call.
        unsafe { slice::from_raw_parts(ptr, len) }
    };
    let Ok(term) = core::str::from_utf8(bytes) else {
        return 0;
    };
    let json = with_state(|state| {
        let graph = state.graph.as_ref()?;
        Some(query_json_string(
            graph,
            term,
            depth as usize,
            budget as usize,
        ))
    });
    let Some(json) = json else {
        return 0;
    };
    pack_json(&json)
}

fn pack_json(json: &str) -> u64 {
    let out = alloc_bytes(json.as_bytes());
    if out.is_null() {
        return 0;
    }
    let ptr_bits = out as usize as u64;
    let len_bits = json.len() as u64 & 0xFFFF_FFFF;
    (ptr_bits << 32) | len_bits
}

/// Return the top-degree god nodes as packed JSON (`(ptr << 32) | len`).
///
/// The JSON object has the shape
/// `{"limit":N,"nodes":[{"id","key","label","kind","degree","degree_in",
/// "degree_out","community","community_name"?}]}`. Returns `0` when no graph
/// is loaded or `limit` is zero.
#[no_mangle]
pub extern "C" fn graph_god_nodes_json(limit: u32) -> u64 {
    if limit == 0 {
        return 0;
    }
    let json = with_state(|state| {
        let graph = state.graph.as_ref()?;
        Some(god_nodes_json_string(graph, limit as usize))
    });
    let Some(json) = json else {
        return 0;
    };
    pack_json(&json)
}

fn god_nodes_json_string(graph: &GraphArena, limit: usize) -> String {
    let gods = analyze::god_nodes(graph, limit);
    let mut out = String::new();
    let _ = write!(out, "{{\"limit\":{},\"nodes\":[", limit);
    for (idx, god) in gods.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let record = graph.node(god.node);
        let community = record.map(|n| n.community.0).unwrap_or(0);
        out.push_str("{\"id\":");
        let _ = write!(out, "{}", god.node.0);
        out.push_str(",\"key\":");
        push_json_string(&mut out, &god.key);
        out.push_str(",\"label\":");
        push_json_string(&mut out, &god.label);
        out.push_str(",\"kind\":");
        push_json_string(&mut out, god.kind.as_str());
        let _ = write!(
            out,
            ",\"degree\":{},\"degree_in\":{},\"degree_out\":{},\"community\":{}",
            god.degree, god.degree_in, god.degree_out, community
        );
        if let Some(record) = record {
            if let Some(community_name) = graph.community_labels.get(&record.community) {
                out.push_str(",\"community_name\":");
                push_json_string(&mut out, community_name);
            }
        }
        out.push('}');
    }
    out.push_str("]}");
    out
}

/// Return explanatory info for a single node as packed JSON
/// (`(ptr << 32) | len`), including metadata, degree, summary text, and
/// immediate connections. Returns `0` for missing graph or invalid node id.
#[no_mangle]
pub extern "C" fn graph_node_json(node: i32) -> u64 {
    if node < 0 {
        return 0;
    }
    let json = with_state(|state| {
        let graph = state.graph.as_ref()?;
        node_json_string(graph, NodeId(node as u32))
    });
    let Some(json) = json else {
        return 0;
    };
    pack_json(&json)
}

fn node_json_string(graph: &GraphArena, node: NodeId) -> Option<String> {
    let info = query::explain(graph, node)?;
    let mut out = String::new();
    out.push_str("{\"node\":{\"id\":");
    let _ = write!(out, "{}", info.node.0);
    out.push_str(",\"key\":");
    push_json_string(&mut out, &info.key);
    out.push_str(",\"label\":");
    push_json_string(&mut out, &info.label);
    out.push_str(",\"kind\":");
    push_json_string(&mut out, info.kind.as_str());
    out.push_str(",\"file_path\":");
    push_json_string(&mut out, &info.file_path);
    let _ = write!(
        out,
        ",\"line_start\":{},\"line_end\":{},\"community\":{},\"degree_in\":{},\"degree_out\":{},\"degree\":{}",
        info.line_start,
        info.line_end,
        info.community.0,
        info.degree_in,
        info.degree_out,
        info.degree
    );
    if let Some(community_name) = &info.community_name {
        out.push_str(",\"community_name\":");
        push_json_string(&mut out, community_name);
    }
    out.push_str(",\"summary\":");
    push_json_string(&mut out, &info.summary);
    out.push_str(",\"connections\":[");
    for (idx, conn) in info.connections.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let direction = match conn.direction {
            query::ConnectionDirection::Outgoing => "outgoing",
            query::ConnectionDirection::Incoming => "incoming",
        };
        let _ = write!(
            out,
            "{{\"direction\":\"{}\",\"edge\":{},\"neighbor\":{}",
            direction, conn.edge.0, conn.neighbor.0
        );
        out.push_str(",\"neighbor_key\":");
        push_json_string(&mut out, &conn.neighbor_key);
        out.push_str(",\"neighbor_label\":");
        push_json_string(&mut out, &conn.neighbor_label);
        out.push_str(",\"relation\":");
        push_json_string(&mut out, conn.relation.as_str());
        out.push_str(",\"provenance\":");
        push_json_string(&mut out, conn.provenance.as_str());
        out.push('}');
    }
    out.push_str("]}}");
    Some(out)
}

fn query_json_string(graph: &GraphArena, term: &str, depth: usize, budget: usize) -> String {
    let result = query::query(graph, term, depth, budget);
    let mut out = String::new();
    out.push_str("{\"term\":");
    push_json_string(&mut out, term);
    let _ = write!(
        out,
        ",\"depth\":{},\"budget\":{},\"mode\":\"{}\",\"tokens_used\":{},\"total_discovered\":{},\"truncated\":{}",
        depth,
        budget,
        match result.mode {
            query::TraversalMode::Bfs => "bfs",
            query::TraversalMode::Dfs => "dfs",
        },
        result.tokens_used,
        result.total_discovered,
        if result.truncated { "true" } else { "false" },
    );

    out.push_str(",\"nodes\":[");
    let mut first = true;
    for (idx, node_id) in result.nodes.iter().copied().enumerate() {
        let Some(node) = graph.node(node_id) else {
            continue;
        };
        if !first {
            out.push(',');
        }
        first = false;
        let key = graph.resolve(node.key).unwrap_or("");
        let label = graph.resolve(node.label).unwrap_or("");
        let file_path = graph.resolve(node.file_path).unwrap_or("");
        out.push_str("{\"id\":");
        let _ = write!(out, "{}", node.id.0);
        out.push_str(",\"key\":");
        push_json_string(&mut out, key);
        out.push_str(",\"label\":");
        push_json_string(&mut out, label);
        out.push_str(",\"kind\":");
        push_json_string(&mut out, node.kind.as_str());
        out.push_str(",\"file_path\":");
        push_json_string(&mut out, file_path);
        let _ = write!(
            out,
            ",\"line_start\":{},\"line_end\":{},\"community\":{}",
            node.line_start, node.line_end, node.community.0
        );
        if let Some(community_name) = graph.community_labels.get(&node.community) {
            out.push_str(",\"community_name\":");
            push_json_string(&mut out, community_name);
        }
        let node_depth = result.depths.get(idx).copied().unwrap_or(0);
        let score = result.scores.get(idx).copied().unwrap_or(0);
        let _ = write!(out, ",\"depth\":{},\"score\":{}", node_depth, score);
        out.push('}');
    }

    out.push_str("],\"edges\":[");
    first = true;
    for edge_id in result.edges.iter().copied() {
        let Some(edge) = graph.edge(edge_id) else {
            continue;
        };
        if !first {
            out.push(',');
        }
        first = false;
        let source = graph
            .node(edge.src)
            .and_then(|node| graph.resolve(node.key))
            .unwrap_or("");
        let target = graph
            .node(edge.dst)
            .and_then(|node| graph.resolve(node.key))
            .unwrap_or("");
        out.push_str("{\"id\":");
        let _ = write!(out, "{}", edge.id.0);
        out.push_str(",\"src\":");
        let _ = write!(out, "{}", edge.src.0);
        out.push_str(",\"dst\":");
        let _ = write!(out, "{}", edge.dst.0);
        out.push_str(",\"source\":");
        push_json_string(&mut out, source);
        out.push_str(",\"target\":");
        push_json_string(&mut out, target);
        out.push_str(",\"relation\":");
        push_json_string(&mut out, edge.relation.as_str());
        out.push_str(",\"confidence\":");
        push_json_string(&mut out, edge.provenance.as_str());
        out.push_str(",\"weight\":");
        push_f32(&mut out, edge.weight);
        out.push('}');
    }
    out.push_str("]}");
    out
}

fn push_f32(out: &mut String, value: f32) {
    if !value.is_finite() {
        out.push_str("null");
        return;
    }
    let cleaned = if value == 0.0 { 0.0 } else { value };
    let mut text = format!("{}", cleaned);
    if !text.contains('.') && !text.contains('e') && !text.contains('E') {
        text.push_str(".0");
    }
    out.push_str(&text);
}

fn push_json_string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;
    use graphify_core::arena::{CommunityId, EdgeKind, NodeKind, Provenance};

    fn sample_graph() -> GraphArena {
        let mut g = GraphArena::new();
        let a = g.add_node(
            "src/a.rs::alpha",
            "alpha",
            NodeKind::Function,
            "src/a.rs",
            1,
            5,
        );
        let b = g.add_node(
            "src/a.rs::beta",
            "beta",
            NodeKind::Function,
            "src/a.rs",
            7,
            9,
        );
        let c = g.add_node(
            "src/b.rs::gamma",
            "gamma",
            NodeKind::Function,
            "src/b.rs",
            1,
            4,
        );
        g.add_edge(a, b, EdgeKind::Calls, Provenance::Extracted, 1.0);
        g.add_edge(b, c, EdgeKind::Imports, Provenance::Inferred, 0.75);
        g.nodes.as_mut_slice()[0].community = CommunityId(0);
        g.nodes.as_mut_slice()[1].community = CommunityId(0);
        g.nodes.as_mut_slice()[2].community = CommunityId(1);
        g.community_labels
            .insert(CommunityId(0), "core".to_string());
        g.community_labels.insert(CommunityId(1), "io".to_string());
        g.rebuild_csr();
        g
    }

    #[test]
    fn wasm_exports_load_layout_render_select_and_query() {
        let g = sample_graph();
        let encoded = codec::encode(&g);

        let buffer = wasm_alloc(encoded.len());
        assert!(!buffer.is_null());
        // SAFETY: buffer has `encoded.len()` writable bytes.
        unsafe {
            ptr::copy_nonoverlapping(encoded.as_ptr(), buffer, encoded.len());
        }
        assert_eq!(graph_load_bin(buffer, encoded.len()), 0);
        wasm_free(buffer, encoded.len());

        assert_eq!(graph_node_count(), 3);
        assert_eq!(graph_edge_count(), 2);
        assert_eq!(graph_community_count(), 2);

        graph_step_layout(5);
        assert_eq!(graph_select_node(0), 0);
        assert_eq!(graph_select_node(99), -1);
        assert_eq!(graph_select_node(-1), 0);

        let fb = graph_render_rgba(64, 48, 1.0, 0.0, 0.0);
        assert!(!fb.is_null());
        // SAFETY: renderer guarantees 64*48*4 bytes until next render.
        let pixels = unsafe { slice::from_raw_parts(fb, 64 * 48 * 4) };
        assert!(pixels.chunks_exact(4).any(|p| p != [13, 16, 23, 255]));

        let json =
            with_state(|state| query_json_string(state.graph.as_ref().unwrap(), "alpha", 2, 100));
        assert!(json.contains("\"term\":\"alpha\""));
        assert!(json.contains("\"key\":\"src/a.rs::alpha\""));
        assert!(json.contains("\"community_name\":\"core\""));
        assert!(json.contains("\"confidence\":\"EXTRACTED\""));
        assert!(json.contains("\"truncated\":false"));

        let packed = graph_query_json(b"alpha".as_ptr(), 5, 2, 100);
        assert_ne!(packed, 0);
        assert_eq!((packed & 0xFFFF_FFFF) as usize, json.len());
    }

    #[test]
    fn god_nodes_and_node_info_json_include_expected_fields() {
        let g = sample_graph();
        let gods = god_nodes_json_string(&g, 10);
        assert!(gods.contains("\"limit\":10"));
        assert!(gods.contains("\"nodes\":["));
        assert!(gods.contains("\"key\":\"src/a.rs::beta\""));
        assert!(gods.contains("\"degree\":2"));
        assert!(gods.contains("\"community_name\":\"core\""));

        let info = node_json_string(&g, NodeId(0)).unwrap();
        assert!(info.contains("\"key\":\"src/a.rs::alpha\""));
        assert!(info.contains("\"summary\":"));
        assert!(info.contains("\"connections\":["));
        assert!(info.contains("\"neighbor\":1"));
        assert!(info.contains("\"direction\":\"outgoing\""));
        assert!(node_json_string(&g, NodeId(99)).is_none());
    }

    #[test]
    fn wasm_pick_node_selects_a_rendered_node() {
        let g = sample_graph();
        let encoded = codec::encode(&g);
        let buffer = wasm_alloc(encoded.len());
        assert!(!buffer.is_null());
        // SAFETY: buffer has `encoded.len()` writable bytes.
        unsafe {
            ptr::copy_nonoverlapping(encoded.as_ptr(), buffer, encoded.len());
        }
        assert_eq!(graph_load_bin(buffer, encoded.len()), 0);
        wasm_free(buffer, encoded.len());
        graph_step_layout(4);

        let mut picked = -1;
        'scan: for y in 0..48 {
            for x in 0..64 {
                let id = graph_pick_node(x as f32, y as f32, 64, 48, 1.0, 0.0, 0.0);
                if id >= 0 {
                    picked = id;
                    break 'scan;
                }
            }
        }
        assert!((0..3).contains(&picked), "expected a node hit, got {picked}");
        assert_eq!(
            graph_pick_node(-100.0, -100.0, 64, 48, 1.0, 0.0, 0.0),
            -1
        );

        let packed = graph_god_nodes_json(2);
        assert_ne!(packed, 0);
        assert_eq!((packed & 0xFFFF_FFFF) as usize, god_nodes_json_string(&g, 2).len());
        assert_eq!(graph_node_json(0) & 0xFFFF_FFFF, node_json_string(&g, NodeId(0)).unwrap().len() as u64);
        assert_eq!(graph_node_json(-1), 0);
    }

    #[test]
    fn load_rejects_corrupt_snapshots_without_panicking() {
        let bad = b"not a valid graph snapshot";
        assert!(graph_load_bin(bad.as_ptr(), bad.len()) < 0);
        assert_eq!(graph_load_bin(ptr::null(), 10), -1);
    }
}
