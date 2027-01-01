//! World streaming rules.
//!
//! The client never holds the whole world. This crate decides, every frame,
//! which tiles to draw, which to ask for and which to drop, from where the
//! camera is and what the device can afford. It knows nothing about files,
//! networks or renderers: it is told when a tile arrives and it answers with
//! what should happen next, so every data source and renderer follows the
//! same rules.

mod governor;
mod index;
mod quality;
mod region;
mod resolution;
mod saver;
mod streamer;
mod view;

pub use governor::Governor;
pub use index::{TilesetIndex, TilesetIndexError};
pub use quality::{DeviceReport, QualitySettings, QualityTier};
pub use region::TileRegion;
pub use resolution::Resolution;
pub use saver::Saver;
pub use streamer::{StreamUpdate, StreamerStats, TileStreamer};
pub use view::View;
