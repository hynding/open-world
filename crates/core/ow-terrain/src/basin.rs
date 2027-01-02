//! Pools, fountains and ponds: openings in the ground that hold still water.

use crate::bore::add_bore;
use crate::rock::{add_cave, add_crag};
use crate::{TerrainTile, TerrainTileError};
use ow_geo::{Geodetic, LocalFrame, MEAN_RADIUS_M, TileId};
use ow_math::polygon::{holds_point, signed_area_m2, triangulate};
use ow_math::{DVec3, hypot};
use ow_wire::{ByteReader, ByteWriter};
use std::collections::HashMap;

/// Corners are stored in steps of this share of a tile's side: a centimetre in the finest.
const STEPS: f64 = 65_536.0;
/// Heights are stored as whole centimetres.
const CENTIMETRES_PER_METRE: f64 = 100.0;
/// The most corners an outline may have.
const MAX_CORNERS: u64 = 4096;
/// On how many steps of a grid each way the middle of a fountain is looked for.
const MIDDLE_STEPS: u32 = 12;
/// How wide the rim of a pool is, and how far the bank of a pond reaches, in metres.
const RIM_WIDE_M: f64 = 0.4;
const BANK_WIDE_M: f64 = 0.9;
/// How far the rim of a pool stands over its water, in metres.
const RIM_OVER_M: f64 = 0.12;
/// How far the outer side of a rim goes into the ground, and over the ground where that is
/// higher, in metres.
const RIM_INTO_M: f64 = 0.4;
const OVER_GROUND_M: f64 = 0.03;
/// The colours of what a pool, a fountain and a pond are made of, as linear red, green,
/// blue and alpha.
const TILES: [f32; 4] = [0.36, 0.62, 0.68, 1.0];
const RIM: [f32; 4] = [0.55, 0.52, 0.45, 1.0];
const STONE: [f32; 4] = [0.4, 0.38, 0.34, 1.0];
const BANK: [f32; 4] = [0.13, 0.11, 0.065, 1.0];
const MUD: [f32; 4] = [0.05, 0.05, 0.03, 1.0];

/// What sort of water it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BasinKind {
    /// A swimming pool, with a rim of stone.
    Pool,
    /// The basin of a fountain.
    Fountain,
    /// A pond, a lake or a reservoir, with a bank of earth.
    Pond,
}

impl BasinKind {
    const ALL: [Self; 3] = [Self::Pool, Self::Fountain, Self::Pond];

    fn has_rim(self) -> bool {
        self != Self::Pond
    }
}

/// A corner of the outline of the water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BasinCorner {
    /// How far east it is, as a share of the tile's side: 0 at the west edge and 1 at the
    /// east. It may lie outside the tile.
    pub u: f64,
    /// How far north, in the same way.
    pub v: f64,
    /// The height of the ground there, in metres above the ellipsoid.
    pub ground_m: f64,
}

/// A pool, a fountain or a pond.
///
/// A tile holds each that reaches into it, whole, so that every tile can be made without
/// looking at another. The one that has its first corner draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct Basin {
    /// What sort it is.
    pub kind: BasinKind,
    /// The outline of the water, counter-clockwise seen from above.
    pub corners: Vec<BasinCorner>,
    /// How high the water stands, in metres above the ellipsoid.
    pub level_m: f64,
    /// How deep it is, in metres.
    pub depth_m: f64,
}

/// What there is at a place in or beside the water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Footing {
    /// The height of the floor, or of the rim, in metres above the ellipsoid.
    pub floor_m: f64,
    /// How high the water stands over it, in metres above the ellipsoid. `None` on the
    /// rim.
    pub water_m: Option<f64>,
}

/// Where the water of a fountain comes up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fountain {
    /// The place, at the surface of the water in its basin.
    pub place: Geodetic,
    /// How far it is from there to the nearest edge of the water, in metres.
    pub room_m: f64,
}

/// The size of a tile, for measuring in it in metres from its south-west corner.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Site {
    east_m: f64,
    north_m: f64,
    id: TileId,
}

type At = (f64, f64);

impl Site {
    pub(crate) fn of(id: TileId) -> Self {
        let bounds = id.bounds();
        Self {
            east_m: bounds.width_rad() * MEAN_RADIUS_M * bounds.center().latitude_rad.cos(),
            north_m: bounds.height_rad() * MEAN_RADIUS_M,
            id,
        }
    }

    pub(crate) fn at(&self, u: f64, v: f64) -> At {
        (u * self.east_m, v * self.north_m)
    }

    pub(crate) fn reach(&self) -> [f64; 4] {
        [0.0, 0.0, self.east_m, self.north_m]
    }

