//! A blob store held in memory.

use ow_port_storage::{
    StorageCapabilities, StorageError, StoragePort, StorageRequestId, StorageResponse,
    StorageSpace, is_safe_path,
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
    /// The most bytes there is room for, if there is a most.
    room_bytes: Option<u64>,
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

    /// The same store with room for so many bytes in all.
    pub fn with_room(mut self, bytes: u64) -> Self {
        self.room_bytes = Some(bytes);
        self
    }

    /// How many bytes are left for the blob at `path` beside all others, if there is a most.
    fn room_for(&self, path: &str) -> Option<u64> {
        let others = self.blobs.iter().filter(|(name, _)| *name != path);
        let taken: u64 = others.map(|(_, blob)| blob.len() as u64).sum();
        Some(self.room_bytes?.saturating_sub(taken))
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
        } else if self
            .room_for(path)
            .is_some_and(|room| room < bytes.len() as u64)
        {
            Err(StorageError::Full)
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

    fn space(&mut self) -> Option<StorageSpace> {
        let total_bytes = self.room_bytes.filter(|_| !self.read_only)?;
        Some(StorageSpace {
            // No blob is called so, and all are in its way.
            left_bytes: self.room_for("")?,
            total_bytes,
        })
    }

    fn poll(&mut self) -> Vec<StorageResponse> {
        std::mem::take(&mut self.finished)
    }
}
