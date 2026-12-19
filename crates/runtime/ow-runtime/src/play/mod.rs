//! Play: a person and a car in the streamed world.
//!
//! The simulation runs on the server half, in [`PlayServer`]: it streams
//! the ground around each player, moves characters with `ow-character`,
//! drives cars with `ow-vehicles` through the physics port, follows a
//! scenario with `ow-scenario`, and tells each player how they are doing.
//! The client half sends controls and follows its player with a camera; it
//! is part of the Earth viewer.

pub mod check;
mod client;
mod ground;
mod hud;
mod server;
mod sounds;

pub use client::PlayControls;
pub use ground::GroundTiles;
pub use hud::{Hud, Minimap};
pub use server::{PlayConfig, PlayServer};
pub use sounds::{PlaySounds, SoundKind, synthesize};