    pub(crate) fn place(&self, at: At, height_m: f64) -> Geodetic {
        let bounds = self.id.bounds();
        Geodetic::new(
            bounds.south_rad + bounds.height_rad() * at.1 / self.north_m,
            bounds.west_rad + bounds.width_rad() * at.0 / self.east_m,
            height_m,
        )
    }
}

/// The place within an outline that is farthest from its edge, and how far that is, in
/// metres.
fn middle_of(outline: &[At]) -> Option<(At, f64)> {
    let first = *outline.first()?;
    let (mut low, mut high) = (first, first);
    for at in outline {
        low = (low.0.min(at.0), low.1.min(at.1));
        high = (high.0.max(at.0), high.1.max(at.1));
    }
    let edges = || {
        outline.iter().zip(
            outline
                .iter()
                .skip(1)
                .chain([outline.first().unwrap_or(&first)]),
        )
    };
    let mut best: Option<(At, f64)> = None;
    // Looked for on a grid, and once more on a finer one about the best of it.
    for _ in 0..2 {
        let step = (
            (high.0 - low.0) / f64::from(MIDDLE_STEPS),
            (high.1 - low.1) / f64::from(MIDDLE_STEPS),
        );
        for number in 0..(MIDDLE_STEPS + 1) * (MIDDLE_STEPS + 1) {
            let (east, north) = (number % (MIDDLE_STEPS + 1), number / (MIDDLE_STEPS + 1));
            let at = (
                low.0 + step.0 * f64::from(east),
                low.1 + step.1 * f64::from(north),
            );
            if !holds_point(outline, at) {
                continue;
            }
            let room_m = edges()
                .map(|(a, b)| from_line_m(at, *a, *b))
                .fold(f64::INFINITY, f64::min);
            if best.is_none_or(|(_, most_m)| room_m > most_m) {
                best = Some((at, room_m));
            }
        }
        let (at, _) = best?;
        low = (at.0 - step.0, at.1 - step.1);
        high = (at.0 + step.0, at.1 + step.1);
    }
    best
}

/// Where the water comes up in the fountains whose first corner lies in a tile.
pub fn fountains_of(tile: &TerrainTile) -> Vec<Fountain> {
    let site = Site::of(tile.id());
    tile.basins()
        .iter()
        .filter(|basin| basin.kind == BasinKind::Fountain && basin.begins_here())
        .filter_map(|basin| {
            let (middle, room_m) = middle_of(&basin.outline(&site))?;
            let place = site.place(middle, basin.level_m);
            Some(Fountain { place, room_m })
        })
        .collect()
}

/// Where a diving board fits at the edge of a pool.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DivingSpot {
    /// The place on its rim, at the height of the rim.
    pub rim: Geodetic,
    /// The way out over the water, in radians clockwise from north.
    pub heading_rad: f64,
    /// How far the water goes on that way, in metres.
    pub long_m: f64,
}

/// How long the water before a diving board has to be, how deep, how wide on each side of the
/// way of whoever dives, and as far out as where, in metres.
const DIVE_LONG_M: f64 = 7.0;
const DIVE_DEEP_M: f64 = 1.5;
const DIVE_ASIDE_M: f64 = 1.3;
const DIVE_OUT_M: [f64; 3] = [1.2, 3.0, 5.0];
/// How long the edge has to be that it stands on, in metres.
const DIVE_EDGE_M: f64 = 1.6;

/// The edges of each pool that begins in a tile from whose middle one could dive, each with
/// the longest way over the water first.
pub fn diving_spots_of(tile: &TerrainTile) -> Vec<Vec<DivingSpot>> {
    let site = Site::of(tile.id());
    tile.basins()
        .iter()
        .filter(|basin| basin.kind == BasinKind::Pool && basin.begins_here())
        .filter(|basin| basin.depth_m >= DIVE_DEEP_M)
        .map(|basin| {
            let outline = basin.outline(&site);
            let mut spots: Vec<DivingSpot> = (outline.iter())
                .zip(outline.iter().cycle().skip(1))
                .filter_map(|(a, b)| {
                    let (along, heading_rad, long_m) = diving_way(&outline, *a, *b)?;
                    let back = (
                        along.0 - heading_rad.sin() * RIM_WIDE_M * 0.5,
                        along.1 - heading_rad.cos() * RIM_WIDE_M * 0.5,
                    );
                    Some(DivingSpot {
                        rim: site.place(back, basin.rim_m()),
                        heading_rad,
                        long_m,
                    })
                })
                .collect();
            spots.sort_by(|a, b| b.long_m.total_cmp(&a.long_m));
            spots
        })
        .filter(|spots| !spots.is_empty())
        .collect()
}

