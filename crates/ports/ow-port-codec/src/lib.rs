//! The codec port.
//!
//! Definitions, manifests and images arrive as bytes in formats the core does
//! not parse itself. An adapter turns them into a [`Value`] tree or into
//! pixels. Decoders must treat every input as hostile.

mod value;

pub use value::Value;

use ow_port_render::{BlockFormat, TextureData};
use std::fmt;

/// A structured text format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataFormat {
    /// JSON, for manifests and anything exchanged with tools or the web.
    Json,
    /// RON, for definitions written by people.
    Ron,
}

/// Why decoding or encoding failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodecError {
    /// The input is not valid in that format.
    Malformed {
        /// The line the problem was found on, counted from 1.
        line: u32,
        /// What was wrong.
        message: String,
    },
    /// The adapter does not handle this format.
    UnsupportedFormat(String),
    /// The input exceeded a size, depth or time limit.
    LimitExceeded(String),
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed { line, message } => write!(f, "line {line}: {message}"),
            Self::UnsupportedFormat(format) => write!(f, "format {format} is not supported"),
            Self::LimitExceeded(what) => write!(f, "input exceeds a limit: {what}"),
        }
    }
}

impl std::error::Error for CodecError {}

/// How a picture is wanted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PictureAsk {
    /// The largest side in pixels that will be accepted.
    pub max_size: u32,
    /// The blocks the renderer takes, if any. A file that holds blocks, such
    /// as KTX2, may then come out in them, with all its smaller copies.
    pub blocks: Option<BlockFormat>,
}

/// What the core needs from structured data and image decoders.
///
/// Several jobs may decode at the same time, so an adapter is shared between
/// threads.
pub trait CodecPort: Send + Sync {
    /// The structured formats this adapter reads and writes.
    fn data_formats(&self) -> Vec<DataFormat>;
    /// Parses structured text.
    fn decode_data(&self, format: DataFormat, bytes: &[u8]) -> Result<Value, CodecError>;
    /// Writes structured text.
    fn encode_data(&self, format: DataFormat, value: &Value) -> Result<Vec<u8>, CodecError>;
    /// Decodes an image file into pixels. `max_size` is the largest side in
    /// pixels that will be accepted.
    fn decode_image(&self, bytes: &[u8], max_size: u32) -> Result<TextureData, CodecError>;
    /// Decodes an image file into pixels, or into blocks where both the file
    /// and the renderer have them, which takes an eighth of the memory.
    fn decode_picture(&self, bytes: &[u8], ask: PictureAsk) -> Result<TextureData, CodecError> {
        self.decode_image(bytes, ask.max_size)
    }
}
