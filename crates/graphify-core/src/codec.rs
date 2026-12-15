//! Zero-copy binary snapshot format and oracle JSON emission.
//!
//! The binary format (`graph.bin`) uses a fixed little-endian header followed
//! by a variable string table, community-label table, 4-byte-aligned fixed
//! node records, and fixed edge records. [`SnapshotView`] validates and exposes
//! the raw sections as borrowed slices before [`SnapshotView::decode`] builds
//! an owned [`GraphArena`]. The JSON emitter produces the oracle `graph.json`
//! shape (`nodes`, `links`, `hyperedges`, confidence tags, communities).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write as _;

use crate::arena::{
    CommunityId, EdgeId, EdgeKind, EdgeRecord, GraphArena, NodeId, NodeKind, NodeRecord,
    Provenance, StringId,
};

/// Magic bytes at the start of every `graph.bin` snapshot.
pub const SNAPSHOT_MAGIC: &[u8; 8] = b"GPHYBIN1";
/// Current binary snapshot format version.
pub const SNAPSHOT_VERSION: u32 = 1;
/// Oracle graph schema version emitted in `graph.json`.
pub const GRAPH_SCHEMA_VERSION: u32 = 1;
/// Graphify version string emitted in oracle-compatible metadata.
pub const ORACLE_GRAPHIFY_VERSION: &str = "0.9.130";

const HEADER_LEN: usize = 44;
const NODE_RECORD_LEN: usize = 36;
const EDGE_RECORD_LEN: usize = 16;

/// Errors returned by snapshot decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodecError {
    /// Missing or incorrect snapshot magic bytes.
    InvalidMagic,
    /// Unsupported snapshot format version.
    UnsupportedVersion,
    /// Input ended before the expected number of bytes.
    UnexpectedEof,
    /// A string section contained invalid UTF-8.
    InvalidUtf8,
    /// A string table entry duplicated an earlier value (ID sequence broken).
    InvalidStringTable,
    /// A node referenced a string ID outside the string pool.
    InvalidStringRef,
    /// An edge referenced a node ID outside the node table.
    InvalidNodeRef,
    /// Unknown node-kind discriminant.
    InvalidNodeKind,
    /// Unknown edge-kind discriminant.
    InvalidEdgeKind,
    /// Unknown provenance discriminant.
    InvalidProvenance,
    /// Additional bytes remained after decoding all sections.
    TrailingBytes,
    /// Header reserved/flags field had an unexpected value.
    InvalidHeader,
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidMagic => "invalid snapshot magic",
            Self::UnsupportedVersion => "unsupported snapshot version",
            Self::UnexpectedEof => "unexpected end of snapshot",
            Self::InvalidUtf8 => "invalid UTF-8 in snapshot",
            Self::InvalidStringTable => "invalid string table ordering",
            Self::InvalidStringRef => "invalid string reference",
            Self::InvalidNodeRef => "invalid node reference",
            Self::InvalidNodeKind => "invalid node kind",
            Self::InvalidEdgeKind => "invalid edge kind",
            Self::InvalidProvenance => "invalid provenance",
            Self::TrailingBytes => "trailing bytes after snapshot",
            Self::InvalidHeader => "invalid snapshot header",
        })
    }
}

impl core::error::Error for CodecError {}

/// Zero-copy-friendly parsed view over an encoded snapshot buffer.
#[derive(Debug, Clone, Copy)]
pub struct SnapshotView<'a> {
    /// Snapshot format version.
    pub version: u32,
    /// Header flags (currently zero).
    pub flags: u32,
    /// Clustering/PRNG seed stored in graph metadata.
    pub seed: u64,
    /// Number of interned strings.
    pub string_count: u32,
    /// Number of node records.
    pub node_count: u32,
    /// Number of edge records.
    pub edge_count: u32,
    /// Number of community labels.
    pub label_count: u32,
    strings_bytes: &'a [u8],
    labels_bytes: &'a [u8],
    nodes_bytes: &'a [u8],
    edges_bytes: &'a [u8],
}

