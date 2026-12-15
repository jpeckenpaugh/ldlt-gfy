//! String interner, dense node/edge identifiers, and CSR adjacency tables.
//!
//! All storage is arena/index based and lives in `alloc` containers so the
//! module stays usable from `#![no_std]` targets (native, wasm, embedded).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// Identifier of an interned UTF-8 string in [`StringInterner`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct StringId(pub u32);

impl StringId {
    /// Return the raw index into the string pool.
    #[inline]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Dense index into a [`NodeTable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct NodeId(pub u32);

impl NodeId {
    /// Return the raw index into the node table.
    #[inline]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Dense index into an [`EdgeTable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct EdgeId(pub u32);

impl EdgeId {
    /// Return the raw index into the edge table.
    #[inline]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Identifier of a clustered community/partition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct CommunityId(pub u32);

impl CommunityId {
    /// Return the raw community number.
    #[inline]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Semantic category of a graph node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NodeKind {
    File,
    Module,
    Class,
    Struct,
    Trait,
    Function,
    Method,
    Variable,
    Document,
    Concept,
}

impl NodeKind {
    /// Canonical lowercase name used by the JSON/oracle boundary.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Module => "module",
            Self::Class => "class",
            Self::Struct => "struct",
            Self::Trait => "trait",
            Self::Function => "function",
            Self::Method => "method",
            Self::Variable => "variable",
            Self::Document => "document",
            Self::Concept => "concept",
        }
    }

    /// Parse a canonical node-kind name.
    pub fn from_str(name: &str) -> Option<Self> {
        Some(match name {
            "file" => Self::File,
            "module" => Self::Module,
            "class" => Self::Class,
            "struct" => Self::Struct,
            "trait" => Self::Trait,
            "function" => Self::Function,
            "method" => Self::Method,
            "variable" => Self::Variable,
            "document" => Self::Document,
            "concept" => Self::Concept,
            _ => return None,
        })
    }
}

/// Semantic category of a graph edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EdgeKind {
    Defines,
    Imports,
    Calls,
    Inherits,
    Implements,
    References,
    Documents,
}

impl EdgeKind {
    /// Canonical lowercase relation name used by the JSON/oracle boundary.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Defines => "defines",
            Self::Imports => "imports",
            Self::Calls => "calls",
            Self::Inherits => "inherits",
            Self::Implements => "implements",
            Self::References => "references",
            Self::Documents => "documents",
        }
    }

    /// Parse a canonical edge-relation name.
    pub fn from_str(name: &str) -> Option<Self> {
        Some(match name {
            "defines" => Self::Defines,
            "imports" => Self::Imports,
            "calls" => Self::Calls,
            "inherits" => Self::Inherits,
            "implements" => Self::Implements,
            "references" => Self::References,
            "documents" => Self::Documents,
            _ => return None,
        })
    }
}

/// Confidence/provenance class attached to an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Provenance {
    /// Direct AST symbol match.
    Extracted,
    /// Heuristic or cross-file resolution.
    Inferred,
    /// Multiple candidate targets; unresolved ambiguity.
    Ambiguous,
}

impl Provenance {
    /// Canonical uppercase label used by the JSON/oracle boundary.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Extracted => "EXTRACTED",
            Self::Inferred => "INFERRED",
            Self::Ambiguous => "AMBIGUOUS",
        }
    }

    /// Parse an oracle confidence label.
    pub fn from_str(label: &str) -> Option<Self> {
        Some(match label {
            "EXTRACTED" => Self::Extracted,
            "INFERRED" => Self::Inferred,
            "AMBIGUOUS" => Self::Ambiguous,
            _ => return None,
        })
    }
}

/// A node stored in a [`NodeTable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeRecord {
    /// Dense internal identifier (matches its index in the table).
    pub id: NodeId,
    /// Canonical Python-compatible node ID (e.g. `src/auth.py::verify_token`).
    pub key: StringId,
    /// Human-readable display name.
    pub label: StringId,
    /// Semantic node category.
    pub kind: NodeKind,
    /// Repo-relative POSIX path.
    pub file_path: StringId,
    /// 1-based start line (`0` if file-level).
    pub line_start: u32,
    /// 1-based end line (`0` if unknown/file-level).
    pub line_end: u32,
    /// Assigned community/cluster ID.
    pub community: CommunityId,
    /// Cached incoming edge count.
    pub degree_in: u32,
    /// Cached outgoing edge count.
    pub degree_out: u32,
}