/// The middle of an edge of a pool, the way from it over the water and how long that is, if
/// there is room to dive.
fn diving_way(outline: &[At], a: At, b: At) -> Option<(At, f64, f64)> {
    let (east, north) = (b.0 - a.0, b.1 - a.1);
    let edge_m = hypot(east, north);
    if edge_m < DIVE_EDGE_M {
        return None;
    }
    let middle = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
    // The water is to the left of each edge.
    let way = (-north / edge_m, east / edge_m);
    let out = |far_m: f64, aside_m: f64| {
        (
            middle.0 + way.0 * far_m - way.1 * aside_m,
            middle.1 + way.1 * far_m + way.0 * aside_m,
        )
    };
    let has_room = DIVE_OUT_M.iter().all(|far_m| {
        [-DIVE_ASIDE_M, 0.0, DIVE_ASIDE_M]
            .iter()
            .all(|aside_m| holds_point(outline, out(*far_m, *aside_m)))
    });
    if !has_room {
        return None;
    }
    let mut long_m = DIVE_LONG_M;
    if !holds_point(outline, out(long_m, 0.0)) {
        return None;
    }
    while long_m < 40.0 && holds_point(outline, out(long_m + 0.5, 0.0)) {
        long_m += 0.5;
    }
    Some((middle, way.0.atan2(way.1), long_m))
}

/// The fountain that has the edge of its water within `within_m` metres of a place beside
/// it, given as shares of the tile's sides as for [`TerrainTile::sample_height_m`].
pub(crate) fn fountain_beside(
    tile: &TerrainTile,
    (u, v): (f64, f64),
    within_m: f64,
) -> Option<Fountain> {
    let site = Site::of(tile.id());
    let at = site.at(u, v);
    tile.basins()
        .iter()
        .filter(|basin| basin.kind == BasinKind::Fountain)
        .find_map(|basin| {
            let outline = basin.outline(&site);
            let last = outline.last().copied()?;
            let mut edges = std::iter::once(last)
                .chain(outline.iter().copied())
                .zip(outline.iter().copied());
            let is_beside =
                edges.any(|(a, b)| from_line_m(at, a, b) <= within_m) && !holds_point(&outline, at);
            if !is_beside {
                return None;
            }
            let (middle, room_m) = middle_of(&outline)?;
            let place = site.place(middle, basin.level_m);
            Some(Fountain { place, room_m })
        })
}

