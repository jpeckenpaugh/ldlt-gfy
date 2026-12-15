//! Force-directed layout stepper and rgba8888 software framebuffer renderer.
//!
//! The renderer is intentionally dependency-free: it draws directly into an
//! owned `Vec<u8>` framebuffer that the WASM host can hand to
//! `ImageData`/WebGL2 as raw bytes. All coordinates are in device pixels and
//! the layout uses world-space coordinates centered near the origin.

use std::collections::BTreeSet;

use graphify_core::arena::{CommunityId, EdgeId, EdgeRecord, GraphArena, NodeId, Provenance};

/// Maximum number of nodes kept in the active layout/render working set.
pub const MAX_RENDER_NODES: usize = 400;
/// Maximum number of active edges kept for layout and rendering.
pub const MAX_RENDER_EDGES: usize = 1200;

/// Bounded working set of nodes and edges used for layout and rendering.
///
/// Large graphs can contain tens of thousands of nodes; interacting with all of
/// them makes each frame quadratic and freezes the browser. The active set is
/// capped to the highest-degree nodes plus the selected node and its direct
/// neighbors.
#[derive(Debug, Clone, Default)]
pub struct ActiveSubset {
    /// Sorted global node indices.
    nodes: Vec<usize>,
    /// Edges whose endpoints are both active, capped to [`MAX_RENDER_EDGES`].
    edges: Vec<EdgeRecord>,
}

impl ActiveSubset {
    /// Compute the bounded active subset for `graph` and `selected`.
    pub fn compute(graph: &GraphArena, selected: Option<NodeId>) -> Self {
        Self::compute_filtered(graph, selected, None, &[], &[])
    }

    /// Compute the bounded active subset for `graph`, `selected`, an optional
    /// community filter, and an optional active shortest path.
    pub fn compute_filtered(
        graph: &GraphArena,
        selected: Option<NodeId>,
        community_filter: Option<CommunityId>,
        path_nodes: &[NodeId],
        path_edges: &[EdgeId],
    ) -> Self {
        let node_count = graph.nodes.len();
        if node_count == 0 {
            return Self::default();
        }

        let allowed: Vec<bool> = match community_filter {
            Some(cid) => graph
                .nodes
                .as_slice()
                .iter()
                .map(|node| node.community == cid)
                .collect(),
            None => vec![true; node_count],
        };

        let mut degrees = vec![0u32; node_count];
        let mut selected_neighbors = Vec::new();
        let selected_idx = selected
            .map(|id| id.index())
            .filter(|&idx| idx < node_count && allowed[idx]);

        for edge in graph.edges.as_slice() {
            let u = edge.src.index();
            let v = edge.dst.index();
            if u >= node_count || v >= node_count || !allowed[u] || !allowed[v] {
                continue;
            }
            if u == v {
                degrees[u] = degrees[u].saturating_add(2);
            } else {
                degrees[u] = degrees[u].saturating_add(1);
                degrees[v] = degrees[v].saturating_add(1);
            }
            if let Some(sel) = selected_idx {
                if u == sel && v != sel {
                    selected_neighbors.push(v);
                } else if v == sel && u != sel {
                    selected_neighbors.push(u);
                }
            }
        }

        let mut chosen = vec![false; node_count];
        let mut nodes = Vec::with_capacity(MAX_RENDER_NODES.min(node_count));

        // Active path nodes have top priority when allowed so the highlighted
        // path remains visible even in huge graphs.
        for &node_id in path_nodes {
            if nodes.len() >= MAX_RENDER_NODES {
                break;
            }
            let idx = node_id.index();
            if idx < node_count && allowed[idx] && !chosen[idx] {
                chosen[idx] = true;
                nodes.push(idx);
            }
        }

        // Selection has priority so the highlighted node and its neighborhood
        // remain visible even when the graph is huge.
        if let Some(sel) = selected_idx {
            if !chosen[sel] && nodes.len() < MAX_RENDER_NODES {
                chosen[sel] = true;
                nodes.push(sel);
            }
            selected_neighbors.sort_unstable();
            selected_neighbors.dedup();
            selected_neighbors.sort_unstable_by(|&a, &b| {
                degrees[b].cmp(&degrees[a]).then_with(|| a.cmp(&b))
            });
            for neighbor in selected_neighbors {
                if nodes.len() >= MAX_RENDER_NODES {
                    break;
                }
                if !chosen[neighbor] {
                    chosen[neighbor] = true;
                    nodes.push(neighbor);
                }
            }
        }

        // Fill the remaining budget with the highest-degree allowed nodes.
        if nodes.len() < MAX_RENDER_NODES {
            let mut rest: Vec<usize> = (0..node_count)
                .filter(|&idx| allowed[idx] && !chosen[idx])
                .collect();
            rest.sort_unstable_by(|&a, &b| {
                degrees[b].cmp(&degrees[a]).then_with(|| a.cmp(&b))
            });
            for idx in rest {
                if nodes.len() >= MAX_RENDER_NODES {
                    break;
                }
                chosen[idx] = true;
                nodes.push(idx);
            }
        }

        nodes.sort_unstable();

        // Prefer active path edges, then edges touching the selection, then
        // remaining active edges up to the edge budget.
        let path_edge_set: BTreeSet<u32> = path_edges.iter().map(|id| id.0).collect();
        let mut edges = Vec::with_capacity(MAX_RENDER_EDGES);
        for pass in 0..3 {
            if edges.len() >= MAX_RENDER_EDGES {
                break;
            }
            for edge in graph.edges.as_slice() {
                if edges.len() >= MAX_RENDER_EDGES {
                    break;
                }
                let u = edge.src.index();
                let v = edge.dst.index();
                if u >= node_count || v >= node_count || u == v {
                    continue;
                }
                if !chosen[u] || !chosen[v] {
                    continue;
                }
                let is_path = path_edge_set.contains(&edge.id.0);
                let touches_selected =
                    selected_idx.map_or(false, |sel| u == sel || v == sel);
                let bucket = if is_path {
                    0
                } else if touches_selected {
                    1
                } else {
                    2
                };
                if bucket != pass {
                    continue;
                }
                edges.push(*edge);
            }
        }

        Self { nodes, edges }
    }

