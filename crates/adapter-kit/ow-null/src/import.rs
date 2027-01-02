//! An import adapter that reads nothing, and files that are in memory.

use ow_port_import::{ImportAsk, ImportFormat, ImportPort, Imported, SourceError, SourceFiles};
use ow_port_models::ModelError;
use std::collections::BTreeMap;

/// An import adapter that knows no format.
#[derive(Debug, Default)]
pub struct NullImport;

impl ImportPort for NullImport {
    fn formats(&self) -> Vec<ImportFormat> {
        Vec::new()
    }

    fn import(
        &self,
        _files: &dyn SourceFiles,
        name: &str,
        _ask: &ImportAsk,
    ) -> Result<Imported, ModelError> {
        Err(ModelError::Unsupported(format!(
            "{name}: the null adapter takes nothing in"
        )))
    }
}

/// Files in memory, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemorySource(pub BTreeMap<String, Vec<u8>>);

impl MemorySource {
    /// One file.
    pub fn one(name: &str, bytes: &[u8]) -> Self {
        Self(BTreeMap::from([(name.to_owned(), bytes.to_vec())]))
    }

    fn named(&self, name: &str) -> Result<&[u8], SourceError> {
        let bytes = self.0.get(name).map(Vec::as_slice);
        bytes.ok_or_else(|| SourceError::NotThere(name.to_owned()))
    }
}

impl SourceFiles for MemorySource {
    fn size(&self, name: &str) -> Result<u64, SourceError> {
        Ok(self.named(name)?.len() as u64)
    }

    fn read(&self, name: &str, from: u64, most: usize) -> Result<Vec<u8>, SourceError> {
        let bytes = self.named(name)?;
        let from = usize::try_from(from).unwrap_or(usize::MAX).min(bytes.len());
        let to = from.saturating_add(most).min(bytes.len());
        Ok(bytes.get(from..to).unwrap_or_default().to_vec())
    }
}
