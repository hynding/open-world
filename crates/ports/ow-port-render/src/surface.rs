//! Meshes, textures and materials as plain data.

use crate::{RenderCapabilities, RenderError, TextureHandle};
use ow_math::Aabb;
use ow_math::Vec3;

/// A triangle mesh in its own local space.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MeshData {
    /// Vertex positions in metres.
    pub positions: Vec<[f32; 3]>,
    /// Unit normals, one per vertex. Empty means the renderer computes them.
    pub normals: Vec<[f32; 3]>,
    /// Texture coordinates, one per vertex. Empty means none.
    pub uvs: Vec<[f32; 2]>,
    /// Linear colours, one per vertex, each channel 0 to 1. Empty means none.
    pub colors: Vec<[f32; 4]>,
    /// Vertex indices, three per triangle, wound anticlockwise seen from outside.
    pub indices: Vec<u32>,
}

impl MeshData {
    /// The number of triangles.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// The box around every vertex, or `None` for a mesh with no vertices.
    pub fn bounds(&self) -> Option<Aabb> {
        Aabb::from_points(self.positions.iter().map(|p| Vec3::from_array(*p)))
    }

    /// Checks that the mesh is internally consistent, so adapters do not each
    /// have to repeat the checks.
    pub fn validate(&self) -> Result<(), RenderError> {
        let vertices = self.positions.len();
        let invalid = |why: String| Err(RenderError::InvalidData(why));
        if vertices == 0 {
            return invalid("mesh has no vertices".to_owned());
        }
        if !self.indices.len().is_multiple_of(3) {
            return invalid(format!(
                "index count {} is not a multiple of three",
                self.indices.len()
            ));
        }
        for (name, len) in [
            ("normals", self.normals.len()),
            ("uvs", self.uvs.len()),
            ("colors", self.colors.len()),
        ] {
            if len != 0 && len != vertices {
                return invalid(format!("{name} has {len} entries for {vertices} vertices"));
            }
        }
        if let Some(bad) = self.indices.iter().find(|i| **i as usize >= vertices) {
            return invalid(format!(
                "index {bad} is past the last vertex {}",
                vertices - 1
            ));
        }
        if self.positions.iter().flatten().any(|v| !v.is_finite()) {
            return invalid("a vertex position is not finite".to_owned());
        }
        Ok(())
    }
}

/// How the bytes of a texture are laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureFormat {
    /// Four bytes per pixel, colour stored with the sRGB curve.
    Rgba8Srgb,
    /// Four bytes per pixel, values stored linearly, for data such as normals.
    Rgba8Linear,
    /// Colour with the sRGB curve and no opacity in blocks of four by four pixels, 8 bytes
    /// each, from the top left row by row. Every smaller copy follows, each half as large as
    /// the one before, down to a single pixel. The sides are multiples of four.
    Blocks(BlockFormat),
}

/// How the pixels of a block of a picture are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockFormat {
    /// BC1, also called DXT1, which graphics cards of computers read.
    Bc1,
    /// ETC2 without its opacity, which those of phones and tablets read.
    Etc2,
}

impl BlockFormat {
    /// The number of bytes a block takes.
    pub const BLOCK_BYTES: usize = 8;

    /// How many bytes a picture of so many pixels takes with all its smaller copies.
    pub fn chain_bytes(width: u32, height: u32) -> u64 {
        let (mut width, mut height) = (u64::from(width), u64::from(height));
        let mut blocks = width.div_ceil(4) * height.div_ceil(4);
        while width > 1 || height > 1 {
            (width, height) = ((width / 2).max(1), (height / 2).max(1));
            blocks += width.div_ceil(4) * height.div_ceil(4);
        }
        blocks * Self::BLOCK_BYTES as u64
    }
}

/// The pixels of a picture, ready to upload.
#[derive(Debug, Clone, PartialEq)]
pub struct TextureData {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// The layout of `pixels`.
    pub format: TextureFormat,
    /// The pixels, row by row from the top, four bytes each, or their blocks.
    pub pixels: Vec<u8>,
    /// Repeat the texture outside 0 to 1 instead of clamping its edge.
    pub repeat: bool,
}