    /// Active global node indices, sorted ascending.
    pub fn nodes(&self) -> &[usize] {
        &self.nodes
    }

    /// Active edges between active nodes.
    pub fn edges(&self) -> &[EdgeRecord] {
        &self.edges
    }
}

/// Deterministic force-directed layout state.
#[derive(Debug, Clone)]
pub struct Layout {
    positions: Vec<[f32; 2]>,
    iterations: u32,
}

impl Layout {
    /// Create a layout seeded deterministically for `node_count` nodes.
    pub fn new(node_count: usize) -> Self {
        let mut layout = Self {
            positions: Vec::with_capacity(node_count),
            iterations: 0,
        };
        layout.reset(node_count);
        layout
    }

    /// Reset positions to a deterministic golden-angle spiral.
    pub fn reset(&mut self, node_count: usize) {
        self.positions.clear();
        self.positions.reserve(node_count);
        self.iterations = 0;
        let n = node_count.max(1) as f32;
        let outer = 80.0 + n.sqrt() * 26.0;
        let golden_angle = 2.399_963_2_f32;
        for i in 0..node_count {
            let t = i as f32 + 0.5;
            let radius = outer * (t / n).sqrt();
            let angle = t * golden_angle;
            self.positions
                .push([angle.cos() * radius, angle.sin() * radius]);
        }
    }

    /// Ensure the layout matches `node_count`, resetting if the count changed.
    pub fn ensure_size(&mut self, node_count: usize) {
        if self.positions.len() != node_count {
            self.reset(node_count);
        }
    }

    /// Advance the simulation by up to `steps` iterations.
    ///
    /// Only the active working set is simulated: for graphs larger than
    /// [`MAX_RENDER_NODES`] this is the highest-degree nodes connected by the
    /// supplied edges.
    pub fn step(&mut self, edges: &[EdgeRecord], steps: u32) {
        let node_count = self.positions.len();
        if node_count == 0 || steps == 0 {
            return;
        }
        let nodes: Vec<usize> = if node_count <= MAX_RENDER_NODES {
            (0..node_count).collect()
        } else {
            let mut degrees = vec![0u32; node_count];
            for edge in edges {
                let u = edge.src.index();
                let v = edge.dst.index();
                if u >= node_count || v >= node_count {
                    continue;
                }
                if u == v {
                    degrees[u] = degrees[u].saturating_add(2);
                } else {
                    degrees[u] = degrees[u].saturating_add(1);
                    degrees[v] = degrees[v].saturating_add(1);
                }
            }
            let mut order: Vec<usize> = (0..node_count).collect();
            order.sort_unstable_by(|&a, &b| {
                degrees[b].cmp(&degrees[a]).then_with(|| a.cmp(&b))
            });
            order.truncate(MAX_RENDER_NODES);
            order.sort_unstable();
            order
        };
        self.step_subset(&nodes, edges, steps);
    }

