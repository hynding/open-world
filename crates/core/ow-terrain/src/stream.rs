//! Creeks: a bed of sand and stones that lies along the ground, and the water that runs
//! in it when there is any.

use crate::basin::{BasinPart, Site};
use crate::cut::{half, reach};
use crate::{TerrainTile, TerrainTileError};
use ow_math::polygon::signed_area_m2;
use ow_math::{DVec3, SeededRng, hypot};
use ow_wire::{ByteReader, ByteWriter};

/// Points are stored in steps of this share of a tile's side: a centimetre in the finest.
const STEPS: f64 = 65_536.0;
/// Lengths are stored as whole centimetres.
const CENTIMETRES_PER_METRE: f64 = 100.0;
/// The most points one creek of a tile may have.
const MAX_POINTS: u64 = 4096;
/// How far over the ground the bed and the water lie, in metres.
const BED_OVER_M: f64 = 0.03;
const WATER_OVER_M: f64 = 0.07;
/// How wide the water is at each stage, as shares of the bed.
const WATER_WIDE: [f64; STREAM_STAGES] = [0.34, 0.56, 0.82];
/// How far the sides of a bed go out and in along its way, as shares of half its width,
/// and over how many metres each does so and back: three waves of it. The left side is
/// so many metres behind the right.
const WANDERS: [(f64, f64); 3] = [(0.14, 23.0), (0.13, 9.1), (0.12, 5.3)];
const LEFT_BEHIND_M: f64 = 71.0;
/// Pieces smaller than this are left out, in square metres.
const LEAST_M2: f64 = 1e-4;
/// The colour of the bed at its sides and in its middle, as linear red, green and blue,
/// and how much lighter and darker it is in patches, as a share.
const BED_SIDE: [f64; 3] = [0.075, 0.07, 0.042];
const BED_MIDDLE: [f64; 3] = [0.2, 0.178, 0.135];
const BED_PATCHES: f64 = 0.28;
/// How wide the parts of a bed are that its colour is made for, as shares of its half.
const BED_PARTS: [f64; 7] = [-1.0, -0.72, -0.4, 0.0, 0.4, 0.72, 1.0];
/// How far apart stones lie along a bed, and how large they are from middle to side, both
/// in metres, and how much of that they are high.
const STONES_APART_M: f64 = 0.22;
const STONE_M: (f64, f64) = (0.09, 0.42);
const STONE_HIGH: f64 = 0.5;
/// How much more often stones are small than large: at 1 each size is as frequent.
const STONES_SMALL: f64 = 1.7;
/// The darkest and the lightest stone, as linear shares of full light.
const STONE_LIGHT: (f64, f64) = (0.16, 0.46);
/// How many sides a stone has.
const STONE_SIDES: usize = 5;
/// Stones are only made in tiles whose samples are nearer to each other than this, in
/// metres. Others are not seen from as near as stones are.
const STONES_BELOW_M: f64 = 12.0;
/// The seed of the stones.
const STONE_SEED: u64 = 0x5703E;
/// How wet the land has to be, 0 to 1, for each stage of a creek that runs all year and
/// one that only runs after rain.
const ALL_YEAR_FROM: [f64; STREAM_STAGES] = [0.0, 0.45, 0.8];
const AFTER_RAIN_FROM: [f64; STREAM_STAGES] = [0.4, 0.62, 0.88];

/// How many stages the water of a creek has, from a trickle to all its bed holds.
pub const STREAM_STAGES: usize = 3;

type At = (f64, f64);

/// When a creek has water in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamRuns {
    /// Always.
    AllYear,
    /// Only while the land is wet.
    AfterRain,
}

impl StreamRuns {
    const ALL: [Self; 2] = [Self::AllYear, Self::AfterRain];

    /// The stage of the water, from 0 up to [`STREAM_STAGES`], when the land is so wet, 0
    /// to 1. `None` when the bed is dry.
    pub fn stage(self, wet: f64) -> Option<usize> {
        let from = match self {
            Self::AllYear => ALL_YEAR_FROM,
            Self::AfterRain => AFTER_RAIN_FROM,
        };
        from.iter().rposition(|from| wet >= *from)
    }
}

