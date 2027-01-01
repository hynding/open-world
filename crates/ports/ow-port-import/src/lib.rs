//! The import port.
//!
//! Models and maps come in many formats that were made for other programs: films,
//! surveys, city registers, web maps. None of them is read while the game runs.
//! A tool reads one with an adapter of this port, and what comes of it is made
//! into what the game does read.
//!
//! An adapter gives plain meshes in metres. Where a file says at which place on
//! the Earth it is, the adapter works that out, so that nobody after it needs to
//! know of the coordinate systems of surveys.

use ow_port_models::{ModelData, ModelError, ModelLimits};
use std::fmt;

/// A kind of file that can be taken in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportFormat {
    /// The endings of its files, lower case without the dot.
    pub extensions: Vec<String>,
    /// What people call it.
    pub name: String,
}

/// Why a file beside another could not be had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceError {
    /// There is none of that name, or the name leads out of the folder.
    NotThere(String),
    /// It could not be read; the text says why.
    Failed(String),
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotThere(name) => write!(f, "there is no file {name}"),
            Self::Failed(why) => write!(f, "a file could not be read: {why}"),
        }
    }
}

impl std::error::Error for SourceError {}

impl From<SourceError> for ModelError {
    fn from(error: SourceError) -> Self {
        Self::Malformed(error.to_string())
    }
}

/// The files an adapter may read: the one it is asked for, and those in the same
/// folder and the folders in it. Names have `/` between folders. Whatever a file
/// says, nothing outside that folder is read, and nothing from a network.
pub trait SourceFiles {
    /// How long a file is, in bytes.
    fn size(&self, name: &str) -> Result<u64, SourceError>;
    /// Reads up to `most` bytes of a file, from a place in it on.
    fn read(&self, name: &str, from: u64, most: usize) -> Result<Vec<u8>, SourceError>;

    /// Reads a whole file, unless it is longer than `most` bytes.
    fn whole(&self, name: &str, most: usize) -> Result<Vec<u8>, ModelError> {
        let size = self.size(name)?;
        if size > most as u64 {
            return Err(ModelError::TooLarge(format!(
                "{name} is {size} bytes, and at most {most} are read"
            )));
        }
        Ok(self.read(name, 0, most)?)
    }
}

/// Part of a map, as a place and how far round it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Around {
    /// The latitude of the middle, in degrees north.
    pub latitude_deg: f64,
    /// Its longitude, in degrees east.
    pub longitude_deg: f64,
    /// How far from it things are taken, in metres.
    pub within_m: f64,
}

/// What is wanted of a file.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ImportAsk {
    /// How much may come of it.
    pub limits: ModelLimits,
    /// Which part is wanted, of a file that says where on the Earth it is. All of
    /// it without one.
    pub around: Option<Around>,
    /// How fine what is made of single points is to be, in metres. 0 leaves it
    /// to the adapter.
    pub detail_m: f64,
}

/// Where on the Earth the origin of something is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Origin {
    /// In degrees north.
    pub latitude_deg: f64,
    /// In degrees east.
    pub longitude_deg: f64,
}

/// What came of a file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Imported {
    /// Its meshes in metres, with Y up. Each node without a parent is a thing of
    /// its own, such as a building, and its name is that of the thing.
    pub model: ModelData,
    /// Where the origin of the model is. +X is then east and -Z north. `None` for
    /// a file that does not say, or not in a way the adapter knows.
    pub origin: Option<Origin>,
    /// Who is to be named for it, as the file says.
    pub credits: Vec<String>,
    /// What was left out or taken for something else, for whoever asked.
    pub notes: Vec<String>,
}

/// What the tools need from something that reads the formats of other programs.
///
/// Every file is hostile: whatever its bytes are an adapter gives something within
/// the limits or an error, and does not panic. Every mesh it gives passes
/// [`ow_port_render::MeshData::validate`] and every texture
/// [`ow_port_render::TextureData::validate`].
pub trait ImportPort: Send + Sync {
    /// The formats this adapter reads.
    fn formats(&self) -> Vec<ImportFormat>;
    /// Reads the file `name` among `files`.
    fn import(
        &self,
        files: &dyn SourceFiles,
        name: &str,
        ask: &ImportAsk,
    ) -> Result<Imported, ModelError>;
}
