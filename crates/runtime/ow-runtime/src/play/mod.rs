//! Play: a person and a car in the streamed world.
//!
//! The simulation runs on the server half, in [`PlayServer`]: it streams
//! the ground around each player, moves characters with `ow-character`,
//! drives cars with `ow-vehicles` through the physics port, follows a
//! scenario with `ow-scenario`, and tells each player how they are doing.
//! The client half sends controls and follows its player with a camera; it
//! is part of the Earth viewer.

/// How thick the line of a machine is that something hangs on, in metres, and its colour as
/// linear red, green, blue and alpha: the camera finds the load by them.
pub(crate) const MACHINE_LINE_THICK_M: f32 = 0.045;
pub(crate) const MACHINE_LINE_COLOR: [f32; 4] = [0.05, 0.05, 0.05, 1.0];

pub(crate) mod building;
pub(crate) mod chase;
pub mod check;
mod client;
mod course;
mod echo;
pub mod experiment;
mod film;
pub(crate) mod films;
mod ground;
mod hud;
mod key_wheel;
pub(crate) mod lamps;
pub(crate) mod lead;
mod level;
pub(crate) mod making;
mod near_tiles;
mod replay;
mod ring;
pub mod runs;
mod server;
pub mod sound;
pub(crate) mod treads;
mod voice;

pub use client::{CameraRoom, PlayControls};
pub(crate) use client::{digit, key_of, typed, typed_in_arabic, typed_with_shift};
pub use course::{CarMark, CraftMark, MARK_EVERY_TICKS, Mark, PlayerMark, Seated};
pub(crate) use ground::solid_errand;
pub use ground::{GroundPorts, GroundTiles, MakeTiles};
#[cfg(test)]
pub(crate) use hud::panel_line_middle_px;
pub(crate) use hud::{
    BAR_WIDE_PX, MAP_ENDS_PX, MAP_UPRIGHT_PX, TOP_LINES_PX, broken_to, panel_line_at_px,
    prompt_lines, text_width_px,
};
pub use hud::{Hud, MapShape, MapSign, Minimap};
pub(crate) use level::horizon;
pub use replay::{Begin, DIGEST_EVERY_TICKS, Digest, Maker, Recording, ReplayOutcome, TickInputs};
pub(crate) use ring::{Ring, is_wheel, on_ring, reach_px, toward};
pub(crate) use server::town::inside as inside_footprint;
// All that the server shows, each with the reach it has there, so that no list is kept twice.
pub use server::*;
pub(crate) use sound::LONGEST_MOD_SOUND_S;
pub use sound::{Hearing, Volumes, WorldSound};
pub use voice::{VoiceChat, VoiceMode};