/// A creek, or the part of one that is in or near a tile.
#[derive(Debug, Clone, PartialEq)]
pub struct Stream {
    /// When there is water in it.
    pub runs: StreamRuns,
    /// How wide its bed is, in metres.
    pub wide_m: f64,
    /// How far from where the creek begins the first point is, in metres.
    pub from_m: f64,
    /// The middle of the bed, the way the water runs, as shares of the tile's side: how
    /// far east of its west edge and how far north of its south edge. Points may lie
    /// outside the tile.
    pub points: Vec<[f64; 2]>,
}

/// What there is at a place in the bed of a creek.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreamAt {
    /// When there is water in it.
    pub runs: StreamRuns,
    /// How far from the middle of the bed it is, as a share: 1 is the side.
    pub aside: f64,
}

impl StreamAt {
    /// Whether water runs there when the land is so wet, 0 to 1.
    pub fn is_wet(&self, wet: f64) -> bool {
        self.runs
            .stage(wet)
            .and_then(|stage| WATER_WIDE.get(stage))
            .is_some_and(|wide| self.aside < *wide)
    }
}

/// One straight piece of a creek.
struct Reach {
    /// Its ends, and from each the way to the right side of the bed and to the left.
    ends: [(At, [At; 2]); 2],
    /// How far from where the creek begins its ends are, in metres.
    along_m: [f64; 2],
}

impl Reach {
    /// The place so far along it and to its left, both as shares.
    fn at(&self, along: f64, left: f64) -> At {
        let end = |(at, [right_side, left_side]): (At, [At; 2])| {
            let to = if left < 0.0 { right_side } else { left_side };
            (at.0 + to.0 * left.abs(), at.1 + to.1 * left.abs())
        };
        let [a, b] = self.ends.map(end);
        (a.0 + (b.0 - a.0) * along, a.1 + (b.1 - a.1) * along)
    }

    /// The part of it between two shares of the way from its middle to its left side.
    fn strip(&self, right: f64, left: f64) -> [At; 4] {
        [
            self.at(0.0, right),
            self.at(1.0, right),
            self.at(1.0, left),
            self.at(0.0, left),
        ]
    }

    /// How far along the creek and to the left of its middle a place is, in metres.
    fn along_and_aside_m(&self, at: At) -> [f64; 2] {
        let [(a, _), (b, _)] = self.ends;
        let way = (b.0 - a.0, b.1 - a.1);
        let length = hypot(way.0, way.1).max(1e-9);
        let from = (at.0 - a.0, at.1 - a.1);
        [
            self.along_m[0] + (from.0 * way.0 + from.1 * way.1) / length,
            (from.1 * way.0 - from.0 * way.1) / length,
        ]
    }
}

/// How far the right side of a bed, or the left, is from its middle so far along it,
/// against how far it is on the whole.
fn wandering(along_m: f64, is_left: bool) -> f64 {
    let along_m = along_m + if is_left { LEFT_BEHIND_M } else { 0.0 };
    WANDERS.iter().fold(1.0, |wide, (share, over_m)| {
        wide + share * (along_m * std::f64::consts::TAU / over_m).sin()
    })
}