impl TextureData {
    /// Checks that the pixel buffer matches the stated size.
    pub fn validate(&self) -> Result<(), RenderError> {
        let expected = match self.format {
            TextureFormat::Blocks(_) => BlockFormat::chain_bytes(self.width, self.height),
            _ => u64::from(self.width) * u64::from(self.height) * 4,
        };
        if self.width == 0 || self.height == 0 {
            return Err(RenderError::InvalidData(
                "texture has zero width or height".to_owned(),
            ));
        }
        if matches!(self.format, TextureFormat::Blocks(_))
            && !(self.width.is_multiple_of(4) && self.height.is_multiple_of(4))
        {
            return Err(RenderError::InvalidData(format!(
                "a picture in blocks cannot be {}x{}",
                self.width, self.height
            )));
        }
        if self.pixels.len() as u64 != expected {
            return Err(RenderError::InvalidData(format!(
                "texture {}x{} needs {expected} bytes but has {}",
                self.width,
                self.height,
                self.pixels.len()
            )));
        }
        Ok(())
    }

    /// Refuses a picture in blocks that the renderer with these capabilities did not name.
    pub fn is_taken_by(&self, capabilities: &RenderCapabilities) -> Result<(), RenderError> {
        match self.format {
            TextureFormat::Blocks(format) if capabilities.block_pictures != Some(format) => Err(
                RenderError::Unsupported(format!("pictures in {format:?} blocks")),
            ),
            _ => Ok(()),
        }
    }

    /// How many bytes of graphics memory the picture takes, with its smaller copies.
    pub fn held_bytes(&self) -> u64 {
        match self.format {
            TextureFormat::Blocks(_) => self.pixels.len() as u64,
            // Those are a third of the whole one together.
            _ => self.pixels.len() as u64 * 4 / 3,
        }
    }
}

/// The most trains of ripples one material may have.
pub const MAX_RIPPLES: usize = 8;

/// One train of waves that crosses a surface and tilts it, without moving
/// it: how water is made to glint. The surface's texture coordinates say
/// where on it a point is, so it needs them.
///
/// At texture coordinates (u, v) and `t` seconds the surface rises along
/// the way the train travels by `steepness` times the cosine of
/// `phase_rad` + 2 pi (`turns[0]` u + `turns[1]` v - t / `period_s`),
/// in metres for each metre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ripple {
    /// Waves in one unit of each texture coordinate. The train travels the
    /// way these point. Whole numbers join up at the edges of a unit.
    pub turns: [f32; 2],
    /// The slope of the steepest part, in metres up for each metre along,
    /// 0 to 1.
    pub steepness: f32,
    /// The time from one crest to the next, in seconds, above 0.
    pub period_s: f32,
    /// Where in its cycle the train is at (0, 0) at time zero, in radians.
    pub phase_rad: f32,
}

/// The most trains of swell one material may have.
pub const MAX_SWELL: usize = 4;

/// One train of waves that crosses a surface and moves it up and down, as
/// far as [`crate::SeaDesc::swell_m`] says.
///
/// At texture coordinates (u, v) and `t` seconds the surface stands
/// `share` times the sea's `swell_m` times the sine of `phase_rad` + 2 pi
/// (`turns[0]` u + `turns[1]` v - t / `period_s`) over where it is made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swell {
    /// Waves in one unit of each texture coordinate. The train travels the
    /// way these point. Whole numbers join up at the edges of a unit.
    pub turns: [f32; 2],
    /// The height of a crest, in metres for each metre of the sea's
    /// `swell_m`, 0 to 1.
    pub share: f32,
    /// The time from one crest to the next, in seconds, above 0.
    pub period_s: f32,
    /// Where in its cycle the train is at (0, 0) at time zero, in radians.
    pub phase_rad: f32,
}

/// The fine pattern of ground seen from near, which no picture of it from
/// above can show: blades of grass where the base colour is greener than it
/// is red, and grains and clods of soil elsewhere.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grain {
    /// How many metres of the surface one unit of u and one of v are.
    pub metres_per_uv: [f32; 2],
    /// The most the pattern makes the base colour darker or lighter, as a
    /// share of it, 0 to 1.
    pub depth: f32,
    /// How far from the camera the pattern starts to be left out, and where
    /// it is gone, in metres.
    pub fades_m: [f32; 2],
    /// Where the surface is laid of slabs, if any of it is.
    pub slabs: Option<Slabs>,
    /// Where the surface is bare rock and earth, if any of it is.
    pub bluffs: Option<Bluffs>,
    /// Where the surface goes on under the sea, if any of it does.
    pub shallows: Option<Shallows>,
}

