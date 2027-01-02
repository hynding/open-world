//! Turning a built tile into triangles.

use crate::billboard::add_billboards;
use crate::court::{add_over_ways, covered, is_seam, rings_of};
use crate::covering::{Covering, Eaves, Skin};
use crate::entrance::{Doorway, OpenDoors, add_entrances, add_roof_machines, add_steps, pads_on};
use crate::escalator::{add_escalators, moving_steps};
use crate::facade::{BARE_WALL_UV, Piece, WallWindows};
use crate::glass::{HOLLOW_M, Pane, Walls, add_hollow, add_splinters_in};
use crate::grounds::add_grounds;
use crate::hillside::{add_deck_doors, add_foundation, add_stilts};
use crate::home::{Around, add_home};
use crate::ladder::{add_ladders, is_pier};
use crate::leaves::SOLID_UV;
use crate::pads::add_pads;
use crate::paint::PAINT_FROM_LEVEL;
use crate::piles::pile_is_lost;
use crate::rebuilding::add_house_sites;
use crate::roof::{Wings, add_slopes};
use crate::room::{ASIDE_M, Behind, DEEP_M};
use crate::ruin::{add_bays, add_fallen, clear_ruins, is_fallen};
use crate::shopfront::{add_shopfronts, broken_windows};
use crate::solar_tables::add_solar_tables;
use crate::species::Habit;
use crate::steps::add_flights;
use crate::sun_roof::{add_frames, is_sun_roof, piles_of};
use crate::tree::add_near_tree;
use crate::trim::add_balconies;
use crate::wings::add_wings;
use crate::{Building, BuiltTile, GeoPoint, Place, Road, RoadKind, Roof, Tree};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::polygon::{holds_origin, signed_area_m2, triangulate};
use ow_math::{DVec3, Vec3, hypot, length_2d};
use ow_props::Solid;
use std::collections::BTreeSet;
use std::ops::Range;

/// How far a road surface is drawn above the baked ground height, in
/// metres, so that it is not level with the ground it lies on.
pub const ROAD_LIFT_M: f64 = 0.08;
/// The stones a track lies in, as sRGB.
pub(crate) const BALLAST_COLOR: [u8; 3] = [96, 84, 76];
/// The sharpest a road corner is widened to keep its width, as a multiple
/// of the half width. Sharper corners are cut off instead of spiking.
const MAX_MITER: f64 = 2.5;
/// The width of a door, in metres.
pub const DOOR_WIDTH_M: f64 = 1.6;
/// The height of a door, in metres.
pub const DOOR_HEIGHT_M: f64 = 2.3;
/// The height of the room behind a door, floor to ceiling, in metres.
pub const ROOM_HEIGHT_M: f64 = 3.0;
/// The least wall left on each side of a door, in metres.
const DOOR_MARGIN_M: f64 = 0.3;
/// The narrowest a door is made to fit a short wall, in metres.
const NARROWEST_DOOR_M: f64 = 0.8;
/// How far the inside face of a wall stands in from the outside face, in metres.
pub(crate) const WALL_THICKNESS_M: f64 = 0.12;
/// How far the floor of a room is drawn above the height at its door, in metres.
pub(crate) const FLOOR_LIFT_M: f64 = 0.06;
/// The colour of the inside of a wall, as sRGB.
pub(crate) const INSIDE_WALL: [u8; 3] = [226, 221, 210];
/// The colour of a floor, as sRGB.
pub(crate) const FLOOR: [u8; 3] = [150, 122, 92];
/// The colour of a ceiling, as sRGB.
pub(crate) const CEILING: [u8; 3] = [236, 236, 232];
/// How many sections a building's outline is divided into for damage:
/// each is a thirty-second of the way round, counted from the first
/// corner in the order the corners are stored.
pub const WALL_SECTIONS: u32 = 32;
/// The section of a building's record that says its front door stands open, so
/// that people can walk in: the one after its sections of wall.
pub const OPEN_DOOR: u32 = WALL_SECTIONS;
/// The first of two sections of a building's record that say the windows of
/// its shop are broken, the left one and the right one: after its front door
/// and the three bits of that one's steps.
pub const SHOP_GLASS: u32 = OPEN_DOOR + 4;
/// The most steps down from the door of a shop, and how far under its floor
/// the highest is, so that it is not seen where the ground is level, in
/// metres.
const MOST_SHOP_STEPS: u32 = 8;
const STEPS_UNDER_FLOOR_M: f64 = 0.02;
/// How much higher an open front door is for each step that the three bits
/// after [`OPEN_DOOR`] name, in metres: a house on a slope has its floor above
/// the ground under it.
pub const DOOR_STEP_M: f64 = 0.17;
/// The first of three bits of a building's record that say how many metres less deep than others
/// the rooms behind its open front door are: after the windows of its shop. Where the ground
/// climbs behind the door it would come up through a deeper floor.
pub const LESS_DEEP: u32 = SHOP_GLASS + 2;
/// The most those three bits can say.
pub(crate) const MOST_LESS_DEEP: u32 = 7;
/// The bit of a building's record that says its open front door is eight steps higher than the
/// three bits after [`OPEN_DOOR`] name.
pub const EIGHT_STEPS_UP: u32 = LESS_DEEP + 3;
/// The width of the hole a knocked-out wall section leaves, in metres.
const BREACH_WIDTH_M: f64 = 3.0;
/// The height of the hole a knocked-out wall section leaves, in metres.
const BREACH_HEIGHT_M: f64 = 2.4;
/// The least wall left between a hole and the wall's corners, in metres.
const BREACH_MARGIN_M: f64 = 0.2;
/// The narrowest hole a short wall is given, in metres.
const NARROWEST_BREACH_M: f64 = 0.8;
/// The least wall left over a hole, in metres.
const BREACH_UNDER_EAVES_M: f64 = 0.3;
/// How far apart the piles under a deck are, in metres.
const PILES_APART_M: f64 = 6.0;
/// The most piles one deck has. A larger one has them further apart.
const MOST_PILES: f64 = 1_200.0;
/// How thick a pile is at most, in metres, and as a share of its length:
/// short ones, such as the posts under a roof, are slimmer.
const PILE_M: (f64, f64) = (0.45, 0.07);
/// How far in from the edge of the deck the piles are at least, in metres.
const PILE_INSET_M: f64 = 0.6;
/// Two sides of a deck that differ by less than this are as long, in metres.
const AS_LONG_M: f64 = 0.2;
/// How bright piles are beside the edge of what they carry, 0 to 1.
const PILE_SHADE: f32 = 0.5;
/// The number of sides of a tree's crown.
const CROWN_SIDES: usize = 6;
/// A day of the year on which every tree is in leaf.
const MIDSUMMER_DAY: f64 = 200.0;
/// The number of sides of a tree's trunk.
const TRUNK_SIDES: usize = 3;
/// A trunk's radius at the foot as a share of the tree's height.
pub(crate) const TRUNK_RADIUS_SHARE: f64 = 0.025;
/// The thinnest a trunk is drawn, as a radius in metres.
pub(crate) const LEAST_TRUNK_RADIUS_M: f64 = 0.12;
/// How thick the trunk of a sapling is instead, as a share of its height.
const SAPLING_TRUNK_SHARE: f64 = 0.05;
/// How much of a felled tree's trunk is left standing, in metres.
const STUMP_HEIGHT_M: f64 = 0.4;
/// How high a tree is whose top moves in the wind as far as anything does, in metres.
const SWAYS_MOST_FROM_M: f64 = 18.0;
/// The colour of burnt wood.
pub(crate) const CHARRED_COLOR: [u8; 3] = [24, 22, 20];
/// The colour of flame.
pub(crate) const FLAME_COLOR: [u8; 3] = [255, 120, 20];
/// How many times brighter than a sunlit white surface flame is drawn.
pub(crate) const FLAME_GLOW: f32 = 6.0;

/// Triangles for part of a built tile.
///
/// Positions are metres relative to `center`, in the Earth-centred frame's
/// orientation, so the mesh is placed by translation alone. Colour is
/// carried on the vertices, so one plain material draws the whole mesh.
/// Faces are flat: the triangles of one wall or one flat roof share their
/// corners, and no vertex is shared between faces that meet at an edge.
/// Roads and trees share vertices along their length and around their
/// crowns, to keep their meshes small.
#[derive(Debug, Clone, PartialEq)]
pub struct BuiltMesh {
    /// The point the positions are relative to, in Earth-centred metres.
    pub center: DVec3,
    /// Vertex positions relative to `center`, in metres.
    pub positions: Vec<[f32; 3]>,
    /// Unit normals, one per vertex.
    pub normals: Vec<[f32; 3]>,
    /// Linear colours, one per vertex. Of trees and hedges the alpha says how freely it
    /// moves in the wind, 0 to 1; of everything else it is 1.
    pub colors: Vec<[f32; 4]>,
    /// Texture coordinates in the pictures of
    /// [`facade_pictures`](crate::facade_pictures), one per vertex, or none
    /// at all for a mesh with no walls.
    pub uvs: Vec<[f32; 2]>,
    /// Triangles as triples of vertex indices, counter-clockwise from outside.
    pub indices: Vec<u32>,
}

