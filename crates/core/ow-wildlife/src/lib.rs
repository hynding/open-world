//! Wildlife.
//!
//! A [`Species`] has a habitat, hours it is about, and weather it sits
//! out. A [`Group`] is a flock of birds or a pod of dolphins moving
//! together by the three rules of Reynolds' boids (keep apart, match
//! your neighbours, stay with the group) around a point that wanders
//! over its habitat. Everything is drawn from a seed, the same on every
//! machine.
//!
//! A [`Dog`] is a pet: it follows its owner, sits, stays, waits where
//! it cannot follow and cowers when the ground shakes.

mod dog;
mod fishing;
mod group;
mod grunion;
mod haulout;
mod herd;
mod insects;
mod snake;
mod species;

pub use dog::{Dog, DogMood, DogRules, DogSees};
pub use fishing::{Catch, Fish, FishingRules, Line, LineEvent};
pub use group::{Animal, Group};
pub use grunion::{GrunionNight, GrunionRules};
pub use haulout::{HauloutRules, heave_rad, turned_rad};
pub use insects::{
    Flight, LIZARD_SHY_M, Outdoors, Small, flight, lizard_is_back, lizard_push, lizard_ran_m,
};
pub use snake::{Snake, SnakeMood, SnakeRules};
pub use species::{Habitat, Species, WildlifeRules};
