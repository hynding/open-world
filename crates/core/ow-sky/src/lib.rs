//! The sky.
//!
//! World time is a moment on the real calendar, so the sun stands where it
//! really would over any place on Earth at that moment. From the sun's
//! height this crate derives the light: how bright and what colour the sun
//! and sky are, and how far the haze lets the eye see.
//!
//! The colours here are a simple fit, not a simulation of the atmosphere;
//! the weather work replaces them with one while keeping this interface.

mod light;
mod sun;
mod time;

pub use light::{SkyLight, sky_light};
pub use sun::{sun_direction, sun_elevation_rad};
pub use time::WorldTime;
