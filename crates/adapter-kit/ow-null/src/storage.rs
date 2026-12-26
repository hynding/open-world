//! A blob store held in memory.

use ow_port_storage::{
    StorageCapabilities, StorageError, StoragePort, StorageRequestId, StorageResponse, is_safe_path,
};
use std::collections::BTreeMap;

/// A storage adapter that keeps every blob in memory. Requests finish at the
/// next `poll`, never inside the call that made them, so the core cannot come
/// to rely on storage being instant.
#[derive(Debug, Default)]
pub struct MemoryStorage {
    next_id: u64,
    blobs: BTreeMap<String, Vec<u8>>,
    finished: Vec<StorageResponse>,
    read_only: bool,
}

impl MemoryStorage {
    /// An empty, writable store.
    pub fn new() -> Self {
        Self::default()
    }

    /// A store that already holds the given blobs.
    pub fn with_blobs(blobs: impl IntoIterator<Item = (String, Vec<u8>)>) -> Self {
        Self {
            blobs: blobs.into_iter().collect(),
            ..Self::default()
        }
    }

    /// The same store, refusing writes from now on.
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// Reads a blob directly, for tests.
    pub fn blob(&self, path: &str) -> Option<&[u8]> {
        self.blobs.get(path).map(Vec::as_slice)
    }

    fn finish(&mut self, path: &str, result: Result<Vec<u8>, StorageError>) -> StorageRequestId {
        self.next_id += 1;
        let id = StorageRequestId(self.next_id);
        self.finished.push(StorageResponse {
            id,
            path: path.to_owned(),
            result,
        });
        id
    }

    fn lookup(&self, path: &str) -> Result<&Vec<u8>, StorageError> {
        if !is_safe_path(path) {
            return Err(StorageError::InvalidPath(path.to_owned()));
        }
        self.blobs
            .get(path)
            .ok_or_else(|| StorageError::NotFound(path.to_owned()))
    }
}

impl StoragePort for MemoryStorage {
    fn capabilities(&self) -> StorageCapabilities {
        StorageCapabilities {
            adapter_name: "memory".to_owned(),
            writable: !self.read_only,
            range_reads: true,
            remote: false,
        }
    }

    fn read(&mut self, path: &str) -> StorageRequestId {
        let result = self.lookup(path).cloned();
        self.finish(path, result)
    }

    fn read_range(&mut self, path: &str, offset: u64, length: u64) -> StorageRequestId {
        let result = self.lookup(path).map(|blob| {
            let start = (offset.min(blob.len() as u64)) as usize;
            let end = (offset.saturating_add(length).min(blob.len() as u64)) as usize;
            blob[start..end].to_vec()
        });
        self.finish(path, result)
    }

    fn write(&mut self, path: &str, bytes: Vec<u8>) -> StorageRequestId {
        let result = if self.read_only {
            Err(StorageError::ReadOnly)
        } else if !is_safe_path(path) {
            Err(StorageError::InvalidPath(path.to_owned()))
        } else {
            self.blobs.insert(path.to_owned(), bytes);
            Ok(Vec::new())
        };
        self.finish(path, result)
    }

    fn cancel(&mut self, id: StorageRequestId) {
        if let Some(response) = self.finished.iter_mut().find(|response| response.id == id) {
            response.result = Err(StorageError::Cancelled);
        }
    }

    fn poll(&mut self) -> Vec<StorageResponse> {
        std::mem::take(&mut self.finished)
    }
}
