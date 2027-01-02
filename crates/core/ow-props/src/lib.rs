//! The model library: the small things of the world, built from code as plain meshes.
//!
//! A [`Prop`] is a kind of thing with a name. [`Prop::solid`] puts it together at its real
//! size, in the frame of whoever holds it: Y is up and -Z is away from the hand. A [`Broken`]
//! is what a piece of a material looks like once it has come off something. Nothing here is
//! read from a file, so all of it can be drawn before anything has been loaded, and it is this
//! project's own work.
//!
//! [`Solid`] holds the shapes the models are put together from.

mod broken;
mod bulk;
mod glow;
mod machine;
mod measure;
mod models;
mod prop;
mod solid;

pub use broken::{BROKEN_LOOKS, Broken};
pub use bulk::{Bulk, MOST_BULKS};
pub use machine::{DIGGER_BACK_M, MachinePart, QUAY_CRANE_BACK_M};
pub use measure::Measure;
pub use prop::{BURGLAR_ALARM, FIRE_ALARM, Prop, is_fire_alarm};
pub use solid::{Color, Rim, Solid, round, shade};
