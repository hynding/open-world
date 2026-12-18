//! The Earth viewer: streamed terrain, a free camera from orbit to street
//! level, and the sun and sky for a moment in time.
//!
//! Everything here works through ports. Tiles come from the geodata port,
//! pictures are decoded by the codec port and the result is drawn through the
//! render port, so the same code runs on a desktop, in a browser and in tests
//! with null adapters.

mod camera;
mod sky;
mod terrain;
mod tour;
mod viewer;

pub use camera::{CameraPose, FlyCamera};
pub use sky::SkyLayer;
pub use terrain::{TerrainLayer, TerrainStats};
pub use tour::{Tour, TourStop};
pub use viewer::{EarthViewer, EarthViewerConfig};
