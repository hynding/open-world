//! Terrain tiles.
//!
//! A terrain tile is a square grid of ground heights covering one quadtree
//! tile, with an optional picture of the ground to drape over it. This crate
//! defines the tile, its file format, and how a tile becomes a mesh that
//! follows the curve of the Earth and meets its neighbours without gaps. Pools and
//! ponds are openings in it, with a floor, sides and water of their own, and
//! creeks lie along it. Tunnels run under it, and so do caves; crags stand on it.
//! What the ground is made of below the surface follows from what a geologic map has there.

mod basin;
mod below;
mod bore;
mod cut;
mod error;
mod ground;
mod mesh;
mod rock;
mod stream;
mod tile;

pub use basin::{
    Basin, BasinCorner, BasinKind, BasinMesh, BasinPart, DivingSpot, Footing, Fountain,
    build_basin_mesh, diving_spots_of, fountains_of,
};
pub use below::{Below, Formation, Formations, Layer, Lie, Rock, Soil};
pub use bore::{Bore, BoreSection, InBore};
pub use cut::{Cut, cut_out};
pub use error::{geometric_error_m, skirt_height_m};
pub use ground::Ground;
pub use mesh::{TerrainMesh, WaterMesh, build_flood_mesh, build_mesh, build_water_mesh};
pub use rock::{Cave, CaveNear, CaveSection, Crag, Stone, TidePool};
pub use stream::{STREAM_STAGES, Stream, StreamAt, StreamMesh, StreamRuns, build_stream_mesh};
pub use tile::{TERRAIN_TILE_FORMAT_VERSION, TerrainTile, TerrainTileError};