impl<'a> SnapshotView<'a> {
    /// Validate header and section framing without copying payload data.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, CodecError> {
        if bytes.len() < HEADER_LEN {
            return Err(CodecError::UnexpectedEof);
        }
        if &bytes[0..8] != SNAPSHOT_MAGIC.as_slice() {
            return Err(CodecError::InvalidMagic);
        }
        let version = read_u32(bytes, 8)?;
        if version != SNAPSHOT_VERSION {
            return Err(CodecError::UnsupportedVersion);
        }
        let flags = read_u32(bytes, 12)?;
        let seed = read_u64(bytes, 16)?;
        let string_count = read_u32(bytes, 24)?;
        let node_count = read_u32(bytes, 28)?;
        let edge_count = read_u32(bytes, 32)?;
        let label_count = read_u32(bytes, 36)?;
        let reserved = read_u32(bytes, 40)?;
        if reserved != 0 || flags != 0 {
            return Err(CodecError::InvalidHeader);
        }

        let mut cursor = HEADER_LEN;
        let strings_start = cursor;
        for _ in 0..string_count {
            let len = read_u32(bytes, cursor)? as usize;
            cursor = cursor
                .checked_add(4)
                .and_then(|v| v.checked_add(len))
                .ok_or(CodecError::UnexpectedEof)?;
            if cursor > bytes.len() {
                return Err(CodecError::UnexpectedEof);
            }
        }
        let strings_end = cursor;

        let labels_start = cursor;
        for _ in 0..label_count {
            let _cid = read_u32(bytes, cursor)?;
            let len = read_u32(bytes, cursor + 4)? as usize;
            cursor = cursor
                .checked_add(8)
                .and_then(|v| v.checked_add(len))
                .ok_or(CodecError::UnexpectedEof)?;
            if cursor > bytes.len() {
                return Err(CodecError::UnexpectedEof);
            }
        }
        let labels_end = cursor;

        let pad = (4 - (cursor % 4)) % 4;
        cursor += pad;
        if cursor > bytes.len() {
            return Err(CodecError::UnexpectedEof);
        }
        let nodes_len = (node_count as usize)
            .checked_mul(NODE_RECORD_LEN)
            .ok_or(CodecError::UnexpectedEof)?;
        let nodes_start = cursor;
        let nodes_end = nodes_start
            .checked_add(nodes_len)
            .ok_or(CodecError::UnexpectedEof)?;
        if nodes_end > bytes.len() {
            return Err(CodecError::UnexpectedEof);
        }
        let edges_len = (edge_count as usize)
            .checked_mul(EDGE_RECORD_LEN)
            .ok_or(CodecError::UnexpectedEof)?;
        let edges_start = nodes_end;
        let edges_end = edges_start
            .checked_add(edges_len)
            .ok_or(CodecError::UnexpectedEof)?;
        if edges_end > bytes.len() {
            return Err(CodecError::UnexpectedEof);
        }
        if edges_end != bytes.len() {
            return Err(CodecError::TrailingBytes);
        }

        Ok(Self {
            version,
            flags,
            seed,
            string_count,
            node_count,
            edge_count,
            label_count,
            strings_bytes: &bytes[strings_start..strings_end],
            labels_bytes: &bytes[labels_start..labels_end],
            nodes_bytes: &bytes[nodes_start..nodes_end],
            edges_bytes: &bytes[edges_start..edges_end],
        })
    }

    /// Raw borrowed string-table section bytes.
    pub fn strings_raw(&self) -> &'a [u8] {
        self.strings_bytes
    }

    /// Raw borrowed community-label section bytes.
    pub fn labels_raw(&self) -> &'a [u8] {
        self.labels_bytes
    }

    /// Raw borrowed fixed-size node records (36 bytes each).
    pub fn nodes_raw(&self) -> &'a [u8] {
        self.nodes_bytes
    }

    /// Raw borrowed fixed-size edge records (16 bytes each).
    pub fn edges_raw(&self) -> &'a [u8] {
        self.edges_bytes
    }

    /// Materialize an owned [`GraphArena`] from this validated view.
    pub fn decode(&self) -> Result<GraphArena, CodecError> {
        decode_sections(
            self.seed,
            self.string_count,
            self.node_count,
            self.edge_count,
            self.label_count,
            self.strings_bytes,
            self.labels_bytes,
            self.nodes_bytes,
            self.edges_bytes,
        )
    }
}