/// How far a place is from the line between two others, in metres.
pub(crate) fn from_line_m(at: At, a: At, b: At) -> f64 {
    let (along, from) = ((b.0 - a.0, b.1 - a.1), (at.0 - a.0, at.1 - a.1));
    let length2 = along.0 * along.0 + along.1 * along.1;
    let share = if length2 > 0.0 {
        ((from.0 * along.0 + from.1 * along.1) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    hypot(from.0 - along.0 * share, from.1 - along.1 * share)
}

impl Basin {
    /// Whether its first corner lies in the tile that holds it, which then draws it.
    fn begins_here(&self) -> bool {
        let within = |share: f64| (0.0..1.0).contains(&share);
        self.corners
            .first()
            .is_some_and(|corner| within(corner.u) && within(corner.v))
    }

    fn outline(&self, site: &Site) -> Vec<At> {
        let corner = |corner: &BasinCorner| site.at(corner.u, corner.v);
        self.corners.iter().map(corner).collect()
    }

    /// The outline so many metres further out.
    fn grown(outline: &[At], by_m: f64) -> Vec<At> {
        let count = outline.len();
        let corner = |index: usize| {
            outline
                .get(index % count.max(1))
                .copied()
                .unwrap_or_default()
        };
        let outward = |a: At, b: At| {
            let (east, north) = (b.0 - a.0, b.1 - a.1);
            let length = hypot(east, north).max(1e-9);
            (north / length, -east / length)
        };
        (0..count)
            .map(|index| {
                let (before, here, after) =
                    (corner(index + count - 1), corner(index), corner(index + 1));
                let (one, two) = (outward(before, here), outward(here, after));
                let sum = (one.0 + two.0, one.1 + two.1);
                // At a sharp corner no further out than twice as far.
                let along = (1.0 + one.0 * two.0 + one.1 * two.1).max(0.5);
                (here.0 + sum.0 / along * by_m, here.1 + sum.1 / along * by_m)
            })
            .collect()
    }

    /// The outline of what is cut out of the ground, in metres from the tile's south-west
    /// corner, counter-clockwise.
    pub(crate) fn opening(&self, site: &Site) -> Vec<At> {
        let outline = self.outline(site);
        if self.kind.has_rim() {
            Self::grown(&outline, RIM_WIDE_M)
        } else {
            outline
        }
    }

    /// How high the rim of a pool is, in metres above the ellipsoid.
    pub fn rim_m(&self) -> f64 {
        self.level_m + RIM_OVER_M
    }

    pub(crate) fn footing_at(&self, site: &Site, u: f64, v: f64) -> Option<Footing> {
        let at = site.at(u, v);
        // Whoever asks is hardly ever near it, which needs no list of its corners to see.
        let corners = || {
            self.corners
                .iter()
                .map(|corner| site.at(corner.u, corner.v))
        };
        let beside_m = RIM_WIDE_M + 0.01;
        if corners().all(|corner| corner.0 > at.0 + beside_m)
            || corners().all(|corner| corner.0 < at.0 - beside_m)
            || corners().all(|corner| corner.1 > at.1 + beside_m)
            || corners().all(|corner| corner.1 < at.1 - beside_m)
        {
            return None;
        }
        let outline = self.outline(site);
        if holds_point(&outline, at) {
            return Some(Footing {
                floor_m: self.level_m - self.depth_m,
                water_m: Some(self.level_m),
            });
        }
        let last = outline.last().copied()?;
        let edges = std::iter::once(last).chain(outline.iter().copied());
        let on_rim = self.kind.has_rim()
            && edges
                .zip(outline.iter().copied())
                .any(|(a, b)| from_line_m(at, a, b) < RIM_WIDE_M);
        on_rim.then(|| Footing {
            floor_m: self.rim_m(),
            water_m: None,
        })
    }

    pub(crate) fn write(&self, w: &mut ByteWriter) {
        let kind = BasinKind::ALL.iter().position(|kind| *kind == self.kind);
        w.u8(kind.unwrap_or(0) as u8);
        let centimetres = |metres: f64| (metres * CENTIMETRES_PER_METRE).round() as i64;
        w.signed_varint(centimetres(self.level_m));
        w.signed_varint(centimetres(self.depth_m));
        w.varint(self.corners.len() as u64);
        let mut before = [0_i64; 3];
        for corner in &self.corners {
            let now = [
                (corner.u * STEPS).round() as i64,
                (corner.v * STEPS).round() as i64,
                centimetres(corner.ground_m),
            ];
            for (now, before) in now.iter().zip(before) {
                w.signed_varint(now - before);
            }
            before = now;
        }
    }

    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Self, TerrainTileError> {
        let kind = BasinKind::ALL
            .get(usize::from(r.u8()?))
            .copied()
            .ok_or(TerrainTileError::BadBasin)?;
        let level_m = r.signed_varint()? as f64 / CENTIMETRES_PER_METRE;
        let depth_m = r.signed_varint()? as f64 / CENTIMETRES_PER_METRE;
        let count = r.varint()?;
        if !(3..=MAX_CORNERS).contains(&count) {
            return Err(TerrainTileError::BadBasin);
        }
        let mut before = [0_i64; 3];
        let mut corners = Vec::with_capacity(count as usize);
        for _ in 0..count {
            for part in &mut before {
                *part = part.saturating_add(r.signed_varint()?);
            }
            let [u, v, ground] = before.map(|part| part as f64);
            corners.push(BasinCorner {
                u: u / STEPS,
                v: v / STEPS,
                ground_m: ground / CENTIMETRES_PER_METRE,
            });
        }
        Ok(Self {
            kind,
            corners,
            level_m,
            depth_m,
        })
    }
}

/// The floors, sides and rims of the pools and ponds of a tile and their water, its
/// tunnels, and its caves and crags.
///
/// Positions are metres from `center` in the Earth-centred frame's orientation, as in a
/// [`crate::TerrainMesh`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BasinMesh {
    /// The point the positions are relative to, in Earth-centred metres.
    pub center: DVec3,
    /// What is solid.
    pub solid: BasinPart,
    /// The rock of caves, arches and crags. The opacity of a colour is how much of the light
    /// of day comes there.
    pub rock: BasinPart,
    /// The surface of the clear water of pools and fountains.
    pub clear: BasinPart,
    /// The surface of the water of ponds, which hides what is under it.
    pub murky: BasinPart,
}

/// Triangles with a colour at each vertex.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BasinPart {
    /// Vertex positions, in metres.
    pub positions: Vec<[f32; 3]>,
    /// Unit surface normals, one for each vertex.
    pub normals: Vec<[f32; 3]>,
    /// Linear red, green, blue and alpha, one for each vertex.
    pub colors: Vec<[f32; 4]>,
    /// How far east and north of the south-west corner of the tile each vertex is, in
    /// metres, for a pattern on the water.
    pub flat_m: Vec<[f32; 2]>,
    /// Triangles as triples of vertex indices, counter-clockwise from the side they face.
    pub indices: Vec<u32>,
}

