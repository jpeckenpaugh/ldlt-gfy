//! Language-agnostic extraction intermediate representation.
//!
//! These structs model the raw per-file/per-corpus records produced by the
//! extractor stage before symbol resolution and graph construction. Their
//! shape mirrors the JSON schema of `tests/oracle/fixtures/graphify/extractions.json`
//! (`nodes`, `edges`, `hyperedges`, `input_tokens`, `output_tokens`), using
//! [`alloc::string::String`] so extractors remain `#![no_std]` compatible.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

/// Generic JSON-like value for extractor-specific metadata bags.
#[derive(Debug, Clone, PartialEq)]
pub enum RawValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    List(Vec<RawValue>),
    Object(BTreeMap<String, RawValue>),
}

/// Metadata object attached to a raw node, edge, or hyperedge.
pub type RawMetadata = BTreeMap<String, RawValue>;

/// A raw extracted node before resolution and dense arena assignment.
///
/// Required fields in the oracle schema (`id`, `label`, `file_type`,
/// `source_file`) are plain strings. Optional fields remain `None` when absent
/// from the extraction payload.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RawNode {
    /// Canonical node identifier, e.g. `pkg_mod_func`.
    pub id: String,
    /// Human-readable display label.
    pub label: String,
    /// Extraction file class (`code`, `rationale`, `concept`, `doc_ref`, ...).
    pub file_type: String,
    /// Repo-relative source path.
    pub source_file: String,
    /// Optional `L<line>` source location (the fixture uses JSON `null` for some nodes).
    pub source_location: Option<String>,
    /// Optional oracle `_origin` tag (e.g. `ast`).
    pub origin: Option<String>,
    /// Optional schema `type` field (e.g. `package`, `namespace`, `module`).
    pub node_type: Option<String>,
    /// Optional extractor metadata object.
    pub metadata: Option<RawMetadata>,
}

impl RawNode {
    /// Construct a raw node with the four required schema fields and all
    /// optional fields unset.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        file_type: impl Into<String>,
        source_file: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            file_type: file_type.into(),
            source_file: source_file.into(),
            source_location: None,
            origin: None,
            node_type: None,
            metadata: None,
        }
    }

    /// Set the optional source location.
    pub fn with_source_location(mut self, location: impl Into<String>) -> Self {
        self.source_location = Some(location.into());
        self
    }

    /// Set the optional oracle `_origin` tag.
    pub fn with_origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = Some(origin.into());
        self
    }

    /// Set the optional schema `type` field.
    pub fn with_type(mut self, node_type: impl Into<String>) -> Self {
        self.node_type = Some(node_type.into());
        self
    }
}

/// A raw extracted edge before endpoint resolution into dense [`crate::arena::NodeId`]s.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RawEdge {
    /// Source node identifier string.
    pub source: String,
    /// Target node identifier string.
    pub target: String,
    /// Relation label (`calls`, `imports`, `contains`, `rationale_for`, ...).
    pub relation: String,
    /// Confidence label (`EXTRACTED`, `INFERRED`, `AMBIGUOUS`).
    pub confidence: String,
    /// Repo-relative source path owning the edge.
    pub source_file: String,
    /// Optional `L<line>` source location.
    pub source_location: Option<String>,
    /// Optional oracle `_origin` tag (e.g. `ast`).
    pub origin: Option<String>,
    /// Optional confidence/structural weight (`1.0` for extracted AST edges).
    pub weight: Option<f32>,
    /// Optional extraction context (`call`, `import`, `parameter_type`, ...).
    pub context: Option<String>,
    /// Additional source locations where the same edge was observed.
    pub also_seen: Vec<String>,
    /// Optional numeric confidence score.
    pub confidence_score: Option<f32>,
    /// Whether the edge came from a `type`-only import/export.
    pub type_only: bool,
    /// Whether resolution of the edge was deferred.
    pub deferred: bool,
    /// Optional extractor metadata object.
    pub metadata: Option<RawMetadata>,
}

impl RawEdge {
    /// Construct a raw edge with the required schema fields and default
    /// optional fields (`weight = Some(1.0)`).
    pub fn new(
        source: impl Into<String>,
        target: impl Into<String>,
        relation: impl Into<String>,
        confidence: impl Into<String>,
        source_file: impl Into<String>,
    ) -> Self {
        Self {
            source: source.into(),
            target: target.into(),
            relation: relation.into(),
            confidence: confidence.into(),
            source_file: source_file.into(),
            source_location: None,
            origin: None,
            weight: Some(1.0),
            context: None,
            also_seen: Vec::new(),
            confidence_score: None,
            type_only: false,
            deferred: false,
            metadata: None,
        }
    }