impl Stream {
    fn reaches(&self, site: &Site) -> Vec<Reach> {
        let points: Vec<At> = self.points.iter().map(|[u, v]| site.at(*u, *v)).collect();
        let ways: Vec<(At, f64)> = points
            .windows(2)
            .map(|pair| match pair {
                [a, b] => {
                    let (east, north) = (b.0 - a.0, b.1 - a.1);
                    let length = hypot(east, north).max(1e-9);
                    ((east / length, north / length), length)
                }
                _ => ((1.0, 0.0), 0.0),
            })
            .collect();
        let mut along_m = self.from_m;
        let ends: Vec<(At, [At; 2], f64)> = points
            .iter()
            .enumerate()
            .filter_map(|(index, at)| {
                let next = ways.get(index);
                let before = index.checked_sub(1).and_then(|before| ways.get(before));
                if let Some((_, length)) = before {
                    along_m += length;
                }
                let (one, two) = (before.or(next)?.0, next.or(before)?.0);
                // Across the middle of the bend, and at a sharp one not too far.
                let both = (1.0 + one.0 * two.0 + one.1 * two.1).max(0.7);
                let side = |is_left: bool| {
                    let sign = if is_left { 1.0 } else { -1.0 };
                    let half_m = sign * self.wide_m * 0.5 * wandering(along_m, is_left) / both;
                    (-(one.1 + two.1) * half_m, (one.0 + two.0) * half_m)
                };
                Some((*at, [side(false), side(true)], along_m))
            })
            .collect();
        ends.windows(2)
            .filter_map(|pair| match pair {
                [(a, a_sides, a_m), (b, b_sides, b_m)] => Some(Reach {
                    ends: [(*a, *a_sides), (*b, *b_sides)],
                    along_m: [*a_m, *b_m],
                }),
                _ => None,
            })
            .collect()
    }

    pub(crate) fn at(&self, site: &Site, u: f64, v: f64) -> Option<StreamAt> {
        let at = site.at(u, v);
        self.reaches(site).iter().find_map(|reach| {
            let [along_m, aside_m] = reach.along_and_aside_m(at);
            let half_m = self.wide_m * 0.5 * wandering(along_m, aside_m > 0.0);
            let is_there = (reach.along_m[0]..=reach.along_m[1]).contains(&along_m);
            (is_there && aside_m.abs() < half_m).then(|| StreamAt {
                runs: self.runs,
                aside: aside_m.abs() / half_m,
            })
        })
    }

