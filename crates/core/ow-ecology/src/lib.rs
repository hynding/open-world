//! Wild plants and what lives on them.
//!
//! Rain fills the soil and warmth empties it; [`YearModel`] keeps that
//! account a day at a time and works out from it how green the grass is,
//! how much leaf the scrub carries and how many animals the land feeds.
//! [`community_at`] says what kind of growth a piece of ground has,
//! [`plants_in`] stands single plants on it, the same on every machine, and
//! [`plants_mesh`] draws them as they look at that time of year.
//! [`color_ground`] does the same for a picture of the ground they stand on.

mod community;
mod food;
mod garden;
mod ground;
mod mesh;
mod plant;
mod scatter;
mod year;

pub use community::{Community, Ground, community_at};
pub use food::{Creature, Numbers};
pub use garden::{Bed, CropFacts, GrowthRules, crop_facts};
pub use ground::{color_ground, looks_dry};
pub use mesh::{PlantMesh, plants_mesh};
pub use plant::{Look, PlantForm, PlantKind};
pub use scatter::{CELL_LEVEL, Detail, Plant, plants_in};
pub use year::{EcologyRules, Growth, Season, YearModel};
