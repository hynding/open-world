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
            other => Err(WireError::UnknownTag(other)),
        }
    }
}
