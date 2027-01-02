//! How things move through the air.
//!
//! Several models, each a set of rules and a small state advanced by plain
//! arithmetic, so flight is the same on every physics adapter and on none:
//!
//! - [`Flyer`]: anything with a wing. Lift and drag come from airspeed and
//!   the angle the wing meets the air at; an aeroplane and a wingsuit are
//!   the same model with different [`Wing`] numbers.
//! - [`Rigging`]: the flaps and the wheels of an aeroplane, and how hard its engines run.
//! - [`Freefall`]: a falling body with drag from the area it shows the air.
//! - [`Canopy`]: an open parachute, settling to the speed and glide its
//!   area and loading give.
//! - [`Jetpack`]: a steerable thrust with a fuel budget.
//! - [`Helicopter`]: a rotor that holds its machine up, with ground effect,
//!   the lift of forward speed, and a glide without its engine.
//! - [`Shot`]: something thrown or fired, with drag, wind and bounces.
//! - [`SlungLoad`]: a bucket on a line under a helicopter.
//! - [`Descent`]: an aeroplane whose engine has quit, on its way down.
//! - [`ShowPose`]: the aeroplanes of an air show, whose places follow from the time.
//!
//! Everything is in a local frame in metres: X east, Y up, Z south, so a
//! heading of zero faces north along -Z. Wind is the velocity of the air in
//! that frame. The models know nothing of the ground; the runtime decides
//! when a flight ends.

mod air;
mod air_show;
mod canopy;
mod fall;
mod forced_landing;
mod jetpack;
mod rigging;
mod rotor;
mod shot;
mod slung;
mod steady;
mod wing;

pub use air::heading_of;
pub use air_show::{
    AirShowRules, SHOW_PLANES, ShowFigure, ShowPose, show_figure, show_pose, show_round_s,
};
pub use canopy::{Canopy, CanopyControls, CanopyRules};
pub use fall::{Freefall, FreefallControls, FreefallRules};
pub use forced_landing::{Descent, ForcedLandingRules};
pub use jetpack::{Jetpack, JetpackControls, JetpackRules};
pub use rigging::{Aeroplanes, FLAPS_FULL, FlapRules, JetRules, PlaneMake, Rigging};
pub use rotor::{
    HeavyHelicopterRules, Helicopter, HelicopterControls, HelicopterMake, HelicopterReport,
    HelicopterRules,
};
pub use shot::{Shot, ShotRules, Thin, hits_person, speed_through};
pub use slung::{BucketRules, SlingRules, SlungLoad};
pub use steady::SteadyRules;
pub use wing::{FlightControls, FlightReport, FloatRules, Flyer, PlaneRules, Wing, WingsuitRules};
