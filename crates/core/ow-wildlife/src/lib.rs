//! Wildlife.
//!
//! A [`Species`] has a habitat, hours it is about, and weather it sits
//! out. A [`Group`] is a flock of birds or a pod of dolphins moving
//! together by the three rules of Reynolds' boids (keep apart, match
//! your neighbours, stay with the group) around a point that wanders
//! over its habitat. Everything is drawn from a seed, the same on every
//! machine.
//!
//! [`pigeon`] says how the birds of a flock on the pavement walk about and fly up when
//! somebody comes, [`sparrow`] the same of sparrows, [`tern`] how terns dive into the surf, and
//! [`squirrel`] how one looks for nuts and runs up its
//! tree, and [`sanderling`] how waders run after the waves, and [`percher`] how gulls,
//! cormorants, pelicans and herons rest on posts by the water. As with [`Small`] animals nothing
//! of them is sent.
//!
//! A group may be sent on an [`Errand`]: to stand on the sand, to feed over a [`Shoal`] of fish
//! that is driven to the top of the water, to go along with a boat, or to go off for good.
//!
//! A [`Swarm`] is honey bees that rest on a tree and come after whoever does not leave them be.
//!
//! [`BayKind`] says what swims in the bay near a diver, and [`crab`] and [`octopus`] how those
//! go about on the floor of the sea and at its edge.
//!
//! A [`Pet`] is a dog, a cat, a rabbit or a parrot that is somebody's: it follows its owner,
//! sits, stays, waits where it cannot follow and cowers when the ground shakes.

mod bay;
mod bees;
mod bottom;
mod errand;
mod fishing;
mod flyway;
mod frog;
mod group;
mod grunion;
mod haulout;
mod herd;
mod insects;
mod percher;
mod pet;
mod pigeon;
mod sanderling;
mod shoal;
mod skunk;
mod snake;
mod sparrow;
mod species;
mod squirrel;
mod tern;
mod territory;

pub use bay::{Afloat, BayKind, opens_m};
pub use bees::{BEES_SHOWN, BeeDeed, BeeMood, BeeRules, Swarm, bee};
pub use bottom::{
    CRAB_SHY_M, Crab, OCTOPUS_SHY_M, Octopus, Scare, crab, crab_is_calm, ink, octopus,
    octopus_is_calm, octopus_may_flee,
};
pub use errand::{Errand, Rest};
pub use fishing::{Catch, Fish, FishingRules, Line, LineEvent};
pub use flyway::{Flyer, Homing, flyers_near, flying_home_share};
pub use frog::{FROG_SHY_M, Frog, Startle, frog, frog_is_back};
pub use group::{Animal, Group};
pub use grunion::{GrunionNight, GrunionRules};
pub use haulout::{HauloutRules, heave_rad, turned_rad};
pub use insects::{
    Flight, LIZARD_SHY_M, Outdoors, Small, flight, lizard_is_back, lizard_push, lizard_ran_m,
};
pub use percher::{Percher, percher, percher_flies_s, perchers_are_out};
pub use pet::{DogRules, Fetch, Habits, Pet, PetCoat, PetKind, PetMood, PetRules, PetSees};
pub use pigeon::{
    FLOCK_SPREADS_M, Pigeon, PigeonWings, flock_flies_s, flock_size, pigeon, pigeon_shy_m,
    pigeons_are_out,
};
pub use sanderling::{
    EdgeM, SANDERLINGS_ROAM_M, sanderling, sanderling_shy_m, sanderlings_along_m,
    sanderlings_are_out, sanderlings_fly_s, sanderlings_in_flock,
};
pub use shoal::{SHOAL_DEPTH_M, Shoal, shoals_near};
pub use skunk::SkunkRules;
pub use snake::{Snake, SnakeMood, SnakeRules};
pub use sparrow::{sparrow, sparrow_shy_m, sparrows_fly_s, sparrows_in_flock};
pub use species::{Habitat, Species, WildlifeRules};
pub use squirrel::{Squirrel, squirrel, squirrel_hides_s, squirrel_shy_m, squirrels_are_out};
pub use tern::{TERNS_ROAM_M, Tern, tern, terns_are_out, terns_in_band};
pub use territory::{Stand, TerritoryRules};