impl BuiltMesh {
    /// A mesh about a place in Earth-centred metres with nothing in it yet.
    pub(crate) fn around(center: DVec3) -> Self {
        Self {
            center,
            positions: Vec::new(),
            normals: Vec::new(),
            colors: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// A mesh of a tile with nothing in it yet.
    pub fn new(tile: &BuiltTile) -> Self {
        Self {
            center: tile.id.bounds().center().to_ecef(),
            positions: Vec::new(),
            normals: Vec::new(),
            colors: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// True when there is nothing to draw.
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// Adds another mesh of the same tile, one with walls to one with walls and one without to
    /// one without.
    pub fn append(&mut self, other: Self) {
        let first = u32::try_from(self.positions.len()).unwrap_or(u32::MAX);
        self.positions.extend(other.positions);
        self.normals.extend(other.normals);
        self.colors.extend(other.colors);
        self.uvs.extend(other.uvs);
        let indices = other.indices.into_iter();
        self.indices
            .extend(indices.map(|index| index.saturating_add(first)));
    }

    /// The number of triangles.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub(crate) fn triangle(&mut self, corners: [DVec3; 3], color: [f32; 4]) {
        let [a, b, c] = corners;
        let Some(normal) = (b - a).cross(c - a).try_normalize() else {
            // A triangle with no area draws nothing.
            return;
        };
        let normal = normal.as_vec3().to_array();
        for corner in corners {
            let Ok(index) = u32::try_from(self.positions.len()) else {
                return;
            };
            self.positions
                .push((corner - self.center).as_vec3().to_array());
            self.normals.push(normal);
            self.colors.push(color);
            self.indices.push(index);
        }
    }

    /// Adds one vertex that triangles may share, and returns its index.
    /// `None` when the mesh is full.
    pub(crate) fn vertex(
        &mut self,
        position: DVec3,
        normal: DVec3,
        color: [f32; 4],
    ) -> Option<u32> {
        let index = u32::try_from(self.positions.len()).ok()?;
        self.positions
            .push((position - self.center).as_vec3().to_array());
        self.normals
            .push(normal.normalize_or(DVec3::Y).as_vec3().to_array());
        self.colors.push(color);
        Some(index)
    }

    /// Gives every vertex that has no texture coordinates yet those of
    /// bare wall.
    pub(crate) fn bare_from_here(&mut self) {
        self.uvs.resize(self.positions.len(), BARE_WALL_UV);
    }

    /// A flat four-cornered piece of a wall, with the texture coordinates of
    /// each corner.
    pub(crate) fn wall_quad(
        &mut self,
        corners: [DVec3; 4],
        uvs: Option<[[f32; 2]; 4]>,
        color: [f32; 4],
    ) {
        self.bare_from_here();
        let before = self.positions.len();
        self.quad(corners, color);
        if let Some(uvs) = uvs
            && self.positions.len() == before + uvs.len()
        {
            self.uvs.extend(uvs);
        }
        self.bare_from_here();
    }

    /// A piece of a wall with the windows `on` it, if it has any. `at` gives
    /// the place a distance along the wall and a height above its foot, in
    /// metres.
    pub(crate) fn windowed_wall(
        &mut self,
        on: Option<WallWindows>,
        at: &dyn Fn(f64, f64) -> DVec3,
        whole: Piece,
        color: [f32; 4],
    ) {
        let corners = |(start, end, low, high): Piece| {
            [at(start, low), at(end, low), at(end, high), at(start, high)]
        };
        let Some(on) = on else {
            self.wall_quad(corners(whole), None, color);
            return;
        };
        for (piece, uvs) in on.pieces(whole) {
            self.wall_quad(corners(piece), Some(uvs), color);
        }
    }

    /// Adds a level face over an outline whose corners run counter-clockwise, seen from the
    /// side `facing`. Its triangles share the corners, which `at` gives their places.
    pub(crate) fn level(
        &mut self,
        outline: &[(f64, f64)],
        facing: DVec3,
        at: &dyn Fn((f64, f64)) -> DVec3,
        color: [f32; 4],
    ) {
        let ring: Vec<Option<u32>> = outline
            .iter()
            .map(|corner| self.vertex(at(*corner), facing, color))
            .collect();
        let pick = |index: usize| ring.get(index).copied().flatten();
        let is_above = outline.first().is_some_and(|first| {
            let east = at((first.0 + 1.0, first.1)) - at(*first);
            let north = at((first.0, first.1 + 1.0)) - at(*first);
            east.cross(north).dot(facing) > 0.0
        });
        for [a, b, c] in triangulate(outline) {
            let turned = if is_above { [a, b, c] } else { [c, b, a] };
            self.join(turned.map(pick));
        }
    }

    /// Adds a model of the library, whose places `at` gives their places here. It may turn the
    /// model and move it, and no more.
    pub(crate) fn model(&mut self, model: &Solid, at: &dyn Fn([f32; 3]) -> DVec3) {
        let Ok(base) = u32::try_from(self.positions.len()) else {
            return;
        };
        let middle = at([0.0; 3]);
        let count = model.positions.len();
        self.positions.reserve(count);
        self.normals.reserve(count);
        self.colors.reserve(count);
        let sides = model.positions.iter().zip(&model.normals);
        for ((place, normal), color) in sides.zip(&model.colors) {
            let _ = self.vertex(at(*place), at(*normal) - middle, *color);
        }
        self.indices
            .extend(model.indices.iter().map(|index| base + index));
    }

    /// A flat face without a hollow, whose triangles share its corners.
    pub(crate) fn fan(&mut self, corners: &[DVec3], color: [f32; 4]) {
        let [first, second, .., last] = corners else {
            return;
        };
        let Some(normal) = (*second - *first).cross(*last - *first).try_normalize() else {
            return;
        };
        let ring: Vec<Option<u32>> = corners
            .iter()
            .map(|corner| self.vertex(*corner, normal, color))
            .collect();
        for pair in ring.windows(2).skip(1) {
            if let [from, to] = pair {
                self.join([ring[0], *from, *to]);
            }
        }
    }

    /// Faces side by side between two lines of as many places each, which share their corners.
    /// `normals` gives the way each pair of places looks. Those of `less` are left out.
    pub(crate) fn ribbon(
        &mut self,
        pairs: impl Iterator<Item = (DVec3, DVec3)>,
        normals: &dyn Fn(usize) -> DVec3,
        color: [f32; 4],
        less: &[usize],
    ) {
        let mut before: Option<[Option<u32>; 2]> = None;
        let mut last = [DVec3::ZERO; 2];
        for (index, (low, high)) in pairs.enumerate() {
            let (normal, places) = (normals(index), [low, high]);
            let now = places.map(|at| self.vertex(at, normal, color));
            if let Some([low, high]) = before
                && !less.contains(&(index - 1))
            {
                let (corners, turned) =
                    ([low, now[0], now[1], high], faces_to(last, places, normal));
                let [a, b, c, d] = corners;
                for [a, b, c] in [[a, b, c], [a, c, d]] {
                    self.join(if turned { [a, b, c] } else { [a, c, b] });
                }
            }
            (before, last) = (Some(now), places);
        }
    }

    /// Adds a triangle between vertices already in the mesh.
    pub(crate) fn join(&mut self, corners: [Option<u32>; 3]) {
        if let [Some(a), Some(b), Some(c)] = corners {
            self.indices.extend([a, b, c]);
        }
    }

    /// A flat four-cornered face whose two triangles share its corners.
    pub(crate) fn quad(&mut self, corners: [DVec3; 4], color: [f32; 4]) {
        let [a, b, c, d] = corners;
        // The normal comes from whichever half has area, so a face with
        // two corners together is still drawn.
        let Some(normal) = (b - a)
            .cross(c - a)
            .try_normalize()
            .or_else(|| (c - a).cross(d - a).try_normalize())
        else {
            return;
        };
        let [a, b, c, d] = corners.map(|corner| self.vertex(corner, normal, color));
        self.join([a, b, c]);
        self.join([a, c, d]);
    }
}

/// Whether a face from one pair of places to the next, the low one first, runs counter-clockwise
/// for who looks against `normal`.
fn faces_to([low, high]: [DVec3; 2], [next_low, next_high]: [DVec3; 2], normal: DVec3) -> bool {
    (next_high - low).cross(high - next_low).dot(normal) > 0.0
}

/// Whether a size is a usable positive number (rejects zero, negatives and NaN).
fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

/// An sRGB colour as the linear colour a renderer lights, so many times as bright.
pub fn linear(color: [u8; 3], brightness: f32) -> [f32; 4] {
    let channel = |value: u8| {
        let v = f32::from(value) / 255.0;
        let linear = if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        };
        (linear * brightness).clamp(0.0, 1.0)
    };
    [channel(color[0]), channel(color[1]), channel(color[2]), 1.0]
}

/// A number from 0 to 1 that depends only on a place, for small natural
/// differences between neighbours that are the same on every machine.
pub(crate) fn variation(point: GeoPoint) -> f32 {
    let mut bits = point.longitude_deg.to_bits() ^ point.latitude_deg.to_bits().rotate_left(29);
    bits ^= bits >> 33;
    bits = bits.wrapping_mul(0xff51_afd7_ed55_8ccd);
    bits ^= bits >> 33;
    (bits >> 40) as f32 / (1_u64 << 24) as f32
}

/// A frame on the ground at a point, and a way to place local points in it.
pub(crate) struct Site {
    frame: LocalFrame,
}

impl Site {
    pub(crate) fn at(point: GeoPoint, height_m: f64) -> Self {
        Self {
            frame: LocalFrame::at(Geodetic::from_degrees(
                point.latitude_deg,
                point.longitude_deg,
                height_m,
            )),
        }
    }

    /// Metres east and north of the site, and metres above it.
    pub(crate) fn local(&self, point: GeoPoint, height_m: f64) -> (f64, f64, f64) {
        let local = self.frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, height_m).to_ecef(),
        );
        (local.x, -local.z, local.y)
    }

    /// Metres east and north of the site, and metres above it, of an Earth-centred position.
    pub(crate) fn within(&self, at: DVec3) -> (f64, f64, f64) {
        let local = self.frame.to_local(at);
        (local.x, -local.z, local.y)
    }

    /// The site some metres east and north of this one, as high.
    pub(crate) fn moved(&self, east: f64, north: f64) -> Self {
        Self {
            frame: LocalFrame::at_ecef(self.world(east, north, 0.0)),
        }
    }

    /// The Earth-centred position of a point given in metres east, north
    /// and up from the site.
    pub(crate) fn world(&self, east: f64, north: f64, up: f64) -> DVec3 {
        self.frame.to_world(DVec3::new(east, up, -north))
    }
}

/// A door, worked out from a place and the wall it is in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Door {
    /// The middle of the doorway on the ground.
    pub point: GeoPoint,
    /// The height of the floor at the door, in metres above the ellipsoid.
    pub floor_m: f32,
    /// The compass direction that leads through the door into the
    /// building, in radians clockwise from north.
    pub inward_rad: f64,
    /// The width of the doorway, in metres.
    pub width_m: f64,
}

/// A door's place in its wall: the wall's first corner, the unit direction
/// along the wall, the wall's length, the distance of the door's middle
/// along it, and the door's width, all in metres east and north of the
/// building's first corner.
#[derive(Clone, Copy)]
pub(crate) struct DoorInWall {
    pub(crate) from: (f64, f64),
    pub(crate) along: (f64, f64),
    pub(crate) length: f64,
    pub(crate) middle: f64,
    pub(crate) width: f64,
}

/// How much brighter or darker than its own colour a building's paint is
/// drawn, by where it stands.
pub(crate) fn tone_of(point: GeoPoint) -> f32 {
    0.92 + 0.16 * variation(point)
}

/// Whether any of the sections of a building's wall `edge` is knocked in,
/// `lost_walls` naming those that are, one bit each. `corners` are the
/// building's, in metres.
pub(crate) fn is_knocked_in(
    corners: &[(f64, f64)],
    wall_height: f64,
    edge: usize,
    lost_walls: u64,
) -> bool {
    (0..WALL_SECTIONS)
        .filter(|section| lost_walls & (1 << section) != 0)
        .filter_map(|section| breach_in_wall(corners, wall_height, section))
        .any(|hole| hole.wall == edge)
}

/// A hole knocked in a wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Breach {
    /// The middle of the hole at the foot of the wall.
    pub point: GeoPoint,
    /// The height of the foot of the wall, in metres above the ellipsoid.
    pub base_m: f32,
    /// The compass direction that leads through the hole into the
    /// building, in radians clockwise from north.
    pub inward_rad: f64,
    /// The width of the hole, in metres.
    pub width_m: f64,
    /// The height of the hole, in metres.
    pub height_m: f64,
}

/// A hole's place in its wall: the wall's number in the order the corners
/// are stored, the wall's first corner, the unit direction along it, its
/// length, the distance of the hole's middle along it, and the hole's
/// width and height, all in metres.
struct BreachInWall {
    wall: usize,
    from: (f64, f64),
    along: (f64, f64),
    length: f64,
    middle: f64,
    width: f64,
    height: f64,
}

/// Where the hole of wall section `section` is, given the corners in the
/// order stored. `None` for a section past the last, an outline with no
/// length, or a wall too short or too low for a hole.
fn breach_in_wall(corners: &[(f64, f64)], wall_height: f64, section: u32) -> Option<BreachInWall> {
    let count = corners.len();
    if count < 3 || section >= WALL_SECTIONS {
        return None;
    }
    let wall = |index: usize| {
        let from = corners.get(index).copied()?;
        let to = corners.get((index + 1) % count).copied()?;
        // Nobody knocks a hole in a seam, where no wall is.
        let length = if is_seam(corners, index) {
            0.0
        } else {
            length_2d(to.0 - from.0, to.1 - from.1)
        };
        Some((from, to, length))
    };
    let around: f64 = (0..count)
        .filter_map(wall)
        .map(|(_, _, length)| length)
        .sum();
    if !positive(around) {
        return None;
    }
    let mut left = (f64::from(section) + 0.5) / f64::from(WALL_SECTIONS) * around;
    for index in 0..count {
        let (from, to, length) = wall(index)?;
        if left > length && index + 1 < count {
            left -= length;
            continue;
        }
        let width = BREACH_WIDTH_M.min(length - 2.0 * BREACH_MARGIN_M);
        let height = BREACH_HEIGHT_M.min(wall_height - BREACH_UNDER_EAVES_M);
        if width.is_nan() || width < NARROWEST_BREACH_M || height.is_nan() || height < 1.0 {
            return None;
        }
        let reach = width / 2.0 + BREACH_MARGIN_M;
        return Some(BreachInWall {
            wall: index,
            from,
            along: ((to.0 - from.0) / length, (to.1 - from.1) / length),
            length,
            middle: left.clamp(reach, length - reach),
            width,
            height,
        });
    }
    None
}

/// The wall section of `building` nearest to `point`, and how far from
/// the outline the point is, in metres. `None` for a building with no
/// outline.
pub fn wall_section_near(building: &Building, point: GeoPoint) -> Option<(u32, f64)> {
    let first = building.footprint.first().copied()?;
    if building.footprint.len() < 3 {
        return None;
    }
    let base = f64::from(building.base_m);
    let site = Site::at(first, base);
    let corners = local_corners(building, &site);
    let (east, north, _) = site.local(point, base);
    let count = corners.len();
    let mut around = 0.0;
    // The nearest point of the outline: how far away, and how far round.
    let mut best: Option<(f64, f64)> = None;
    for index in 0..count {
        let from = corners.get(index).copied()?;
        let to = corners.get((index + 1) % count).copied()?;
        let length = length_2d(to.0 - from.0, to.1 - from.1);
        if length < 1e-6 || is_seam(&corners, index) {
            continue;
        }
        let along = ((to.0 - from.0) / length, (to.1 - from.1) / length);
        let run = ((east - from.0) * along.0 + (north - from.1) * along.1).clamp(0.0, length);
        let away = length_2d(
            east - from.0 - along.0 * run,
            north - from.1 - along.1 * run,
        );
        if best.is_none_or(|(least, _)| away < least) {
            best = Some((away, around + run));
        }
        around += length;
    }
    let (away, round) = best?;
    if !positive(around) || !away.is_finite() {
        return None;
    }
    let section = (round / around * f64::from(WALL_SECTIONS)) as u32;
    Some((section.min(WALL_SECTIONS - 1), away))
}

