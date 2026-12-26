//! Terrain tiles.
//!
//! A terrain tile is a square grid of ground heights covering one quadtree
//! tile, with an optional picture of the ground to drape over it. This crate
//! defines the tile, its file format, and how a tile becomes a mesh that
//! follows the curve of the Earth and meets its neighbours without gaps.

mod error;
mod ground;
mod mesh;
mod tile;

pub use error::{geometric_error_m, skirt_height_m};
pub use ground::Ground;
pub use mesh::{TerrainMesh, WaterMesh, build_mesh, build_water_mesh};
pub use tile::{TERRAIN_TILE_FORMAT_VERSION, TerrainTile, TerrainTileError};
