//! How a replicated entity should look, described without any renderer types.

use ow_math::Vec3;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// A simple solid the client can build without loading a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrimitiveShape {
    /// A box. Its size is the full length of each side.
    Cuboid,
    /// An ellipsoid. Its size is the full diameter along each axis.
    Sphere,
    /// A flat rectangle facing up. Its size is the X and Z length; Y is ignored.
    Plane,
}

/// A simple figure the client builds from a few solids, standing in for a
/// model that has not been made yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StandIn {
    /// A standing person. The size is shoulder width, height and depth; the
    /// origin is at the feet.
    Person,
    /// A car. The size is width, height and length; the origin is at the
    /// balance point, with the wheels reaching `ground_drop` below it.
    Car,
}

/// What to draw for an entity.
#[derive(Debug, Clone, PartialEq)]
pub enum Appearance {
    /// Nothing is drawn.
    Hidden,
    /// A simple coloured solid.
    Primitive {
        /// The solid to draw.
        shape: PrimitiveShape,
        /// Its size in metres along each local axis.
        size: Vec3,
        /// Its colour as linear red, green, blue and alpha, each 0 to 1.
        color: [f32; 4],
    },
    /// A figure built from a few solids.
    Figure {
        /// Which figure.
        kind: StandIn,
        /// Its overall size in metres along each local axis.
        size: Vec3,
        /// Its main colour as linear red, green, blue and alpha, each 0 to 1.
        color: [f32; 4],
        /// How far below the origin the figure reaches, in metres.
        ground_drop: f32,
    },
    /// A model from a content package, named by its asset path.
    Model {
        /// The asset path inside the package, for example `props/bench.glb`.
        asset: String,
    },
}

impl Appearance {
    pub(crate) fn write(&self, w: &mut ByteWriter) {
        match self {
            Self::Hidden => w.u8(0),
            Self::Primitive { shape, size, color } => {
                w.u8(1);
                w.u8(match shape {
                    PrimitiveShape::Cuboid => 0,
                    PrimitiveShape::Sphere => 1,
                    PrimitiveShape::Plane => 2,
                });
                for v in size.to_array().into_iter().chain(*color) {
                    w.f32(v);
                }
            }
            Self::Model { asset } => {
                w.u8(2);
                w.string(asset);
            }
            Self::Figure {
                kind,
                size,
                color,
                ground_drop,
            } => {
                w.u8(3);
                w.u8(match kind {
                    StandIn::Person => 0,
                    StandIn::Car => 1,
                });
                for v in size.to_array().into_iter().chain(*color) {
                    w.f32(v);
                }
                w.f32(*ground_drop);
            }
        }
    }

    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        match r.u8()? {
            0 => Ok(Self::Hidden),
            1 => {
                let shape = match r.u8()? {
                    0 => PrimitiveShape::Cuboid,
                    1 => PrimitiveShape::Sphere,
                    2 => PrimitiveShape::Plane,
                    other => return Err(WireError::UnknownTag(other)),
                };
                let size = Vec3::new(r.f32()?, r.f32()?, r.f32()?);
                let color = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
                Ok(Self::Primitive { shape, size, color })
            }
            2 => Ok(Self::Model {
                asset: r.string()?.to_owned(),
            }),
            3 => {
                let kind = match r.u8()? {
                    0 => StandIn::Person,
                    1 => StandIn::Car,
                    other => return Err(WireError::UnknownTag(other)),
                };
                let size = Vec3::new(r.f32()?, r.f32()?, r.f32()?);
                let color = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
                Ok(Self::Figure {
                    kind,
                    size,
                    color,
                    ground_drop: r.f32()?,
                })
            }
            other => Err(WireError::UnknownTag(other)),
        }
    }
}
