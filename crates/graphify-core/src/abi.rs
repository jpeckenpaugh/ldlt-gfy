//! Capability-gated host ABI boundary.

use alloc::vec::Vec;
use core::fmt;

/// Errors returned by host operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiError {
    /// The requested path or artifact does not exist.
    NotFound,
    /// The host denied access to the requested path.
    AccessDenied,
    /// An underlying I/O operation failed.
    Io,
    /// The host does not support the requested operation.
    Unsupported,
}

impl fmt::Display for AbiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotFound => "not found",
            Self::AccessDenied => "access denied",
            Self::Io => "I/O error",
            Self::Unsupported => "unsupported operation",
        })
    }
}

impl core::error::Error for AbiError {}

/// Minimal trait boundary for platform side effects.
pub trait HostAbi {
    /// Read raw bytes for a repo-relative path into caller-provided buffer or arena.
    fn read_file(&mut self, path: &str, out: &mut Vec<u8>) -> Result<(), AbiError>;

    /// Persist a serialized artifact (graph.bin, graph.json, GRAPH_REPORT.md) to disk or OPFS.
    fn write_artifact(&mut self, name: &str, data: &[u8]) -> Result<(), AbiError>;

    /// Monotonic timestamp in milliseconds for benchmarking and cache metadata.
    fn now_ms(&self) -> u64;
}
