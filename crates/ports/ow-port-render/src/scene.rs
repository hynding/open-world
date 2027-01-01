//! Instances, lights, the camera and the environment.

use crate::{MaterialHandle, MeshHandle, RenderError, TextureHandle};
use ow_math::{DVec3, Transform, Vec3};

/// One placed copy of a mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct InstanceDesc {
    /// The mesh to draw.
    pub mesh: MeshHandle,
    /// The surface to draw it with.
    pub material: MaterialHandle,
    /// Where it is, in world metres.
    pub transform: Transform,
    /// Whether it blocks light.
    pub casts_shadows: bool,
    /// Whether it is drawn at all.
    pub visible: bool,
}

impl InstanceDesc {
    /// A visible, shadow-casting instance.
    pub fn new(mesh: MeshHandle, material: MaterialHandle, transform: Transform) -> Self {
        Self {
            mesh,
            material,
            transform,
            casts_shadows: true,
            visible: true,
        }
    }
}

/// The kind of a light and the numbers that go with it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LightKind {
    /// Parallel light from far away, such as the sun, shining along the
    /// light's forward direction.
    Directional {
        /// Illuminance on a surface facing the light, in lux. Full sun is about 100,000.
        illuminance_lux: f32,
    },
    /// Light spreading from a point in every direction.
    Point {
        /// Luminous power in lumens. A household bulb is about 800.
        power_lumens: f32,
        /// The distance in metres beyond which the light is ignored.
        range_m: f32,
    },
    /// A cone of light along the light's forward direction.
    Spot {
        /// Luminous power in lumens.
        power_lumens: f32,
        /// The distance in metres beyond which the light is ignored.
        range_m: f32,
        /// The half-angle of the cone in radians.
        outer_angle_rad: f32,
    },
}

/// A light in the scene.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightDesc {
    /// The kind of light and its strength.
    pub kind: LightKind,
    /// Linear red, green and blue, each 0 to 1.
    pub color: [f32; 3],
    /// Position and direction, in world metres. Light shines along local -Z.
    pub transform: Transform,
    /// How far from the camera the shadows this light casts are drawn, in
    /// metres. Zero, or anything that is not a positive number, is a light
    /// without shadows.
    pub shadows_to_m: f32,
    /// The picture the light shines through, if any. Only a renderer whose
    /// [`crate::RenderCapabilities::light_masks`] is true shows it, and only on
    /// a [`LightKind::Directional`] light.
    pub mask: Option<LightMask>,
}

/// A picture a directional light shines through, such as the clouds before the
/// sun. It lies across the light, its middle at the light's position, and
/// repeats without end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightMask {
    /// The picture. Its red is the share of the light that comes through. Its
    /// first column lies toward the light's local +X and its first row toward
    /// its local -Y.
    pub picture: TextureHandle,
    /// How far one picture reaches along the light's local X and Y, in metres.
    pub across_m: [f32; 2],
}

impl LightMask {
    /// Checks that the picture has a size.
    pub fn validate(&self) -> Result<(), RenderError> {
        if self.across_m.iter().all(|m| m.is_finite() && *m > 0.0) {
            Ok(())
        } else {
            Err(RenderError::InvalidData(
                "a light mask without a size".to_owned(),
            ))
        }
    }
}

/// How the camera maps the scene onto the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Projection {
    /// A perspective view.
    Perspective {
        /// The full vertical field of view in radians.
        fov_y_rad: f32,
        /// The nearest distance drawn, in metres.
        near_m: f32,
        /// The farthest distance drawn, in metres.
        far_m: f32,
    },
}

/// The camera the scene is drawn from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraDesc {
    /// Position and direction, in world metres. The camera looks along local -Z.
    pub transform: Transform,
    /// The projection.
    pub projection: Projection,
    /// How sensitive the camera is to light, as an exposure value at ISO 100.
    /// About 15 suits full sun, 12 an overcast day and 7 a lit room.
    pub exposure_ev100: f32,
    /// What is sharp, if not all of it is. A renderer that cannot blur draws all of it sharp.
    pub focus: Option<Focus>,
    /// How far ahead somebody stands whom the camera looks at the head of, in metres, or `None`
    /// where it follows nobody. What is nearer than them and has a
    /// [`crate::MaterialDesc::clear_within_m`] is thinned out where it would hide them.
    pub follows_m: Option<f32>,
}

/// What a camera's lens is set to, so that things nearer and farther off are blurred.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Focus {
    /// How far off what is sharp is, in metres.
    pub at_m: f32,
    /// How wide a point far behind it becomes, as a share of the picture's height, 0 to 1.
    pub spot: f32,
}

impl CameraDesc {
    /// The exposure value that suits a scene lit by full sun.
    pub const SUNLIGHT_EV100: f32 = 15.0;
}

impl Default for CameraDesc {
    fn default() -> Self {
        Self {
            transform: Transform::IDENTITY,
            projection: Projection::Perspective {
                fov_y_rad: 60.0_f32.to_radians(),
                near_m: 0.1,
                far_m: 100_000.0,
            },
            exposure_ev100: Self::SUNLIGHT_EV100,
            focus: None,
            follows_m: None,
        }
    }
}

