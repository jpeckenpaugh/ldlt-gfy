//! Native `std::fs` implementation of `HostAbi`.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::Instant;

use graphify_core::abi::{AbiError, HostAbi};

/// Host ABI backed by the local filesystem.
pub struct StdHost {
    root: PathBuf,
    start: Instant,
}

impl StdHost {
    /// Create a host rooted at `root` for all relative file operations.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            start: Instant::now(),
        }
    }
}

fn map_io_error(err: &std::io::Error) -> AbiError {
    match err.kind() {
        ErrorKind::NotFound => AbiError::NotFound,
        ErrorKind::PermissionDenied => AbiError::AccessDenied,
        _ => AbiError::Io,
    }
}

impl HostAbi for StdHost {
    fn read_file(&mut self, path: &str, out: &mut Vec<u8>) -> Result<(), AbiError> {
        let data = fs::read(self.root.join(path)).map_err(|e| map_io_error(&e))?;
        out.extend_from_slice(&data);
        Ok(())
    }

    fn write_artifact(&mut self, name: &str, data: &[u8]) -> Result<(), AbiError> {
        fs::write(self.root.join(name), data).map_err(|e| map_io_error(&e))
    }

    fn now_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
}