/// Encode a graph arena into the deterministic `graph.bin` snapshot format.
pub fn encode(graph: &GraphArena) -> Vec<u8> {
    let label_count = graph.community_labels.len() as u32;
    let mut out = Vec::with_capacity(
        HEADER_LEN
            + graph.strings.len() * 8
            + graph.nodes.len() * NODE_RECORD_LEN
            + graph.edges.len() * EDGE_RECORD_LEN,
    );
    out.extend_from_slice(SNAPSHOT_MAGIC);
    push_u32(&mut out, SNAPSHOT_VERSION);
    push_u32(&mut out, 0); // flags
    push_u64(&mut out, graph.seed);
    push_u32(&mut out, graph.strings.len() as u32);
    push_u32(&mut out, graph.nodes.len() as u32);
    push_u32(&mut out, graph.edges.len() as u32);
    push_u32(&mut out, label_count);
    push_u32(&mut out, 0); // reserved

    for string in graph.strings.iter() {
        push_u32(&mut out, string.len() as u32);
        out.extend_from_slice(string.as_bytes());
    }
    for (cid, label) in &graph.community_labels {
        push_u32(&mut out, cid.0);
        push_u32(&mut out, label.len() as u32);
        out.extend_from_slice(label.as_bytes());
    }
    while out.len() % 4 != 0 {
        out.push(0);
    }
    for node in graph.nodes.iter() {
        push_u32(&mut out, node.key.0);
        push_u32(&mut out, node.label.0);
        push_u32(&mut out, node.file_path.0);
        push_u32(&mut out, node.line_start);
        push_u32(&mut out, node.line_end);
        push_u32(&mut out, node.community.0);
        push_u32(&mut out, node.degree_in);
        push_u32(&mut out, node.degree_out);
        out.push(node_kind_code(node.kind));
        out.extend_from_slice(&[0, 0, 0]);
    }
    for edge in graph.edges.iter() {
        push_u32(&mut out, edge.src.0);
        push_u32(&mut out, edge.dst.0);
        out.push(edge_kind_code(edge.relation));
        out.push(provenance_code(edge.provenance));
        out.extend_from_slice(&[0, 0]);
        push_u32(&mut out, edge.weight.to_bits());
    }
    out
}

/// Alias for [`encode`].
pub fn encode_snapshot(graph: &GraphArena) -> Vec<u8> {
    encode(graph)
}

/// Decode a `graph.bin` snapshot into an owned [`GraphArena`].
pub fn decode(bytes: &[u8]) -> Result<GraphArena, CodecError> {
    SnapshotView::parse(bytes)?.decode()
}

/// Alias for [`decode`].
pub fn decode_snapshot(bytes: &[u8]) -> Result<GraphArena, CodecError> {
    decode(bytes)
}

/// Alias for [`encode`].
pub fn encode_graph(graph: &GraphArena) -> Vec<u8> {
    encode(graph)
}

/// Alias for [`decode`].
pub fn decode_graph(bytes: &[u8]) -> Result<GraphArena, CodecError> {
    decode(bytes)
}

/// Whether `bytes` begins with the binary snapshot magic header.
pub fn is_snapshot(bytes: &[u8]) -> bool {
    bytes.len() >= SNAPSHOT_MAGIC.len()
        && &bytes[..SNAPSHOT_MAGIC.len()] == SNAPSHOT_MAGIC.as_slice()
}

