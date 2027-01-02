//! The sea surface.
//!
//! One model answers every question about open water: how high the surface
//! is at a place and time, which way it slopes, and how hard it pushes up on
//! something partly under it. Swimming, boats, the drawn surface and sound
//! all read the same [`Ocean`], so they agree.
//!
//! Places are given in metres east and north on any flat map of the region
//! (the runtime uses the region's transverse Mercator grid), heights in
//! metres above the same zero as the terrain, and time in seconds of world
//! time.

mod buoyancy;
mod chop;
mod current;
mod glow;
mod rescue;
mod rip;
mod stream;
mod surf;
mod surface;
mod surge;
mod swash;
mod swell;
mod tide;
mod tsunami;

pub use buoyancy::{SEA_WATER_DENSITY_KG_M3, float_acceleration_m_s2, submerged_fraction};
pub use chop::{Ripple, mean_square_slope, ripples, white_share};
pub use current::CurrentRules;
pub use glow::{GlowRules, sea_glow};
pub use rescue::RescueRules;
pub use rip::{Drift, RipRules};
pub use stream::StreamRules;
pub use surf::{Ride, SurfRules};
pub use surface::{GRAVITY_M_S2, Ocean, SeaRound, Wave};
pub use surge::{Surge, SurgeRules};
pub use swash::{Strand, Swash, SwashNow};
pub use swell::{SeaRules, SwellTrain, room_for_waves_m, swell};
pub use tide::{MoonsPath, SAMPLE_TIDE, Tide, TideBefore, TideNow, TidePart, TideRules, tide_m};
pub use tsunami::{Tsunami, TsunamiRules};
