//! A file port that keeps what it is given in memory and gives it back when asked.

use ow_port_platform::{
    FileError, FilePort, MAX_TAKEN, MAX_TAKEN_BYTES, TakenFile, is_plain_file_name,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

/// Files in memory. Its copies share the same files, so that a check can put one there for a
/// player to take, and see what they gave away.
#[derive(Debug, Clone, Default)]
pub struct MemoryFiles {
    files: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
    coming: Vec<TakenFile>,
}

impl MemoryFiles {
    /// No files.
    pub fn new() -> Self {
        Self::default()
    }

    /// Puts a file there, as somebody else would.
    pub fn put(&self, name: &str, bytes: &[u8]) {
        let mut files = self.files.lock().unwrap_or_else(PoisonError::into_inner);
        files.insert(name.to_owned(), bytes.to_vec());
    }

    /// What is in the file of a name.
    pub fn get(&self, name: &str) -> Option<Vec<u8>> {
        let files = self.files.lock().unwrap_or_else(PoisonError::into_inner);
        files.get(name).cloned()
    }
}

impl FilePort for MemoryFiles {
    fn give(&mut self, name: &str, bytes: &[u8]) -> Result<String, FileError> {
        if !is_plain_file_name(name) {
            return Err(FileError::BadName(name.to_owned()));
        }
        self.put(name, bytes);
        Ok("memory".to_owned())
    }

    fn ask(&mut self, ending: &str) -> Result<String, FileError> {
        let files = self.files.lock().unwrap_or_else(PoisonError::into_inner);
        let fit = files
            .iter()
            .filter(|(name, bytes)| name.ends_with(ending) && bytes.len() <= MAX_TAKEN_BYTES)
            .take(MAX_TAKEN);
        self.coming.extend(fit.map(|(name, bytes)| TakenFile {
            name: name.clone(),
            bytes: bytes.clone(),
        }));
        Ok(String::new())
    }

    fn poll(&mut self) -> Vec<TakenFile> {
        std::mem::take(&mut self.coming)
    }
}