#[allow(clippy::too_many_arguments)]
fn decode_sections(
    seed: u64,
    string_count: u32,
    node_count: u32,
    edge_count: u32,
    label_count: u32,
    strings_bytes: &[u8],
    labels_bytes: &[u8],
    nodes_bytes: &[u8],
    edges_bytes: &[u8],
) -> Result<GraphArena, CodecError> {
    let mut graph = GraphArena::new();
    graph.seed = seed;

    let mut cursor = 0usize;
    for index in 0..string_count {
        let len = read_u32(strings_bytes, cursor)? as usize;
        cursor += 4;
        let end = cursor.checked_add(len).ok_or(CodecError::UnexpectedEof)?;
        if end > strings_bytes.len() {
            return Err(CodecError::UnexpectedEof);
        }
        let value = core::str::from_utf8(&strings_bytes[cursor..end])
            .map_err(|_| CodecError::InvalidUtf8)?;
        let id = graph.strings.intern(value);
        if id.0 != index {
            return Err(CodecError::InvalidStringTable);
        }
        cursor = end;
    }
    if cursor != strings_bytes.len() {
        return Err(CodecError::TrailingBytes);
    }

    cursor = 0;
    for _ in 0..label_count {
        let cid = read_u32(labels_bytes, cursor)?;
        let len = read_u32(labels_bytes, cursor + 4)? as usize;
        cursor += 8;
        let end = cursor.checked_add(len).ok_or(CodecError::UnexpectedEof)?;
        if end > labels_bytes.len() {
            return Err(CodecError::UnexpectedEof);
        }
        let value = core::str::from_utf8(&labels_bytes[cursor..end])
            .map_err(|_| CodecError::InvalidUtf8)?;
        graph
            .community_labels
            .insert(CommunityId(cid), value.to_string());
        cursor = end;
    }
    if cursor != labels_bytes.len() {
        return Err(CodecError::TrailingBytes);
    }

    let string_total = graph.strings.len() as u32;
    cursor = 0;
    for _ in 0..node_count {
        let key = StringId(read_u32(nodes_bytes, cursor)?);
        let label = StringId(read_u32(nodes_bytes, cursor + 4)?);
        let file_path = StringId(read_u32(nodes_bytes, cursor + 8)?);
        let line_start = read_u32(nodes_bytes, cursor + 12)?;
        let line_end = read_u32(nodes_bytes, cursor + 16)?;
        let community = CommunityId(read_u32(nodes_bytes, cursor + 20)?);
        let degree_in = read_u32(nodes_bytes, cursor + 24)?;
        let degree_out = read_u32(nodes_bytes, cursor + 28)?;
        let kind_byte = *nodes_bytes
            .get(cursor + 32)
            .ok_or(CodecError::UnexpectedEof)?;
        let kind = node_kind_from_code(kind_byte)?;
        for sid in [key, label, file_path] {
            if sid.0 >= string_total {
                return Err(CodecError::InvalidStringRef);
            }
        }
        let record = NodeRecord {
            id: NodeId(0),
            key,
            label,
            kind,
            file_path,
            line_start,
            line_end,
            community,
            degree_in,
            degree_out,
        };
        graph.add_node_record(record);
        cursor += NODE_RECORD_LEN;
    }
    if cursor != nodes_bytes.len() {
        return Err(CodecError::TrailingBytes);
    }

    let node_total = graph.nodes.len() as u32;
    cursor = 0;
    for _ in 0..edge_count {
        let src = NodeId(read_u32(edges_bytes, cursor)?);
        let dst = NodeId(read_u32(edges_bytes, cursor + 4)?);
        let relation_byte = *edges_bytes
            .get(cursor + 8)
            .ok_or(CodecError::UnexpectedEof)?;
        let prov_byte = *edges_bytes
            .get(cursor + 9)
            .ok_or(CodecError::UnexpectedEof)?;
        let relation = edge_kind_from_code(relation_byte)?;
        let provenance = provenance_from_code(prov_byte)?;
        let weight_bits = read_u32(edges_bytes, cursor + 12)?;
        let weight = f32::from_bits(weight_bits);
        if src.0 >= node_total || dst.0 >= node_total {
            return Err(CodecError::InvalidNodeRef);
        }
        let record = EdgeRecord {
            id: EdgeId(0),
            src,
            dst,
            relation,
            provenance,
            weight,
        };
        graph.add_edge_record(record);
        cursor += EDGE_RECORD_LEN;
    }
    if cursor != edges_bytes.len() {
        return Err(CodecError::TrailingBytes);
    }
    graph.rebuild_csr();
    Ok(graph)
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, CodecError> {
    let end = offset.checked_add(4).ok_or(CodecError::UnexpectedEof)?;
    let slice = bytes.get(offset..end).ok_or(CodecError::UnexpectedEof)?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_u64(bytes: &[u8], offset: usize) -> Result<u64, CodecError> {
    let end = offset.checked_add(8).ok_or(CodecError::UnexpectedEof)?;
    let slice = bytes.get(offset..end).ok_or(CodecError::UnexpectedEof)?;
    Ok(u64::from_le_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn push_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn node_kind_code(kind: NodeKind) -> u8 {
    match kind {
        NodeKind::File => 0,
        NodeKind::Module => 1,
        NodeKind::Class => 2,
        NodeKind::Struct => 3,
        NodeKind::Trait => 4,
        NodeKind::Function => 5,
        NodeKind::Method => 6,
        NodeKind::Variable => 7,
        NodeKind::Document => 8,
        NodeKind::Concept => 9,
    }
}

fn node_kind_from_code(code: u8) -> Result<NodeKind, CodecError> {
    Ok(match code {
        0 => NodeKind::File,
        1 => NodeKind::Module,
        2 => NodeKind::Class,
        3 => NodeKind::Struct,
        4 => NodeKind::Trait,
        5 => NodeKind::Function,
        6 => NodeKind::Method,
        7 => NodeKind::Variable,
        8 => NodeKind::Document,
        9 => NodeKind::Concept,
        _ => return Err(CodecError::InvalidNodeKind),
    })
}

fn edge_kind_code(kind: EdgeKind) -> u8 {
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

fn edge_kind_from_code(code: u8) -> Result<EdgeKind, CodecError> {
    Ok(match code {
        0 => EdgeKind::Defines,
        1 => EdgeKind::Imports,
        2 => EdgeKind::Calls,
        3 => EdgeKind::Inherits,
        4 => EdgeKind::Implements,
        5 => EdgeKind::References,
        6 => EdgeKind::Documents,
        _ => return Err(CodecError::InvalidEdgeKind),
    })
}

fn provenance_code(provenance: Provenance) -> u8 {
    match provenance {
        Provenance::Extracted => 0,
        Provenance::Inferred => 1,
        Provenance::Ambiguous => 2,
    }
}

fn provenance_from_code(code: u8) -> Result<Provenance, CodecError> {
    Ok(match code {
        0 => Provenance::Extracted,
        1 => Provenance::Inferred,
        2 => Provenance::Ambiguous,
        _ => return Err(CodecError::InvalidProvenance),
    })
}

/// Options controlling oracle-compatible `graph.json` emission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmitOptions {
    /// Top-level `directed` flag (oracle fixtures use `false`).
    pub directed: bool,
    /// Top-level `multigraph` flag.
    pub multigraph: bool,
    /// Graphify version string written into `graph.graphify_version`.
    pub graphify_version: &'static str,
}

impl Default for EmitOptions {
    fn default() -> Self {
        Self {
            directed: false,
            multigraph: false,
            graphify_version: ORACLE_GRAPHIFY_VERSION,
        }
    }
}

/// Emit an oracle-compatible compact `graph.json` string.
pub fn emit_graph_json(graph: &GraphArena) -> String {
    emit_graph_json_with_labels(graph, &graph.community_labels)
}

/// Emit `graph.json` using an explicit community-label map.
pub fn emit_graph_json_with_labels(
    graph: &GraphArena,
    labels: &BTreeMap<CommunityId, String>,
) -> String {
    emit_graph_json_with_options(graph, labels, &EmitOptions::default())
}

/// Emit `graph.json` with explicit labels and options.
pub fn emit_graph_json_with_options(
    graph: &GraphArena,
    labels: &BTreeMap<CommunityId, String>,
    options: &EmitOptions,
) -> String {
    let mut out = String::new();
    out.push_str("{\"directed\":");
    out.push_str(if options.directed { "true" } else { "false" });
    out.push_str(",\"multigraph\":");
    out.push_str(if options.multigraph { "true" } else { "false" });
    out.push_str(",\"graph\":{\"schema_version\":");
    out.push_str(&GRAPH_SCHEMA_VERSION.to_string());
    out.push_str(",\"graphify_version\":");
    push_json_string(&mut out, options.graphify_version);
    out.push_str("},\"nodes\":[");

    let mut first = true;
    for node in graph.nodes.iter() {
        if !first {
            out.push(',');
        }
        first = false;
        let key = graph.resolve(node.key).unwrap_or("");
        let label = graph.resolve(node.label).unwrap_or("");
        let file = graph.resolve(node.file_path).unwrap_or("");
        out.push_str("{\"id\":");
        push_json_string(&mut out, key);
        out.push_str(",\"label\":");
        push_json_string(&mut out, label);
        out.push_str(",\"file_type\":");
        push_json_string(&mut out, file_type_for_kind(node.kind));
        out.push_str(",\"source_file\":");
        push_json_string(&mut out, file);
        out.push_str(",\"source_location\":");
        if node.line_start > 0 {
            let loc = format!("L{}", node.line_start);
            push_json_string(&mut out, &loc);
        } else {
            out.push_str("null");
        }
        out.push_str(",\"_origin\":\"ast\",\"norm_label\":");
        let norm = label.to_lowercase();
        push_json_string(&mut out, &norm);
        out.push_str(",\"community\":");
        out.push_str(&node.community.0.to_string());
        if let Some(name) = labels.get(&node.community) {
            out.push_str(",\"community_name\":");
            push_json_string(&mut out, name);
        }
        out.push('}');
    }

    out.push_str("],\"links\":[");
    first = true;
    for edge in graph.edges.iter() {
        if !first {
            out.push(',');
        }
        first = false;
        let src = graph
            .node(edge.src)
            .and_then(|n| graph.resolve(n.key))
            .unwrap_or("");
        let dst = graph
            .node(edge.dst)
            .and_then(|n| graph.resolve(n.key))
            .unwrap_or("");
        out.push_str("{\"source\":");
        push_json_string(&mut out, src);
        out.push_str(",\"target\":");
        push_json_string(&mut out, dst);
        out.push_str(",\"relation\":");
        push_json_string(&mut out, edge.relation.as_str());
        out.push_str(",\"confidence\":");
        push_json_string(&mut out, edge.provenance.as_str());
        out.push_str(",\"confidence_score\":");
        push_f32(&mut out, edge.weight);
        out.push_str(",\"weight\":");
        push_f32(&mut out, edge.weight);
        out.push_str("}");
    }
    out.push_str("],\"hyperedges\":[]}");
    out
}

/// Alias for [`emit_graph_json`].
pub fn oracle_graph_json(graph: &GraphArena) -> String {
    emit_graph_json(graph)
}

/// Alias for [`emit_graph_json`].
pub fn to_graph_json(graph: &GraphArena) -> String {
    emit_graph_json(graph)
}

/// Alias for [`emit_graph_json`].
pub fn to_json(graph: &GraphArena) -> String {
    emit_graph_json(graph)
}

/// Alias for [`emit_graph_json`].
pub fn emit_json(graph: &GraphArena) -> String {
    emit_graph_json(graph)
}

fn file_type_for_kind(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Concept => "concept",
        NodeKind::Document => "rationale",
        _ => "code",
    }
}

fn push_f32(out: &mut String, value: f32) {
    if !(value == value && value != f32::INFINITY && value != f32::NEG_INFINITY) {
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
    use crate::arena::{CommunityId, EdgeKind, GraphArena, NodeKind, Provenance};

    fn sample_graph() -> GraphArena {
        let mut g = GraphArena::with_capacity(4, 4, 16);
        let a = g.add_node(
            "src/auth.rs::login",
            "login",
            NodeKind::Function,
            "src/auth.rs",
            10,
            20,
        );
        let b = g.add_node(
            "src/auth.rs::verify",
            "verify",
            NodeKind::Function,
            "src/auth.rs",
            22,
            30,
        );
        let c = g.add_node(
            "src/api.rs::handle",
            "handle \"quoted\"\nlabel",
            NodeKind::Function,
            "src/api.rs",
            1,
            8,
        );
        g.add_edge(a, b, EdgeKind::Calls, Provenance::Extracted, 1.0);
        g.add_edge(c, a, EdgeKind::Imports, Provenance::Inferred, 0.75);
        g.add_edge(b, c, EdgeKind::References, Provenance::Ambiguous, 0.35);
        g.rebuild_csr();
        g.seed = 0xDEAD_BEEF_u64;
        g.community_labels
            .insert(CommunityId(0), "auth".to_string());
        g.community_labels.insert(CommunityId(1), "api".to_string());
        g
    }

    #[test]
    fn binary_snapshot_round_trips_graph_metadata_and_records() {
        let g = sample_graph();
        let bytes = encode(&g);
        assert!(is_snapshot(&bytes));
        let view = SnapshotView::parse(&bytes).unwrap();
        assert_eq!(view.seed, 0xDEAD_BEEF);
        assert_eq!(view.node_count, 3);
        assert_eq!(view.edge_count, 3);
        assert_eq!(view.string_count, g.strings.len() as u32);
        assert_eq!(view.label_count, 2);
        assert_eq!(view.nodes_raw().len(), 3 * NODE_RECORD_LEN);
        assert_eq!(view.edges_raw().len(), 3 * EDGE_RECORD_LEN);

        let decoded = decode(&bytes).unwrap();
        assert_eq!(decoded.seed, g.seed);
        assert_eq!(decoded.strings.as_slice(), g.strings.as_slice());
        assert_eq!(decoded.nodes.as_slice(), g.nodes.as_slice());
        assert_eq!(decoded.edges.as_slice(), g.edges.as_slice());
        assert_eq!(decoded.community_labels, g.community_labels);
        assert_eq!(decoded.outgoing.offsets(), g.outgoing.offsets());
        assert_eq!(decoded.incoming.offsets(), g.incoming.offsets());
        assert_eq!(view.decode().unwrap().edges.len(), 3);
    }

    #[test]
    fn binary_snapshot_rejects_corrupt_inputs() {
        let g = sample_graph();
        let bytes = encode(&g);
        let mut bad_magic = bytes.clone();
        bad_magic[0] = b'X';
        assert_eq!(
            SnapshotView::parse(&bad_magic).unwrap_err(),
            CodecError::InvalidMagic
        );
        assert_eq!(
            decode(&bytes[..HEADER_LEN - 1]).unwrap_err(),
            CodecError::UnexpectedEof
        );
        let mut bad_version = bytes.clone();
        bad_version[8..12].copy_from_slice(&99u32.to_le_bytes());
        assert_eq!(
            SnapshotView::parse(&bad_version).unwrap_err(),
            CodecError::UnsupportedVersion
        );
        let truncated = &bytes[..bytes.len() - 1];
        assert!(matches!(
            SnapshotView::parse(truncated),
            Err(CodecError::UnexpectedEof)
        ));
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert_eq!(
            SnapshotView::parse(&trailing).unwrap_err(),
            CodecError::TrailingBytes
        );
    }

    #[test]
    fn empty_graph_round_trips() {
        let g = GraphArena::new();
        let bytes = encode(&g);
        let decoded = decode(&bytes).unwrap();
        assert_eq!(decoded.nodes.len(), 0);
        assert_eq!(decoded.edges.len(), 0);
        assert_eq!(decoded.strings.len(), 0);
    }

    #[test]
    fn oracle_json_emitter_includes_schema_nodes_links_and_escapes() {
        let mut g = sample_graph();
        g.nodes.as_mut_slice()[0].community = CommunityId(0);
        g.nodes.as_mut_slice()[1].community = CommunityId(0);
        g.nodes.as_mut_slice()[2].community = CommunityId(1);
        let json = emit_graph_json(&g);
        assert!(json.starts_with("{\"directed\":false,\"multigraph\":false,\"graph\":{\"schema_version\":1,\"graphify_version\":\"0.9.130\"}"));
        assert!(json.contains("\"nodes\":["));
        assert!(json.contains("\"links\":["));
        assert!(json.contains("\"hyperedges\":[]"));
        assert!(json.contains("\"id\":\"src/auth.rs::login\""));
        assert!(json.contains("\"source_file\":\"src/auth.rs\""));
        assert!(json.contains("\"source_location\":\"L10\""));
        assert!(json.contains("\"community\":0"));
        assert!(json.contains("\"community_name\":\"auth\""));
        assert!(json.contains("\"confidence\":\"EXTRACTED\""));
        assert!(json.contains("\"confidence\":\"INFERRED\""));
        assert!(json.contains("\"confidence\":\"AMBIGUOUS\""));
        assert!(json.contains("\"weight\":1.0"));
        assert!(json.contains("\"weight\":0.75"));
        // Quotes/newlines in a label are escaped.
        assert!(json.contains("handle \\\"quoted\\\"\\nlabel"));
        assert!(!json.contains("handle \"quoted\"\n"));
        assert_eq!(oracle_graph_json(&g), json);
    }

    #[test]
    fn json_emitter_omits_label_when_not_provided() {
        let mut g = GraphArena::new();
        g.add_node("a", "alpha", NodeKind::Concept, "notes.md", 0, 0);
        let json = emit_graph_json(&g);
        assert!(!json.contains("community_name"));
        assert!(json.contains("\"file_type\":\"concept\""));
        assert!(json.contains("\"source_location\":null"));
    }
}