/// The hole that knocking out wall section `section` of `building`
/// leaves, or `None` when the section's wall is too short or too low for
/// one.
pub fn breach_of(building: &Building, section: u32) -> Option<Breach> {
    let first = building.footprint.first().copied()?;
    let base = f64::from(building.base_m);
    let site = Site::at(first, base);
    let corners = local_corners(building, &site);
    let hole = breach_in_wall(&corners, f64::from(building.height_m), section)?;
    let side = if signed_area_m2(&corners) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let inward = (-hole.along.1 * side, hole.along.0 * side);
    let at = Geodetic::from_ecef(site.world(
        hole.from.0 + hole.along.0 * hole.middle,
        hole.from.1 + hole.along.1 * hole.middle,
        0.0,
    ));
    Some(Breach {
        point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
        base_m: building.base_m,
        inward_rad: inward.0.atan2(inward.1),
        width_m: hole.width,
        height_m: hole.height,
    })
}

/// The building's corners in metres east and north of its first corner,
/// in the order stored.
/// The holes of the wall sections `lost_walls` names, each with the number of
/// its wall once the corners run counter-clockwise. `stored` are the corners
/// as the building has them.
pub(crate) fn breaches_of(
    stored: &[(f64, f64)],
    wall_height: f64,
    lost_walls: u64,
) -> Vec<(usize, Hole)> {
    let reversed = signed_area_m2(stored) < 0.0;
    (0..WALL_SECTIONS)
        .filter(|section| lost_walls & (1 << section) != 0)
        .filter_map(|section| {
            let hole = breach_in_wall(stored, wall_height, section)?;
            let (wall, middle) = if reversed {
                let count = stored.len();
                (
                    (2 * count - 2 - hole.wall) % count,
                    hole.length - hole.middle,
                )
            } else {
                (hole.wall, hole.middle)
            };
            Some((
                wall,
                (
                    middle - hole.width / 2.0,
                    middle + hole.width / 2.0,
                    0.0,
                    hole.height,
                ),
            ))
        })
        .collect()
}

/// Whether the corners of a building are stored clockwise.
pub(crate) fn is_reversed(building: &Building, site: &Site) -> bool {
    signed_area_m2(&local_corners(building, site)) < 0.0
}

pub(crate) fn local_corners(building: &Building, site: &Site) -> Vec<(f64, f64)> {
    let base = f64::from(building.base_m);
    building
        .footprint
        .iter()
        .map(|point| {
            let (east, north, _) = site.local(*point, base);
            (east, north)
        })
        .collect()
}

pub(crate) fn door_in_wall(corners: &[(f64, f64)], place: &Place) -> Option<DoorInWall> {
    let count = corners.len();
    let from = *corners.get(usize::from(place.edge))?;
    let to = *corners.get((usize::from(place.edge) + 1) % count)?;
    let length = length_2d(to.0 - from.0, to.1 - from.1);
    let width = DOOR_WIDTH_M.min(length - 2.0 * DOOR_MARGIN_M);
    if width.is_nan() || width < NARROWEST_DOOR_M {
        return None;
    }
    let reach = width / 2.0 + DOOR_MARGIN_M;
    let fraction = if place.along.is_finite() {
        f64::from(place.along)
    } else {
        0.5
    };
    Some(DoorInWall {
        from,
        along: ((to.0 - from.0) / length, (to.1 - from.1) / length),
        length,
        middle: (fraction * length).clamp(reach, length - reach),
        width,
    })
}

/// The door of a place, or `None` when the place names a building or wall
/// the tile does not have, or a wall too short for a door.
pub fn door_of(tile: &BuiltTile, place: &Place) -> Option<Door> {
    let building = tile.buildings.get(place.building as usize)?;
    let first = building.footprint.first().copied()?;
    if building.footprint.len() < 3 {
        return None;
    }
    let site = Site::at(first, f64::from(building.base_m));
    let corners = local_corners(building, &site);
    let door = door_in_wall(&corners, place)?;
    let (east, north) = (
        door.from.0 + door.along.0 * door.middle,
        door.from.1 + door.along.1 * door.middle,
    );
    // The inside is to the left of a wall when the corners run
    // counter-clockwise seen from above, and to the right otherwise.
    let side = if signed_area_m2(&corners) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let inward = (-door.along.1 * side, door.along.0 * side);
    let at = Geodetic::from_ecef(site.world(east, north, 0.0));
    Some(Door {
        point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
        floor_m: place.floor_m,
        inward_rad: inward.0.atan2(inward.1),
        width_m: door.width,
    })
}

/// A part of a wall from one place along it to another, with the heights between which it has
/// holes, in metres.
type Strip = (f64, f64, Vec<(f64, f64)>);

/// The rectangles of wall left around the holes in one wall, each as
/// its start and end along the wall and its bottom and top, in metres.
/// The holes may be over one another and may overlap.
pub(crate) fn wall_pieces(length: f64, bottom: f64, top: f64, holes: &[Hole]) -> Vec<Piece> {
    let holes: Vec<Hole> = holes
        .iter()
        .copied()
        .map(|(start, end, low, high)| {
            (
                start.max(0.0),
                end.min(length),
                low.max(bottom),
                high.min(top),
            )
        })
        .filter(|hole| hole.1 > hole.0 && hole.3 > hole.2)
        .collect();
    let mut cuts: Vec<f64> = holes.iter().flat_map(|hole| [hole.0, hole.1]).collect();
    cuts.extend([0.0, length]);
    cuts.sort_by(f64::total_cmp);
    // From one cut to the next the same holes are over one another.
    let mut strips: Vec<Strip> = Vec::new();
    for ends in cuts.windows(2) {
        let [start, end] = *ends else { continue };
        if end <= start {
            continue;
        }
        let middle = f64::midpoint(start, end);
        let mut here: Vec<(f64, f64)> = holes
            .iter()
            .filter(|hole| (hole.0..hole.1).contains(&middle))
            .map(|hole| (hole.2, hole.3))
            .collect();
        here.sort_by(|a, b| a.0.total_cmp(&b.0));
        match strips.last_mut() {
            Some(last) if last.2 == here => last.1 = end,
            _ => strips.push((start, end, here)),
        }
    }
    let mut pieces = Vec::new();
    for (start, end, here) in strips {
        let mut from = bottom;
        for (low, high) in here {
            if low > from {
                pieces.push((start, end, from, low));
            }
            from = from.max(high);
        }
        if top > from {
            pieces.push((start, end, from, top));
        }
    }
    pieces
}

/// A hole in a wall: where along the wall it starts and ends, and its foot and
/// its top above the building's base, in metres.
pub(crate) type Hole = (f64, f64, f64, f64);

/// The piles under a deck.
pub(crate) struct Piles {
    /// The way their rows run, one metre long.
    pub(crate) along: (f64, f64),
    /// Half of how thick each is, in metres.
    pub(crate) half_m: f64,
    /// The middle of each, in metres as the corners are.
    pub(crate) at: Vec<(f64, f64)>,
}

impl Piles {
    /// How their rows run, in radians from east towards north.
    pub(crate) fn turned_rad(&self) -> f64 {
        self.along.1.atan2(self.along.0)
    }
}

/// The piles that a deck with these corners stands on, which run counter-clockwise, in metres.
/// The piles go `deep_m` metres down. `None` for one without.
pub(crate) fn piles_under(corners: &[(f64, f64)], deep_m: f64) -> Option<Piles> {
    if !positive(deep_m) {
        return None;
    }
    // The piles stand in rows along the deck's longest side. Of two as long it is the first,
    // whatever the last digits say, so that all who ask have the same piles.
    let sides: Vec<(f64, f64, f64)> = corners
        .iter()
        .zip(corners.iter().cycle().skip(1))
        .map(|(from, to)| {
            let (east, north) = (to.0 - from.0, to.1 - from.1);
            (length_2d(east, north), east, north)
        })
        .collect();
    let longest_m = sides.iter().map(|side| side.0).fold(0.0, f64::max);
    let mut longest = sides.iter().filter(|side| side.0 >= longest_m - AS_LONG_M);
    let (length, east, north) = longest.next().copied().filter(|side| positive(side.0))?;
    let (along, aside) = (
        (east / length, north / length),
        (-north / length, east / length),
    );
    let by_rows = |(east, north): &(f64, f64)| {
        (
            east * along.0 + north * along.1,
            east * aside.0 + north * aside.1,
        )
    };
    let turned: Vec<(f64, f64)> = corners.iter().map(by_rows).collect();
    let area = signed_area_m2(corners).abs();
    let apart = PILES_APART_M.max((area / MOST_PILES).sqrt());
    let steps = |of: fn(&(f64, f64)) -> f64| {
        let low = turned.iter().map(of).fold(f64::INFINITY, f64::min);
        let high = turned.iter().map(of).fold(f64::NEG_INFINITY, f64::max);
        (low, ((high - low) / apart) as usize)
    };
    let ((from_x, count_x), (from_y, count_y)) = (steps(|c| c.0), steps(|c| c.1));
    let holds = |x: f64, y: f64| {
        let around: Vec<(f64, f64)> = turned.iter().map(|c| (c.0 - x, c.1 - y)).collect();
        holds_origin(&around)
    };
    let mut at = Vec::new();
    for (i, j) in (0..=count_x).flat_map(|i| (0..=count_y).map(move |j| (i, j))) {
        let x = from_x + PILE_INSET_M + i as f64 * apart;
        let y = from_y + PILE_INSET_M + j as f64 * apart;
        let square = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        if square
            .iter()
            .all(|(a, b)| holds(x + a * PILE_INSET_M * 0.9, y + b * PILE_INSET_M * 0.9))
        {
            at.push((x * along.0 + y * aside.0, x * along.1 + y * aside.1));
        }
    }
    Some(Piles {
        along,
        half_m: PILE_M.0.min(deep_m * PILE_M.1) / 2.0,
        at,
    })
}

/// Adds what is under a deck: its underside and the piles it stands on, which go `deep_m`
/// metres down. `corners` run counter-clockwise, in metres from the site, which is as high as
/// the underside. `has_pile` says which of the piles are there.
fn add_underside(
    mesh: &mut BuiltMesh,
    site: &Site,
    corners: &[(f64, f64)],
    (piles, deep_m): (Option<Piles>, f64),
    color: [f32; 4],
    has_pile: &dyn Fn(usize) -> bool,
) {
    let down = site.world(0.0, 0.0, 0.0) - site.world(0.0, 0.0, 1.0);
    let ring: Vec<Option<u32>> = corners
        .iter()
        .map(|(east, north)| mesh.vertex(site.world(*east, *north, 0.0), down, color))
        .collect();
    let pick = |index: usize| ring.get(index).copied().flatten();
    for [a, b, c] in triangulate(corners) {
        mesh.join([pick(a), pick(c), pick(b)]);
    }
    let Some(piles) = piles else {
        return;
    };
    let (along, half) = (piles.along, piles.half_m);
    let aside = (-along.1, along.0);
    let [red, green, blue, alpha] = color;
    let dark = [
        red * PILE_SHADE,
        green * PILE_SHADE,
        blue * PILE_SHADE,
        alpha,
    ];
    let square = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let there = piles.at.into_iter().enumerate();
    for (_, (east, north)) in there.filter(|(pile, _)| has_pile(*pile)) {
        let at = |side: usize, up: f64| {
            let (a, b) = square[side % square.len()];
            site.world(
                east + (a * along.0 + b * aside.0) * half,
                north + (a * along.1 + b * aside.1) * half,
                up,
            )
        };
        for side in 0..square.len() {
            mesh.quad(
                [
                    at(side, -deep_m),
                    at(side + 1, -deep_m),
                    at(side + 1, 0.0),
                    at(side, 0.0),
                ],
                dark,
            );
        }
    }
}