/// An edge stored in an [`EdgeTable`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeRecord {
    /// Dense internal identifier (matches its index in the table).
    pub id: EdgeId,
    /// Source node.
    pub src: NodeId,
    /// Target node.
    pub dst: NodeId,
    /// Relation category.
    pub relation: EdgeKind,
    /// Provenance/confidence class.
    pub provenance: Provenance,
    /// Confidence / structural weight.
    pub weight: f32,
}

/// Deduplicated UTF-8 string pool.
///
/// Interning an already-known string returns its existing [`StringId`].
/// Lookup uses a `BTreeMap` so iteration and IDs are deterministic.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StringInterner {
    strings: Vec<String>,
    ids: BTreeMap<String, StringId>,
}

impl StringInterner {
    /// Create an empty interner.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create an empty interner with space reserved for `capacity` strings.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            strings: Vec::with_capacity(capacity),
            ids: BTreeMap::new(),
        }
    }

    /// Intern `value`, returning its stable [`StringId`].
    pub fn intern(&mut self, value: &str) -> StringId {
        if let Some(&id) = self.ids.get(value) {
            return id;
        }
        let owned = String::from(value);
        let id = StringId(self.strings.len() as u32);
        self.strings.push(owned.clone());
        self.ids.insert(owned, id);
        id
    }

    /// Resolve a [`StringId`] back to its string, or `None` if out of range.
    pub fn resolve(&self, id: StringId) -> Option<&str> {
        self.strings.get(id.index()).map(String::as_str)
    }

    /// Alias for [`StringInterner::resolve`].
    pub fn get(&self, id: StringId) -> Option<&str> {
        self.resolve(id)
    }

    /// Number of distinct interned strings.
    pub fn len(&self) -> usize {
        self.strings.len()
    }

    /// Whether no strings have been interned.
    pub fn is_empty(&self) -> bool {
        self.strings.is_empty()
    }

    /// All interned strings, ordered by [`StringId`].
    pub fn iter(&self) -> core::slice::Iter<'_, String> {
        self.strings.iter()
    }

    /// View the string pool as a slice.
    pub fn as_slice(&self) -> &[String] {
        &self.strings
    }
}

/// Dense node storage. `NodeRecord::id` always equals its table index.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NodeTable {
    records: Vec<NodeRecord>,
}

impl NodeTable {
    /// Create an empty node table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create an empty node table with space for `capacity` nodes.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            records: Vec::with_capacity(capacity),
        }
    }

    /// Number of nodes in the table.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Whether the table has no nodes.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Append a node record, assigning and returning its dense [`NodeId`].
    pub fn push(&mut self, mut record: NodeRecord) -> NodeId {
        let id = NodeId(self.records.len() as u32);
        record.id = id;
        self.records.push(record);
        id
    }

    /// Look up a node by ID.
    pub fn get(&self, id: NodeId) -> Option<&NodeRecord> {
        self.records.get(id.index())
    }

    /// Mutably look up a node by ID.
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut NodeRecord> {
        self.records.get_mut(id.index())
    }

    /// Iterate over all node records in ID order.
    pub fn iter(&self) -> core::slice::Iter<'_, NodeRecord> {
        self.records.iter()
    }

    /// View all node records as a slice.
    pub fn as_slice(&self) -> &[NodeRecord] {
        &self.records
    }

    /// Mutable slice access for bulk passes such as clustering/degree caches.
    pub fn as_mut_slice(&mut self) -> &mut [NodeRecord] {
        &mut self.records
    }
}

/// Dense edge storage. `EdgeRecord::id` always equals its table index.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EdgeTable {
    records: Vec<EdgeRecord>,
}

impl EdgeTable {
    /// Create an empty edge table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create an empty edge table with space for `capacity` edges.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            records: Vec::with_capacity(capacity),
        }
    }

    /// Number of edges in the table.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Whether the table has no edges.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Append an edge record, assigning and returning its dense [`EdgeId`].
    pub fn push(&mut self, mut record: EdgeRecord) -> EdgeId {
        let id = EdgeId(self.records.len() as u32);
        record.id = id;
        self.records.push(record);
        id
    }

    /// Look up an edge by ID.
    pub fn get(&self, id: EdgeId) -> Option<&EdgeRecord> {
        self.records.get(id.index())
    }

    /// Mutably look up an edge by ID.
    pub fn get_mut(&mut self, id: EdgeId) -> Option<&mut EdgeRecord> {
        self.records.get_mut(id.index())
    }

    /// Iterate over all edge records in ID order.
    pub fn iter(&self) -> core::slice::Iter<'_, EdgeRecord> {
        self.records.iter()
    }

    /// View all edge records as a slice.
    pub fn as_slice(&self) -> &[EdgeRecord] {
        &self.records
    }
}

