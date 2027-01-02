//! The physics port.
//!
//! The core creates bodies and colliders from plain descriptions, steps the
//! world by a fixed time, and reads positions back. Vehicle, character and
//! flight models live in the core and use this port for contact and
//! integration only.

mod body;
mod joint;
mod shape;

pub use body::{BodyDesc, BodyKind, BodyState, MassProperties};
pub use joint::{JointDesc, JointKind};
pub use shape::{ColliderDesc, ReadyShape, Shape, ShapeMaker, ShapePacker, Surfaces};

use ow_math::{DVec3, Transform, Vec3};
use std::fmt;
use std::sync::Arc;

/// A rigid body in the physics world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BodyId(pub u64);
/// A collider attached to a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ColliderId(pub u64);
/// A joint between two bodies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct JointId(pub u64);

/// Why a physics call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysicsError {
    /// The body does not exist.
    UnknownBody(BodyId),
    /// The collider does not exist.
    UnknownCollider(ColliderId),
    /// The joint does not exist.
    UnknownJoint(JointId),
    /// The description was not usable; the text says why.
    InvalidData(String),
    /// The adapter cannot do this; the text names the missing capability.
    Unsupported(String),
}

impl fmt::Display for PhysicsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownBody(b) => write!(f, "unknown physics body {}", b.0),
            Self::UnknownCollider(c) => write!(f, "unknown collider {}", c.0),
            Self::UnknownJoint(j) => write!(f, "unknown joint {}", j.0),
            Self::InvalidData(why) => write!(f, "invalid physics data: {why}"),
            Self::Unsupported(what) => write!(f, "physics adapter does not support {what}"),
        }
    }
}

impl std::error::Error for PhysicsError {}

/// What a physics adapter can do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicsCapabilities {
    /// A name for logs.
    pub adapter_name: String,
    /// Bodies collide with each other. False for the null adapter.
    pub collisions: bool,
    /// Fast bodies are swept so they cannot tunnel through thin walls.
    pub continuous_collision: bool,
    /// The same inputs give bit-identical results on every machine.
    pub cross_platform_deterministic: bool,
    /// Triangle mesh colliders are supported.
    pub triangle_meshes: bool,
    /// Height field colliders are supported.
    pub height_fields: bool,
    /// Shapes can be swept through the world with [`PhysicsPort::cast_shape`].
    pub shape_casts: bool,
    /// Bodies can be joined with [`PhysicsPort::create_joint`].
    pub joints: bool,
}

/// What a ray hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    /// The body that was hit.
    pub body: BodyId,
    /// The distance from the ray origin to the hit, in metres.
    pub distance_m: f64,
    /// The hit position in world metres.
    pub point: DVec3,
    /// The unit surface normal at the hit.
    pub normal: Vec3,
}

/// What a swept shape hit first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapeHit {
    /// The body that was hit.
    pub body: BodyId,
    /// How far the shape travelled before touching, in metres.
    pub distance_m: f64,
    /// The unit surface normal of the thing hit, pointing back at the shape.
    pub normal: Vec3,
}

/// Two bodies that started touching during the last step, told once for each pair of their
/// colliders. They may be told again after they parted, not because they fell asleep.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactEvent {
    /// One of the bodies.
    pub first: BodyId,
    /// The other body.
    pub second: BodyId,
    /// The size of the impulse that separated them, in newton seconds.
    pub impulse_ns: f32,
}

/// What the core needs from a physics engine.
pub trait PhysicsPort: Send {
    /// What this engine can do.
    fn capabilities(&self) -> PhysicsCapabilities;

    /// Sets gravity as an acceleration in metres per second squared. What it is before this is
    /// called is up to the adapter.
    fn set_gravity(&mut self, gravity: Vec3);

    /// Makes every surface more or less slippery and bouncy than what it is made of, for
    /// the colliders there are and those still to come. Each keeps the friction and the
    /// restitution of its description, and this says what they come to. Surfaces with a
    /// number that is not finite are passed over. An engine whose bodies touch nothing has
    /// no use for it.
    fn set_surfaces(&mut self, surfaces: Surfaces) {
        let _ = surfaces;
    }