/// What is not as built of a building, and how it is looked at.
struct Now<'a> {
    /// The sections of its walls that are knocked in, one bit each.
    lost_walls: u64,
    /// The numbers of its broken windows.
    broken: &'a [u32],
    /// The tile, for whoever is near enough to see small things.
    near: Option<&'a BuiltTile>,
    /// Whether it is seen from among the buildings: what is thinner than a hand along the
    /// eaves, and which windows a slope buries, is for those there.
    is_among: bool,
    /// Its front doorway, if that stands open.
    open: Option<Doorway>,
    /// Whether whole windows of its rooms are seen through, or things are stopped by them.
    sees: bool,
    /// Which of the piles it stands on are there.
    has_pile: &'a dyn Fn(usize) -> bool,
}

fn add_building(mesh: &mut BuiltMesh, building: &Building, places: &[&Place], now: &Now<'_>) {
    let Now {
        lost_walls,
        broken,
        near,
        is_among,
        open,
        sees,
        has_pile,
    } = *now;
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    if building.footprint.len() < 3 || !positive(f64::from(building.height_m)) {
        return;
    }
    let base = f64::from(building.base_m);
    let site = Site::at(first, base);
    let mut corners = local_corners(building, &site);
    // Doorways, each with the wall it is in: the wall's number once the
    // corners run counter-clockwise, the doorway's start and end along
    // that wall, and its bottom and top above the building's base.
    let stored = corners.clone();
    let reversed = signed_area_m2(&corners) < 0.0;
    if reversed {
        corners.reverse();
    }
    let wall_height = f64::from(building.height_m);
    let doorways: Vec<(usize, (f64, f64, f64, f64))> = places
        .iter()
        .filter_map(|place| {
            let door = door_in_wall(&stored, place)?;
            let floor = (f64::from(place.floor_m) - base).clamp(0.0, wall_height);
            let top = (floor + DOOR_HEIGHT_M).min(wall_height);
            let (wall, middle) = if reversed {
                let count = stored.len();
                (
                    (2 * count - 2 - usize::from(place.edge)) % count,
                    door.length - door.middle,
                )
            } else {
                (usize::from(place.edge), door.middle)
            };
            Some((
                wall,
                (
                    middle - door.width / 2.0,
                    middle + door.width / 2.0,
                    floor,
                    top,
                ),
            ))
        })
        .collect();
    let breaches = breaches_of(&stored, wall_height, lost_walls);
    let tone = tone_of(first);
    let wall = linear(building.wall_color, tone);
    let roof = linear(building.roof_color, tone);
    let count = corners.len();
    let corner = |index: usize| corners.get(index % count).copied().unwrap_or((0.0, 0.0));
    let top = |index: usize| site.world(corner(index).0, corner(index).1, wall_height);

    let draw = f64::from(variation(first));
    let walls = Walls::of(building, &corners, reversed, !places.is_empty());
    let windows = |index: usize| walls.finish(index, near.is_some() && is_among);
    let gone: Vec<Pane> = if broken.is_empty() {
        Vec::new()
    } else {
        let mut panes = walls.panes();
        panes.retain(|pane| broken.contains(&pane.number));
        panes
    };

    if let Some(doorway) = &open {
        let around = Around {
            site: &site,
            corners: &corners,
            walls: &walls,
            color: wall,
            near: near.is_some(),
            sees,
        };
        add_home(mesh, &around, doorway, &breaches, broken);
    } else if doorways.is_empty() && breaches.is_empty() && gone.is_empty() {
        for index in 0..count {
            let (from, to) = (corner(index), corner(index + 1));
            let length = length_2d(to.0 - from.0, to.1 - from.1);
            let at = |distance: f64, up: f64| {
                let share = distance / length.max(1e-9);
                let mix = |a: f64, b: f64| a + (b - a) * share;
                site.world(mix(from.0, to.0), mix(from.1, to.1), up)
            };
            let whole = (0.0, length, 0.0, walls.top_m(index));
            mesh.windowed_wall(windows(index), &at, whole, wall);
        }
    } else if doorways.is_empty() {
        // A building nobody goes into, with holes knocked in it: the
        // walls around the holes, and the dark inside behind each.
        for index in 0..count {
            let (from, to) = (corner(index), corner(index + 1));
            let length = length_2d(to.0 - from.0, to.1 - from.1);
            if length < 1e-6 {
                continue;
            }
            let along = ((to.0 - from.0) / length, (to.1 - from.1) / length);
            let inward = (-along.1, along.0);
            let here: Vec<_> = breaches
                .iter()
                .filter(|(wall, _)| *wall == index)
                .map(|(_, hole)| *hole)
                .chain(
                    gone.iter()
                        .filter(|pane| pane.wall == index)
                        .map(|pane| pane.hole),
                )
                .collect();
            let at = |distance: f64, up: f64, inset: f64| {
                site.world(
                    from.0 + along.0 * distance + inward.0 * inset,
                    from.1 + along.1 * distance + inward.1 * inset,
                    up,
                )
            };
            for (start, end, low, high) in wall_pieces(length, 0.0, walls.top_m(index), &here) {
                let outside = |distance: f64, up: f64| at(distance, up, 0.0);
                mesh.windowed_wall(windows(index), &outside, (start, end, low, high), wall);
            }
            for (start, end, low, high) in here {
                let hole = (start.max(0.0), end.min(length), low, high);
                add_hollow(mesh, &at, hole, HOLLOW_M);
            }
            for pane in gone.iter().filter(|pane| pane.wall == index) {
                add_splinters_in(mesh, &at, pane.hole);
            }
        }
    } else {
        let panes = broken_windows(building, places, lost_walls);
        let panes = panes.into_iter().map(|(edge, hole)| {
            let wall = usize::from(edge);
            let count = stored.len();
            let wall = if reversed {
                (2 * count - 2 - wall) % count
            } else {
                wall
            };
            (wall, hole)
        });
        let holes: Vec<_> = doorways
            .iter()
            .chain(breaches.iter())
            .copied()
            .chain(panes)
            .collect();
        // A building with a door has walls with doorways in them, and a
        // room inside: the walls' inside faces, a floor and a ceiling.
        let floor = doorways
            .iter()
            .map(|(_, door)| door.2)
            .fold(f64::MAX, f64::min)
            + FLOOR_LIFT_M;
        let ceiling = (floor + ROOM_HEIGHT_M).min(wall_height - 0.05).max(floor);
        let inside = linear(INSIDE_WALL, 1.0);
        for index in 0..count {
            let (from, to) = (corner(index), corner(index + 1));
            let length = length_2d(to.0 - from.0, to.1 - from.1);
            if length < 1e-6 {
                continue;
            }
            let along = ((to.0 - from.0) / length, (to.1 - from.1) / length);
            // The corners run counter-clockwise, so inside is to the left.
            let inward = (-along.1, along.0);
            let mut here: Vec<_> = holes
                .iter()
                .filter(|(wall, _)| *wall == index)
                .map(|(_, door)| *door)
                .collect();
            let at = |distance: f64, up: f64, inset: f64| {
                site.world(
                    from.0 + along.0 * distance + inward.0 * inset,
                    from.1 + along.1 * distance + inward.1 * inset,
                    up,
                )
            };
            // A window is before the room or over it, where nobody goes.
            for pane in gone.iter().filter(|pane| pane.wall == index) {
                here.push(pane.hole);
                if pane.hole.2 < floor || pane.hole.3 > ceiling {
                    let over_m = (pane.hole.2 - ceiling).max(0.0);
                    let deep_m = if over_m > 0.0 {
                        HOLLOW_M
                    } else {
                        WALL_THICKNESS_M
                    };
                    add_hollow(mesh, &at, pane.hole, deep_m);
                }
                add_splinters_in(mesh, &at, pane.hole);
            }
            for (start, end, low, high) in wall_pieces(length, 0.0, walls.top_m(index), &here) {
                let outside = |distance: f64, up: f64| at(distance, up, 0.0);
                mesh.windowed_wall(windows(index), &outside, (start, end, low, high), wall);
            }
            for (start, end, low, high) in wall_pieces(length, floor, ceiling, &here) {
                mesh.quad(
                    [
                        at(end, low, WALL_THICKNESS_M),
                        at(start, low, WALL_THICKNESS_M),
                        at(start, high, WALL_THICKNESS_M),
                        at(end, high, WALL_THICKNESS_M),
                    ],
                    inside,
                );
            }
        }
        let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
        for (height, normal, color, flip) in [
            (floor, up, linear(FLOOR, 1.0), false),
            (ceiling, -up, linear(CEILING, 1.0), true),
        ] {
            let ring: Vec<Option<u32>> = (0..count)
                .map(|index| {
                    mesh.vertex(
                        site.world(corner(index).0, corner(index).1, height),
                        normal,
                        color,
                    )
                })
                .collect();
            let pick = |index: usize| ring.get(index).copied().flatten();
            for [a, b, c] in triangulate(&corners) {
                if flip {
                    mesh.join([pick(a), pick(c), pick(b)]);
                } else {
                    mesh.join([pick(a), pick(b), pick(c)]);
                }
            }
        }
        // The room is a box behind the one door, with partitions where the
        // building goes on.
        if let [(wall, (start, end, ..))] = doorways[..] {
            let (from, to) = (corner(wall), corner(wall + 1));
            let length = hypot(to.0 - from.0, to.1 - from.1);
            let along = ((to.0 - from.0) / length, (to.1 - from.1) / length);
            let middle = f64::midpoint(start, end);
            let behind = Behind {
                door: (from.0 + along.0 * middle, from.1 + along.1 * middle),
                inward: (-along.1, along.0),
                deep_m: DEEP_M,
                aside_m: ASIDE_M,
            };
            for (from, to) in behind.partitions(&corners) {
                let at = |end: (f64, f64), up: f64| site.world(end.0, end.1, up);
                for (left, right) in [(from, to), (to, from)] {
                    mesh.quad(
                        [
                            at(left, floor),
                            at(right, floor),
                            at(right, ceiling),
                            at(left, ceiling),
                        ],
                        inside,
                    );
                }
            }
        }
    }

    if near.is_some() {
        add_stilts(mesh, &site, building, &stored);
        if sees && open.is_none() {
            add_deck_doors(mesh, &site, building, &stored);
        }
    }
    if near.is_some() && sees && is_among {
        let holes: Vec<(usize, Hole)> = match &open {
            Some(open) => open.holes().chain(breaches.iter().copied()).collect(),
            None => breaches.clone(),
        };
        add_foundation(mesh, &site, building, (&corners, reversed), &holes);
    }
    add_over_ways(mesh, &site, building, &corners, wall);
    // What covers the building goes on over the ways into its courts.
    let roofed = covered(building, &corners);
    let look = building.style.look();
    let rise = f64::from(building.roof_height_m);
    let shaped = rise > 0.0 && building.roof != Roof::Flat;
    let is_ridged = matches!(building.roof, Roof::Gabled | Roof::Hipped);
    let ground = site.world(0.0, 0.0, 0.0);
    let skin = Skin {
        color: roof,
        covering: near
            .map(|_| look.map_or_else(|| Covering::of(building.roof_color), |look| look.covering)),
        from: ground,
        up: site.world(0.0, 0.0, 1.0) - ground,
        eaves: look.map_or(Eaves::PLAIN, |look| Eaves {
            out_m: look.eaves_m.0,
            rake_m: look.eaves_m.1,
            boards: (near.is_some() && sees && is_among).then(|| linear(look.trim, tone)),
            has_rafters: near.is_some() && sees && is_among && look.has_rafters,
        }),
    };
    if shaped
        && is_ridged
        && let Some(wings) = Wings::of(&rings_of(building, &corners))
    {
        let hipped = building.roof == Roof::Hipped;
        wings.add_roofs(mesh, &site, (wall_height, rise), hipped, (&skin, wall));
        return;
    }
    if shaped
        && is_ridged
        && count > 4
        && building.courts.is_empty()
        && add_slopes(mesh, &site, &corners, (wall_height, rise), &skin)
    {
        return;
    }
    match building.roof {
        Roof::Gabled | Roof::Hipped if shaped && count == 4 => {
            let length = |a: (f64, f64), b: (f64, f64)| length_2d(b.0 - a.0, b.1 - a.1);
            // Start from the corner whose edge is one of the two long sides.
            let start = usize::from(length(corner(0), corner(1)) < length(corner(1), corner(2)));
            let c = |offset: usize| corner(start + offset);
            let t = |offset: usize| top(start + offset);
            let mid = |a: (f64, f64), b: (f64, f64)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            // The ridge runs between the middles of the two short sides.
            let (mut ridge_a, mut ridge_b) = (mid(c(3), c(0)), mid(c(1), c(2)));
            let hipped = building.roof == Roof::Hipped;
            if hipped {
                let run = length(ridge_a, ridge_b);
                let inset = (length(c(1), c(2)) / 2.0).min(run * 0.45);
                if run > 0.0 {
                    let step = (
                        (ridge_b.0 - ridge_a.0) / run * inset,
                        (ridge_b.1 - ridge_a.1) / run * inset,
                    );
                    ridge_a = (ridge_a.0 + step.0, ridge_a.1 + step.1);
                    ridge_b = (ridge_b.0 - step.0, ridge_b.1 - step.1);
                }
            }
            let ra = site.world(ridge_a.0, ridge_a.1, wall_height + rise);
            let rb = site.world(ridge_b.0, ridge_b.1, wall_height + rise);
            skin.face(mesh, &[t(0), t(1), rb, ra]);
            skin.face(mesh, &[t(2), t(3), ra, rb]);
            // The ends are wall on a gabled roof and roof on a hipped one.
            for end in [[t(1), t(2), rb], [t(3), t(0), ra]] {
                if hipped {
                    skin.face(mesh, &end);
                } else {
                    mesh.triangle(end, wall);
                }
            }
        }
        Roof::Pyramid if shaped && building.courts.is_empty() => {
            let sum = corners
                .iter()
                .fold((0.0, 0.0), |sum, c| (sum.0 + c.0, sum.1 + c.1));
            let apex = site.world(
                sum.0 / count as f64,
                sum.1 / count as f64,
                wall_height + rise,
            );
            for index in 0..count {
                skin.face(mesh, &[top(index), top(index + 1), apex]);
            }
        }
        _ => {
            if building.roof == Roof::Deck {
                let piles = (piles_of(building, &corners), rise);
                add_underside(mesh, &site, &corners, piles, wall, has_pile);
            }
            let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
            mesh.level(
                &roofed,
                up,
                &|(east, north)| site.world(east, north, wall_height),
                roof,
            );
            if near.is_some() && is_sun_roof(building) {
                add_frames(mesh, &site, &corners, wall_height);
            }
            // Nothing stands on a deck but what people put there.
            if let Some(tile) = near.filter(|_| building.roof != Roof::Deck) {
                let pads = pads_on(tile, &site, base);
                add_roof_machines(mesh, &site, &corners, &pads, (wall_height, draw));
            }
        }
    }
}