    /// Advance the simulation using only the supplied active nodes and edges.
    ///
    /// Repulsion and edge attraction are both O(K^2) / O(K + E_active) in the
    /// size of `active_nodes` (capped by [`MAX_RENDER_NODES`] and
    /// [`MAX_RENDER_EDGES`]), independent of the full graph size.
    pub fn step_subset(&mut self, active_nodes: &[usize], edges: &[EdgeRecord], steps: u32) {
        let total = self.positions.len();
        if total == 0 || steps == 0 {
            return;
        }
        let mut nodes: Vec<usize> = active_nodes
            .iter()
            .copied()
            .filter(|&idx| idx < total)
            .collect();
        nodes.sort_unstable();
        nodes.dedup();
        nodes.truncate(MAX_RENDER_NODES);
        let n = nodes.len();
        if n == 0 {
            return;
        }

        let mut positions: Vec<[f32; 2]> = nodes.iter().map(|&idx| self.positions[idx]).collect();
        let mut local_edges: Vec<(usize, usize, f32)> =
            Vec::with_capacity(edges.len().min(MAX_RENDER_EDGES));
        for edge in edges {
            if local_edges.len() >= MAX_RENDER_EDGES {
                break;
            }
            let Ok(u) = nodes.binary_search(&edge.src.index()) else {
                continue;
            };
            let Ok(v) = nodes.binary_search(&edge.dst.index()) else {
                continue;
            };
            if u == v {
                continue;
            }
            let weight = if edge.weight.is_finite() {
                edge.weight.clamp(0.2, 1.5)
            } else {
                1.0
            };
            local_edges.push((u, v, weight));
        }

        let n_f = n as f32;
        // Ideal edge length / repulsion constant (Fruchterman-Reingold style).
        let k = 55.0 + n_f.sqrt() * 4.0;
        let k_sq = k * k;

        for _ in 0..steps {
            let mut disp = vec![[0.0_f32; 2]; n];

            // Pairwise repulsion over active nodes only.
            for i in 0..n {
                let pi = positions[i];
                for j in (i + 1)..n {
                    let pj = positions[j];
                    let mut dx = pi[0] - pj[0];
                    let mut dy = pi[1] - pj[1];
                    let mut dist_sq = dx * dx + dy * dy;
                    if dist_sq < 1.0e-4 {
                        // Deterministic tiny separation for coincident nodes.
                        let jitter = ((i * 31 + j * 17) % 13) as f32 * 0.01 + 0.01;
                        dx = if (i + j) % 2 == 0 { jitter } else { -jitter };
                        dy = if (i * 3 + j) % 2 == 0 {
                            jitter
                        } else {
                            -jitter
                        };
                        dist_sq = dx * dx + dy * dy;
                    }
                    let dist = dist_sq.sqrt();
                    let force = k_sq / dist;
                    let fx = dx / dist * force;
                    let fy = dy / dist * force;
                    disp[i][0] += fx;
                    disp[i][1] += fy;
                    disp[j][0] -= fx;
                    disp[j][1] -= fy;
                }
            }

            // Edge attraction over active edges only.
            for &(u, v, weight) in &local_edges {
                let dx = positions[v][0] - positions[u][0];
                let dy = positions[v][1] - positions[u][1];
                let dist = (dx * dx + dy * dy).sqrt().max(0.01);
                let force = (dist * dist) / k * weight;
                let fx = dx / dist * force;
                let fy = dy / dist * force;
                disp[u][0] += fx;
                disp[u][1] += fy;
                disp[v][0] -= fx;
                disp[v][1] -= fy;
            }

            // Gentle central gravity plus a cooling schedule.
            let temperature = (12.0 / (1.0 + self.iterations as f32 * 0.008)).max(0.35);
            for i in 0..n {
                let px = positions[i][0];
                let py = positions[i][1];
                disp[i][0] -= px * 0.03;
                disp[i][1] -= py * 0.03;

                let dx = disp[i][0];
                let dy = disp[i][1];
                let len = (dx * dx + dy * dy).sqrt();
                if len > 1.0e-6 {
                    let step = len.min(temperature);
                    positions[i][0] += dx / len * step;
                    positions[i][1] += dy / len * step;
                }
                if !positions[i][0].is_finite() {
                    positions[i][0] = 0.0;
                }
                if !positions[i][1].is_finite() {
                    positions[i][1] = 0.0;
                }
            }
            self.iterations = self.iterations.saturating_add(1);
        }

        for (local, &global) in nodes.iter().enumerate() {
            self.positions[global] = positions[local];
        }
    }

