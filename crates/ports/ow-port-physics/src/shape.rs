//! Collision shapes.

use crate::PhysicsError;
use ow_math::{Quat, Vec3};
use std::any::Any;
use std::fmt;
use std::sync::Arc;

/// A shape already worked out by the adapter that will collide with it.
///
/// What is inside is the adapter's own and nobody else looks at it.
#[derive(Clone)]
pub struct ReadyShape(Arc<dyn Any + Send + Sync>);

impl ReadyShape {
    /// Wraps what an adapter worked out.
    pub fn new<T: Any + Send + Sync>(inner: T) -> Self {
        Self(Arc::new(inner))
    }

    /// What the adapter worked out, or `None` when it was another adapter
    /// that did.
    pub fn get<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.0.downcast_ref()
    }
}

impl fmt::Debug for ReadyShape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReadyShape")
    }
}

impl PartialEq for ReadyShape {
    /// Two are equal when they are the same one.
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// Works a shape out ahead of adding it to the world. It can be sent to
/// another thread and holds nothing of the world.
pub type ShapeMaker = Arc<dyn Fn(Shape) -> Shape + Send + Sync>;

/// Turns what a [`ShapeMaker`] made into bytes and back, so that another copy of the same
/// program, which shares nothing with this one, can do the working out. The bytes are no format
/// to keep: both ends are always the same build.
#[derive(Debug, Clone, Copy)]
pub struct ShapePacker {
    /// The bytes of a shape, or `None` for one that is not worth it or that another adapter made.
    pub pack: fn(&Shape) -> Option<Vec<u8>>,
    /// The shape that some bytes are of, or `None` when they are of none.
    pub unpack: fn(&[u8]) -> Option<Shape>,
}

/// The geometry of a collider, in the body's local space.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// A sphere of the given radius in metres.
    Sphere {
        /// Radius in metres.
        radius_m: f32,
    },
    /// A box given by half its size along each axis, in metres.
    Cuboid {
        /// Half the length of each side, in metres.
        half_extents_m: Vec3,
    },
    /// A cylinder with rounded ends standing along local Y.
    Capsule {
        /// Half the distance between the centres of the two end spheres, in metres.
        half_height_m: f32,
        /// Radius in metres.
        radius_m: f32,
    },
    /// A triangle mesh, for static geometry such as buildings. The front of a triangle is the
    /// side from which its corners go round against the clock. It carries what lies on its
    /// front; what comes at its back may go through. Rays and sweeps meet both sides.
    TriangleMesh {
        /// Vertex positions in metres.
        vertices: Vec<[f32; 3]>,
        /// Vertex indices, three per triangle.
        indices: Vec<u32>,
    },
    /// A grid of heights, for terrain. The grid spans `size_m` on X and Z,
    /// centred on the collider origin.
    HeightField {
        /// Heights in metres, `rows` by `columns`, row by row along Z.
        heights_m: Vec<f32>,
        /// The number of samples along Z.
        rows: u32,
        /// The number of samples along X.
        columns: u32,
        /// The full extent on X and Z, in metres.
        size_m: [f32; 2],
    },
    /// Any of the others, worked out ahead by the adapter's
    /// [`shape_maker`](crate::PhysicsPort::shape_maker). It is for adding to
    /// a body only, and cannot be swept through the world.
    Ready(ReadyShape),
}

/// A collider to attach to a body.
#[derive(Debug, Clone, PartialEq)]
pub struct ColliderDesc {
    /// The geometry.
    pub shape: Shape,
    /// The collider's offset from the body origin, in metres.
    pub offset_m: Vec3,
    /// The collider's rotation relative to the body.
    pub rotation: Quat,
    /// Mass per volume in kilograms per cubic metre. Water is 1000.
    pub density_kg_m3: f32,
    /// Resistance to sliding, 0 for ice to about 1 for rubber.
    pub friction: f32,
    /// Bounciness, 0 for none to 1 for a perfect bounce.
    pub restitution: f32,
    /// Report overlaps but do not push anything.
    pub sensor: bool,
}

impl ColliderDesc {
    /// A solid collider of the given shape with ordinary friction and no bounce.
    pub fn new(shape: Shape) -> Self {
        Self {
            shape,
            offset_m: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            density_kg_m3: 1000.0,
            friction: 0.7,
            restitution: 0.0,
            sensor: false,
        }
    }

    /// Refuses a description that holds a number that is not finite, besides those of its
    /// shape. Every adapter asks this before it makes a collider.
    pub fn check(&self) -> Result<(), PhysicsError> {
        let is_usable = self.offset_m.is_finite()
            && self.density_kg_m3.is_finite()
            && self.friction.is_finite()
            && self.restitution.is_finite();
        if is_usable {
            return Ok(());
        }
        Err(PhysicsError::InvalidData(
            "a collider description holds a number that is not finite".to_owned(),
        ))
    }
}

/// How all surfaces of a world differ from what they are made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surfaces {
    /// The share of its usual friction each surface has, 0 or more.
    pub grip: f32,
    /// How far each surface is on the way from its usual bounce to keeping all the speed of
    /// a hit, 0 to 1.
    pub bounce: f32,
}

impl Default for Surfaces {
    fn default() -> Self {
        Self {
            grip: 1.0,
            bounce: 0.0,
        }
    }
}

impl Surfaces {
    /// These surfaces if they can be, with what is out of bounds brought into them. `None`
    /// if a number is not finite.
    pub fn usable(self) -> Option<Self> {
        (self.grip.is_finite() && self.bounce.is_finite()).then(|| Self {
            grip: self.grip.max(0.0),
            bounce: self.bounce.clamp(0.0, 1.0),
        })
    }

    /// The friction of a collider made with `usual`.
    pub fn friction(&self, usual: f32) -> f32 {
        usual.max(0.0) * self.grip
    }

    /// The restitution of a collider made with `usual`.
    pub fn restitution(&self, usual: f32) -> f32 {
        let usual = usual.clamp(0.0, 1.0);
        usual + (1.0 - usual) * self.bounce
    }

    /// The friction, or the restitution, where two surfaces touch: halfway between theirs.
    /// Engines differ in what they do of themselves, and an adapter asks for this.
    pub fn between(one: f32, other: f32) -> f32 {
        f32::midpoint(one, other)
    }
}
