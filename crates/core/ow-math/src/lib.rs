//! Maths for the open-world core.
//!
//! Every type comes in a 32-bit form for data handed to renderers and a 64-bit
//! form (prefixed `D`) for world positions, where 32 bits cannot hold a point on
//! the Earth to better than about a metre. Units are SI throughout: metres,
//! seconds and radians.

mod aabb;
mod matrix;
pub mod polygon;
mod quat;
mod random;
mod scalar;
pub mod season;
mod transform;
mod vector;

pub use aabb::{Aabb, DAabb};
pub use matrix::{DMat4, Mat4};
pub use quat::{DQuat, Quat};
pub use random::SeededRng;
pub use scalar::{
    approx_eq, approx_eq_f32, clamp01, hypot, inverse_lerp, length_2d, lerp, shorter_2d,
    sin_of_turns, smoothstep, wrap_angle,
};
pub use transform::Transform;
pub use vector::{DVec2, DVec3, DVec4, Vec2, Vec3, Vec4};