/// The mesh of every building in a tile, with nothing that only lies on it.
pub fn buildings_mesh(tile: &BuiltTile) -> BuiltMesh {
    whole_mesh(tile, (&|_| 0, &|_| &[]), true)
}

/// The mesh of every building in a tile, with nothing that only lies on it
/// and with what `lost_walls` names as in [`buildings_mesh_as`]. The piles of
/// piers are not in it: they are solid by themselves, as
/// [`pier_piles`](crate::pier_piles) says.
pub fn buildings_solid(tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) -> BuiltMesh {
    solid_as(tile, lost_walls, &|_| &[])
}

/// The same with the windows broken whose numbers `broken` gives for a building.
pub fn solid_as<'a>(
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    broken: &dyn Fn(u32) -> &'a [u32],
) -> BuiltMesh {
    whole_mesh(tile, (lost_walls, broken), false)
}

fn whole_mesh<'a>(tile: &BuiltTile, lost: Broken<'_, 'a>, with_piles: bool) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    let all = 0..tile.buildings.len();
    let has_pile = |building: usize, _| {
        let building = tile.buildings.get(building);
        with_piles || !building.is_some_and(is_pier)
    };
    let nothing = BTreeSet::new();
    let lost_walls = lost.0;
    add_buildings(
        &mut mesh,
        tile,
        all,
        lost,
        (&nothing, false, true),
        &has_pile,
    );
    let from_index = mesh.indices.len();
    add_balconies(&mut mesh, tile, lost_walls);
    add_escalators(&mut mesh, tile);
    add_flights(&mut mesh, tile);
    add_grounds(&mut mesh, tile);
    add_house_sites(&mut mesh, tile);
    add_billboards(&mut mesh, tile, false);
    add_solar_tables(&mut mesh, tile, lost_walls, false);
    mesh.bare_from_here();
    clear_ruins(&mut mesh, from_index, tile, lost_walls);
    mesh
}

/// The mesh of the buildings in a tile, each with the wall sections
/// knocked out that `lost_walls` names, one bit a section, when asked
/// with the building's place in the tile's list. The landing places on them
/// and on the ground are drawn too, and the ladders of piers.
pub fn buildings_mesh_as(tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    for part in 0..BUILDING_PARTS {
        add_buildings_part(&mut mesh, tile, part, lost_walls, &|_| &[], false);
    }
    mesh
}

/// How many parts [`add_buildings_part`] cuts the buildings of a tile into.
pub const BUILDING_PARTS: usize = 8;

/// Adds one part of what [`buildings_mesh_as`] makes to `mesh`, for a program
/// that has other things to do in between. `broken` gives the numbers of the broken windows of a
/// building, as [`window_panes`](crate::window_panes) has them. Adding part 0, 1 and so on up to
/// [`BUILDING_PARTS`] to an empty mesh gives the same mesh as that does. `is_among` is for an eye
/// among the buildings: it has the boards and rafters under the eaves too, and leaves out the
/// windows that a slope buries.
pub fn add_buildings_part<'a>(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    part: usize,
    lost_walls: &dyn Fn(u32) -> u64,
    broken: &dyn Fn(u32) -> &'a [u32],
    is_among: bool,
) {
    let until = |part: usize| tile.buildings.len() * part / BUILDING_PARTS;
    let part_of = until(part)..until(part + 1);
    let has_pile = |building, pile| !pile_is_lost(building, pile, lost_walls);
    let steps = moving_steps(tile);
    let lost = (lost_walls, broken);
    add_buildings(
        mesh,
        tile,
        part_of,
        lost,
        (&steps, true, is_among),
        &has_pile,
    );
    if part + 1 == BUILDING_PARTS {
        let from_index = mesh.indices.len();
        add_pads(mesh, tile);
        add_ladders(mesh, tile);
        add_escalators(mesh, tile);
        clear_ruins(mesh, from_index, tile, lost_walls);
        add_grounds(mesh, tile);
        add_house_sites(mesh, tile);
        mesh.bare_from_here();
    }
}

/// Adds the steps up to the door of a shop, as far down as the ground can be.
/// Where it is level they lie under it.
fn add_shop_steps(mesh: &mut BuiltMesh, building: &Building, place: &Place) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let base = f64::from(building.base_m);
    let site = Site::at(first, base);
    let corners = local_corners(building, &site);
    let Some(door) = door_in_wall(&corners, place) else {
        return;
    };
    let floor = f64::from(place.floor_m) - base;
    if floor.is_nan() || floor <= 0.0 || floor > f64::from(building.height_m) {
        return;
    }
    // The steps are drawn along the wall from left to right as seen from
    // outside, whichever way its corners run.
    let turn = if signed_area_m2(&corners) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let out = (door.along.1 * turn, -door.along.0 * turn);
    let at = |along: f64, up: f64, off: f64| {
        let along = door.middle + along * turn;
        site.world(
            door.from.0 + door.along.0 * along + out.0 * off,
            door.from.1 + door.along.1 * along + out.1 * off,
            up,
        )
    };
    let half = door.width / 2.0;
    let count = (floor / DOOR_STEP_M).ceil() as u32;
    let foot = floor - STEPS_UNDER_FLOOR_M;
    add_steps(mesh, &at, (-half, half), foot, count.min(MOST_SHOP_STEPS));
}

/// What says the damage record of a building and which of its windows are broken.
type Broken<'a, 'b> = (&'a dyn Fn(u32) -> u64, &'a dyn Fn(u32) -> &'b [u32]);

fn add_buildings<'a>(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    which: Range<usize>,
    (lost_walls, broken): Broken<'_, 'a>,
    (left_out, sees, is_among): (&BTreeSet<usize>, bool, bool),
    has_pile: &dyn Fn(usize, usize) -> bool,
) {
    let mut doors = OpenDoors::of(tile, lost_walls);
    let buildings = tile.buildings.iter().enumerate();
    for (index, building) in buildings.skip(which.start).take(which.len()) {
        if left_out.contains(&index) {
            continue;
        }
        let here = tile
            .places
            .iter()
            .filter(|place| place.building as usize == index);
        let places: Vec<&Place> = here.clone().filter(|place| place.is_shop()).collect();
        let lost = lost_walls(index as u32);
        if is_fallen(lost) {
            add_fallen(mesh, building, sees);
            continue;
        }
        let from_index = mesh.indices.len();
        let has_pile = |pile| has_pile(index, pile);
        let now = Now {
            lost_walls: lost,
            broken: broken(index as u32),
            near: (tile.id.level >= PAINT_FROM_LEVEL).then_some(tile),
            is_among,
            open: doors.add_way_in(mesh, index as u32),
            sees,
            has_pile: &has_pile,
        };
        add_building(mesh, building, &places, &now);
        // A coarse tile has the doors of its shops and no others.
        for place in here.filter(|place| place.is_shop() || now.open.is_some()) {
            add_shop_steps(mesh, building, place);
        }
        add_shopfronts(mesh, building, &places, lost);
        add_wings(mesh, from_index, building, lost, sees && is_among);
        add_bays(mesh, from_index, building, lost, sees);
    }
}

/// The mesh of one building of a tile alone, with the wall sections knocked out that
/// `lost_walls` names.
pub(crate) fn building_mesh(tile: &BuiltTile, index: u32, lost_walls: u64) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    let index = index as usize;
    let lost: Broken<'_, '_> = (&|_| lost_walls, &|_| &[]);
    let what = (&BTreeSet::new(), true, false);
    add_buildings(&mut mesh, tile, index..index + 1, lost, what, &|_, _| true);
    mesh.bare_from_here();
    mesh
}

/// The mesh of the buildings in a tile as they look to someone among them: as
/// [`buildings_mesh_as`] makes them, with what is under their eaves, the balconies and cornices, and the doors and garages that nobody
/// can go in by, which are too flat to run into.
pub fn buildings_look_as(tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    for part in 0..BUILDING_PARTS {
        add_buildings_part(&mut mesh, tile, part, lost_walls, &|_| &[], true);
    }
    add_entrances(&mut mesh, tile, lost_walls);
    mesh
}

pub(crate) fn road_color(kind: RoadKind) -> [u8; 3] {
    match kind {
        RoadKind::Motorway => [92, 92, 96],
        RoadKind::Major => [100, 100, 104],
        RoadKind::Minor => [108, 108, 110],
        RoadKind::Residential => [116, 116, 116],
        RoadKind::Service => [128, 126, 122],
        RoadKind::Path => [176, 164, 140],
        RoadKind::Rail => BALLAST_COLOR,
        RoadKind::Runway => [84, 84, 88],
    }
}

fn add_road(mesh: &mut BuiltMesh, road: &Road) {
    let Some(first) = road.points.first() else {
        return;
    };
    if road.points.len() < 2 || !positive(f64::from(road.width_m)) {
        return;
    }
    let site = Site::at(first.point, f64::from(first.height_m));
    let line: Vec<(f64, f64, f64)> = road
        .points
        .iter()
        .map(|point| site.local(point.point, f64::from(point.height_m) + ROAD_LIFT_M))
        .collect();
    let half = f64::from(road.width_m) / 2.0;
    let color = linear(road_color(road.kind), 1.0);
    let unit = |from: (f64, f64, f64), to: (f64, f64, f64)| {
        let (east, north) = (to.0 - from.0, to.1 - from.1);
        let length = length_2d(east, north);
        (length > 1e-6).then(|| (east / length, north / length))
    };
    // The left and right edge at each point, widened at bends so the road
    // keeps its width.
    let mut edges: Vec<(Option<u32>, Option<u32>)> = Vec::with_capacity(line.len());
    let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
    for (index, here) in line.iter().enumerate() {
        let before = index
            .checked_sub(1)
            .and_then(|i| line.get(i))
            .and_then(|previous| unit(*previous, *here));
        let after = line.get(index + 1).and_then(|next| unit(*here, *next));
        let (direction, widen) = match (before, after) {
            (Some(a), Some(b)) => {
                let sum = (a.0 + b.0, a.1 + b.1);
                let length = length_2d(sum.0, sum.1);
                if length < 1e-6 {
                    (b, 1.0)
                } else {
                    let bisector = (sum.0 / length, sum.1 / length);
                    let cosine = (bisector.0 * b.0 + bisector.1 * b.1).max(1.0 / MAX_MITER);
                    (bisector, 1.0 / cosine)
                }
            }
            (Some(only), None) | (None, Some(only)) => (only, 1.0),
            (None, None) => continue,
        };
        // Left of the direction of travel, seen from above.
        let left = (-direction.1 * half * widen, direction.0 * half * widen);
        let left_edge = site.world(here.0 + left.0, here.1 + left.1, here.2);
        let right_edge = site.world(here.0 - left.0, here.1 - left.1, here.2);
        edges.push((
            mesh.vertex(left_edge, up, color),
            mesh.vertex(right_edge, up, color),
        ));
    }
    for pair in edges.windows(2) {
        if let [(left_a, right_a), (left_b, right_b)] = pair {
            mesh.join([*right_a, *right_b, *left_b]);
            mesh.join([*right_a, *left_b, *left_a]);
        }
    }
}

