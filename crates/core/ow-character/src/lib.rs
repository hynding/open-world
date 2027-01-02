//! How a person moves.
//!
//! The character is moved by this crate's own logic, not by a physics
//! library, so it behaves the same on every physics adapter and on none. It
//! reads the world through [`Surroundings`] (where the ground is, where the
//! water is, what is in the way) and takes plain [`Intent`]s, which a
//! player's controls and an AI both produce.
//!
//! Everything is in a local frame in metres: X east, Y up, Z south, so a
//! heading of zero faces north along -Z. The runtime places that frame on
//! the Earth and keeps it near the character.

#[cfg(test)]
mod blocks;
mod camera;
mod climb;
mod cover;
mod handling;
mod hang;
mod ladder;
mod lifter;
mod line;
mod motor;
mod rest;
mod rope;
mod stance;
mod tuning;
mod warmth;

pub use camera::{CameraKind, CameraRig, RigView};
pub use cover::{LEANS_OUT_M, LooksOut};
pub use handling::HandlingRules;
pub use ladder::Ladder;
pub use lifter::{
    Balloon, Burn, Fires, Hauled, LIFTER_STEPS, LifterRules, Thruster, next_step, strength_of,
    turns_share,
};
pub use line::{HOLDS_FAST_KG, Line, LineRules};
pub use motor::{
    Blocked, Character, Gait, Ground, Intent, Mode, StepReport, Surroundings, heading_vector,
};
pub use rest::{RefreshRules, RestRules};
pub use rope::{GrappleRules, Rope};
pub use tuning::CharacterRules;
pub use warmth::{AT_EASE_C, Exposure, Feels, Warmth, WarmthRules};