    /// Set the optional source location.
    pub fn with_source_location(mut self, location: impl Into<String>) -> Self {
        self.source_location = Some(location.into());
        self
    }

    /// Set the optional oracle `_origin` tag.
    pub fn with_origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = Some(origin.into());
        self
    }

    /// Set the optional extraction context.
    pub fn with_context(mut self, context: impl Into<String>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Set the optional edge weight.
    pub fn with_weight(mut self, weight: f32) -> Self {
        self.weight = Some(weight);
        self
    }
}

/// A hyperedge grouping multiple raw node identifiers.
///
/// The fixture's `hyperedges` list is currently empty, but the batch schema
/// includes the field and upstream hyperedges carry `nodes` (or alias
/// `members`/`node_ids`) plus standard edge metadata.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RawHyperedge {
    /// Optional hyperedge identifier.
    pub id: Option<String>,
    /// Member node identifier strings.
    pub nodes: Vec<String>,
    /// Optional relation label.
    pub relation: Option<String>,
    /// Optional confidence label.
    pub confidence: Option<String>,
    /// Optional owning source path.
    pub source_file: Option<String>,
    /// Optional `L<line>` source location.
    pub source_location: Option<String>,
    /// Optional oracle `_origin` tag.
    pub origin: Option<String>,
    /// Optional extractor metadata object.
    pub metadata: Option<RawMetadata>,
}

/// Complete extraction batch matching the top-level `extractions.json` object.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExtractionBatch {
    /// Raw extracted nodes.
    pub nodes: Vec<RawNode>,
    /// Raw extracted edges.
    pub edges: Vec<RawEdge>,
    /// Raw extracted hyperedges.
    pub hyperedges: Vec<RawHyperedge>,
    /// Input token accounting for LLM-assisted extractors.
    pub input_tokens: u64,
    /// Output token accounting for LLM-assisted extractors.
    pub output_tokens: u64,
}

impl ExtractionBatch {
    /// Create an empty extraction batch.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the batch contains no nodes, edges, or hyperedges.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty() && self.edges.is_empty() && self.hyperedges.is_empty()
    }

    /// Append a raw node.
    pub fn push_node(&mut self, node: RawNode) {
        self.nodes.push(node);
    }

    /// Append a raw edge.
    pub fn push_edge(&mut self, edge: RawEdge) {
        self.edges.push(edge);
    }

    /// Append a raw hyperedge.
    pub fn push_hyperedge(&mut self, hyperedge: RawHyperedge) {
        self.hyperedges.push(hyperedge);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_records_match_oracle_schema_shape() {
        let mut batch = ExtractionBatch::new();
        batch.push_node(
            RawNode::new(
                "graphify_init_rationale_1",
                "graphify - extract · build · cluster",
                "rationale",
                "graphify/__init__.py",
            )
            .with_source_location("L1")
            .with_origin("ast"),
        );
        batch.push_edge(
            RawEdge::new(
                "graphify_init_rationale_1",
                "graphify_init",
                "rationale_for",
                "EXTRACTED",
                "graphify/__init__.py",
            )
            .with_source_location("L1")
            .with_origin("ast")
            .with_context("rationale"),
        );

        assert_eq!(batch.nodes.len(), 1);
        assert_eq!(batch.edges.len(), 1);
        assert!(batch.hyperedges.is_empty());
        assert_eq!(batch.input_tokens, 0);
        assert_eq!(batch.output_tokens, 0);

        let node = &batch.nodes[0];
        assert_eq!(node.file_type, "rationale");
        assert_eq!(node.source_location.as_deref(), Some("L1"));
        assert_eq!(node.origin.as_deref(), Some("ast"));

        let edge = &batch.edges[0];
        assert_eq!(edge.relation, "rationale_for");
        assert_eq!(edge.confidence, "EXTRACTED");
        assert_eq!(edge.weight, Some(1.0));
        assert_eq!(edge.context.as_deref(), Some("rationale"));
        assert!(!edge.type_only);
    }
}