/// The part of a surface with [`Grain`] that lies under the sea: the waves over it gather the
/// sunlight into a net of bright lines that wanders over it, as strongly as
/// [`crate::SeaDesc::dapples`] says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shallows {
    /// The way up, along the world's axes, of length 1.
    pub up: [f32; 3],
    /// How high the place the mesh is measured from is, in metres over the sea without the
    /// tide of [`crate::SeaDesc::tide_m`].
    pub foot_m: f32,
    /// How many metres one unit of u and one of v are, and how far on the zeros of both are,
    /// in metres: for the net to go on from one mesh to the next. It repeats every
    /// [`Self::REPEAT_M`].
    pub metres_per_uv: [f32; 2],
    /// See [`Self::metres_per_uv`].
    pub from_m: [f32; 2],
}

impl Shallows {
    /// After how many metres to either side the net of light is the same again.
    pub const REPEAT_M: f32 = 32.0;
}

/// The part of a surface with [`Grain`] that is too steep for soil to lie on: layers of
/// rock and earth, one over another, with gullies the rain has cut down through them. Where
/// the mesh has colours, their opacity is how much of the light of day comes to the rock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bluffs {
    /// The way up, along the world's axes, of length 1.
    pub up: [f32; 3],
    /// How high the place the mesh is measured from is, in metres over what the layers are
    /// counted from: so that they go on from one mesh to the next.
    pub foot_m: f32,
    /// How steep the surface is where the layers begin to show, and where nothing else is
    /// seen, in metres up for each metre along.
    pub steep: [f32; 2],
    /// How far along the bluffs the zeros of u and v are, in metres: for what runs along them
    /// to go on from one mesh to the next.
    pub from_m: [f32; 2],
}

/// The part of a surface with [`Grain`] that is laid of slabs, with a dark
/// joint between one and the next: a pavement, which has cracks here and there and spots that
/// were trodden into it.
///
/// Where u is less than 0 the surface is a street of asphalt, and u and v say where on the plan a
/// place is: there are stones in it, cracks, lines of tar over older cracks and stains of oil,
/// and what is painted on it is worn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slabs {
    /// Slabs lie where u is at least this, which is above 0. There u goes along the pavement,
    /// and a joint is where what it is over this is a whole number of slabs.
    pub from_u: f32,
    /// How long a slab is along u, in metres, above 0.
    pub long_m: f32,
    /// Boards lie where u is at least twice `from_u`, one after another from there: how wide
    /// one is along u, in metres, above 0. They differ more in tone than slabs do.
    pub boards_m: f32,
}

/// The foam on a sea: whitecaps where it is deep, as many as [`crate::SeaDesc::white`] says,
/// and a net of foam that drifts about in the shallows. Such a sea is also the clearer the
/// shallower it is, down to nothing at its edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Foam {
    /// How much of the sea's foam lies here, 0 to 1.
    pub share: f32,
    /// How many metres of the surface one unit of u and one of v are.
    pub metres_per_uv: [f32; 2],
}

impl Foam {
    /// The depths a vertex colour's red of 0 and of 1 stand for, in metres, with the sea where
    /// its mesh is made: less than 0 is land the tide or a flood may cover. [`crate::SeaDesc::tide_m`] is
    /// added to it.
    pub const DEPTHS_M: [f32; 2] = [-6.0, 12.0];
}

/// How far a surface seen from near stands out or is set back from place to place: windows lie
/// deep in a wall, and bricks stand out from the mortar between them. The surface itself stays
/// flat; what is seen of it and how light falls on it are worked out for each pixel.
///
/// The red channel of [`MaterialDesc::roughness_texture`] says where each place lies, from 0 for
/// the deepest to 1 for what stands out the most.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Relief {
    /// How far a place at 1 stands before one at 0, in metres, above 0.
    pub deep_m: f32,
    /// What the picture says of places that lie on the surface itself, 0 to 1.
    pub level: f32,
    /// How far from the camera places start to be drawn without being moved aside by their
    /// depth, and from where on none is, in metres. Light still falls on them by it.
    pub moves_m: [f32; 2],
    /// How far from the camera light starts to fall on the surface as if it were flat, and from
    /// where on it does, in metres.
    pub fades_m: [f32; 2],
    /// The rooms behind the panes of the surface, if it has windows that are looked into.
    pub rooms: Option<Rooms>,
}