    /// Current world-space positions.
    pub fn positions(&self) -> &[[f32; 2]] {
        &self.positions
    }

    /// Number of completed layout iterations.
    pub fn iterations(&self) -> u32 {
        self.iterations
    }
}

const BACKGROUND: [u8; 4] = [13, 16, 23, 255];

const COMMUNITY_PALETTE: [[u8; 3]; 12] = [
    [76, 154, 255],
    [255, 107, 107],
    [90, 209, 150],
    [255, 196, 87],
    [186, 128, 255],
    [72, 209, 204],
    [255, 143, 177],
    [163, 209, 86],
    [255, 156, 74],
    [125, 166, 255],
    [214, 139, 255],
    [94, 201, 163],
];

/// Color for a community ID.
pub fn community_color(community: u32) -> [u8; 3] {
    COMMUNITY_PALETTE[(community as usize) % COMMUNITY_PALETTE.len()]
}

/// Hex color string (`#rrggbb`) matching [`community_color`].
pub fn community_color_hex(community: u32) -> String {
    let [r, g, b] = community_color(community);
    format!("#{:02x}{:02x}{:02x}", r, g, b)
}

/// Software rgba8888 framebuffer renderer.
#[derive(Debug, Default)]
pub struct Renderer {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Renderer {
    /// Create an empty renderer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Current framebuffer width.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Current framebuffer height.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Borrow the raw rgba8888 bytes.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Pointer to the raw rgba8888 bytes.
    pub fn as_ptr(&self) -> *const u8 {
        self.pixels.as_ptr()
    }

    fn prepare(&mut self, width: u32, height: u32) -> bool {
        let Some(pixel_count) = (width as usize).checked_mul(height as usize) else {
            return false;
        };
        let Some(byte_count) = pixel_count.checked_mul(4) else {
            return false;
        };
        if byte_count > 256 * 1024 * 1024 {
            return false;
        }
        self.width = width;
        self.height = height;
        self.pixels.clear();
        self.pixels.resize(byte_count, 0);
        for pixel in self.pixels.chunks_exact_mut(4) {
            pixel.copy_from_slice(&BACKGROUND);
        }
        true
    }

    /// Render the graph into the internal framebuffer and return its bytes.
    ///
    /// Only the bounded [`ActiveSubset`] (capped by [`MAX_RENDER_NODES`] and
    /// [`MAX_RENDER_EDGES`]) is drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        graph: &GraphArena,
        layout: &Layout,
        width: u32,
        height: u32,
        zoom: f32,
        pan_x: f32,
        pan_y: f32,
        selected: Option<NodeId>,
    ) -> &[u8] {
        if width == 0 || height == 0 {
            self.pixels.clear();
            return &self.pixels;
        }
        let active = ActiveSubset::compute(graph, selected);
        self.render_active(
            graph, layout, &active, width, height, zoom, pan_x, pan_y, selected,
        )
    }

    /// Render a precomputed bounded active subset.
    #[allow(clippy::too_many_arguments)]
    pub fn render_active(
        &mut self,
        graph: &GraphArena,
        layout: &Layout,
        active: &ActiveSubset,
        width: u32,
        height: u32,
        zoom: f32,
        pan_x: f32,
        pan_y: f32,
        selected: Option<NodeId>,
    ) -> &[u8] {
        self.render_active_with_path(
            graph, layout, active, width, height, zoom, pan_x, pan_y, selected, &[], &[],
        )
    }

