//! The project's compact binary encoding.
//!
//! Network snapshots, saves and replays are all written with this crate, so they
//! share one set of size limits and one way of failing. Every decoder treats its
//! input as hostile: lengths are checked against the bytes that are actually
//! present before anything is allocated.

mod reader;
mod writer;

pub use reader::{ByteReader, WireError};
pub use writer::ByteWriter;

/// The longest string or byte block a reader will accept, in bytes.
pub const MAX_BLOCK_BYTES: usize = 16 * 1024 * 1024;
