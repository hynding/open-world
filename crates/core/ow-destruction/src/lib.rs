//! Damage.
//!
//! Everything that can be damaged is made of a [`Material`], which says
//! how heavy it is, how much of a blow it takes and whether it burns. A
//! blow is energy ([`impact_energy_j`]); [`damage_from`] turns it into a
//! share of the thing's strength lost. What state a thing is in is its
//! [`Condition`]; the conditions of the things in a map tile that are not
//! as built are that tile's [`TileDamage`], and a [`DamageBook`] holds
//! them for every tile, so damage outlives the tile being unloaded and a
//! session being saved. Whoever holds a book is sent [`DamageChanges`] of it. A thing that breaks comes apart into the
//! [`Piece`]s [`fracture`] gives, the same for the same seed on every
//! machine (a trunk or a pole into the [`lengths`] it is cut in), and each piece of [`Debris`] comes to rest and is cleared
//! away. [`burn`] and [`catch_chance`] are fire: what burning does to a
//! thing each second and how likely it is to pass to a neighbour.
//!
//! A [`Quake`] is an earthquake: how fast the ground moves, for how
//! long, and what share of walls give way.
//!
//! A blast is energy too: [`blast_kpa`] says how hard it pushes the air at a distance,
//! and [`BlastRules`] what that does.
//!
//! [`DigRules`] say how much a spade takes out of sand and earth, and [`castle_part`] what a
//! castle of sand is made of.
//! [`BuriedRules`] and [`buried_near`] say what lies in them that somebody lost.
//! [`SlideRules`] say when rain brings steep banks down on the roads.
//!
//! [`SinkholeRules`] say when a road falls into a hollow under it.
//!
//! [`StructureRules`] and [`overborne`] say when a building without some of its walls falls.
//!
//! [`BridgeRules`] say when a part of a bridge falls, and how it comes to lie.
//!
//! [`FellingRules`] say how a tree comes down to an axe.
//!
//! [`MendingRules`] say when a town has mended what was broken.
//!
//! All of it is plain maths with no clock and no random source of its
//! own.

mod blast;
mod bridge;
mod brigade;
mod buried;
mod car_fire;
mod changes;
mod condition;
mod cordon;
mod debris;
mod dig;
mod felling;
mod fire;
mod fracture;
mod gas;
mod hydrant;
mod impact;
mod material;
mod mending;
mod quake;
mod sandcastle;
mod scene;
mod sinkhole;
mod slide;
mod structure;
mod windfall;

pub use blast::{BlastRules, blast_kpa};
pub use bridge::{BridgeRules, FallsAs, fallen_m};
pub use brigade::BrigadeRules;
pub use buried::{Buried, BuriedRules, buried_near};
pub use car_fire::{Blaze, CarFireRules, Flaming};
pub use changes::{DAMAGE_CHANGES_MAGIC, DAMAGE_CHANGES_VERSION, DamageChanges};
pub use condition::{
    Condition, DAMAGE_FORMAT_VERSION, DAMAGE_MAGIC, DamageBook, DamageError, FALLEN, FRONT_DOOR,
    LAMP_GLASS, MOST_DOOR_STEPS, MOST_FLAT, MOST_GARAGE_UP, MOST_LESS_DEEP, MOST_OPEN_FLATS,
    ObjectKey, ObjectKind, SHOP_GLASS, TileDamage,
};
pub use cordon::{CordonRules, comes_to_circle_m, tape_round};
pub use debris::{Debris, DebrisStage};
pub use dig::{DigRules, heap_size_m, hole_across_m, hole_deep_m, hole_holds_l, hole_share_at};
pub use felling::FellingRules;
pub use fire::{BurnStep, FireRules, burn, catch_chance};
pub use fracture::{Piece, fracture, lengths};
pub use gas::GasRules;
pub use hydrant::{HydrantRules, MainRules, leaves_m_s};
pub use impact::{
    DestructionRules, crash, damage_from, energy_to_break_j, impact_energy_j, power_left,
};
pub use material::{Failure, Material};
pub use mending::MendingRules;
pub use quake::{
    Quake, QuakeRules, aftershocks, peak_velocity_m_s, shaking_seconds, share_failing,
};
pub use sandcastle::{CASTLE_PARTS, CastlePart, SandcastleRules, castle_part};
pub use scene::SceneRules;
pub use sinkhole::{SINKHOLE_CORNERS, SinkholeRules, sinkhole_edge};
pub use slide::SlideRules;
pub use structure::{StructureRules, overborne};
pub use windfall::{WindfallRules, fallen_share, lies_over};