    /// The place in the middle of the bed that is nearest to one, both as shares of the
    /// tile's side, and how far off it is, in metres.
    pub(crate) fn nearest(&self, site: &Site, to: [f64; 2]) -> Option<([f64; 2], f64)> {
        let from = site.at(to[0], to[1]);
        self.points
            .windows(2)
            .filter_map(|pair| {
                let [one, two] = pair else { return None };
                let (a, b) = (site.at(one[0], one[1]), site.at(two[0], two[1]));
                let way = (b.0 - a.0, b.1 - a.1);
                let length2 = (way.0 * way.0 + way.1 * way.1).max(1e-12);
                let along = ((from.0 - a.0) * way.0 + (from.1 - a.1) * way.1) / length2;
                let along = along.clamp(0.0, 1.0);
                let away_m = hypot(a.0 + way.0 * along - from.0, a.1 + way.1 * along - from.1);
                let between = |axis: usize| {
                    let end = |point: &[f64; 2]| point.get(axis).copied().unwrap_or(0.0);
                    end(one) + (end(two) - end(one)) * along
                };
                Some(([between(0), between(1)], away_m))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    pub(crate) fn write(&self, w: &mut ByteWriter) {
        let runs = StreamRuns::ALL.iter().position(|runs| *runs == self.runs);
        w.u8(runs.unwrap_or(0) as u8);
        let centimetres = |metres: f64| (metres * CENTIMETRES_PER_METRE).round().max(0.0) as u64;
        w.varint(centimetres(self.wide_m));
        w.varint(centimetres(self.from_m));
        w.varint(self.points.len() as u64);
        let mut before = [0_i64; 2];
        for point in &self.points {
            let now = point.map(|share| (share * STEPS).round() as i64);
            for (now, before) in now.iter().zip(before) {
                w.signed_varint(now - before);
            }
            before = now;
        }
    }

    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Self, TerrainTileError> {
        let runs = StreamRuns::ALL
            .get(usize::from(r.u8()?))
            .copied()
            .ok_or(TerrainTileError::BadStream)?;
        let wide_m = r.varint()? as f64 / CENTIMETRES_PER_METRE;
        let from_m = r.varint()? as f64 / CENTIMETRES_PER_METRE;
        let count = r.varint()?;
        if !(2..=MAX_POINTS).contains(&count) {
            return Err(TerrainTileError::BadStream);
        }
        let mut before = [0_i64; 2];
        let mut points = Vec::with_capacity(count as usize);
        for _ in 0..count {
            for part in &mut before {
                *part = part.saturating_add(r.signed_varint()?);
            }
            points.push(before.map(|part| part as f64 / STEPS));
        }
        Ok(Self {
            runs,
            wide_m,
            from_m,
            points,
        })
    }
}

/// The beds of the creeks of a tile, and their water at each stage.
///
/// Positions are metres from `center` in the Earth-centred frame's orientation, as in a
/// [`crate::TerrainMesh`]. In each part `flat_m` is how far along the creek and to the
/// left of its middle a vertex is, for a pattern that goes with the water.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StreamMesh {
    /// The point the positions are relative to, in Earth-centred metres.
    pub center: DVec3,
    /// The beds.
    pub bed: BasinPart,
    /// The water of the creeks that run all year, at each stage.
    pub all_year: [BasinPart; STREAM_STAGES],
    /// The water of those that run after rain, at each stage.
    pub after_rain: [BasinPart; STREAM_STAGES],
}

/// The ground of a tile, as the triangles it is drawn with.
struct Drape<'a> {
    tile: &'a TerrainTile,
    site: Site,
    center: DVec3,
    /// How far apart the samples are, east and north, in metres.
    cell_m: At,
}

impl Drape<'_> {
    /// Lays a convex piece, counter-clockwise, so far over the ground, in metres. What is
    /// outside the tile is left out.
    fn lay(
        &self,
        piece: &[At; 4],
        over_m: f64,
        color: &dyn Fn([f64; 2]) -> [f32; 4],
        flat_m: &dyn Fn(At) -> [f64; 2],
        part: &mut BasinPart,
    ) {
        let last = i32::from(self.tile.samples()) - 2;
        let [west, south, east, north] = reach(piece);
        let cells = |from: f64, to: f64, cell: f64| {
            ((from / cell).floor() as i32).max(0)..=((to / cell).floor() as i32).min(last)
        };
        for row in cells(south, north, self.cell_m.1) {
            for column in cells(west, east, self.cell_m.0) {
                let corner = |right: i32, up: i32| {
                    let at = (
                        f64::from(column + right) * self.cell_m.0,
                        f64::from(row + up) * self.cell_m.1,
                    );
                    (at, f64::from(self.tile.height_m(column + right, row + up)))
                };
                let (a, b, c, d) = (corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1));
                for triangle in [[a, b, c], [a, c, d]] {
                    self.lay_on(triangle, piece, over_m, color, flat_m, part);
                }
            }
        }
    }

    fn lay_on(
        &self,
        triangle: [(At, f64); 3],
        piece: &[At; 4],
        over_m: f64,
        color: &dyn Fn([f64; 2]) -> [f32; 4],
        flat_m: &dyn Fn(At) -> [f64; 2],
        part: &mut BasinPart,
    ) {
        let [a, b, c] = triangle;
        let within = [(a, b), (b, c), (c, a)]
            .into_iter()
            .fold(piece.to_vec(), |left, (from, to)| {
                half(&left, from.0, to.0, 1.0)
            });
        if signed_area_m2(&within) < LEAST_M2 {
            return;
        }
        // The slope of the triangle to the east and to the north.
        let (one, two) = (
            (b.0.0 - a.0.0, b.0.1 - a.0.1, b.1 - a.1),
            (c.0.0 - a.0.0, c.0.1 - a.0.1, c.1 - a.1),
        );
        let across = one.0 * two.1 - one.1 * two.0;
        let slope = (
            (one.2 * two.1 - one.1 * two.2) / across,
            (one.0 * two.2 - one.2 * two.0) / across,
        );
        let height_m = |at: At| a.1 + slope.0 * (at.0 - a.0.0) + slope.1 * (at.1 - a.0.1) + over_m;
        let point =
            |at: At, up_m: f64| self.site.place(at, height_m(at) + up_m).to_ecef() - self.center;
        let middle = within.first().copied().unwrap_or_default();
        let east = point((middle.0 + 1.0, middle.1), 0.0) - point(middle, 0.0);
        let north = point((middle.0, middle.1 + 1.0), 0.0) - point(middle, 0.0);
        let normal = east.cross(north).normalize_or(DVec3::Z);
        let base = part.positions.len() as u32;
        for at in &within {
            let flat = flat_m(*at);
            push(part, point(*at, 0.0), normal, color(flat), flat);
        }
        for corner in 1..(within.len() as u32).saturating_sub(1) {
            part.indices
                .extend([base, base + corner, base + corner + 1]);
        }
    }

    /// Puts a stone on the ground, `size_m` from its middle to its side.
    fn stone(&self, at: At, size_m: f64, rng: &mut SeededRng, part: &mut BasinPart) {
        let [_, _, wide_m, high_m] = self.site.reach();
        if !(0.0..wide_m).contains(&at.0) || !(0.0..high_m).contains(&at.1) {
            return;
        }
        let light = STONE_LIGHT.0 + (STONE_LIGHT.1 - STONE_LIGHT.0) * rng.next_f64();
        let color = [
            light as f32,
            (light * 0.95) as f32,
            (light * 0.86) as f32,
            1.0,
        ];
        let ground_m = self.tile.sample_height_m(at.0 / wide_m, at.1 / high_m);
        let point = |east_m: f64, north_m: f64, up_m: f64| {
            let at = (at.0 + east_m, at.1 + north_m);
            self.site.place(at, ground_m + up_m).to_ecef() - self.center
        };
        let turn = rng.next_f64();
        let long = 1.0 + 0.6 * rng.next_f64();
        let sides: Vec<DVec3> = (0..STONE_SIDES)
            .map(|side| {
                let (sin, cos) =
                    ((side as f64 + turn) / STONE_SIDES as f64 * std::f64::consts::TAU).sin_cos();
                // It goes into the ground, which may slope.
                point(cos * size_m * long, sin * size_m, -size_m * STONE_HIGH)
            })
            .collect();
        let top = point(size_m * 0.2, 0.0, size_m * STONE_HIGH);
        for (a, b) in sides.iter().zip(sides.iter().cycle().skip(1)) {
            let normal = (*b - *a).cross(top - *a).normalize_or(DVec3::Z);
            let base = part.positions.len() as u32;
            for corner in [*a, *b, top] {
                push(part, corner, normal, color, [0.0; 2]);
            }
            part.indices.extend([base, base + 1, base + 2]);
        }
    }

    /// Strews stones over a piece of a bed.
    fn strew(&self, stream: &Stream, reach: &Reach, part: &mut BasinPart) {
        let [from_m, to_m] = reach.along_m;
        let first = (from_m / STONES_APART_M).ceil().max(0.0) as u64;
        let end = (to_m / STONES_APART_M).ceil().max(0.0) as u64;
        for index in first..end {
            // Its number in the creek and how wide that is are the same in every tile.
            let wide = (stream.wide_m * CENTIMETRES_PER_METRE).round() as u64;
            let mut rng = SeededRng::new(STONE_SEED).fork(wide).fork(index);
            let along = (index as f64 * STONES_APART_M - from_m) / (to_m - from_m).max(1e-9);
            let aside = rng.next_f64() * 2.1 - 1.05;
            let size_m = STONE_M.0 + (STONE_M.1 - STONE_M.0) * rng.next_f64().powf(STONES_SMALL);
            self.stone(reach.at(along, aside), size_m, &mut rng, part);
        }
    }
}