    /// Render a precomputed bounded active subset with optional shortest-path
    /// edge and node highlighting.
    #[allow(clippy::too_many_arguments)]
    pub fn render_active_with_path(
        &mut self,
        graph: &GraphArena,
        layout: &Layout,
        active: &ActiveSubset,
        width: u32,
        height: u32,
        zoom: f32,
        pan_x: f32,
        pan_y: f32,
        selected: Option<NodeId>,
        path_nodes: &[NodeId],
        path_edges: &[EdgeId],
    ) -> &[u8] {
        if width == 0 || height == 0 || !self.prepare(width, height) {
            self.pixels.clear();
            return &self.pixels;
        }

        let Projection {
            nodes,
            points: projected,
        } = project_active(graph, layout, active, width, height, zoom, pan_x, pan_y);
        if nodes.is_empty() {
            return &self.pixels;
        }

        let path_node_set: BTreeSet<u32> = path_nodes.iter().map(|id| id.0).collect();
        let path_edge_set: BTreeSet<u32> = path_edges.iter().map(|id| id.0).collect();
        let path_start = path_nodes.first().copied();
        let path_end = path_nodes.last().copied();

        let pixels = &mut self.pixels;
        // Normal and selection edges first, then path edges on top so the
        // highlighted path stays crisp even in dense regions.
        let mut deferred_path_edges: Vec<([f32; 2], [f32; 2])> = Vec::new();
        for edge in &active.edges {
            let Ok(u) = nodes.binary_search(&edge.src.index()) else {
                continue;
            };
            let Ok(v) = nodes.binary_search(&edge.dst.index()) else {
                continue;
            };
            if u == v {
                continue;
            }
            let a = projected[u];
            let b = projected[v];
            if path_edge_set.contains(&edge.id.0) {
                deferred_path_edges.push((a, b));
                continue;
            }
            let touches_selected = selected == Some(edge.src) || selected == Some(edge.dst);
            let (color, thickness) = if touches_selected {
                ([255, 214, 102, 255], 3)
            } else {
                let color = match edge.provenance {
                    Provenance::Extracted => [92, 112, 145, 175],
                    Provenance::Inferred => [124, 104, 160, 140],
                    Provenance::Ambiguous => [150, 106, 94, 120],
                };
                (color, 1)
            };
            draw_line(
                pixels, width, height, a[0], a[1], b[0], b[1], color, thickness,
            );
        }

        for (a, b) in deferred_path_edges {
            draw_line(
                pixels,
                width,
                height,
                a[0],
                a[1],
                b[0],
                b[1],
                [56, 232, 255, 255],
                4,
            );
        }

        // Nodes colored by community.
        for (local, &idx) in nodes.iter().enumerate() {
            let Some(node) = graph.nodes.as_slice().get(idx) else {
                continue;
            };
            let p = projected[local];
            let radius = node_radius(graph, idx);
            let rgb = community_color(node.community.0);
            draw_disc(
                pixels,
                width,
                height,
                p[0],
                p[1],
                radius,
                [rgb[0], rgb[1], rgb[2], 255],
            );
            // Subtle darker rim to separate overlapping nodes.
            draw_ring(
                pixels,
                width,
                height,
                p[0],
                p[1],
                radius + 0.5,
                1.0,
                [10, 12, 18, 180],
            );
            if path_node_set.contains(&node.id.0) {
                let is_endpoint = path_start == Some(node.id) || path_end == Some(node.id);
                draw_ring(
                    pixels,
                    width,
                    height,
                    p[0],
                    p[1],
                    radius + 2.8,
                    if is_endpoint { 2.0 } else { 1.5 },
                    [56, 232, 255, 255],
                );
            }
            if selected == Some(node.id) {
                draw_ring(
                    pixels,
                    width,
                    height,
                    p[0],
                    p[1],
                    radius + 3.8,
                    1.8,
                    [255, 245, 190, 255],
                );
            }
        }

        &self.pixels
    }
}

struct Projection {
    nodes: Vec<usize>,
    points: Vec<[f32; 2]>,
}

/// Project the active nodes from world space into device pixels using the
/// same fit/zoom/pan transform as [`Renderer::render_active`].
fn project_active(
    graph: &GraphArena,
    layout: &Layout,
    active: &ActiveSubset,
    width: u32,
    height: u32,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
) -> Projection {
    if width == 0 || height == 0 {
        return Projection {
            nodes: Vec::new(),
            points: Vec::new(),
        };
    }
    let positions = layout.positions();
    let max_nodes = positions.len().min(graph.nodes.len());
    let nodes: Vec<usize> = active
        .nodes
        .iter()
        .copied()
        .filter(|&idx| idx < max_nodes)
        .collect();
    if nodes.is_empty() {
        return Projection {
            nodes,
            points: Vec::new(),
        };
    }

    // Fit the active world-space bounding box into the viewport, then apply
    // the caller's zoom and pan (pan is in device pixels).
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for &idx in &nodes {
        let pos = positions[idx];
        min_x = min_x.min(pos[0]);
        max_x = max_x.max(pos[0]);
        min_y = min_y.min(pos[1]);
        max_y = max_y.max(pos[1]);
    }
    let center_x = (min_x + max_x) * 0.5;
    let center_y = (min_y + max_y) * 0.5;
    let half_w = ((max_x - min_x) * 0.5).max(1.0);
    let half_h = ((max_y - min_y) * 0.5).max(1.0);
    let fit = (width as f32 / (2.0 * half_w)).min(height as f32 / (2.0 * half_h)) * 0.88;
    let zoom = if zoom.is_finite() && zoom > 0.0 {
        zoom
    } else {
        1.0
    };
    let pan_x = if pan_x.is_finite() { pan_x } else { 0.0 };
    let pan_y = if pan_y.is_finite() { pan_y } else { 0.0 };
    let scale = fit.max(1.0e-6) * zoom;
    let screen_cx = width as f32 * 0.5 + pan_x;
    let screen_cy = height as f32 * 0.5 + pan_y;

    let mut projected: Vec<[f32; 2]> = Vec::with_capacity(nodes.len());
    for &idx in &nodes {
        let pos = positions[idx];
        projected.push([
            screen_cx + (pos[0] - center_x) * scale,
            screen_cy + (pos[1] - center_y) * scale,
        ]);
    }
    Projection {
        nodes,
        points: projected,
    }
}