/// Rooms behind the windows of a wall, which no mesh has. What is seen of one through its pane
/// is worked out for each pixel, and moves as the eye does: its floor and ceiling, its walls and
/// what stands in it.
///
/// The picture of the wall is made of cells of one size, each a bay wide and a storey high with
/// one room behind it. The blue channel of [`MaterialDesc::roughness_texture`] says where a pane
/// is clear: 0 for the wall, a blind or a curtain, and from [`Rooms::CLEAR`] to 1 for a room that
/// is the better lit at night the more it is. That light has the colour of
/// [`MaterialDesc::emissive`]; what is not clear gives off what
/// [`MaterialDesc::emissive_texture`] says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rooms {
    /// How many cells the picture is wide and high, both above 0.
    pub cells: [f32; 2],
    /// How deep a room is, in metres, above 0.
    pub deep_m: f32,
    /// How far from the camera rooms start to be drawn as flat pictures of themselves, and from
    /// where on all are, in metres.
    pub fades_m: [f32; 2],
    /// The share of windows with a light that are dark on one building and lit on the next, so
    /// that two walls with one picture are not lit alike: 0 to 1.
    pub varies: f32,
}

impl Rooms {
    /// What the picture says where a pane is clear and the room behind it is dark at night.
    pub const CLEAR: f32 = 64.0 / 255.0;
}

/// What a surface is of, for what is seen of it from close by. Places on it are those of the
/// mesh before it is turned and stretched, in metres, so that a pattern stays on whoever wears it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Finish {
    /// Bare skin: pores, and blood that shows through in some places more than in others.
    Skin,
    /// Woven or knitted cloth, which hangs in creases.
    Cloth,
    /// Cloth of cotton in twill, paler where it is worn.
    Denim,
    /// Hair, whose strands run down along the surface from the mesh's Y axis.
    Hair,
    /// Painted metal under a clear coat. Where the alpha of a vertex colour is 0, as on tyres,
    /// there is no coat and no gloss; the surface is whole there too.
    Lacquer,
    /// Clear glass, which has to blend ([`MaterialDesc::alpha_blend`]). What it mirrors is as
    /// bright however clear it is, and at a shallow angle it mirrors nearly all.
    Glass,
}