/// The mesh of every road in a tile. In a tile fine enough for painted lines
/// the footpaths and railways are left to
/// [`streets_mesh`](crate::streets_mesh), which knows where they meet a road.
pub fn roads_mesh(tile: &BuiltTile) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    let is_painted = tile.id.level >= PAINT_FROM_LEVEL;
    let kept = |road: &&Road| !(is_painted && matches!(road.kind, RoadKind::Path | RoadKind::Rail));
    for road in tile.roads.iter().filter(kept) {
        add_road(&mut mesh, road);
    }
    mesh
}

/// A ring of shared vertices around the trunk line at a height and
/// radius, with normals pointing outwards and tilted by `lean` (0 is level,
/// 1 is 45 degrees upwards).
pub(crate) fn ring<const N: usize>(
    mesh: &mut BuiltMesh,
    site: &Site,
    (height, radius, turn, lean): (f64, f64, f64, f64),
    color: [f32; 4],
) -> [Option<u32>; N] {
    let mut vertices = [None; N];
    let centre = site.world(0.0, 0.0, height);
    for (index, vertex) in vertices.iter_mut().enumerate() {
        let angle = turn + std::f64::consts::TAU * index as f64 / N as f64;
        let (east, north) = (angle.cos(), angle.sin());
        let position = site.world(east * radius, north * radius, height);
        let outward = site.world(east, north, height + lean) - centre;
        *vertex = mesh.vertex(position, outward, color);
    }
    vertices
}

/// The share of a tree's height that is bare trunk, by how it grows.
fn trunk_share(habit: Habit) -> f64 {
    match habit {
        Habit::Round | Habit::Dome => 0.35,
        Habit::Umbrella => 0.45,
        Habit::Upright => 0.22,
        Habit::Column => 0.05,
        Habit::Boughs(from, _) => from + 0.03,
        Habit::Fronds(..) => 0.9,
    }
}

/// The trunk of a tree as something solid: its radius at the foot and
/// the height of bare trunk under the crown, both in metres. `None` for a
/// tree with no size.
pub fn trunk_of(tree: &Tree) -> Option<(f64, f64)> {
    let height = f64::from(tree.height_m);
    if !positive(height) || !positive(f64::from(tree.crown_radius_m)) {
        return None;
    }
    Some((
        (height * TRUNK_RADIUS_SHARE * tree.species.stout())
            .max(LEAST_TRUNK_RADIUS_M.min(height * SAPLING_TRUNK_SHARE)),
        height * trunk_share(tree.species.habit()),
    ))
}

/// How a tree is to be drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TreeLook {
    /// As it grew.
    #[default]
    Standing,
    /// On fire: its crown the colour of flame.
    Burning,
    /// Burnt out: a black trunk with no crown.
    Charred,
    /// Felled: a stump.
    Stump,
    /// Without the limbs that a storm tore off, one bit for each of its
    /// [`TREE_LIMBS`](crate::TREE_LIMBS).
    Torn(u8),
}

/// The stump a felled tree leaves, or the black trunk a burnt one does.
fn add_trunk_only(mesh: &mut BuiltMesh, tree: &Tree, charred: bool) {
    let Some((trunk_radius, bare_m)) = trunk_of(tree) else {
        return;
    };
    if charred {
        let site = Site::at(tree.point, f64::from(tree.base_m));
        let turn = f64::from(variation(tree.point)) * std::f64::consts::TAU;
        let soot = linear(CHARRED_COLOR, 1.0);
        let top_m = (bare_m * 1.4).min(f64::from(tree.height_m));
        let foot: [Option<u32>; TRUNK_SIDES] =
            ring(mesh, &site, (0.0, trunk_radius, turn, 0.0), soot);
        let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
        let tip = mesh.vertex(site.world(0.0, 0.0, top_m), up, soot);
        for index in 0..TRUNK_SIDES {
            let next = (index + 1) % TRUNK_SIDES;
            let pick = |i: usize| foot.get(i).copied().flatten();
            mesh.join([pick(index), pick(next), tip]);
        }
        return;
    }
    let site = Site::at(tree.point, f64::from(tree.base_m));
    let chance = variation(tree.point);
    let turn = f64::from(chance) * std::f64::consts::TAU;
    let bark = linear([92, 72, 54], 0.8 + 0.4 * chance);
    let pale = linear([186, 150, 108], 1.0);
    let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
    let foot: [Option<u32>; TRUNK_SIDES] = ring(mesh, &site, (0.0, trunk_radius, turn, 0.0), bark);
    let top: [Option<u32>; TRUNK_SIDES] =
        ring(mesh, &site, (STUMP_HEIGHT_M, trunk_radius, turn, 0.0), bark);
    let cut = mesh.vertex(site.world(0.0, 0.0, STUMP_HEIGHT_M), up, pale);
    for index in 0..TRUNK_SIDES {
        let next = (index + 1) % TRUNK_SIDES;
        let pick = |ring: &[Option<u32>; TRUNK_SIDES], i: usize| ring.get(i).copied().flatten();
        mesh.join([pick(&foot, index), pick(&foot, next), pick(&top, next)]);
        mesh.join([pick(&foot, index), pick(&top, next), pick(&top, index)]);
        mesh.join([pick(&top, index), pick(&top, next), cut]);
    }
}

/// A tree as it looks from far off.
fn add_tree(mesh: &mut BuiltMesh, tree: &Tree, (burning, _): (bool, u8), day_of_year: f64) {
    let height = f64::from(tree.height_m);
    let radius = f64::from(tree.crown_radius_m);
    if !positive(height) || !positive(radius) {
        return;
    }
    let site = Site::at(tree.point, f64::from(tree.base_m));
    let chance = variation(tree.point);
    let turn = f64::from(chance) * std::f64::consts::TAU;
    let tone = 0.8 + 0.4 * chance;
    let (habit, dress) = (tree.species.habit(), tree.species.dress(day_of_year));
    let trunk_top = trunk_share(habit);
    let (crown_low, crown_wide, crown_high) = match habit {
        Habit::Round | Habit::Dome => (0.3, 0.62, 1.0),
        Habit::Umbrella => (0.45, 0.78, 0.96),
        Habit::Upright => (0.16, 0.42, 1.0),
        Habit::Column => (0.02, 0.4, 1.0),
        Habit::Boughs(from, _) => (from, from, 1.0),
        Habit::Fronds(..) => (0.84, 0.9, 1.0),
    };
    let green = tree.species.leaves().first().copied().unwrap_or_default();
    let leaf = dress.crown(tree, green);
    // Bare twigs hide less of what is behind them.
    let radius = radius * (0.55 + 0.45 * dress.fullness());
    let bark = tree.species.bark();
    let bark = linear(if burning { CHARRED_COLOR } else { bark }, tone);
    let leaf = if burning {
        // Brighter than anything lit by the sun, so it glows at night too.
        let flame = linear(FLAME_COLOR, tone);
        [
            flame[0] * FLAME_GLOW,
            flame[1] * FLAME_GLOW,
            flame[2] * FLAME_GLOW,
            flame[3],
        ]
    } else {
        linear(leaf, tone)
    };
    let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);

    // The trunk: a thin three-sided column that tapers a little.
    let trunk_radius = trunk_of(tree).map_or(LEAST_TRUNK_RADIUS_M, |(radius, _)| radius);
    let foot: [Option<u32>; TRUNK_SIDES] = ring(mesh, &site, (0.0, trunk_radius, turn, 0.0), bark);
    let neck: [Option<u32>; TRUNK_SIDES] = ring(
        mesh,
        &site,
        (height * trunk_top, trunk_radius * 0.7, turn, 0.0),
        bark,
    );
    for index in 0..TRUNK_SIDES {
        let next = (index + 1) % TRUNK_SIDES;
        let pick = |ring: &[Option<u32>; TRUNK_SIDES], i: usize| ring.get(i).copied().flatten();
        mesh.join([pick(&foot, index), pick(&foot, next), pick(&neck, next)]);
        mesh.join([pick(&foot, index), pick(&neck, next), pick(&neck, index)]);
    }
    // The crown: a point below, a wide ring, a point above.
    let wide: [Option<u32>; CROWN_SIDES] =
        ring(mesh, &site, (height * crown_wide, radius, turn, 0.35), leaf);
    let below = mesh.vertex(site.world(0.0, 0.0, height * crown_low), -up, leaf);
    let above = mesh.vertex(site.world(0.0, 0.0, height * crown_high), up, leaf);
    for index in 0..CROWN_SIDES {
        let next = (index + 1) % CROWN_SIDES;
        let pick = |i: usize| wide.get(i).copied().flatten();
        mesh.join([pick(index), pick(next), above]);
        mesh.join([pick(next), pick(index), below]);
    }
}

/// The mesh of every tree in a tile, as they are in summer.
pub fn trees_mesh(tile: &BuiltTile) -> BuiltMesh {
    trees_mesh_as(tile, &|_| TreeLook::Standing, MIDSUMMER_DAY)
}

/// The mesh of the trees in a tile, each drawn the way `look` says when
/// asked with the tree's place in the tile's list. For trees seen from near
/// there is [`trees_look_as`]. They are in the leaf and flower of a day, counted from the turn
/// of the year.
pub fn trees_mesh_as(
    tile: &BuiltTile,
    look: &dyn Fn(u32) -> TreeLook,
    day_of_year: f64,
) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    add_trees(
        &mut mesh,
        tile,
        0..tile.trees.len(),
        look,
        day_of_year,
        false,
    );
    mesh
}

/// The mesh of the trees in a tile as they look to someone among them: as
/// [`trees_mesh_as`], but with leaves in clumps, tiers and fronds. It has
/// some ten times as many vertices. What of them would be inside of the tile's buildings is
/// left out.
///
/// Its texture coordinates are those of [`leaf_picture`](crate::leaf_picture).
pub fn trees_look_as(
    tile: &BuiltTile,
    look: &dyn Fn(u32) -> TreeLook,
    day_of_year: f64,
) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    add_trees(
        &mut mesh,
        tile,
        0..tile.trees.len(),
        look,
        day_of_year,
        true,
    );
    mesh
}

/// Adds those trees of a tile whose places in its list are in `which`, as [`trees_look_as`] has
/// them where they are seen from `near`, and as [`trees_mesh_as`] has them otherwise. All of a
/// tile's take tens of milliseconds, so they can be made some at a time.
pub fn add_trees(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    which: std::ops::Range<usize>,
    look: &dyn Fn(u32) -> TreeLook,
    day_of_year: f64,
    near: bool,
) {
    if !near {
        return trees_grown_as(mesh, tile, which, look, day_of_year, add_tree);
    }
    let walls = crate::prune::Solid::of(&tile.buildings);
    trees_grown_as(
        mesh,
        tile,
        which,
        look,
        day_of_year,
        |mesh, tree, burning, day| {
            let from = (mesh.positions.len(), mesh.indices.len());
            add_near_tree(mesh, tree, burning, day);
            walls.prune(mesh, tree, from);
        },
    );
    mesh.uvs.resize(mesh.positions.len(), SOLID_UV);
}

fn trees_grown_as(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    which: std::ops::Range<usize>,
    look: &dyn Fn(u32) -> TreeLook,
    day_of_year: f64,
    grow: impl Fn(&mut BuiltMesh, &Tree, (bool, u8), f64),
) {
    let trees = tile.trees.iter().enumerate();
    for (index, tree) in trees.take(which.end).skip(which.start) {
        if tree.is_gone() {
            continue;
        }
        let first = mesh.positions.len();
        let look = look(index as u32);
        match look {
            TreeLook::Standing => grow(mesh, tree, (false, 0), day_of_year),
            TreeLook::Torn(limbs) => grow(mesh, tree, (false, limbs), day_of_year),
            TreeLook::Burning => grow(mesh, tree, (true, 0), day_of_year),
            TreeLook::Charred => add_trunk_only(mesh, tree, true),
            TreeLook::Stump => add_trunk_only(mesh, tree, false),
        }
        let height_m = match look {
            TreeLook::Standing | TreeLook::Burning | TreeLook::Torn(_) => f64::from(tree.height_m),
            TreeLook::Charred | TreeLook::Stump => 0.0,
        };
        mesh.sway_from(
            first,
            &Site::at(tree.point, f64::from(tree.base_m)),
            height_m,
        );
    }
}

