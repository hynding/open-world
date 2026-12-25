//! Living bodies.
//!
//! A [`BodyPlan`] says what parts a person, a bird or a four-legged animal
//! is made of and how the parts are joined, so that a physics adapter can
//! let the whole of it fall. [`Injuries`] says how each region of a
//! person's body is holding up, and a [`Bout`] times the blows they strike.
//!
//! Nobody dies of any of this. Someone hurt badly enough goes down, lies a
//! while and gets up, and what hurts mends. How hard all of it is, and
//! whether it happens at all, is in the `strike` rules.

mod fall;
mod injury;
mod plan;
mod strike;

pub use fall::RagdollRules;
pub use injury::{Injuries, Region};
pub use plan::{Bend, BodyPlan, Limb, LimbKind, Link, Tone};
pub use strike::{Bout, StrikeRules, landed};