/// Compressed Sparse Row adjacency table.
///
/// For each node `u`, its incident edge IDs occupy the slice
/// `edge_ids[offsets[u]..offsets[u + 1]]`. Edge IDs (rather than neighbor node
/// IDs) are stored so traversal can recover direction, relation, provenance,
/// and weight without an extra lookup table.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Csr {
    offsets: Vec<u32>,
    edge_ids: Vec<EdgeId>,
}

impl Csr {
    /// Build a CSR table from edge records.
    ///
    /// When `outgoing` is true edges are grouped by `src`, otherwise by `dst`.
    /// Edges preserve their insertion order within each node's adjacency list.
    /// Edges referencing nodes outside `num_nodes` are ignored.
    pub fn from_edges(num_nodes: usize, edges: &[EdgeRecord], outgoing: bool) -> Self {
        let mut offsets = vec![0u32; num_nodes + 1];
        let mut valid_edges = 0u32;

        for edge in edges {
            let endpoint = if outgoing { edge.src } else { edge.dst };
            if let Some(slot) = offsets.get_mut(endpoint.index() + 1) {
                *slot += 1;
                valid_edges += 1;
            }
        }

        let mut running = 0u32;
        for offset in &mut offsets {
            running += *offset;
            *offset = running;
        }

        let mut cursor = offsets[..num_nodes].to_vec();
        let mut edge_ids = vec![EdgeId(0); valid_edges as usize];

        for edge in edges {
            let endpoint = if outgoing { edge.src } else { edge.dst };
            if let Some(slot) = cursor.get_mut(endpoint.index()) {
                let pos = *slot as usize;
                edge_ids[pos] = edge.id;
                *slot += 1;
            }
        }

        Self { offsets, edge_ids }
    }

    /// Number of nodes covered by this adjacency table.
    pub fn node_count(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    /// Number of stored edge IDs.
    pub fn edge_count(&self) -> usize {
        self.edge_ids.len()
    }

    /// Whether no edges are stored.
    pub fn is_empty(&self) -> bool {
        self.edge_ids.is_empty()
    }

    /// Raw offsets, length `node_count + 1`.
    pub fn offsets(&self) -> &[u32] {
        &self.offsets
    }

    /// All adjacency edge IDs in CSR order.
    pub fn edge_ids(&self) -> &[EdgeId] {
        &self.edge_ids
    }

    /// Return the edge IDs adjacent to `node`, or an empty slice if out of range.
    pub fn neighbors(&self, node: NodeId) -> &[EdgeId] {
        let idx = node.index();
        let Some(&start) = self.offsets.get(idx) else {
            return &[];
        };
        let Some(&end) = self.offsets.get(idx + 1) else {
            return &[];
        };
        let start = start as usize;
        let end = end as usize;
        if start <= end && end <= self.edge_ids.len() {
            &self.edge_ids[start..end]
        } else {
            &[]
        }
    }

    /// Alias for [`Csr::neighbors`].
    pub fn get(&self, node: NodeId) -> &[EdgeId] {
        self.neighbors(node)
    }

    /// Number of incident edge IDs for `node`.
    pub fn degree(&self, node: NodeId) -> u32 {
        self.neighbors(node).len() as u32
    }
}

/// Complete integer-indexed graph arena.
///
/// Nodes and edges use dense `u32` IDs and strings live in a deduplicated
/// pool. Cached degrees on [`NodeRecord`] are updated on every `add_edge`;
/// CSR adjacency tables are rebuilt in bulk with [`GraphArena::rebuild_csr`].
#[derive(Debug, Clone, Default)]
pub struct GraphArena {
    /// Deduplicated string pool for keys, labels, and paths.
    pub strings: StringInterner,
    /// Dense node records.
    pub nodes: NodeTable,
    /// Dense edge records.
    pub edges: EdgeTable,
    /// Outgoing CSR adjacency (edges grouped by `src`).
    pub outgoing: Csr,
    /// Incoming CSR adjacency (edges grouped by `dst`).
    pub incoming: Csr,
    /// PRNG seed used for deterministic clustering (stored as graph metadata).
    pub seed: u64,
    /// Human-readable community labels keyed by assigned community ID.
    pub community_labels: BTreeMap<CommunityId, String>,
}

impl GraphArena {
    /// Create an empty graph arena.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create an empty graph arena with reserved capacities.
    pub fn with_capacity(nodes: usize, edges: usize, strings: usize) -> Self {
        Self {
            strings: StringInterner::with_capacity(strings),
            nodes: NodeTable::with_capacity(nodes),
            edges: EdgeTable::with_capacity(edges),
            outgoing: Csr::default(),
            incoming: Csr::default(),
            seed: 0,
            community_labels: BTreeMap::new(),
        }
    }