/// A physically based surface, following the glTF material model.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialDesc {
    /// Base colour as linear red, green, blue and alpha, each 0 to 1.
    pub base_color: [f32; 4],
    /// An image multiplied into the base colour.
    pub base_color_texture: Option<TextureHandle>,
    /// 0 for a non-metal, 1 for a metal.
    pub metallic: f32,
    /// 0 for a mirror, 1 for fully rough.
    pub roughness: f32,
    /// An image whose green channel is multiplied into the roughness, at the
    /// same texture coordinates as the base colour's: windows are smoother
    /// than the wall they are in. Its values are linear. A renderer that
    /// cannot do this gives the whole surface its one roughness.
    pub roughness_texture: Option<TextureHandle>,
    /// Light the surface gives off, as linear red, green and blue.
    pub emissive: [f32; 3],
    /// An image multiplied into the light given off, at the same texture
    /// coordinates as the base colour's.
    pub emissive_texture: Option<TextureHandle>,
    /// Draw at full brightness, ignoring lights.
    pub unlit: bool,
    /// Draw both faces of each triangle.
    pub double_sided: bool,
    /// Blend with what is behind using the alpha channel.
    pub alpha_blend: bool,
    /// Leave out every place whose alpha is below this, 0 to 1: the gaps
    /// between leaves. What is left is drawn whole. 0 leaves out nothing. Not
    /// for a surface that blends. A renderer that cannot do this draws the
    /// gaps as well.
    pub alpha_cutoff: f32,
    /// Treats the surface as nearer the camera than it is when deciding
    /// what hides what, by this fraction of its distance. A thin thing lying
    /// on another surface, such as a road on the ground or a marking on a
    /// road, sets a small value such as 0.002 so it does not flicker or sink
    /// where the two surfaces nearly coincide. 0 for none; values are
    /// expected between 0 and 0.1.
    pub depth_bias_fraction: f32,
    /// Trains of waves that tilt the surface as they cross it, at most
    /// [`MAX_RIPPLES`]. Where they are too small to be made out they make
    /// the surface rougher instead. Time is [`crate::SeaDesc::seconds`]. A
    /// renderer that cannot do this leaves the surface flat.
    pub ripples: Vec<Ripple>,
    /// Trains of waves that lift the surface along its normals as they
    /// cross it, at most [`MAX_SWELL`]. A renderer that cannot do this
    /// leaves the surface where it is made.
    pub swell: Vec<Swell>,
    /// The most the swell may lift the surface where a vertex colour's
    /// alpha is 1, in metres, and in proportion where it is less: water
    /// gets shallow toward the shore. On a material with swell, that alpha
    /// says only this and the vertex colours are not drawn. A mesh without
    /// colours has this much room everywhere.
    pub swell_room_m: f32,
    /// How far from the camera the swell starts to be left out, and where
    /// it is gone, in metres.
    pub swell_fades_m: [f32; 2],
    /// The fine pattern of ground seen from near. A renderer that cannot do
    /// this, or that has a material with waves as well, leaves it out.
    pub grain: Option<Grain>,
    /// The foam of the sea, on a surface that has it. Only for a material with ripples, and
    /// a vertex colour's red says how deep it is, over [`Foam::DEPTHS_M`]. A renderer that
    /// cannot do this leaves it out.
    pub foam: Option<Foam>,
    /// The depth of the surface seen from near, which needs a [`Self::roughness_texture`]. A
    /// renderer that cannot do this, or that has a material with waves, grain or sway as well,
    /// draws the surface flat.
    pub relief: Option<Relief>,
    /// What the surface is of. A renderer that cannot tell, or that has a material with waves,
    /// grain, relief or sway as well, draws a plain surface of its colour and roughness.
    pub finish: Option<Finish>,
    /// How far a strong wind moves the surface where a vertex colour's alpha
    /// is 1, in metres, and in proportion where it is less: leaves sway and
    /// the foot of a trunk does not. That alpha then says only this. The
    /// wind is [`crate::SeaDesc::wind`]. 0 for what stands still. A renderer
    /// that cannot do this, or that has a material with waves as well, leaves
    /// the surface where it is made.
    pub sway_m: f32,
    /// How near the camera the surface may come and still be seen, in metres:
    /// what is nearer is left out, and thinned out from twice as far, so that
    /// a leaf before the lens does not fill the view. It is thinned out as well where it hides
    /// whom the camera follows ([`crate::CameraDesc::follows_m`]). 0 leaves out nothing. A
    /// renderer that cannot do this draws all of it.
    pub clear_within_m: f32,
    /// Drawn as if there were no fog, however far off it is: for the sun, the
    /// moon and the stars.
    pub beyond_fog: bool,
}

impl Default for MaterialDesc {
    fn default() -> Self {
        Self {
            base_color: [1.0, 1.0, 1.0, 1.0],
            base_color_texture: None,
            metallic: 0.0,
            roughness: 0.8,
            roughness_texture: None,
            emissive: [0.0, 0.0, 0.0],
            emissive_texture: None,
            unlit: false,
            double_sided: false,
            alpha_blend: false,
            alpha_cutoff: 0.0,
            depth_bias_fraction: 0.0,
            ripples: Vec::new(),
            swell: Vec::new(),
            swell_room_m: 0.0,
            swell_fades_m: [1_000.0, 2_000.0],
            grain: None,
            foam: None,
            relief: None,
            finish: None,
            sway_m: 0.0,
            clear_within_m: 0.0,
            beyond_fog: false,
        }
    }
}

impl MaterialDesc {
    /// A plain, rough, non-metal surface of one colour.
    pub fn colored(base_color: [f32; 4]) -> Self {
        Self {
            base_color,
            ..Self::default()
        }
    }

