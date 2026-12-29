//! The sky.
//!
//! World time is a moment on the real calendar, so the sun stands where it
//! really would over any place on Earth at that moment, and so do the moon,
//! the planets the eye sees and the bright stars. From the sun's
//! height this crate derives the light: how bright and what colour the sun
//! and sky are, and how far the haze lets the eye see.
//!
//! The colours here are a simple fit, not a simulation of the atmosphere;
//! the weather work replaces them with one while keeping this interface.

mod eclipse;
mod frame;
mod light;
mod meteors;
mod moon;
mod planets;
mod stars;
mod sun;
mod time;

pub use eclipse::{earth_shade, moon_in_shadow, sun_covered};
pub use frame::{earth_fixed, greenwich_rad, toward_star};
pub use light::{SkyLight, sky_light};
pub use meteors::{Meteor, meteors};
pub use moon::{MOON_RADIUS_M, Moon, moon};
pub use planets::Planet;
pub use stars::{Star, stars};
pub use sun::{SUN_RADIUS_M, sun_direction, sun_distance_m, sun_elevation_rad};
pub use time::WorldTime;