    /// Adds a body.
    fn create_body(&mut self, desc: BodyDesc) -> Result<BodyId, PhysicsError>;
    /// Removes a body with its colliders and its joints.
    fn remove_body(&mut self, body: BodyId) -> Result<(), PhysicsError>;
    /// How to work a shape out ahead of [`PhysicsPort::add_collider`], away
    /// from the world and on any thread. A big triangle mesh takes
    /// milliseconds to work out and next to nothing to add once it is.
    ///
    /// The maker gives back [`Shape::Ready`], or the shape as it was when
    /// there is nothing to gain or something is wrong with it; adding that
    /// says what. An adapter that works nothing out ahead leaves this alone.
    fn shape_maker(&self) -> ShapeMaker {
        Arc::new(|shape| shape)
    }
    /// How to send what the [`shape_maker`](PhysicsPort::shape_maker) makes to another copy of
    /// this program. An adapter that cannot leaves this alone, and its shapes are worked out
    /// where they are needed.
    fn shape_packer(&self) -> Option<ShapePacker> {
        None
    }
    /// Attaches a collider to a body. Where two touch, their friction and their restitution are
    /// halfway between those of the one and of the other ([`Surfaces::between`]). A mesh is for
    /// bodies that forces do not move; on one that they do, an adapter may refuse it.
    fn add_collider(
        &mut self,
        body: BodyId,
        collider: ColliderDesc,
    ) -> Result<ColliderId, PhysicsError>;
    /// Detaches a collider.
    fn remove_collider(&mut self, collider: ColliderId) -> Result<(), PhysicsError>;

    /// Joins two bodies. An adapter without the capability answers
    /// [`PhysicsError::Unsupported`].
    fn create_joint(&mut self, desc: JointDesc) -> Result<JointId, PhysicsError>;
    /// Lets two joined bodies go. A joint also goes when either of its
    /// bodies is removed.
    fn remove_joint(&mut self, joint: JointId) -> Result<(), PhysicsError>;

    /// Reads a body's position and velocity.
    fn body_state(&self, body: BodyId) -> Result<BodyState, PhysicsError>;
    /// Teleports a body.
    fn set_body_transform(
        &mut self,
        body: BodyId,
        transform: Transform,
    ) -> Result<(), PhysicsError>;
    /// Sets a body's linear velocity in metres per second and angular velocity
    /// in radians per second.
    fn set_body_velocity(
        &mut self,
        body: BodyId,
        linear: Vec3,
        angular: Vec3,
    ) -> Result<(), PhysicsError>;
    /// Applies a force in newtons at the centre of mass for the next step.
    fn apply_force(&mut self, body: BodyId, force: Vec3) -> Result<(), PhysicsError>;
    /// Applies a force in newtons at a point in world metres for the next
    /// step. A point away from the centre of mass also turns the body.
    fn apply_force_at_point(
        &mut self,
        body: BodyId,
        force: Vec3,
        point: DVec3,
    ) -> Result<(), PhysicsError>;
    /// Applies an instant change of momentum in newton seconds at the centre of mass.
    fn apply_impulse(&mut self, body: BodyId, impulse: Vec3) -> Result<(), PhysicsError>;
    /// Applies a turning force in newton metres for the next step.
    fn apply_torque(&mut self, body: BodyId, torque: Vec3) -> Result<(), PhysicsError>;

    /// The mass of a body and where it balances, from its colliders. The meshes of a static
    /// body may count for nothing: it does not move, and a large one takes long to weigh.
    fn body_mass(&self, body: BodyId) -> Result<MassProperties, PhysicsError>;

    /// Advances the world by `dt_seconds`.
    fn step(&mut self, dt_seconds: f32);
    /// Contacts that began during the last step.
    fn drain_contacts(&mut self) -> Vec<ContactEvent>;

    /// Finds the first thing a ray hits within `max_distance_m`. The direction
    /// need not be unit length. `ignore` skips one body, usually the caster.
    ///
    /// Rays and sweeps see everything as it was after the last step. A
    /// collider added, or a body moved, since then may or may not be seen
    /// before the next step: adapters differ, and callers must come out
    /// the same either way (decision 0030).
    fn raycast(
        &self,
        origin: DVec3,
        direction: Vec3,
        max_distance_m: f64,
        ignore: Option<BodyId>,
    ) -> Option<RayHit>;

    /// Sweeps a shape from a starting transform along a direction and finds
    /// the first thing it touches within `max_distance_m`. The direction need
    /// not be unit length. `ignore` skips one body, usually the mover. Sensors
    /// are never hit. Adapters without the capability return `None`.
    ///
    /// A shape that touches something from the start, or is across a triangle, may go away
    /// from it: it is hit, at 0 m, only when it goes further in.
    fn cast_shape(
        &self,
        shape: &Shape,
        from: Transform,
        direction: Vec3,
        max_distance_m: f64,
        ignore: Option<BodyId>,
    ) -> Option<ShapeHit>;

    /// Moves the physics origin, in world metres. Engines that compute in 32
    /// bits use it to stay accurate far from the world's zero.
    fn set_origin(&mut self, origin: DVec3);

    /// The number of live bodies.
    fn body_count(&self) -> usize;
}
