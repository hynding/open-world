//! The shape of the Earth.
//!
//! Positions in the world are Earth-centred, Earth-fixed metres: the origin is
//! the centre of the Earth, +Z passes through the north pole, +X through the
//! point where the equator meets the prime meridian, and +Y through the
//! equator at 90 degrees east. This crate converts between that frame,
//! latitude and longitude on the WGS 84 ellipsoid, flat local frames, the
//! transverse Mercator projection that survey data arrives in, and the
//! quadtree of tiles the world is cut into.
//!
//! Angles are radians and lengths are metres unless a name says otherwise.

mod distance;
mod ellipsoid;
mod frame;
mod quarter;
mod surveyed;
mod tile;
mod transverse_mercator;

pub use distance::{
    MEAN_RADIUS_M, great_circle_distance_m, horizon_distance_m, initial_bearing_rad,
};
pub use ellipsoid::{Geodetic, WGS84_A_M, WGS84_B_M, WGS84_E2, WGS84_F};
pub use frame::LocalFrame;
pub use quarter::Quarter;
pub use surveyed::Survey;
pub use tile::{GeoRect, TileId};
pub use transverse_mercator::{TransverseMercator, UtmZone};