fn node_radius(graph: &GraphArena, node_idx: usize) -> f32 {
    let degree = graph
        .nodes
        .as_slice()
        .get(node_idx)
        .map(|node| node.degree_in.saturating_add(node.degree_out))
        .unwrap_or(0) as f32;
    (2.6 + degree.sqrt() * 0.95).min(12.0)
}

/// Hit-test a device-pixel coordinate against the active nodes.
///
/// Uses the exact same projection and node radii as [`Renderer::render_active`]
/// so clicking a rendered node selects the expected node.
#[allow(clippy::too_many_arguments)]
pub fn pick_node(
    graph: &GraphArena,
    layout: &Layout,
    active: &ActiveSubset,
    px: f32,
    py: f32,
    width: u32,
    height: u32,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
) -> Option<NodeId> {
    if !px.is_finite() || !py.is_finite() {
        return None;
    }
    let Projection { nodes, points } = project_active(
        graph, layout, active, width, height, zoom, pan_x, pan_y,
    );
    let mut best: Option<(f32, NodeId)> = None;
    for (local, &idx) in nodes.iter().enumerate() {
        let Some(node) = graph.nodes.as_slice().get(idx) else {
            continue;
        };
        let p = points[local];
        if !p[0].is_finite() || !p[1].is_finite() {
            continue;
        }
        let radius = node_radius(graph, idx) + 3.0;
        let dx = px - p[0];
        let dy = py - p[1];
        let dist_sq = dx * dx + dy * dy;
        if dist_sq <= radius * radius {
            let better = match best {
                None => true,
                Some((best_dist, best_id)) => {
                    dist_sq < best_dist || (dist_sq == best_dist && node.id < best_id)
                }
            };
            if better {
                best = Some((dist_sq, node.id));
            }
        }
    }
    best.map(|(_, id)| id)
}

fn blend_pixel(pixels: &mut [u8], width: u32, height: u32, x: i32, y: i32, color: [u8; 4]) {
    if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
        return;
    }
    let offset = ((y as u32 * width + x as u32) as usize) * 4;
    let Some(dst) = pixels.get_mut(offset..offset + 4) else {
        return;
    };
    let alpha = color[3] as u32;
    if alpha == 255 {
        dst.copy_from_slice(&color);
    } else if alpha > 0 {
        let inv = 255 - alpha;
        for channel in 0..3 {
            dst[channel] =
                ((color[channel] as u32 * alpha + dst[channel] as u32 * inv) / 255) as u8;
        }
        dst[3] = 255;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_line(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    color: [u8; 4],
    thickness: i32,
) {
    let Some((cx0, cy0, cx1, cy1)) =
        clip_segment(x0, y0, x1, y1, width as f32 - 1.0, height as f32 - 1.0)
    else {
        return;
    };
    let dx = cx1 - cx0;
    let dy = cy1 - cy0;
    let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
    let half = thickness.max(1) / 2;
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let x = (cx0 + dx * t).round() as i32;
        let y = (cy0 + dy * t).round() as i32;
        for oy in -half..=half {
            for ox in -half..=half {
                blend_pixel(pixels, width, height, x + ox, y + oy, color);
            }
        }
    }
}

fn clip_segment(
    mut x0: f32,
    mut y0: f32,
    mut x1: f32,
    mut y1: f32,
    max_x: f32,
    max_y: f32,
) -> Option<(f32, f32, f32, f32)> {
    if !(x0.is_finite()
        && y0.is_finite()
        && x1.is_finite()
        && y1.is_finite()
        && max_x >= 0.0
        && max_y >= 0.0)
    {
        return None;
    }
    let dx = x1 - x0;
    let dy = y1 - y0;
    let mut t0 = 0.0_f32;
    let mut t1 = 1.0_f32;
    let checks = [(-dx, x0), (dx, max_x - x0), (-dy, y0), (dy, max_y - y0)];
    for (p, q) in checks {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let r = q / p;
        if p < 0.0 {
            if r > t1 {
                return None;
            }
            if r > t0 {
                t0 = r;
            }
        } else {
            if r < t0 {
                return None;
            }
            if r < t1 {
                t1 = r;
            }
        }
    }
    let nx0 = x0 + dx * t0;
    let ny0 = y0 + dy * t0;
    x0 = x0 + dx * t1;
    y0 = y0 + dy * t1;
    x1 = nx0;
    y1 = ny0;
    Some((x0, y0, x1, y1))
}