    /// Checks that the ripples and the swell are few enough, and that they,
    /// the grain, the relief and the sway make sense.
    pub fn validate(&self) -> Result<(), RenderError> {
        if self.ripples.len() > MAX_RIPPLES {
            return Err(RenderError::InvalidData(format!(
                "a material has {} trains of ripples and may have {MAX_RIPPLES}",
                self.ripples.len()
            )));
        }
        let sound = |ripple: &Ripple| {
            ripple.turns.iter().all(|turns| turns.is_finite())
                && (0.0..=1.0).contains(&ripple.steepness)
                && ripple.period_s.is_finite()
                && ripple.period_s > 0.0
                && ripple.phase_rad.is_finite()
        };
        if !self.ripples.iter().all(sound) {
            return Err(RenderError::InvalidData(
                "a train of ripples has a number that cannot be".to_owned(),
            ));
        }
        if self.swell.len() > MAX_SWELL {
            return Err(RenderError::InvalidData(format!(
                "a material has {} trains of swell and may have {MAX_SWELL}",
                self.swell.len()
            )));
        }
        let sound = |swell: &Swell| {
            swell.turns.iter().all(|turns| turns.is_finite())
                && (0.0..=1.0).contains(&swell.share)
                && swell.period_s.is_finite()
                && swell.period_s > 0.0
                && swell.phase_rad.is_finite()
        };
        let [from, to] = self.swell_fades_m;
        if !self.swell.iter().all(sound)
            || !self.swell_room_m.is_finite()
            || self.swell_room_m < 0.0
            || !(from.is_finite() && to.is_finite() && 0.0 <= from && from < to)
        {
            return Err(RenderError::InvalidData(
                "the swell of a material has a number that cannot be".to_owned(),
            ));
        }
        let is_sound = self.grain.is_none_or(|grain| {
            let [from, to] = grain.fades_m;
            let are_laid = grain.slabs.is_none_or(|slabs| {
                slabs.from_u.is_finite()
                    && [slabs.long_m, slabs.boards_m]
                        .iter()
                        .all(|metres| metres.is_finite() && *metres > 0.0)
            });
            let is_steep = grain.bluffs.is_none_or(|bluffs| {
                let length: f32 = bluffs.up.iter().map(|part| part * part).sum();
                let [from, to] = bluffs.steep;
                (length - 1.0).abs() < 1e-3
                    && bluffs.foot_m.is_finite()
                    && bluffs.from_m.iter().all(|metres| metres.is_finite())
                    && (from.is_finite() && to.is_finite() && 0.0 <= from && from < to)
            });
            let is_under = grain.shallows.is_none_or(|sea| {
                let length: f32 = sea.up.iter().map(|part| part * part).sum();
                (length - 1.0).abs() < 1e-3
                    && sea.foot_m.is_finite()
                    && sea.from_m.iter().all(|metres| metres.is_finite())
                    && sea
                        .metres_per_uv
                        .iter()
                        .all(|metres| metres.is_finite() && *metres > 0.0)
            });
            are_laid
                && is_steep
                && is_under
                && grain
                    .metres_per_uv
                    .iter()
                    .all(|metres| metres.is_finite() && *metres > 0.0)
                && (0.0..=1.0).contains(&grain.depth)
                && (from.is_finite() && to.is_finite() && 0.0 <= from && from < to)
        });
        if !is_sound {
            return Err(RenderError::InvalidData(
                "the grain of a material has a number that cannot be".to_owned(),
            ));
        }
        let goes_on =
            |[from, to]: &[f32; 2]| from.is_finite() && to.is_finite() && 0.0 <= *from && from < to;
        let is_sound = self.relief.is_none_or(|relief| {
            self.roughness_texture.is_some()
                && relief.deep_m.is_finite()
                && relief.deep_m > 0.0
                && (0.0..=1.0).contains(&relief.level)
                && [relief.moves_m, relief.fades_m].iter().all(goes_on)
                && relief.rooms.is_none_or(|rooms| {
                    let [across, down] = rooms.cells;
                    [across, down, rooms.deep_m]
                        .iter()
                        .all(|number| number.is_finite() && *number > 0.0)
                        && goes_on(&rooms.fades_m)
                        && (0.0..=1.0).contains(&rooms.varies)
                })
        });
        if !is_sound {
            return Err(RenderError::InvalidData(
                "the relief of a material has a number that cannot be, or no picture".to_owned(),
            ));
        }
        if self.finish == Some(Finish::Glass) && !self.alpha_blend {
            return Err(RenderError::InvalidData(
                "a material of clear glass does not blend".to_owned(),
            ));
        }
        if !(0.0..=1.0).contains(&self.alpha_cutoff) || self.alpha_blend && self.alpha_cutoff > 0.0
        {
            return Err(RenderError::InvalidData(
                "a material leaves out what no alpha is below, or blends as well".to_owned(),
            ));
        }
        let is_sound = self.foam.is_none_or(|foam| {
            (0.0..=1.0).contains(&foam.share)
                && foam
                    .metres_per_uv
                    .iter()
                    .all(|metres| metres.is_finite() && *metres > 0.0)
        });
        if !is_sound {
            return Err(RenderError::InvalidData(
                "the foam of a material has a number that cannot be".to_owned(),
            ));
        }
        if !self.sway_m.is_finite() || self.sway_m < 0.0 {
            return Err(RenderError::InvalidData(
                "a material sways by a distance that cannot be".to_owned(),
            ));
        }
        if !self.clear_within_m.is_finite() || self.clear_within_m < 0.0 {
            return Err(RenderError::InvalidData(
                "a material is clear within a distance that cannot be".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Fails unless a material can have this base colour, linear red, green, blue and alpha,
/// and this roughness: each a number from 0 to 1. For adapters, before they change one.
pub fn validate_look(base_color: [f32; 4], roughness: f32) -> Result<(), RenderError> {
    let is_share = |number: &f32| (0.0..=1.0).contains(number);
    if base_color.iter().all(is_share) && is_share(&roughness) {
        Ok(())
    } else {
        Err(RenderError::InvalidData(
            "the look of a material has a number that cannot be".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle() -> MeshData {
        MeshData {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 2.0, 0.0]],
            indices: vec![0, 1, 2],
            ..MeshData::default()
        }
    }

    #[test]
    fn a_simple_triangle_is_valid_and_bounded() {
        let mesh = triangle();
        assert_eq!(mesh.validate(), Ok(()));
        assert_eq!(mesh.triangle_count(), 1);
        assert_eq!(mesh.bounds().unwrap().max, Vec3::new(1.0, 2.0, 0.0));
    }

    #[test]
    fn inconsistent_meshes_are_rejected() {
        assert!(MeshData::default().validate().is_err());
        let mut bad_index = triangle();
        bad_index.indices = vec![0, 1, 3];
        assert!(bad_index.validate().is_err());
        let mut bad_count = triangle();
        bad_count.indices = vec![0, 1];
        assert!(bad_count.validate().is_err());
        let mut bad_normals = triangle();
        bad_normals.normals = vec![[0.0, 0.0, 1.0]];
        assert!(bad_normals.validate().is_err());
        let mut not_finite = triangle();
        not_finite.positions[0][1] = f32::NAN;
        assert!(not_finite.validate().is_err());
    }

    #[test]
    fn texture_size_must_match_its_pixels() {
        let good = TextureData {
            width: 2,
            height: 2,
            format: TextureFormat::Rgba8Srgb,
            pixels: vec![0; 16],
            repeat: false,
        };
        assert_eq!(good.validate(), Ok(()));
        assert!(
            TextureData {
                pixels: vec![0; 15],
                ..good.clone()
            }
            .validate()
            .is_err()
        );
        assert!(TextureData { width: 0, ..good }.validate().is_err());
    }

    #[test]
    fn a_picture_in_blocks_brings_its_smaller_copies() {
        // 8 by 8 pixels are 4 blocks; 4, 2 and 1 pixels are one each.
        assert_eq!(BlockFormat::chain_bytes(8, 8), 7 * 8);
        let blocks = |width: u32, bytes: usize| TextureData {
            width,
            height: 8,
            format: TextureFormat::Blocks(BlockFormat::Bc1),
            pixels: vec![0; bytes],
            repeat: false,
        };
        assert_eq!(blocks(8, 56).validate(), Ok(()));
        assert_eq!(blocks(8, 56).held_bytes(), 56);
        assert!(blocks(8, 32).validate().is_err());
        let whole = BlockFormat::chain_bytes(6, 8) as usize;
        assert!(blocks(6, whole).validate().is_err());
    }
}