/// A part being made.
pub(crate) struct Maker<'a> {
    site: &'a Site,
    center: DVec3,
    part: &'a mut BasinPart,
}

impl Maker<'_> {
    fn point(&self, (at, height_m): (At, f64)) -> DVec3 {
        self.site.place(at, height_m).to_ecef() - self.center
    }

    /// Adds a flat piece with four corners, counter-clockwise from the side it faces.
    pub(crate) fn quad(&mut self, corners: [(At, f64); 4], color: [f32; 4]) {
        let places = corners.map(|(at, _)| at);
        let points = corners.map(|corner| self.point(corner));
        let [a, b, c, d] = points;
        let normal = (c - a).cross(d - b).normalize_or(DVec3::ZERO);
        if normal == DVec3::ZERO {
            return;
        }
        let base = self.part.positions.len() as u32;
        for (point, at) in points.into_iter().zip(places) {
            self.push((point, at), normal, color);
        }
        self.part
            .indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
    }

    /// Adds a surface through points in rows, with one normal at each, and the colour that
    /// `color` gives for a row. It faces the side from which the way along the rows, from one
    /// to the next, and the way across them are against the clock, or the other if `flip`.
    pub(crate) fn rows(
        &mut self,
        rows: &[Vec<(At, f64)>],
        flip: bool,
        color: &dyn Fn(usize) -> [f32; 4],
    ) {
        let wide = rows.iter().map(Vec::len).min().unwrap_or(0);
        if wide < 2 || rows.len() < 2 {
            return;
        }
        let points: Vec<(DVec3, At)> = rows
            .iter()
            .flat_map(|row| row.iter().take(wide))
            .map(|corner| (self.point(*corner), corner.0))
            .collect();
        let at = |index: usize| points.get(index).map_or(DVec3::ZERO, |point| point.0);
        let mut normals = vec![DVec3::ZERO; points.len()];
        let mut triangles = Vec::new();
        for row in 0..rows.len() - 1 {
            for column in 0..wide - 1 {
                let a = row * wide + column;
                let (b, c, d) = (a + wide, a + wide + 1, a + 1);
                for [one, two, three] in [[a, b, c], [a, c, d]] {
                    let corners = if flip {
                        [one, three, two]
                    } else {
                        [one, two, three]
                    };
                    let [p, q, r] = corners.map(at);
                    let normal = (q - p).cross(r - p);
                    // Two corners may be in one place.
                    if normal.length() < 1e-6 {
                        continue;
                    }
                    for corner in corners {
                        if let Some(sum) = normals.get_mut(corner) {
                            *sum += normal;
                        }
                    }
                    triangles.push(corners);
                }
            }
        }
        // Where several corners are in one place, as where a row closes, they have one normal.
        let mut shared: HashMap<[i64; 3], DVec3> = HashMap::new();
        let key = |at: DVec3| [at.x, at.y, at.z].map(|part| (part * 1000.0).round() as i64);
        for ((point, _), normal) in points.iter().zip(&normals) {
            let sum = shared.entry(key(*point)).or_insert(DVec3::ZERO);
            *sum += *normal;
        }
        let base = self.part.positions.len() as u32;
        for (index, point) in points.iter().enumerate() {
            let normal = shared.get(&key(point.0)).copied().unwrap_or(DVec3::ZERO);
            let normal = normal.normalize_or(DVec3::Z);
            self.push(*point, normal, color(index / wide));
        }
        let corners = triangles.into_iter().flatten();
        self.part
            .indices
            .extend(corners.map(|corner| base + corner as u32));
    }

    /// Adds a level piece at a height in metres.
    fn level(&mut self, outline: &[At], height_m: f64, color: [f32; 4]) {
        let base = self.part.positions.len() as u32;
        for at in outline {
            let place = self.site.place(*at, height_m);
            let point = place.to_ecef() - self.center;
            self.push((point, *at), LocalFrame::at(place).up, color);
        }
        for triangle in triangulate(outline) {
            self.part
                .indices
                .extend(triangle.map(|corner| base + corner as u32));
        }
    }

    fn push(&mut self, (point, at): (DVec3, At), normal: DVec3, color: [f32; 4]) {
        self.part.flat_m.push([at.0 as f32, at.1 as f32]);
        self.part.positions.push(point.as_vec3().to_array());
        self.part.normals.push(normal.as_vec3().to_array());
        self.part.colors.push(color);
    }
}