/// How the sea and the air over it are at the moment drawn: what the trains
/// of waves on every material, and what sways, read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeaDesc {
    /// The time the waves are drawn at, in seconds. It may start anywhere
    /// and need not run evenly.
    pub seconds: f64,
    /// The height of the swell, trough to crest, in metres.
    pub swell_m: f32,
    /// How steep the ripples are against what their materials say: 1 for
    /// the same.
    pub ripple_scale: f32,
    /// The share of the open sea that is white with breaking crests, 0 to 1: see
    /// [`crate::MaterialDesc::foam`].
    pub white: f32,
    /// How far the tide has the sea over where the meshes of its surface are made, in metres:
    /// so much deeper it is there than they say.
    pub tide_m: f32,
    /// How much brighter and darker the waves make the light on the floor of the sea, 0 for
    /// none to 1 for all that a clear sun high in the sky does: see [`crate::Shallows`].
    pub dapples: f32,
    /// How strong the rip currents are, 0 for none to 1: where a vertex colour's green of a
    /// surface with [`crate::MaterialDesc::foam`] is less than 1, one of them runs out to sea
    /// through the surf. Its water is sandy and breaks less than that beside it.
    pub rips: f32,
    /// The way the wind blows over the land, along the world's axes, in
    /// metres per second: what [`crate::MaterialDesc::sway_m`] goes by.
    pub wind: Vec3,
}

impl Default for SeaDesc {
    fn default() -> Self {
        Self {
            seconds: 0.0,
            swell_m: 0.0,
            ripple_scale: 1.0,
            white: 0.0,
            tide_m: 0.0,
            dapples: 0.0,
            rips: 0.0,
            wind: Vec3::ZERO,
        }
    }
}

/// The most plumes of hot air a renderer is told of at once.
pub const MAX_PLUMES: usize = 4;

/// Hot air that rises over a fire: what is seen through it trembles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plume {
    /// Where it begins and where nothing of it is left, in world metres.
    pub foot: DVec3,
    /// See [`Plume::foot`].
    pub top: DVec3,
    /// How far it reaches from its middle at its foot, in metres; it grows wider upwards. 0 is
    /// no plume.
    pub wide_m: f32,
}

impl Plume {
    /// No plume at all.
    pub const NONE: Self = Self {
        foot: DVec3::ZERO,
        top: DVec3::ZERO,
        wide_m: 0.0,
    };

    /// Whether there is anything of it to draw.
    pub fn is_there(&self) -> bool {
        self.wide_m > 0.0
            && self.wide_m.is_finite()
            && self.foot.is_finite()
            && self.top.is_finite()
            && self.foot.distance(self.top) > 0.0
    }
}

/// Hot air close over the ground, which bends the light that comes through it from far off:
/// what is seen near the horizon wavers, and distant ground shows the sky as water would.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shimmer {
    /// How much things waver, 0 to 1.
    pub wavers: f32,
    /// How much of the sky distant ground shows, 0 to 1.
    pub mirrors: f32,
    /// The way up, along the world's axes, of length 1.
    pub up: Vec3,
    /// The time the air is drawn at, in seconds. It may start anywhere and run any way.
    pub seconds: f32,
    /// The hot air over fires. Those that are there come first, the nearest before the others.
    pub plumes: [Plume; MAX_PLUMES],
}

impl Shimmer {
    /// Whether there is anything of it to draw.
    pub fn is_seen(&self) -> bool {
        self.up.is_finite() && (self.wavers > 0.0 || self.plumes[0].is_there())
    }
}

/// Everything around the scene that is not an object.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvironmentDesc {
    /// The colour drawn where there is nothing, as linear red, green and blue.
    pub clear_color: [f32; 3],
    /// The colour of light arriving from every direction.
    pub ambient_color: [f32; 3],
    /// The strength of ambient light, in lux.
    pub ambient_lux: f32,
    /// From where more of it comes than from elsewhere, along the world's axes: a surface that
    /// faces the way this points gets one more than its length times as much as one that stands
    /// across it, and one that faces away so much less. Shorter than 1.
    pub ambient_from: Vec3,
    /// The colour of it on what faces down, beside that on what faces up, channel by channel:
    /// the ground throws back other colours than the sky.
    pub ambient_below: [f32; 3],
    /// How much less of it gets into corners and under things than onto what is open, from 0
    /// for none to 1. A renderer that cannot tell where corners are leaves it out.
    pub corner_shade: f32,
    /// The colour distant objects fade towards.
    pub fog_color: [f32; 3],
    /// The distance in metres at which fog hides half of an object. `None` turns fog off.
    pub fog_half_distance_m: Option<f32>,
    /// The hot air over the ground, if there is any. A renderer that cannot bend light leaves
    /// it out.
    pub shimmer: Option<Shimmer>,
}

impl Default for EnvironmentDesc {
    fn default() -> Self {
        Self {
            clear_color: [0.45, 0.65, 0.9],
            ambient_color: [1.0, 1.0, 1.0],
            ambient_lux: 8_000.0,
            ambient_from: Vec3::ZERO,
            ambient_below: [1.0; 3],
            corner_shade: 0.0,
            fog_color: [0.7, 0.8, 0.9],
            fog_half_distance_m: None,
            shimmer: None,
        }
    }
}