fn draw_disc(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    cx: f32,
    cy: f32,
    radius: f32,
    color: [u8; 4],
) {
    if !cx.is_finite() || !cy.is_finite() || !radius.is_finite() || radius <= 0.0 {
        return;
    }
    let r = radius.max(0.5);
    let x0 = (cx - r).floor() as i32;
    let x1 = (cx + r).ceil() as i32;
    let y0 = (cy - r).floor() as i32;
    let y1 = (cy + r).ceil() as i32;
    let r_sq = r * r;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            if dx * dx + dy * dy <= r_sq {
                blend_pixel(pixels, width, height, x, y, color);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_ring(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    cx: f32,
    cy: f32,
    radius: f32,
    thickness: f32,
    color: [u8; 4],
) {
    if !cx.is_finite() || !cy.is_finite() || !radius.is_finite() || radius <= 0.0 {
        return;
    }
    let outer = radius + thickness;
    let inner = (radius - thickness).max(0.0);
    let outer_sq = outer * outer;
    let inner_sq = inner * inner;
    let x0 = (cx - outer).floor() as i32;
    let x1 = (cx + outer).ceil() as i32;
    let y0 = (cy - outer).floor() as i32;
    let y1 = (cy + outer).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let d_sq = dx * dx + dy * dy;
            if d_sq <= outer_sq && d_sq >= inner_sq {
                blend_pixel(pixels, width, height, x, y, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use graphify_core::arena::{EdgeKind, NodeKind};

    fn sample_graph() -> GraphArena {
        let mut g = GraphArena::new();
        let a = g.add_node("a", "alpha", NodeKind::Function, "a.rs", 1, 2);
        let b = g.add_node("b", "beta", NodeKind::Function, "b.rs", 1, 2);
        let c = g.add_node("c", "gamma", NodeKind::Function, "c.rs", 1, 2);
        g.add_edge(a, b, EdgeKind::Calls, Provenance::Extracted, 1.0);
        g.add_edge(b, c, EdgeKind::Calls, Provenance::Inferred, 0.75);
        g.nodes.as_mut_slice()[0].community = graphify_core::arena::CommunityId(0);
        g.nodes.as_mut_slice()[1].community = graphify_core::arena::CommunityId(1);
        g.nodes.as_mut_slice()[2].community = graphify_core::arena::CommunityId(1);
        g.rebuild_csr();
        g
    }

    #[test]
    fn layout_steps_move_positions_deterministically() {
        let g = sample_graph();
        let mut a = Layout::new(g.nodes.len());
        let mut b = Layout::new(g.nodes.len());
        assert_eq!(a.positions().len(), 3);
        let before = a.positions().to_vec();
        a.step(g.edges.as_slice(), 5);
        b.step(g.edges.as_slice(), 5);
        assert_eq!(a.iterations(), 5);
        assert_eq!(a.positions(), b.positions());
        assert_ne!(a.positions(), before.as_slice());
        for pos in a.positions() {
            assert!(pos[0].is_finite() && pos[1].is_finite());
        }
    }

    #[test]
    fn renderer_draws_background_nodes_edges_and_selection() {
        let g = sample_graph();
        let mut layout = Layout::new(g.nodes.len());
        layout.step(g.edges.as_slice(), 10);
        let mut renderer = Renderer::new();
        let plain = renderer
            .render(&g, &layout, 96, 72, 1.0, 0.0, 0.0, None)
            .to_vec();
        assert_eq!(plain.len(), 96 * 72 * 4);
        let bg_count = plain.chunks_exact(4).filter(|p| *p == BACKGROUND).count();
        assert!(bg_count < plain.len() / 4, "renderer drew nothing");
        assert!(plain
            .chunks_exact(4)
            .any(|p| p[3] == 255 && p[0] > 40 && p[1] > 40));

        let selected = renderer
            .render(&g, &layout, 96, 72, 1.0, 0.0, 0.0, Some(NodeId(0)))
            .to_vec();
        assert_eq!(selected.len(), plain.len());
        assert_ne!(plain, selected, "selection highlight must change pixels");
    }

    #[test]
    fn pick_node_hits_projected_node_centers_and_misses_background() {
        let g = sample_graph();
        let mut layout = Layout::new(g.nodes.len());
        layout.step(g.edges.as_slice(), 10);
        let active = ActiveSubset::compute(&g, None);
        let Projection { nodes, points } = project_active(&g, &layout, &active, 96, 72, 1.0, 0.0, 0.0);
        assert_eq!(nodes.len(), 3);
        for (local, &_idx) in nodes.iter().enumerate() {
            let p = points[local];
            let picked = pick_node(&g, &layout, &active, p[0], p[1], 96, 72, 1.0, 0.0, 0.0);
            assert!(picked.is_some());
        }
        // Far outside any node radius.
        assert_eq!(
            pick_node(&g, &layout, &active, -50.0, -50.0, 96, 72, 1.0, 0.0, 0.0),
            None
        );
        // Zoom + pan should shift the projection consistently.
        let p = points[0];
        let zoomed_x = 48.0 + (p[0] - 48.0) * 1.5 + 12.0;
        let zoomed_y = 36.0 + (p[1] - 36.0) * 1.5 + 8.0;
        let zoomed = pick_node(
            &g,
            &layout,
            &active,
            zoomed_x,
            zoomed_y,
            96,
            72,
            1.5,
            12.0,
            8.0,
        );
        assert!(zoomed.is_some());
    }

    #[test]
    fn large_graph_active_subset_is_bounded_and_includes_selection() {
        let mut g = GraphArena::new();
        let mut ids = Vec::new();
        for i in 0..1000 {
            ids.push(g.add_node(
                &format!("n{i}"),
                &format!("n{i}"),
                NodeKind::Function,
                "large.rs",
                i,
                i + 1,
            ));
        }
        for i in 0..999 {
            g.add_edge(
                ids[i],
                ids[i + 1],
                EdgeKind::Calls,
                Provenance::Extracted,
                1.0,
            );
        }
        g.rebuild_csr();

        let selected = ids[999];
        let active = ActiveSubset::compute(&g, Some(selected));
        assert!(active.nodes().len() <= MAX_RENDER_NODES);
        assert_eq!(active.nodes().len(), MAX_RENDER_NODES);
        assert!(active.nodes().contains(&selected.index()));
        assert!(active.nodes().contains(&ids[998].index()));
        assert!(active.edges().len() <= MAX_RENDER_EDGES);

        let mut layout = Layout::new(g.nodes.len());
        let before = layout.positions()[0];
        layout.step(g.edges.as_slice(), 2);
        assert_eq!(layout.positions()[0], before);

        let mut renderer = Renderer::new();
        let pixels = renderer.render(&g, &layout, 64, 64, 1.0, 0.0, 0.0, Some(selected));
        assert_eq!(pixels.len(), 64 * 64 * 4);
        assert!(pixels.chunks_exact(4).any(|p| *p != BACKGROUND));
    }

    #[test]
    fn renderer_handles_empty_and_zero_sizes() {
        let g = sample_graph();
        let layout = Layout::new(g.nodes.len());
        let mut renderer = Renderer::new();
        assert!(renderer
            .render(&g, &layout, 0, 10, 1.0, 0.0, 0.0, None)
            .is_empty());
        assert!(renderer
            .render(&g, &layout, 10, 0, 1.0, 0.0, 0.0, None)
            .is_empty());
    }

    #[test]
    fn community_filter_and_path_highlight_work() {
        let g = sample_graph();
        let mut layout = Layout::new(g.nodes.len());
        layout.step(g.edges.as_slice(), 10);

        assert_eq!(community_color_hex(0), "#4c9aff");
        assert_eq!(community_color_hex(1), "#ff6b6b");

        let filtered = ActiveSubset::compute_filtered(&g, None, Some(CommunityId(1)), &[], &[]);
        assert_eq!(filtered.nodes(), &[1, 2]);
        assert_eq!(filtered.edges().len(), 1);

        let full = ActiveSubset::compute(&g, None);
        let mut renderer = Renderer::new();
        let plain = renderer
            .render_active(&g, &layout, &full, 96, 72, 1.0, 0.0, 0.0, None)
            .to_vec();
        let with_path = renderer
            .render_active_with_path(
                &g,
                &layout,
                &full,
                96,
                72,
                1.0,
                0.0,
                0.0,
                None,
                &[NodeId(0), NodeId(1), NodeId(2)],
                &[EdgeId(0), EdgeId(1)],
            )
            .to_vec();
        assert_ne!(plain, with_path, "path highlight must change rendered pixels");
    }
}
