//! Rigid body descriptions and state.

use crate::PhysicsError;
use ow_math::{DVec3, Transform, Vec3};

/// How a body moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyKind {
    /// Never moves, such as terrain and buildings.
    Static,
    /// Moved by forces and collisions.
    Dynamic,
    /// Moved only by setting its velocity or transform; pushes dynamic bodies
    /// but is not pushed back.
    Kinematic,
}

/// A body to create.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyDesc {
    /// How the body moves.
    pub kind: BodyKind,
    /// Where it starts, in world metres.
    pub transform: Transform,
    /// Starting linear velocity in metres per second.
    pub linear_velocity: Vec3,
    /// Starting angular velocity in radians per second.
    pub angular_velocity: Vec3,
    /// How quickly linear motion dies away, per second.
    pub linear_damping: f32,
    /// How quickly spin dies away, per second.
    pub angular_damping: f32,
    /// Multiplies gravity for this body. 0 makes it float.
    pub gravity_scale: f32,
    /// Sweep this body so it cannot pass through thin obstacles at speed.
    pub continuous_collision: bool,
    /// Stop the body from rotating, as for an upright character.
    pub lock_rotation: bool,
}

impl BodyDesc {
    /// A body of the given kind at a transform, at rest, with default settings.
    pub fn new(kind: BodyKind, transform: Transform) -> Self {
        Self {
            kind,
            transform,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            linear_damping: 0.0,
            angular_damping: 0.0,
            gravity_scale: 1.0,
            continuous_collision: false,
            lock_rotation: false,
        }
    }

    /// Refuses a description that holds a number that is not finite. Every adapter asks this
    /// before it makes a body.
    pub fn check(&self) -> Result<(), PhysicsError> {
        let is_usable = self.transform.translation.is_finite()
            && self.linear_velocity.is_finite()
            && self.angular_velocity.is_finite()
            && self.linear_damping.is_finite()
            && self.angular_damping.is_finite()
            && self.gravity_scale.is_finite();
        if is_usable {
            return Ok(());
        }
        Err(PhysicsError::InvalidData(
            "a body description holds a number that is not finite".to_owned(),
        ))
    }
}

/// Where a body is and how it is moving.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyState {
    /// Position and orientation in world metres.
    pub transform: Transform,
    /// Linear velocity in metres per second.
    pub linear_velocity: Vec3,
    /// Angular velocity in radians per second.
    pub angular_velocity: Vec3,
    /// True when the engine has put the body to sleep because it is at rest.
    pub sleeping: bool,
}

/// How heavy a body is and how its mass is spread.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MassProperties {
    /// Mass in kilograms. Zero for a body with no solid collider.
    pub mass_kg: f32,
    /// The balance point in world metres.
    pub center_of_mass: DVec3,
    /// Resistance to turning about each of the body's own axes, in kilogram
    /// metres squared.
    pub inertia_kg_m2: Vec3,
}