    /// Intern a string into the graph's string pool.
    pub fn intern(&mut self, value: &str) -> StringId {
        self.strings.intern(value)
    }

    /// Resolve an interned string ID.
    pub fn resolve(&self, id: StringId) -> Option<&str> {
        self.strings.resolve(id)
    }

    /// Add a node, interning its string fields, and return its new [`NodeId`].
    ///
    /// The returned record starts with `community = CommunityId(0)` and zero
    /// cached degrees.
    #[allow(clippy::too_many_arguments)]
    pub fn add_node(
        &mut self,
        key: &str,
        label: &str,
        kind: NodeKind,
        file_path: &str,
        line_start: u32,
        line_end: u32,
    ) -> NodeId {
        let key = self.strings.intern(key);
        let label = self.strings.intern(label);
        let file_path = self.strings.intern(file_path);
        let id = NodeId(self.nodes.len() as u32);
        let record = NodeRecord {
            id,
            key,
            label,
            kind,
            file_path,
            line_start,
            line_end,
            community: CommunityId(0),
            degree_in: 0,
            degree_out: 0,
        };
        self.nodes.push(record)
    }

    /// Append an already-built [`NodeRecord`], overwriting its `id` with the
    /// assigned dense ID. Strings referenced by the record must already exist
    /// in this arena's interner.
    pub fn add_node_record(&mut self, record: NodeRecord) -> NodeId {
        self.nodes.push(record)
    }

    /// Add a directed edge between two existing nodes and update cached degrees.
    ///
    /// `src` and `dst` must be valid node IDs. The CSR adjacency tables are not
    /// updated incrementally; call [`GraphArena::rebuild_csr`] after batch
    /// insertion (or after each mutation if adjacency is queried immediately).
    pub fn add_edge(
        &mut self,
        src: NodeId,
        dst: NodeId,
        relation: EdgeKind,
        provenance: Provenance,
        weight: f32,
    ) -> EdgeId {
        assert!(
            src.index() < self.nodes.len(),
            "edge source node ID out of range"
        );
        assert!(
            dst.index() < self.nodes.len(),
            "edge destination node ID out of range"
        );

        let id = EdgeId(self.edges.len() as u32);
        let record = EdgeRecord {
            id,
            src,
            dst,
            relation,
            provenance,
            weight,
        };
        let id = self.edges.push(record);

        if let Some(node) = self.nodes.get_mut(src) {
            node.degree_out = node.degree_out.saturating_add(1);
        }
        if let Some(node) = self.nodes.get_mut(dst) {
            node.degree_in = node.degree_in.saturating_add(1);
        }

        id
    }

    /// Append an already-built [`EdgeRecord`], overwriting its `id` with the
    /// assigned dense ID. This bypasses cached degree maintenance; prefer
    /// [`GraphArena::add_edge`] unless replaying a precomputed table.
    pub fn add_edge_record(&mut self, record: EdgeRecord) -> EdgeId {
        self.edges.push(record)
    }

    /// Look up a node record.
    pub fn node(&self, id: NodeId) -> Option<&NodeRecord> {
        self.nodes.get(id)
    }

    /// Look up an edge record.
    pub fn edge(&self, id: EdgeId) -> Option<&EdgeRecord> {
        self.edges.get(id)
    }

    /// Cached incoming degree for `node` (`0` if out of range).
    pub fn degree_in(&self, node: NodeId) -> u32 {
        self.nodes.get(node).map_or(0, |record| record.degree_in)
    }

    /// Cached outgoing degree for `node` (`0` if out of range).
    pub fn degree_out(&self, node: NodeId) -> u32 {
        self.nodes.get(node).map_or(0, |record| record.degree_out)
    }

    /// Total incident degree for `node` (in + out).
    pub fn degree(&self, node: NodeId) -> u32 {
        self.degree_in(node).saturating_add(self.degree_out(node))
    }

