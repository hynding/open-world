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
    /// A light aeroplane. The size is wing span, height and length; the
    /// origin is at the balance point, with the wheels reaching
    /// `ground_drop` below it.
    Plane,
    /// An open boat. The size is width, height and length; the origin is
    /// at the waterline amidships, with the keel `ground_drop` below it.
    Boat,
    /// A motorcycle with its rider. The size is width, height and length;
    /// the origin is on the ground between the wheels.
    Bike,
    /// A person lying flat in the air, arms and legs spread, as in freefall
    /// or a wingsuit. The size is arm span, body depth and height head to
    /// toe; the origin is at the middle of the body and -Z is head first.
    Flier,
    /// A person hanging under an open parachute. The size is shoulder
    /// width, the person's height and depth; the origin is at the feet and
    /// the canopy is above.
    Parachutist,
    /// A standing person with a jetpack on their back. The size is as for
    /// a person.
    Jetpacker,
    /// A bird in flight, wings spread. The size is wing span, the body's
    /// height and length beak to tail; the origin is under the belly and
    /// -Z is beak first.
    Bird,
    /// A dolphin. The size is width, height with the fin and length; the
    /// origin is under the belly amidships and -Z is nose first.
    Dolphin,
    /// A small submersible. The size is width, height and length; the
    /// origin is at the middle of the hull.
    Submersible,
    /// A dog on its four legs. The size is width, height to the top of
    /// the head and length nose to tail; the origin is on the ground
    /// under its middle and -Z is nose first.
    Dog,
    /// A person standing on a surfboard. The size is the board's width,
    /// the height of board and person, and the board's length; the
    /// origin is under the middle of the board and -Z is nose first.
    Surfer,
    /// A traffic light on its post. The size is the head's width, the
    /// height of it all and the head's depth; -Z faces the drivers it is
    /// for. The colour is that of the lamp that is lit, and which lamp
    /// that is follows from it: red at the top, green at the bottom. A
    /// dark colour is a light with no power.
    TrafficLight,
    /// The trunk of a person whose limbs are drawn apart from it, as when
    /// they lie where they fell. The size is width, height and depth; the
    /// origin is at its middle, Y is towards the head and -Z is the chest.
    Torso,
    /// A person's head on its own, with a face on the -Z side. The size is
    /// width, height and depth; the origin is at its middle.
    Head,
    /// A deer on its four legs. The size is width, height to the top of
    /// the head and length; the origin is on the ground under its middle
    /// and -Z is nose first.
    Deer,
    /// A coyote, measured as a deer is.
    Coyote,
    /// A standing person with an arm out in a blow, measured as a person is.
    Striking,
    /// A standing person with their arms up before their face.
    Guarding,
    /// A city bus with its doors on the right. The size and the origin are as
    /// for a car.
    Bus,
    /// A rabbit sitting on the ground, measured as a deer is.
    Rabbit,
}

impl StandIn {
    /// Every figure, in the order of their codes on the wire.
    pub const ALL: [Self; 22] = [
        Self::Person,
        Self::Car,
        Self::Plane,
        Self::Boat,
        Self::Bike,
        Self::Flier,
        Self::Parachutist,
        Self::Jetpacker,
        Self::Bird,
        Self::Dolphin,
        Self::Submersible,
        Self::Dog,
        Self::Surfer,
        Self::TrafficLight,
        Self::Torso,
        Self::Head,
        Self::Deer,
        Self::Coyote,
        Self::Striking,
        Self::Guarding,
        Self::Bus,
        Self::Rabbit,
    ];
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
                w.u8(StandIn::ALL
                    .iter()
                    .position(|figure| figure == kind)
                    .unwrap_or(0) as u8);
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
                let code = r.u8()?;
                let kind = *StandIn::ALL
                    .get(usize::from(code))
                    .ok_or(WireError::UnknownTag(code))?;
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
