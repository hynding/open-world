//! Wildlife.
//!
//! A [`Species`] has a habitat, hours it is about, and weather it sits
//! out. A [`Group`] is a flock of birds or a pod of dolphins moving
//! together by the three rules of Reynolds' boids (keep apart, match
//! your neighbours, stay with the group) around a point that wanders
//! over its habitat. Everything is drawn from a seed, the same on every
//! machine.

mod group;
mod species;

pub use group::{Animal, Group};
pub use species::{Habitat, Species, WildlifeRules};
