//! The geodata port.
//!
//! The world streams in as tiles. The core names the tile it wants by layer,
//! state and quadtree address; an adapter finds it, wherever it lives, and
//! hands back its bytes. Open data and paid sources both fit behind this.

use std::fmt;

/// The quadtree address of a tile within one layer.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileAddress {
    /// The kind of content, such as `terrain` or `buildings`.
    pub layer: String,
    /// The named version of the world, such as `base`.
    pub state: String,
    /// The quadtree level, where 0 is the coarsest.
    pub level: u8,
    /// The column at that level.
    pub x: u32,
    /// The row at that level.
    pub y: u32,
}

/// One requested tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileRequestId(pub u64);

/// Why a tile could not be delivered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeodataError {
    /// The source has no tile at that address. This is normal at the edge of
    /// a built region.
    NoSuchTile,
    /// The source could not be reached or failed; the text says why.
    SourceFailed(String),
    /// The tile arrived but was not usable; the text says why.
    Malformed(String),
    /// The request was cancelled before it finished.
    Cancelled,
}

impl fmt::Display for GeodataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchTile => write!(f, "the source has no tile at that address"),
            Self::SourceFailed(why) => write!(f, "tile source failed: {why}"),
            Self::Malformed(why) => write!(f, "tile is malformed: {why}"),
            Self::Cancelled => write!(f, "tile request was cancelled"),
        }
    }
}

impl std::error::Error for GeodataError {}

/// What a tile source offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeodataCapabilities {
    /// A name for logs.
    pub adapter_name: String,
    /// The text that must be shown to credit the data's owners.
    pub attribution: String,
    /// The layers this source provides.
    pub layers: Vec<String>,
    /// The world states this source provides.
    pub states: Vec<String>,
    /// The finest quadtree level available.
    pub max_level: u8,
}

/// A finished tile request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileResponse {
    /// The request this answers.
    pub id: TileRequestId,
    /// The address that was asked for.
    pub address: TileAddress,
    /// The tile's bytes in the project's tile format, or the failure.
    pub result: Result<Vec<u8>, GeodataError>,
}

/// A finished request for a tileset's index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexResponse {
    /// The request this answers.
    pub id: TileRequestId,
    /// The layer that was asked for.
    pub layer: String,
    /// The state that was asked for.
    pub state: String,
    /// The index in the project's tileset index format, which lists the
    /// tiles that exist, or the failure.
    pub result: Result<Vec<u8>, GeodataError>,
}

/// What the core needs from a source of map tiles.
pub trait GeodataPort: Send {
    /// What this source offers.
    fn capabilities(&self) -> GeodataCapabilities;
    /// Asks for the index of a layer in a state: the list of tiles that
    /// exist. The core reads it before asking for any tile. The answer
    /// arrives through [`GeodataPort::poll_indexes`].
    fn request_index(&mut self, layer: &str, state: &str) -> TileRequestId;
    /// Collects every index request that has finished since the last call.
    fn poll_indexes(&mut self) -> Vec<IndexResponse>;
    /// Asks for a tile. `priority` orders waiting requests, larger first.
    fn request(&mut self, address: TileAddress, priority: f32) -> TileRequestId;
    /// Changes the priority of a request that has not started yet.
    fn reprioritize(&mut self, id: TileRequestId, priority: f32);
    /// Gives up on a request that is no longer wanted.
    fn cancel(&mut self, id: TileRequestId);
    /// Collects every request that has finished since the last call.
    fn poll(&mut self) -> Vec<TileResponse>;
    /// The number of requests, for tiles and indexes, not yet answered.
    fn pending(&self) -> usize;
    /// Waits until every request made so far has its answer ready for
    /// [`GeodataPort::poll`] or [`GeodataPort::poll_indexes`], in an order
    /// that the same requests always give. A source that
    /// answers at once has nothing to wait for, which is what this does
    /// unless an adapter says otherwise. With it a session can be run
    /// again and see every tile arrive on the same tick.
    fn settle(&mut self) {}
}