    /// Rebuild both outgoing and incoming CSR adjacency tables from `edges`.
    pub fn rebuild_csr(&mut self) {
        let node_count = self.nodes.len();
        self.outgoing = Csr::from_edges(node_count, self.edges.as_slice(), true);
        self.incoming = Csr::from_edges(node_count, self.edges.as_slice(), false);
    }

    /// Alias for [`GraphArena::rebuild_csr`].
    pub fn build_csr(&mut self) {
        self.rebuild_csr();
    }

    /// Outgoing edge IDs for `node` from the CSR table.
    pub fn outgoing(&self, node: NodeId) -> &[EdgeId] {
        self.outgoing.neighbors(node)
    }

    /// Incoming edge IDs for `node` from the CSR table.
    pub fn incoming(&self, node: NodeId) -> &[EdgeId] {
        self.incoming.neighbors(node)
    }

    /// Iterate over outgoing edge records for `node` via the CSR table.
    pub fn outgoing_edges(&self, node: NodeId) -> impl Iterator<Item = &EdgeRecord> + '_ {
        self.outgoing(node)
            .iter()
            .filter_map(move |id| self.edges.get(*id))
    }

    /// Iterate over incoming edge records for `node` via the CSR table.
    pub fn incoming_edges(&self, node: NodeId) -> impl Iterator<Item = &EdgeRecord> + '_ {
        self.incoming(node)
            .iter()
            .filter_map(move |id| self.edges.get(*id))
    }

    /// Iterator over distinct/duplicated outgoing neighbor node IDs.
    pub fn outgoing_neighbors(&self, node: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        self.outgoing_edges(node).map(|edge| edge.dst)
    }

    /// Iterator over distinct/duplicated incoming neighbor node IDs.
    pub fn incoming_neighbors(&self, node: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        self.incoming_edges(node).map(|edge| edge.src)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_interning_deduplicates_and_round_trips() {
        let mut interner = StringInterner::new();
        let a = interner.intern("src/lib.rs");
        let b = interner.intern("verify_token");
        let a_again = interner.intern("src/lib.rs");
        let unicode = interner.intern("naïve/λ.rs");

        assert_eq!(a, a_again);
        assert_ne!(a, b);
        assert_ne!(b, unicode);
        assert_eq!(interner.len(), 3);
        assert_eq!(interner.resolve(a), Some("src/lib.rs"));
        assert_eq!(interner.resolve(b), Some("verify_token"));
        assert_eq!(interner.resolve(unicode), Some("naïve/λ.rs"));
        assert_eq!(interner.resolve(StringId(99)), None);
    }

    #[test]
    fn node_and_edge_insertion_assigns_dense_ids_and_degrees() {
        let mut graph = GraphArena::new();
        let file = graph.add_node("src/lib.rs", "lib.rs", NodeKind::File, "src/lib.rs", 1, 20);
        let func = graph.add_node(
            "src/lib.rs::run",
            "run",
            NodeKind::Function,
            "src/lib.rs",
            5,
            12,
        );
        let helper = graph.add_node(
            "src/lib.rs::helper",
            "helper",
            NodeKind::Function,
            "src/lib.rs",
            14,
            18,
        );

        assert_eq!(file, NodeId(0));
        assert_eq!(func, NodeId(1));
        assert_eq!(helper, NodeId(2));
        assert_eq!(graph.nodes.len(), 3);
        assert_eq!(graph.node(func).unwrap().kind, NodeKind::Function);
        assert_eq!(graph.resolve(graph.node(func).unwrap().label), Some("run"));
        assert_eq!(graph.node(func).unwrap().line_start, 5);
        assert_eq!(graph.node(func).unwrap().line_end, 12);

        let defines = graph.add_edge(file, func, EdgeKind::Defines, Provenance::Extracted, 1.0);
        let calls = graph.add_edge(func, helper, EdgeKind::Calls, Provenance::Inferred, 0.75);
        let recursive = graph.add_edge(
            helper,
            helper,
            EdgeKind::Calls,
            Provenance::Ambiguous,
            0.5,
        );

        assert_eq!(defines, EdgeId(0));
        assert_eq!(calls, EdgeId(1));
        assert_eq!(recursive, EdgeId(2));
        assert_eq!(graph.edges.len(), 3);

        let call_record = graph.edge(calls).unwrap();
        assert_eq!(call_record.src, func);
        assert_eq!(call_record.dst, helper);
        assert_eq!(call_record.relation, EdgeKind::Calls);
        assert_eq!(call_record.provenance, Provenance::Inferred);
        assert_eq!(call_record.weight, 0.75);

        assert_eq!(graph.degree_in(file), 0);
        assert_eq!(graph.degree_out(file), 1);
        assert_eq!(graph.degree_in(func), 1);
        assert_eq!(graph.degree_out(func), 1);
        assert_eq!(graph.degree_in(helper), 2);
        assert_eq!(graph.degree_out(helper), 1);
        assert_eq!(graph.degree(helper), 3);
    }

    #[test]
    fn csr_adjacency_lookup_preserves_direction_and_insertion_order() {
        let mut graph = GraphArena::new();
        let a = graph.add_node("a", "a", NodeKind::Function, "a.rs", 1, 1);
        let b = graph.add_node("b", "b", NodeKind::Function, "b.rs", 1, 1);
        let c = graph.add_node("c", "c", NodeKind::Function, "c.rs", 1, 1);
        let d = graph.add_node("d", "d", NodeKind::Function, "d.rs", 1, 1);
        let isolated = graph.add_node("e", "e", NodeKind::Function, "e.rs", 1, 1);

        let a_b = graph.add_edge(a, b, EdgeKind::Calls, Provenance::Extracted, 1.0);
        let a_c = graph.add_edge(a, c, EdgeKind::Calls, Provenance::Extracted, 1.0);
        let d_a = graph.add_edge(d, a, EdgeKind::Imports, Provenance::Inferred, 0.6);
        let b_c = graph.add_edge(b, c, EdgeKind::References, Provenance::Extracted, 1.0);

        graph.rebuild_csr();

        assert_eq!(graph.outgoing.node_count(), 5);
        assert_eq!(graph.outgoing.edge_count(), 4);
        assert_eq!(graph.incoming.node_count(), 5);
        assert_eq!(graph.incoming.edge_count(), 4);

        // Offsets are strictly cumulative and cover every edge exactly once.
        assert_eq!(graph.outgoing.offsets(), &[0, 2, 3, 3, 4, 4]);
        assert_eq!(graph.incoming.offsets(), &[0, 1, 2, 4, 4, 4]);

        assert_eq!(graph.outgoing(a), &[a_b, a_c]);
        assert_eq!(graph.outgoing(b), &[b_c]);
        assert_eq!(graph.outgoing(c), &[]);
        assert_eq!(graph.outgoing(d), &[d_a]);
        assert_eq!(graph.outgoing(isolated), &[]);

        assert_eq!(graph.incoming(a), &[d_a]);
        assert_eq!(graph.incoming(b), &[a_b]);
        assert_eq!(graph.incoming(c), &[a_c, b_c]);
        assert_eq!(graph.incoming(d), &[]);
        assert_eq!(graph.incoming(isolated), &[]);

        let outgoing_neighbors: Vec<NodeId> = graph.outgoing_neighbors(a).collect();
        assert_eq!(outgoing_neighbors, [b, c]);
        let incoming_neighbors: Vec<NodeId> = graph.incoming_neighbors(c).collect();
        assert_eq!(incoming_neighbors, [a, b]);

        // CSR degrees agree with the cached record degrees.
        for node in [a, b, c, d, isolated] {
            assert_eq!(graph.outgoing.degree(node), graph.degree_out(node));
            assert_eq!(graph.incoming.degree(node), graph.degree_in(node));
        }
        assert_eq!(graph.outgoing.degree(isolated), 0);
        assert_eq!(graph.incoming.degree(isolated), 0);
        // Out-of-range lookups are safe and empty.
        assert_eq!(graph.outgoing(NodeId(99)), &[]);
        assert_eq!(graph.degree_in(NodeId(99)), 0);
    }

    #[test]
    fn self_loop_appears_in_both_directions() {
        let mut graph = GraphArena::new();
        let node = graph.add_node("self", "self", NodeKind::Function, "self.rs", 1, 1);
        let loop_edge = graph.add_edge(node, node, EdgeKind::Calls, Provenance::Extracted, 1.0);
        graph.rebuild_csr();

        assert_eq!(graph.outgoing(node), &[loop_edge]);
        assert_eq!(graph.incoming(node), &[loop_edge]);
        assert_eq!(graph.degree_out(node), 1);
        assert_eq!(graph.degree_in(node), 1);
        assert_eq!(graph.degree(node), 2);
    }
}
