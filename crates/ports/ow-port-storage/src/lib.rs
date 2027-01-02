//! The storage port.
//!
//! Tiles, packages, settings and saves are all named blobs. A read never
//! blocks: the core asks, carries on, and collects finished reads later, which
//! is the only shape that works both for local files and for a browser.

use std::fmt;

/// One requested read or write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StorageRequestId(pub u64);

/// Why a storage request failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    /// Nothing is stored under that path.
    NotFound(String),
    /// The store cannot be written to.
    ReadOnly,
    /// The path is not allowed, for example because it tries to leave the store.
    InvalidPath(String),
    /// There is no room left for what was to be stored.
    Full,
    /// The read or write failed; the text says why.
    Io(String),
    /// The request was cancelled before it finished.
    Cancelled,
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(path) => write!(f, "nothing stored at {path}"),
            Self::ReadOnly => write!(f, "storage is read-only"),
            Self::InvalidPath(path) => write!(f, "path {path} is not allowed"),
            Self::Full => write!(f, "there is no room left to store it"),
            Self::Io(why) => write!(f, "storage failed: {why}"),
            Self::Cancelled => write!(f, "storage request was cancelled"),
        }
    }
}

impl std::error::Error for StorageError {}

/// What a store can do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageCapabilities {
    /// A name for logs.
    pub adapter_name: String,
    /// Blobs can be written as well as read.
    pub writable: bool,
    /// Part of a blob can be read without fetching all of it.
    pub range_reads: bool,
    /// The data comes over a network, so reads may be slow or fail.
    pub remote: bool,
}

/// How much room a store has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageSpace {
    /// How many more bytes can be stored, as far as is known.
    pub left_bytes: u64,
    /// How many there is room for in all, with what is stored already. Never less than what
    /// is left.
    pub total_bytes: u64,
}

/// A finished request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageResponse {
    /// The request this answers.
    pub id: StorageRequestId,
    /// The path that was asked for.
    pub path: String,
    /// The bytes read, an empty block for a finished write, or the failure.
    pub result: Result<Vec<u8>, StorageError>,
}

/// True when a path stays inside the store: relative, with no empty, `.` or
/// `..` parts and no backslashes. Every adapter applies this before touching
/// a file system or building a URL.
pub fn is_safe_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(':')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// What the core needs from a blob store.
pub trait StoragePort: Send {
    /// What this store can do.
    fn capabilities(&self) -> StorageCapabilities;
    /// Asks for a whole blob. The result arrives through [`StoragePort::poll`].
    fn read(&mut self, path: &str) -> StorageRequestId;
    /// Asks for `length` bytes starting at `offset`. Stores without range reads
    /// fetch the whole blob and return the slice.
    fn read_range(&mut self, path: &str, offset: u64, length: u64) -> StorageRequestId;
    /// Asks to store a blob, replacing any earlier one.
    fn write(&mut self, path: &str, bytes: Vec<u8>) -> StorageRequestId;
    /// Gives up on a request. Its response, if any, reports [`StorageError::Cancelled`].
    fn cancel(&mut self, id: StorageRequestId);
    /// Collects every request that has finished since the last call.
    fn poll(&mut self) -> Vec<StorageResponse>;
    /// How much room there is, for a store that can be written to and knows. It answers from
    /// what is known at once and never waits; `None`, as an adapter that says nothing of it
    /// has it, is for a store that does not know.
    fn space(&mut self) -> Option<StorageSpace> {
        None
    }
    /// Waits until every request made so far has its answer ready for
    /// [`StoragePort::poll`]. A store that answers at once has nothing to
    /// wait for, which is what this does unless an adapter says otherwise.
    /// A store that works on other threads waits for them here, so that a
    /// session can be run again and see each answer on the same tick. A
    /// store that cannot wait, such as one in a browser, does nothing.
    fn settle(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::is_safe_path;

    #[test]
    fn paths_that_leave_the_store_are_refused() {
        for good in ["tiles/12/3/4.glb", "settings.json", "a/b/c"] {
            assert!(is_safe_path(good), "{good}");
        }
        for bad in [
            "",
            "/etc/passwd",
            "../secret",
            "a/../b",
            "a//b",
            "a/./b",
            "c:\\x",
            "a\\b",
            "https://x",
        ] {
            assert!(!is_safe_path(bad), "{bad}");
        }
    }
}