impl BuiltMesh {
    /// Says how freely each vertex from the number `first` on moves in the wind, as its
    /// colour's alpha: not at all at the foot of a tree `height_m` high, and the more the
    /// higher up it is. The tallest trees move the most.
    pub(crate) fn sway_from(&mut self, first: usize, site: &Site, height_m: f64) {
        let foot = site.world(0.0, 0.0, 0.0);
        let up = site.world(0.0, 0.0, 1.0) - foot;
        let foot = foot - self.center;
        let most = (height_m / SWAYS_MOST_FROM_M).clamp(0.0, 1.0);
        let vertices = self.positions.iter().zip(&mut self.colors).skip(first);
        for (position, color) in vertices {
            let at = Vec3::from_array(*position).as_dvec3() - foot;
            let share = if height_m > 0.0 {
                (at.dot(up) / height_m).clamp(0.0, 1.0)
            } else {
                0.0
            };
            color[3] = (most * share * share) as f32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use ow_math::Vec3;

    /// The outward direction at the middle of the tile.
    fn up(tile: &BuiltTile) -> Vec3 {
        tile.id.bounds().center().up().as_vec3()
    }

    fn heights(mesh: &BuiltMesh) -> (f64, f64) {
        let mut range = (f64::INFINITY, f64::NEG_INFINITY);
        for position in &mesh.positions {
            let world = mesh.center + Vec3::from_array(*position).as_dvec3();
            let height = Geodetic::from_ecef(world).height_m;
            range = (range.0.min(height), range.1.max(height));
        }
        range
    }

    fn check_sound(mesh: &BuiltMesh) {
        assert_eq!(mesh.positions.len(), mesh.normals.len());
        assert_eq!(mesh.positions.len(), mesh.colors.len());
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(
            mesh.indices
                .iter()
                .all(|i| (*i as usize) < mesh.positions.len())
        );
        for normal in &mesh.normals {
            assert!((Vec3::from_array(*normal).length() - 1.0).abs() < 1e-4);
        }
        assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
    }

    #[test]
    fn what_is_left_of_a_wall_goes_round_holes_that_are_over_one_another() {
        let holes = [
            (1.0, 2.0, 0.5, 1.5),
            (1.0, 2.0, 3.5, 4.5),
            (1.5, 3.0, 1.0, 2.0),
            (5.0, 9.0, -1.0, 9.0),
        ];
        let pieces = wall_pieces(6.0, 0.0, 6.0, &holes);
        let area: f64 = pieces.iter().map(|p| (p.1 - p.0) * (p.3 - p.2)).sum();
        // The second and the third overlap by a quarter of a square metre.
        assert!((area - (36.0 - 1.0 - 1.0 - 1.5 + 0.25 - 6.0)).abs() < 1e-9);
        assert_eq!(wall_pieces(4.0, 0.0, 3.0, &[]), [(0.0, 4.0, 0.0, 3.0)]);
    }

    #[test]
    fn a_tree_sways_at_its_top_and_a_stump_does_not() {
        let tile = sample();
        for mesh in [
            trees_mesh(&tile),
            trees_look_as(&tile, &|_| TreeLook::Standing, MIDSUMMER_DAY),
        ] {
            let sways = |color: &&[f32; 4]| color[3] > 0.05;
            assert!(mesh.colors.iter().all(|color| color[3] <= 1.0));
            assert!(mesh.colors.iter().filter(sways).count() > 0);
            assert!(mesh.colors.iter().any(|color| color[3] < 1e-3), "a foot");
        }
        let stumps = trees_mesh_as(&tile, &|_| TreeLook::Stump, MIDSUMMER_DAY);
        assert!(stumps.colors.iter().all(|color| color[3] == 0.0));
        let hedges = crate::hedges_mesh(&tile, MIDSUMMER_DAY);
        assert!(hedges.colors.iter().all(|color| color[3] == 0.0));
    }

    #[test]
    fn a_gabled_house_has_walls_from_the_ground_to_the_ridge() {
        let mut tile = sample();
        tile.places.clear();
        let mesh = buildings_mesh(&tile);
        check_sound(&mesh);
        // Four walls and the underside of the eaves, of two triangles each,
        // two gable ends, and two slopes cut in two where the picture of
        // shingles begins again.
        assert_eq!(mesh.triangle_count(), 4 * 2 + 2 + 2 + 2 * 2 * 2);
        let (low, high) = heights(&mesh);
        assert!((low - 12.5).abs() < 0.01, "{low}");
        assert!((high - 20.5).abs() < 0.01, "{high}");
        // Walls face sideways and the slopes face up and out.
        let up = up(&tile);
        let level = mesh
            .normals
            .iter()
            .filter(|n| Vec3::from_array(**n).dot(up).abs() < 1e-3)
            .count();
        // Four walls of four shared corners each and two gable ends.
        assert_eq!(level, 4 * 4 + 2 * 3);
        // Only the underside of the eaves looks down, and nothing looks
        // partly down.
        let down = |least: f32, most: f32| {
            let looks = mesh.normals.iter().map(|n| Vec3::from_array(*n).dot(up));
            looks.filter(|n| (least..most).contains(n)).count()
        };
        assert_eq!((down(-1.1, -0.99), down(-0.99, -1e-3)), (4, 0));
    }

    #[test]
    fn a_slope_does_not_cut_up_the_walls_of_a_building_far_off() {
        let vertices = |level: u8, right_m: f32| {
            let mut tile = sample();
            tile.places.clear();
            tile.id.level = level;
            tile.buildings.truncate(1);
            for building in &mut tile.buildings {
                building.height_m = 14.0;
                building.ground_m = vec![0.0; building.footprint.len()];
                if let Some(ground_m) = building.ground_m.get_mut(1) {
                    *ground_m = right_m;
                }
            }
            buildings_mesh(&tile).positions.len()
        };
        let far = PAINT_FROM_LEVEL - 1;
        assert_eq!(vertices(far, 5.0), vertices(far, 0.0));
    }

    #[test]
    fn a_house_round_a_corner_has_a_ridge_over_each_wing() {
        for roof in [Roof::Gabled, Roof::Hipped] {
            let mut tile = sample();
            tile.places.clear();
            // From far away, where slopes are not cut for their picture.
            while tile.id.level >= PAINT_FROM_LEVEL {
                tile.id = tile.id.parent().unwrap();
            }
            let building = &mut tile.buildings[0];
            building.roof = roof;
            let [a, b, c, d] = building.footprint[..] else {
                panic!("the sample has four corners");
            };
            let mix = |from: GeoPoint, to: GeoPoint, share: f64| {
                GeoPoint::new(
                    from.longitude_deg + (to.longitude_deg - from.longitude_deg) * share,
                    from.latitude_deg + (to.latitude_deg - from.latitude_deg) * share,
                )
            };
            // The north-east corner is left out.
            let half = mix(b, c, 0.5);
            let inner = mix(mix(a, d, 0.5), half, 0.4);
            building.footprint = vec![a, b, half, inner, mix(d, c, 0.4), d];
            let mesh = buildings_mesh(&tile);
            check_sound(&mesh);
            // Two wings, each of three faces of two triangles and two ends.
            let walls = buildings_mesh(&{
                let mut tile = tile.clone();
                tile.buildings[0].roof = Roof::Flat;
                tile
            })
            .triangle_count()
                - 4;
            assert_eq!(mesh.triangle_count() - walls, 2 * (3 * 2 + 2));
            let (_, high) = heights(&mesh);
            assert!((high - 20.5).abs() < 0.02, "{high}");
            // Seen from above it is covered: slopes and only the undersides
            // of the eaves look down.
            let up = up(&tile);
            let down = mesh
                .normals
                .iter()
                .filter(|n| Vec3::from_array(**n).dot(up) < -0.1)
                .count();
            assert_eq!(down, 2 * 4);
        }
    }

    #[test]
    fn every_roof_shape_and_either_winding_gives_outward_faces() {
        let mut tile = sample();
        tile.places.clear();
        let template = tile.buildings[0].clone();
        tile.buildings.clear();
        for roof in [Roof::Flat, Roof::Gabled, Roof::Hipped, Roof::Pyramid] {
            for reversed in [false, true] {
                let mut building = template.clone();
                building.roof = roof;
                if reversed {
                    building.footprint.reverse();
                }
                tile.buildings.push(building);
            }
        }
        let mesh = buildings_mesh(&tile);
        check_sound(&mesh);
        let up = up(&tile);
        // The eaves of the two gabled and the two hipped roofs have an
        // underside each, of four corners. Nothing else looks down.
        let is_underside = |n: &[f32; 3]| Vec3::from_array(*n).dot(up) < -0.99;
        assert_eq!(
            mesh.normals.iter().filter(|n| is_underside(n)).count(),
            4 * 4
        );
        assert!(
            mesh.normals
                .iter()
                .all(|n| is_underside(n) || Vec3::from_array(*n).dot(up) > -1e-3),
            "no face of a building on the ground looks down"
        );
        // Every face looks away from the middle of its building.
        let middle = {
            let sum = mesh
                .positions
                .iter()
                .fold(Vec3::ZERO, |sum, p| sum + Vec3::from_array(*p));
            sum * (1.0 / mesh.positions.len() as f32)
        };
        for triangle in mesh.indices.chunks(3) {
            if is_underside(&mesh.normals[triangle[0] as usize]) {
                continue;
            }
            let centre = triangle.iter().fold(Vec3::ZERO, |sum, i| {
                sum + Vec3::from_array(mesh.positions[*i as usize])
            }) * (1.0 / 3.0);
            let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
            assert!(normal.dot(centre - middle) > -0.5, "a face looks inwards");
        }
    }

    #[test]
    fn a_deck_is_open_underneath_and_stands_on_piles() {
        let mut tile = sample();
        tile.places.clear();
        tile.buildings.truncate(1);
        let deck = &mut tile.buildings[0];
        let start = deck.footprint[0];
        let corner = |east: f64, north: f64| {
            GeoPoint::new(
                start.longitude_deg + east / 92_300.0,
                start.latitude_deg + north / 110_900.0,
            )
        };
        deck.footprint = vec![
            corner(0.0, 0.0),
            corner(0.0, 20.0),
            corner(60.0, 20.0),
            corner(60.0, 0.0),
        ];
        (deck.base_m, deck.height_m) = (6.0, 1.0);
        (deck.roof, deck.roof_height_m) = (Roof::Deck, 9.0);
        let mesh = buildings_mesh(&tile);
        check_sound(&mesh);
        let (low, high) = heights(&mesh);
        assert!((low + 3.0).abs() < 0.02 && (high - 7.0).abs() < 0.02);
        // The edge, the top, the underside, and ten rows of four piles.
        assert_eq!(mesh.triangle_count(), 4 * 2 + 2 + 2 + 10 * 4 * 4 * 2);
        let up = up(&tile);
        let level = |way: f32| {
            mesh.normals
                .iter()
                .filter(|n| Vec3::from_array(**n).dot(up) * way > 0.99)
                .count()
        };
        assert_eq!((level(1.0), level(-1.0)), (4, 4));
        tile.roads.clear();
        tile.trees.clear();
        tile.barriers.clear();
        tile.poles.clear();
        tile.standing.clear();
        tile.wires.clear();
        let range = tile.height_range_m().unwrap();
        assert!((range.0 + 3.0).abs() < 1e-3, "{range:?}");
    }

    #[test]
    fn a_road_is_a_ribbon_of_its_width_lying_face_up_just_above_the_ground() {
        let tile = sample();
        let mesh = roads_mesh(&tile);
        check_sound(&mesh);
        assert_eq!(mesh.triangle_count(), 2 * 2);
        let up = up(&tile);
        assert!(
            mesh.normals
                .iter()
                .all(|n| Vec3::from_array(*n).dot(up) > 0.99)
        );
        let (low, high) = heights(&mesh);
        assert!((low - (12.0 + ROAD_LIFT_M)).abs() < 0.02, "{low}");
        assert!((high - (13.1 + ROAD_LIFT_M)).abs() < 0.02, "{high}");
        // The first cross-section is as wide as the road.
        // Vertices are shared: two for each of the road's three points.
        assert_eq!(mesh.positions.len(), 3 * 2);
        let a = Vec3::from_array(mesh.positions[0]);
        let d = Vec3::from_array(mesh.positions[1]);
        assert!(
            ((a - d).length() - 9.0).abs() < 0.01,
            "{}",
            (a - d).length()
        );
    }

    #[test]
    fn a_tree_stands_on_its_base_and_reaches_its_height() {
        let tile = sample();
        let mesh = trees_mesh(&tile);
        check_sound(&mesh);
        assert_eq!(mesh.triangle_count(), TRUNK_SIDES * 2 + CROWN_SIDES * 2);
        assert_eq!(mesh.positions.len(), TRUNK_SIDES * 2 + CROWN_SIDES + 2);
        let (low, high) = heights(&mesh);
        assert!(
            (low - 12.8).abs() < 0.01 && (high - 26.8).abs() < 0.01,
            "{low} {high}"
        );
    }

    #[test]
    fn a_felled_tree_leaves_a_stump_the_width_of_its_trunk() {
        let tile = sample();
        let mesh = trees_mesh_as(&tile, &|_| TreeLook::Stump, MIDSUMMER_DAY);
        check_sound(&mesh);
        assert_eq!(mesh.triangle_count(), TRUNK_SIDES * 3);
        let (low, high) = heights(&mesh);
        assert!(
            (low - 12.8).abs() < 0.01 && (high - 12.8 - STUMP_HEIGHT_M).abs() < 0.01,
            "{low} {high}"
        );
        let (radius, bare) = trunk_of(&tile.trees[0]).unwrap();
        assert!(
            (radius - 0.35).abs() < 1e-6 && bare > 1.0 && bare < 14.0,
            "{radius} {bare}"
        );
        // Asking about every tree gives the plain mesh.
        assert_eq!(
            trees_mesh_as(&tile, &|_| TreeLook::Standing, MIDSUMMER_DAY),
            trees_mesh(&tile)
        );
    }

    #[test]
    fn a_burning_tree_keeps_its_shape_and_a_burnt_one_is_a_bare_black_trunk() {
        let tile = sample();
        let whole = trees_mesh(&tile);
        let alight = trees_mesh_as(&tile, &|_| TreeLook::Burning, MIDSUMMER_DAY);
        check_sound(&alight);
        assert_eq!(alight.positions, whole.positions);
        assert_ne!(alight.colors, whole.colors);
        assert!(alight.colors.iter().any(|color| color[0] > 1.0));
        let burnt = trees_mesh_as(&tile, &|_| TreeLook::Charred, MIDSUMMER_DAY);
        check_sound(&burnt);
        assert_eq!(burnt.triangle_count(), TRUNK_SIDES);
        let (low, high) = heights(&burnt);
        assert!(
            (low - 12.8).abs() < 0.01 && high > 14.0 && high < 26.8,
            "{low} {high}"
        );
        assert!(burnt.colors.iter().all(|color| color[0] < 0.02));
    }

    #[test]
    fn broken_items_are_skipped_and_an_empty_tile_gives_empty_meshes() {
        let mut tile = sample();
        tile.buildings[0].footprint.truncate(2);
        tile.roads[0].points.truncate(1);
        tile.trees[0].height_m = f32::NAN;
        assert!(buildings_mesh(&tile).is_empty());
        assert!(roads_mesh(&tile).is_empty());
        assert!(trees_mesh(&tile).is_empty());
        let empty = BuiltTile::empty(tile.id);
        assert!(buildings_mesh(&empty).is_empty());
    }

    #[test]
    fn meshes_are_the_same_every_time() {
        let tile = sample();
        assert_eq!(trees_mesh(&tile), trees_mesh(&tile));
        assert_eq!(buildings_mesh(&tile), buildings_mesh(&tile));
    }

    #[test]
    fn a_door_leaves_a_way_through_the_wall_into_a_room() {
        let tile = sample();
        let door = door_of(&tile, &tile.places[0]).unwrap();
        // The middle of the south wall, leading north.
        assert!((door.point.longitude_deg - (-118.4986 + 10.0 / 92_300.0)).abs() < 2e-6);
        assert!((door.point.latitude_deg - 34.0086).abs() < 2e-6);
        assert!(door.inward_rad.abs() < 0.01, "{}", door.inward_rad);
        assert!((door.width_m - DOOR_WIDTH_M).abs() < 1e-9);

        let mesh = buildings_mesh(&tile);
        check_sound(&mesh);
        // No triangle crosses the doorway: a ray through its middle, a
        // metre over the floor, meets nothing between outside and inside.
        let site = Site::at(tile.buildings[0].footprint[0], 12.5);
        let from = site.world(10.0, -1.0, 1.0) - mesh.center;
        let to = site.world(10.0, 1.0, 1.0) - mesh.center;
        let crossed = |a: DVec3, b: DVec3| {
            mesh.indices.chunks(3).any(|t| {
                let p = |i: usize| Vec3::from_array(mesh.positions[t[i] as usize]).as_dvec3();
                let (v0, v1, v2) = (p(0), p(1), p(2));
                let n = (v1 - v0).cross(v2 - v0);
                let (da, db) = ((a - v0).dot(n), (b - v0).dot(n));
                if da * db >= 0.0 {
                    return false;
                }
                let hit = a + (b - a) * (da / (da - db));
                let inside = |p: DVec3, q: DVec3| (q - p).cross(hit - p).dot(n) >= 0.0;
                inside(v0, v1) && inside(v1, v2) && inside(v2, v0)
            })
        };
        assert!(!crossed(from, to), "the doorway is blocked");
        // Beside the door the wall is still there, outside face and inside.
        let beside_from = site.world(4.0, -1.0, 1.0) - mesh.center;
        let beside_to = site.world(4.0, 1.0, 1.0) - mesh.center;
        assert!(crossed(beside_from, beside_to));
        // Over the door too.
        let over_from = site.world(10.0, -1.0, 2.8) - mesh.center;
        let over_to = site.world(10.0, 1.0, 2.8) - mesh.center;
        assert!(crossed(over_from, over_to));
        // There is a floor to stand on and a ceiling overhead.
        let down_from = site.world(10.0, 5.0, 1.0) - mesh.center;
        assert!(crossed(
            down_from,
            site.world(10.0, 5.0, -0.5) - mesh.center
        ));
        assert!(crossed(down_from, site.world(10.0, 5.0, 3.5) - mesh.center));
    }

    #[test]
    fn a_door_is_in_the_same_place_whichever_way_the_corners_run() {
        let tile = sample();
        let mut turned = sample();
        turned.buildings[0].footprint.reverse();
        // Reversed, the south wall runs from corner 2 to corner 3, and the
        // inside is on the other hand.
        turned.places[0].edge = 2;
        let a = door_of(&tile, &tile.places[0]).unwrap();
        let b = door_of(&turned, &turned.places[0]).unwrap();
        assert!((a.point.longitude_deg - b.point.longitude_deg).abs() < 1e-7);
        assert!((a.point.latitude_deg - b.point.latitude_deg).abs() < 1e-7);
        assert!(ow_math::wrap_angle(a.inward_rad - b.inward_rad).abs() < 1e-6);
        assert_eq!(
            buildings_mesh(&tile).triangle_count(),
            buildings_mesh(&turned).triangle_count()
        );
    }

    #[test]
    fn a_wall_too_short_for_a_door_has_none() {
        let mut tile = sample();
        let at = |east_m: f64, north_m: f64| {
            GeoPoint::new(-118.4986 + east_m / 92_300.0, 34.0086 + north_m / 110_900.0)
        };
        tile.buildings[0].footprint =
            vec![at(0.0, 0.0), at(1.0, 0.0), at(1.0, 10.0), at(0.0, 10.0)];
        assert_eq!(door_of(&tile, &tile.places[0]), None);
        tile.places[0].building = 9;
        assert_eq!(door_of(&tile, &tile.places[0]), None);
        check_sound(&buildings_mesh(&tile));
    }
    #[test]
    fn a_knocked_out_wall_section_leaves_a_hole_where_it_was() {
        let mut tile = sample();
        tile.places.clear();
        let building = tile.buildings[0].clone();
        let whole = buildings_mesh(&tile);
        // Every section of this house has a hole to give, each in a
        // different place, and the nearest section to a hole's middle is
        // its own.
        let mut seen = Vec::new();
        for section in 0..WALL_SECTIONS {
            let hole = breach_of(&building, section).unwrap();
            assert!(hole.width_m >= NARROWEST_BREACH_M && hole.width_m <= BREACH_WIDTH_M);
            assert!(hole.height_m <= f64::from(building.height_m));
            let (near, away) = wall_section_near(&building, hole.point).unwrap();
            assert!(away < 0.01, "{away}");
            assert!(near.abs_diff(section) <= 1, "{near} for {section}");
            seen.push((hole.point.longitude_deg, hole.point.latitude_deg));
        }
        seen.dedup();
        assert!(seen.len() > 16);
        assert!(breach_of(&building, WALL_SECTIONS).is_none());

        // Section 2 is on the first wall, the south one: its hole leads north.
        let hole = breach_of(&building, 2).unwrap();
        assert!(hole.inward_rad.abs() < 0.01, "{}", hole.inward_rad);
        let mesh = buildings_mesh_as(&tile, &|_| 1 << 2);
        check_sound(&mesh);
        assert!(mesh.triangle_count() > whole.triangle_count());
        let site = Site::at(building.footprint[0], f64::from(building.base_m));
        let (east, north, _) = site.local(hole.point, f64::from(building.base_m));
        let crossed = |mesh: &BuiltMesh, a: DVec3, b: DVec3| {
            let (a, b) = (a - mesh.center, b - mesh.center);
            mesh.indices.chunks(3).any(|t| {
                let p = |i: usize| Vec3::from_array(mesh.positions[t[i] as usize]).as_dvec3();
                let (v0, v1, v2) = (p(0), p(1), p(2));
                let n = (v1 - v0).cross(v2 - v0);
                let (da, db) = ((a - v0).dot(n), (b - v0).dot(n));
                if da * db >= 0.0 {
                    return false;
                }
                let hit = a + (b - a) * (da / (da - db));
                let inside = |p: DVec3, q: DVec3| (q - p).cross(hit - p).dot(n) >= 0.0;
                inside(v0, v1) && inside(v1, v2) && inside(v2, v0)
            })
        };
        // Through the hole a metre up, the wall's face is gone; the dark
        // back of the hollow is further in.
        let outside = site.world(east, north - 0.5, 1.0);
        let just_in = site.world(east, north + 0.5, 1.0);
        let deep = site.world(east, north + 1.5, 1.0);
        assert!(crossed(&whole, outside, just_in));
        assert!(!crossed(&mesh, outside, just_in));
        assert!(crossed(&mesh, outside, deep));
        // Over the hole and beside it the wall still stands.
        let over = hole.height_m + 0.2;
        assert!(crossed(
            &mesh,
            site.world(east, north - 0.5, over),
            site.world(east, north + 0.5, over)
        ));
        let beside = hole.width_m / 2.0 + 0.5;
        assert!(crossed(
            &mesh,
            site.world(east + beside, north - 0.5, 1.0),
            site.world(east + beside, north + 0.5, 1.0)
        ));
        // The same hole whichever way the corners run.
        let mut turned = tile.clone();
        turned.buildings[0].footprint.reverse();
        let other = wall_section_near(&turned.buildings[0], hole.point)
            .unwrap()
            .0;
        let back = buildings_mesh_as(&turned, &|_| 1 << other);
        check_sound(&back);
        assert!(!crossed(&back, outside, just_in));
        assert!(crossed(&back, outside, deep));
    }

    #[test]
    fn a_hole_in_a_shop_wall_opens_into_its_room() {
        let tile = sample();
        let building = tile.buildings[0].clone();
        // The north wall, away from the door.
        let far = (0..WALL_SECTIONS)
            .filter_map(|section| Some((section, breach_of(&building, section)?)))
            .find(|(_, hole)| (hole.inward_rad.abs() - std::f64::consts::PI).abs() < 0.01)
            .unwrap();
        let mesh = buildings_mesh_as(&tile, &|_| 1 << far.0);
        check_sound(&mesh);
        assert!(mesh.triangle_count() > buildings_mesh(&tile).triangle_count());
    }
}
