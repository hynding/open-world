//! How things move through the air.
//!
//! Several models, each a set of rules and a small state advanced by plain
//! arithmetic, so flight is the same on every physics adapter and on none:
//!
//! - [`Flyer`]: anything with a wing. Lift and drag come from airspeed and
//!   the angle the wing meets the air at; an aeroplane and a wingsuit are
//!   the same model with different [`Wing`] numbers.
//! - [`Freefall`]: a falling body with drag from the area it shows the air.
//! - [`Canopy`]: an open parachute, settling to the speed and glide its
//!   area and loading give.
//! - [`Jetpack`]: a steerable thrust with a fuel budget.
//! - [`Helicopter`]: a rotor that holds its machine up, with ground effect,
//!   the lift of forward speed, and a glide without its engine.
//! - [`Shot`]: something thrown or fired, with drag, wind and bounces.
//! - [`SlungLoad`]: a bucket on a line under a helicopter.
//!
//! Everything is in a local frame in metres: X east, Y up, Z south, so a
//! heading of zero faces north along -Z. Wind is the velocity of the air in
//! that frame. The models know nothing of the ground; the runtime decides
//! when a flight ends.

mod air;
mod canopy;
mod fall;
mod jetpack;
mod rotor;
mod shot;
mod slung;
mod wing;

pub use air::{GRAVITY_M_S2, air_density_kg_m3, heading_of};
pub use canopy::{Canopy, CanopyControls, CanopyRules};
pub use fall::{Freefall, FreefallControls, FreefallRules};
pub use jetpack::{Jetpack, JetpackControls, JetpackRules};
pub use rotor::{Helicopter, HelicopterControls, HelicopterReport, HelicopterRules};
pub use shot::{Shot, ShotRules, hits_person};
pub use slung::{BucketRules, SlungLoad};
pub use wing::{FlightControls, FlightReport, FloatRules, Flyer, PlaneRules, Wing, WingsuitRules};