/// Adds what is solid of one, given its outline and the outline of its rim or bank.
fn add_solid(maker: &mut Maker<'_>, basin: &Basin, inner: &[At], outer: &[At]) {
    let (side, top) = match basin.kind {
        BasinKind::Pool => (TILES, RIM),
        BasinKind::Fountain => (STONE, STONE),
        BasinKind::Pond => (MUD, BANK),
    };
    let floor_m = basin.level_m - basin.depth_m;
    maker.level(inner, floor_m, side);
    let count = basin.corners.len();
    let corners = basin.corners.iter().zip(inner).zip(outer);
    let next = corners.clone().skip(1).chain(corners.clone().take(1));
    for (((from, a), a_out), ((to, b), b_out)) in corners.zip(next).take(count) {
        let ground = (from.ground_m, to.ground_m);
        // How high the inner and the outer edge of the rim or bank is, at either end.
        let (edge, out) = if basin.kind.has_rim() {
            let rim_m = basin.rim_m();
            ((rim_m, rim_m), (rim_m, rim_m))
        } else {
            let over = |ground_m: f64| ground_m.max(basin.level_m) + OVER_GROUND_M;
            let edge = (over(ground.0), over(ground.1));
            (
                edge,
                (edge.0 - 3.0 * OVER_GROUND_M, edge.1 - 3.0 * OVER_GROUND_M),
            )
        };
        maker.quad(
            [(*b, floor_m), (*a, floor_m), (*a, edge.0), (*b, edge.1)],
            side,
        );
        maker.quad(
            [(*a_out, out.0), (*b_out, out.1), (*b, edge.1), (*a, edge.0)],
            top,
        );
        if !basin.kind.has_rim() {
            continue;
        }
        // Outside, down into the ground, or up to where it is higher.
        let low = (
            out.0.min(ground.0) - RIM_INTO_M,
            out.1.min(ground.1) - RIM_INTO_M,
        );
        let high = |rim_m: f64, ground_m: f64| {
            if ground_m > rim_m {
                ground_m + OVER_GROUND_M
            } else {
                rim_m
            }
        };
        let high = (high(out.0, ground.0), high(out.1, ground.1));
        let is_dug_in = ground.0 + ground.1 > out.0 + out.1;
        let outside = [
            (*a_out, low.0),
            (*b_out, low.1),
            (*b_out, high.1),
            (*a_out, high.0),
        ];
        let [one, two, three, four] = outside;
        maker.quad(
            if is_dug_in {
                [two, one, four, three]
            } else {
                outside
            },
            top,
        );
    }
}

