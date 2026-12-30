//! How each model is put together, by what it is for.

pub(crate) mod balls;
pub(crate) mod food;
pub(crate) mod gear;
pub(crate) mod home;
pub(crate) mod house;
pub(crate) mod rooms;
pub(crate) mod sand;
pub(crate) mod street;
pub(crate) mod tools;
pub(crate) mod trade;
pub(crate) mod wear;
pub(crate) mod workshop;

use crate::solid::Color;
use ow_math::Vec3;

/// Black rubber, as on grips and wheels.
pub(crate) const RUBBER: Color = [0.02, 0.02, 0.024, 1.0];
/// Bare steel.
pub(crate) const STEEL: Color = [0.42, 0.43, 0.45, 1.0];
/// Dark iron.
pub(crate) const IRON: Color = [0.07, 0.075, 0.085, 1.0];
/// Pale wood.
pub(crate) const WOOD: Color = [0.52, 0.34, 0.17, 1.0];
/// White plastic and paper.
pub(crate) const WHITE: Color = [0.82, 0.82, 0.8, 1.0];

/// A place in metres: to the right, up and toward the hand.
pub(crate) fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