/// The colour of a bed so far along the creek and to the left of its middle, in metres,
/// where the sides are so far from the middle.
fn bed_color([along_m, aside_m]: [f64; 2], half_m: f64) -> [f32; 4] {
    let to_side = (aside_m.abs() / half_m.max(1e-9)).clamp(0.0, 1.0).powi(2);
    let patch = (along_m * 0.9 + aside_m * 2.1).sin() * (along_m * 0.37 - aside_m * 1.3).cos();
    let light = 1.0 + BED_PATCHES * patch;
    let mut color = [1.0; 4];
    for (channel, (middle, side)) in color.iter_mut().zip(BED_MIDDLE.iter().zip(BED_SIDE)) {
        *channel = ((middle + (side - middle) * to_side) * light) as f32;
    }
    color
}

fn push(part: &mut BasinPart, at: DVec3, normal: DVec3, color: [f32; 4], flat_m: [f64; 2]) {
    let narrow = |v: DVec3| [v.x as f32, v.y as f32, v.z as f32];
    part.positions.push(narrow(at));
    part.normals.push(narrow(normal));
    part.colors.push(color);
    part.flat_m.push(flat_m.map(|metres| metres as f32));
}

/// Builds the creeks of a tile. `None` when it has none.
pub fn build_stream_mesh(tile: &TerrainTile) -> Option<StreamMesh> {
    if tile.streams().is_empty() {
        return None;
    }
    let site = Site::of(tile.id());
    let [_, _, east_m, north_m] = site.reach();
    let cells = f64::from(tile.samples() - 1);
    let (low, high) = tile.height_range_m();
    let middle = (east_m * 0.5, north_m * 0.5);
    let drape = Drape {
        tile,
        site,
        center: site.place(middle, f64::from(low + high) * 0.5).to_ecef(),
        cell_m: (east_m / cells, north_m / cells),
    };
    let mut mesh = StreamMesh {
        center: drape.center,
        ..StreamMesh::default()
    };
    for stream in tile.streams() {
        for reach in stream.reaches(&site) {
            let flat_m = |at: At| reach.along_and_aside_m(at);
            let bed = &mut mesh.bed;
            let color = |at: [f64; 2]| bed_color(at, stream.wide_m * 0.5);
            for pair in BED_PARTS.windows(2) {
                if let [right, left] = pair {
                    let strip = reach.strip(*right, *left);
                    drape.lay(&strip, BED_OVER_M, &color, &flat_m, bed);
                }
            }
            if drape.cell_m.1 < STONES_BELOW_M {
                drape.strew(stream, &reach, bed);
            }
            let stages = match stream.runs {
                StreamRuns::AllYear => &mut mesh.all_year,
                StreamRuns::AfterRain => &mut mesh.after_rain,
            };
            for (part, wide) in stages.iter_mut().zip(WATER_WIDE) {
                let strip = reach.strip(-wide, wide);
                drape.lay(&strip, WATER_OVER_M, &|_| [1.0; 4], &flat_m, part);
            }
        }
    }
    (!mesh.bed.indices.is_empty()).then_some(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::{Geodetic, TileId};

    fn tile() -> TerrainTile {
        let id = TileId::containing(15, 34.04_f64.to_radians(), -118.52_f64.to_radians());
        let heights = (0..35 * 35)
            .map(|index| ((index * 7919) % 13) as f32 + 50.0)
            .collect();
        TerrainTile::new(id, 33, heights, Vec::new())
            .unwrap()
            .with_streams(vec![
                Stream {
                    runs: StreamRuns::AfterRain,
                    wide_m: 3.0,
                    from_m: 120.0,
                    points: vec![[-0.2, 0.1], [0.3, 0.4], [0.5, 0.45], [0.7, 0.9]],
                },
                Stream {
                    runs: StreamRuns::AllYear,
                    wide_m: 2.0,
                    from_m: 0.0,
                    points: vec![[0.8, 0.1], [0.82, 0.3]],
                },
            ])
    }

    #[test]
    fn creeks_survive_encoding() {
        let tile = tile();
        let back = TerrainTile::decode(&tile.encode()).unwrap();
        assert_eq!(back.streams().len(), 2);
        for (was, is) in tile.streams().iter().zip(back.streams()) {
            assert_eq!((was.runs, was.wide_m), (is.runs, is.wide_m));
            assert_eq!(was.from_m, is.from_m);
            for (was, is) in was.points.iter().flatten().zip(is.points.iter().flatten()) {
                assert!((was - is).abs() < 1.0 / STEPS);
            }
        }
        let bytes = tile.encode();
        for cut in 0..bytes.len() {
            assert!(TerrainTile::decode(&bytes[..cut]).is_err(), "cut at {cut}");
        }
    }

    #[test]
    fn a_bed_lies_on_the_ground_as_it_is_drawn() {
        let tile = tile();
        let mesh = build_stream_mesh(&tile).unwrap();
        let ground = crate::build_mesh(&tile, 0.0, 1.0);
        let place = |center: DVec3, at: &[f32; 3]| {
            center + DVec3::new(f64::from(at[0]), f64::from(at[1]), f64::from(at[2]))
        };
        // Every corner of the water is as far over the triangle of the ground under it.
        let water = &mesh.all_year[1];
        assert!(!water.indices.is_empty());
        for at in &water.positions {
            let at = place(mesh.center, at);
            let up = Geodetic::from_ecef(at).to_ecef().normalize_or(DVec3::Z);
            let over = ground
                .indices
                .as_chunks::<3>()
                .0
                .iter()
                .find_map(|triangle| {
                    let [a, b, c] = triangle
                        .map(|index| place(ground.center, &ground.positions[index as usize]));
                    let normal = (b - a).cross(c - a).normalize_or(DVec3::Z);
                    let over_m = (at - a).dot(normal) / up.dot(normal);
                    let foot = at - up * over_m;
                    let is_in = [(a, b), (b, c), (c, a)]
                        .iter()
                        .all(|(from, to)| (*to - *from).cross(foot - *from).dot(normal) > -0.5);
                    is_in.then_some(over_m)
                });
            let over_m = over.unwrap();
            assert!((over_m - WATER_OVER_M).abs() < 0.03, "{over_m}");
        }
    }

    #[test]
    fn water_comes_with_the_rain() {
        assert_eq!(StreamRuns::AllYear.stage(0.0), Some(0));
        assert_eq!(StreamRuns::AfterRain.stage(0.1), None);
        assert_eq!(StreamRuns::AfterRain.stage(1.0), Some(STREAM_STAGES - 1));
        let tile = tile();
        let middle = tile.stream_at(0.4, 0.425).unwrap();
        assert!(middle.aside < 0.1);
        assert!(middle.is_wet(0.9) && !middle.is_wet(0.1));
        assert!(tile.stream_at(0.4, 0.6).is_none());
        // The nearest of those that run.
        let (at, runs) = tile.stream_near([0.4, 0.43], 40.0, &|_| true).unwrap();
        assert_eq!(runs, StreamRuns::AfterRain);
        assert!((at[0] - 0.4).abs() < 0.02 && (at[1] - 0.425).abs() < 0.02);
        let all_year = |runs: StreamRuns| runs == StreamRuns::AllYear;
        assert!(tile.stream_near([0.4, 0.43], 40.0, &all_year).is_none());
    }

    #[test]
    fn a_creek_is_as_wide_as_it_is_said_to_be() {
        let mesh = build_stream_mesh(&tile()).unwrap();
        let area = |part: &BasinPart| -> f64 {
            part.indices
                .as_chunks::<3>()
                .0
                .iter()
                .map(|triangle| {
                    let [a, b, c] = triangle.map(|index| part.flat_m[index as usize]);
                    let at = |p: [f32; 2]| (f64::from(p[0]), f64::from(p[1]));
                    signed_area_m2(&[at(a), at(b), at(c)])
                })
                .sum()
        };
        let site = Site::of(tile().id());
        let ends = [site.at(0.8, 0.1), site.at(0.82, 0.3)];
        let length = (ends[1].0 - ends[0].0).hypot(ends[1].1 - ends[0].1);
        let wide = area(&mesh.all_year[2]) / length;
        let ends = [0.0, length]
            .iter()
            .flat_map(|at| [wandering(*at, true), wandering(*at, false)])
            .sum::<f64>()
            / 4.0;
        assert!((wide - 2.0 * WATER_WIDE[2] * ends).abs() < 0.03, "{wide}");
    }
}