/// Builds the pools, ponds and tunnels whose first corner lies in a tile, and its caves and
/// crags, or `None` if there are none.
pub fn build_basin_mesh(tile: &TerrainTile) -> Option<BasinMesh> {
    let site = Site::of(tile.id());
    let is_here = |basin: &&Basin| basin.begins_here();
    let mut basins = tile.basins().iter().filter(is_here).peekable();
    let mut bores = tile
        .bores()
        .iter()
        .filter(|bore| bore.begins_here())
        .peekable();
    let (at, height_m) = match (basins.peek(), bores.peek()) {
        (Some(basin), _) => {
            let corner = basin.corners.first()?;
            (site.at(corner.u, corner.v), basin.level_m)
        }
        (None, Some(bore)) => {
            let section = bore.sections.first()?;
            (site.at(section.left[0], section.left[1]), section.floor_m)
        }
        (None, None) => {
            let caves = tile.caves().iter().filter_map(|cave| cave.sections.first());
            let crags = tile.crags().iter().map(|crag| (crag.at, crag.base_m));
            let mut rocks = caves.map(|cut| (cut.at, cut.floor_m)).chain(crags);
            let ([u, v], height_m) = rocks.next()?;
            (site.at(u, v), height_m)
        }
    };
    let center = site.place(at, height_m).to_ecef();
    let mut mesh = BasinMesh {
        center,
        ..BasinMesh::default()
    };
    for basin in basins {
        let inner = basin.outline(&site);
        if signed_area_m2(&inner) <= 0.0 {
            continue;
        }
        let wide_m = if basin.kind.has_rim() {
            RIM_WIDE_M
        } else {
            BANK_WIDE_M
        };
        let outer = Basin::grown(&inner, wide_m);
        let maker = |part| Maker {
            site: &site,
            center,
            part,
        };
        add_solid(&mut maker(&mut mesh.solid), basin, &inner, &outer);
        let water = if basin.kind.has_rim() {
            &mut mesh.clear
        } else {
            &mut mesh.murky
        };
        maker(water).level(&inner, basin.level_m, [1.0; 4]);
    }
    for bore in bores {
        let mut maker = Maker {
            site: &site,
            center,
            part: &mut mesh.solid,
        };
        add_bore(&mut maker, bore, &site);
    }
    let mut maker = Maker {
        site: &site,
        center,
        part: &mut mesh.rock,
    };
    for cave in tile.caves() {
        add_cave(&mut maker, cave, &site);
    }
    for crag in tile.crags() {
        add_crag(&mut maker, crag, &site);
    }
    let is_empty = mesh.solid.indices.is_empty() && mesh.rock.indices.is_empty();
    (!is_empty).then_some(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build_mesh;
    use crate::cut::reach;

    /// A tile of level ground 20 m high with a pool 10 m by 5 m, whose west side is so
    /// far from the west edge of the tile, in metres.
    fn with_pool(west_m: f64, kind: BasinKind) -> TerrainTile {
        let id = TileId::containing(15, 0.5935, -2.0682);
        let site = Site::of(id);
        let corner = |east: f64, north: f64| BasinCorner {
            u: (west_m + east) / site.east_m,
            v: (200.0 + north) / site.north_m,
            ground_m: 20.0,
        };
        let basin = Basin {
            kind,
            corners: vec![
                corner(0.0, 0.0),
                corner(10.0, 0.0),
                corner(10.0, 5.0),
                corner(0.0, 5.0),
            ],
            level_m: 19.9,
            depth_m: 1.6,
        };
        TerrainTile::flat(id, 65, 20.0)
            .unwrap()
            .with_basins(vec![basin])
    }

    #[test]
    fn one_dives_from_the_ends_of_a_pool_along_it() {
        let spots = diving_spots_of(&with_pool(300.0, BasinKind::Pool));
        let [pool] = spots.as_slice() else {
            panic!("{spots:?}")
        };
        let ways: Vec<i32> = (pool.iter())
            .map(|spot| spot.heading_rad.to_degrees().round() as i32)
            .collect();
        assert_eq!(pool.len(), 2, "{pool:?}");
        assert!(ways.contains(&90) && ways.contains(&-90), "{ways:?}");
        assert!(
            pool.iter()
                .all(|spot| (9.0..10.1).contains(&spot.long_m) && spot.rim.height_m > 19.9)
        );
        assert!(diving_spots_of(&with_pool(300.0, BasinKind::Pond)).is_empty());
    }

    fn area_m2(positions: &[[f32; 3]], indices: &[u32], up: DVec3) -> f64 {
        let at = |index: u32| {
            let [x, y, z] = positions[index as usize];
            DVec3::new(f64::from(x), f64::from(y), f64::from(z))
        };
        let (triangles, _) = indices.as_chunks::<3>();
        triangles
            .iter()
            .map(|[a, b, c]| (at(*b) - at(*a)).cross(at(*c) - at(*a)).dot(up) * 0.5)
            .sum()
    }

    #[test]
    fn a_tile_with_a_pool_reads_back_and_one_without_is_as_it_was() {
        let tile = with_pool(100.0, BasinKind::Pool);
        let read = TerrainTile::decode(&tile.encode()).unwrap();
        let (a, b) = (&tile.basins()[0], &read.basins()[0]);
        assert_eq!((a.kind, a.corners.len()), (b.kind, b.corners.len()));
        assert!((a.level_m - b.level_m).abs() < 0.01 && (a.depth_m - b.depth_m).abs() < 0.01);
        for (a, b) in a.corners.iter().zip(&b.corners) {
            assert!((a.u - b.u).abs() < 1e-4 && (a.v - b.v).abs() < 1e-4);
        }
        assert_eq!(read, TerrainTile::decode(&read.encode()).unwrap());
        let bytes = tile.encode();
        assert!(TerrainTile::decode(&bytes[..bytes.len() - 1]).is_err());
        let bare = tile.with_basins(Vec::new()).encode();
        assert_eq!(bare[4], 1);
    }

    #[test]
    fn the_ground_has_an_opening_as_large_as_the_pool_and_its_rim() {
        let tile = with_pool(100.0, BasinKind::Pool);
        // Pieces of the ground lie a little over each other, so their areas do not add up: count
        // the places without any ground instead.
        let open_m2 = |tile: &TerrainTile| {
            const STEP_M: f64 = 0.083;
            let mesh = build_mesh(tile, 0.0, 1.0);
            let site = Site::of(tile.id());
            let places: Vec<At> = mesh
                .uvs
                .iter()
                .map(|[u, v]| site.at(f64::from(*u), 1.0 - f64::from(*v)))
                .collect();
            let [west, south, east, north] = reach(&tile.basins()[0].opening(&site));
            let (west, south) = (west.max(0.0) - 1.0, south.max(0.0) - 1.0);
            let columns = ((east + 1.0 - west) / STEP_M) as usize;
            let rows = ((north + 1.0 - south) / STEP_M) as usize;
            let mut is_open = vec![true; columns * rows];
            for triangle in mesh.indices.as_chunks::<3>().0 {
                let corners = triangle.map(|index| places[index as usize]);
                let [left, low, right, high] = reach(&corners);
                if left > east + 1.0 || right < west || low > north + 1.0 || high < south {
                    continue;
                }
                for (number, is_open) in is_open.iter_mut().enumerate() {
                    let at = (
                        west + (number % columns) as f64 * STEP_M,
                        south + (number / columns) as f64 * STEP_M,
                    );
                    let [a, b, c] = corners;
                    let is_in = [(a, b), (b, c), (c, a)]
                        .iter()
                        .all(|(a, b)| signed_area_m2(&[*a, *b, at]) >= 0.0);
                    // What is beyond the tile is a neighbour's.
                    *is_open &= !is_in && at.0 >= 0.0 && at.1 >= 0.0;
                }
            }
            is_open.iter().filter(|is_open| **is_open).count() as f64 * STEP_M * STEP_M
        };
        let opening = open_m2(&tile);
        let wanted = (10.0 + 2.0 * RIM_WIDE_M) * (5.0 + 2.0 * RIM_WIDE_M);
        assert!(
            (opening - wanted).abs() < wanted * 0.02,
            "{opening} {wanted}"
        );
        // The neighbour a pool reaches into has only that part of it cut out.
        let over_the_edge = with_pool(-4.0, BasinKind::Pond);
        let opening = open_m2(&over_the_edge);
        assert!((opening - 30.0).abs() < 1.0, "{opening}");
        assert!(build_basin_mesh(&over_the_edge).is_none());
    }

    #[test]
    fn a_pool_has_a_floor_and_sides_and_level_water() {
        for kind in BasinKind::ALL {
            let tile = with_pool(100.0, kind);
            let up = tile.id().bounds().center().to_ecef().normalize_or(DVec3::Z);
            let mesh = build_basin_mesh(&tile).unwrap();
            let (water, other) = if kind.has_rim() {
                (&mesh.clear, &mesh.murky)
            } else {
                (&mesh.murky, &mesh.clear)
            };
            assert!(other.indices.is_empty());
            assert_eq!(water.flat_m.len(), water.positions.len());
            let water = area_m2(&water.positions, &water.indices, up);
            assert!((water - 50.0).abs() < 1.0, "{water}");
            // Seen from above, all of it is floor and rim or bank.
            let wide_m = if kind.has_rim() {
                RIM_WIDE_M
            } else {
                BANK_WIDE_M
            };
            let solid = area_m2(&mesh.solid.positions, &mesh.solid.indices, up);
            let wanted = (10.0 + 2.0 * wide_m) * (5.0 + 2.0 * wide_m);
            assert!((solid - wanted).abs() < wanted * 0.03, "{solid} {wanted}");
            let normals = mesh.solid.normals.iter();
            assert!(normals.flatten().all(|part| part.is_finite()));
        }
    }

    #[test]
    fn a_fountain_comes_up_where_there_is_most_room() {
        assert!(fountains_of(&with_pool(100.0, BasinKind::Pool)).is_empty());
        let tile = with_pool(100.0, BasinKind::Fountain);
        let [fountain] = fountains_of(&tile)[..] else {
            panic!("not one fountain");
        };
        assert!((fountain.room_m - 2.5).abs() < 0.05, "{fountain:?}");
        let bounds = tile.id().bounds();
        let at = [
            (fountain.place.longitude_rad - bounds.west_rad) / bounds.width_rad(),
            (fountain.place.latitude_rad - bounds.south_rad) / bounds.height_rad(),
        ];
        let footing = tile.basins()[0].footing_at(&Site::of(tile.id()), at[0], at[1]);
        assert_eq!(footing.unwrap().water_m, Some(fountain.place.height_m));
        // The neighbour it reaches into leaves it to the tile it begins in.
        assert!(fountains_of(&with_pool(-4.0, BasinKind::Fountain)).is_empty());
    }

    #[test]
    fn whoever_is_in_a_pool_stands_on_its_floor_under_water() {
        let tile = with_pool(100.0, BasinKind::Pool);
        let site = Site::of(tile.id());
        let at = |east: f64, north: f64| {
            tile.basin_at((100.0 + east) / site.east_m, (200.0 + north) / site.north_m)
        };
        let within = at(5.0, 2.5).unwrap();
        assert!((within.floor_m - 18.3).abs() < 1e-9);
        assert_eq!(within.water_m, Some(19.9));
        let rim = at(-0.2, 2.5).unwrap();
        assert_eq!((rim.floor_m, rim.water_m), (19.9 + RIM_OVER_M, None));
        assert!(at(-1.0, 2.5).is_none() && at(5.0, 7.0).is_none());
    }
}
