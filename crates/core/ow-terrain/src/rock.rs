//! Rock that heights cannot give the shape of: caves, arches and rocks that lean over.
//!
//! A cave is a way cut across at sections, each an arch over a floor. It has a skin of rock
//! outside as well, which is seen wherever the ground does not cover it: at its mouth, and
//! all round where it stands free. The ground is taken out where it would run through the
//! room inside. A crag is a rock on the ground that is wider than its foot.

use crate::basin::{Maker, Site};
use crate::{InBore, TerrainTile, TerrainTileError};
use ow_geo::Geodetic;
use ow_math::{SeededRng, hypot, lerp, smoothstep};
use ow_wire::{ByteReader, ByteWriter};
use std::f64::consts::{PI, TAU};

type At = (f64, f64);

/// Places are stored in steps of this share of a tile's side: a centimetre in the finest.
const STEPS: f64 = 65_536.0;
/// Lengths and heights are stored as whole centimetres.
const CENTIMETRES_PER_METRE: f64 = 100.0;
/// The most sections a cave may have.
const MAX_SECTIONS: u64 = 1024;
/// How many pieces an arch is made of from one foot to the other.
const ARCH: usize = 14;
/// How far rough rock stands back from the smooth shape of a wall inside, at the most, in
/// metres. It never stands into the room.
const ROUGH_M: f64 = 0.4;
/// How much of its thickness the outside of a rock is rough by.
const ROUGH_OUT: f64 = 0.5;
/// How large the lumps of rock are, in metres.
const LUMP_M: f64 = 2.3;
/// How large the bulges of the outside are, in metres, and how far they stand out at the most,
/// as a share of its thickness.
const BULGE_M: f64 = 5.5;
const BULGES: f64 = 1.5;
/// How many sections it takes the bulges to come to nothing where the ground covers the rock.
const LEVELS_OUT: f64 = 3.0;
/// How much wider the outside is at the ground than its thickness alone makes it, as a share
/// of its half width.
const FLARE: f64 = 0.22;
/// How far the outline of a crag goes in and out, and how uneven its top is, as shares of its
/// reach and of how high it is over its edge.
const UNEVEN: [f64; 2] = [0.13, 0.55];
/// How thick the rock over a cave is where the ground covers it, in metres. Nobody sees it: it
/// keeps the sun out, for the ground casts no shadow.
const COVERED_M: f64 = 0.6;
/// How far behind its last section a shut cave ends, in metres, or half its width.
const ENDS_M: f64 = 1.2;
/// How far the rock round a mouth stands out from it at the most, in metres.
const FACE_M: f64 = 1.5;
/// How high the ledges of a rock are, in metres, and how far they stand out, in metres.
const LEDGE_M: f64 = 0.7;
const LEDGES_M: f64 = 0.45;
/// How far the outside goes down into the ground, in metres.
const INTO_M: f64 = 2.0;
/// How far over the middle of an arch someone still counts as under it, in metres.
const UNDER_M: f64 = 0.3;
/// Into how many strips across a cave the ground over it is cut to be taken out, and how
/// long a piece is along it at the most, in metres.
const STRIPS: usize = 10;
const PIECE_M: f64 = 0.7;
/// How far over the smooth inside of the rock the ground still has to be taken out, in metres.
const SPARE_M: f64 = ROUGH_M + 0.15;
/// How far in the light of day reaches, in metres, and how much of it is left there.
const LIGHT_REACHES_M: f64 = 14.0;
const LIGHT_LEFT: f64 = 0.12;
/// How deep the hollow in the top of a tide pool is under its rim, and how far under that its
/// water stands, in metres.
const POOL_DEEP_M: f64 = 0.4;
const POOL_FULL_TO_M: f64 = 0.12;
/// How far the water goes from the middle of a tide pool, as a share of its reach: under the
/// rock of the rim.
const POOL_WIDE: f64 = 0.76;
/// How rough a tide pool is that the sea has worn smooth, as a share of what other rocks are:
/// its hollow and round that.
const POOL_ROUGH: [f64; 2] = [0.3, 0.9];
/// The rim of its hollow, as a share of its reach, and by what share that goes in and out.
const POOL_RIM: f64 = 0.8;
const POOL_BAYS: f64 = 0.2;
/// How wide the rock outside the rim is, as a share of what it is in the middle, from and to.
const POOL_SIDES: [f64; 2] = [0.7, 2.1];
/// How much higher the rim is here and there than the water needs, at the most, in metres.
const POOL_RISES_M: f64 = 0.3;
/// Into how many pieces a crag is cut round about.
const ROUND: usize = 28;
/// Into how many parts it is cut between one level of its shape and the next.
const PARTS: usize = 2;

/// What a rock is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stone {
    /// The tan sandstone of the hills.
    Sandstone,
    /// The dark rock of the shore.
    Shore,
    /// The same, worn low by the sea, with a hollow in its top that the tide leaves full: a
    /// [`Crag`] of it is a tide pool.
    TidePool,
}

impl Stone {
    const ALL: [Self; 3] = [Self::Sandstone, Self::Shore, Self::TidePool];

    /// Its colour and that of the floor of a cave in it, as linear red, green and blue.
    fn colors(self) -> [[f64; 3]; 2] {
        match self {
            Self::Sandstone => [[0.36, 0.26, 0.17], [0.3, 0.22, 0.14]],
            Self::Shore | Self::TidePool => [[0.17, 0.14, 0.11], [0.14, 0.12, 0.09]],
        }
    }

    fn write(self, w: &mut ByteWriter) {
        let kind = Self::ALL.iter().position(|kind| *kind == self);
        w.u8(kind.unwrap_or(0) as u8);
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Self, TerrainTileError> {
        let kind = usize::from(r.u8()?);
        Self::ALL
            .get(kind)
            .copied()
            .ok_or(TerrainTileError::BadRock)
    }
}

/// A cave cut across.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaveSection {
    /// The middle of its floor, as shares of the tile's side east and north of its
    /// south-west corner.
    pub at: [f64; 2],
    /// How far the walls are from the middle at the floor, in metres.
    pub half_m: f64,
    /// The height of the floor, in metres above the ellipsoid.
    pub floor_m: f64,
    /// How high the middle of the arch is over that, in metres.
    pub high_m: f64,
    /// How thick the rock over it is, in metres, or 0 where the ground covers it and nobody
    /// sees its outside.
    pub thick_m: f64,
}

/// A cave, or an arch of rock that is open at both ends.
///
/// It lies wholly within the tile that holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct Cave {
    /// What it is in.
    pub stone: Stone,
    /// What tells its rough walls from those of another.
    pub seed: u32,
    /// Whether it has a floor of its own. Otherwise the ground, or the floor of the sea,
    /// goes on in it.
    pub has_floor: bool,
    /// Whether it ends in rock behind its last section, and is not open there too.
    pub is_shut: bool,
    /// How far the top of its mouth leans out over the foot of it, in metres.
    pub leans_m: f64,
    /// Its sections from the mouth inwards, two or more.
    pub sections: Vec<CaveSection>,
}

/// A rock on the ground that is wider above than at its foot, so that one can stand under
/// its edge.
///
/// It lies wholly within the tile that holds it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crag {
    /// What it is made of.
    pub stone: Stone,
    /// What tells its shape from that of another.
    pub seed: u32,
    /// Its middle, as shares of the tile's side east and north of its south-west corner.
    pub at: [f64; 2],
    /// The height of the ground there, in metres above the ellipsoid.
    pub base_m: f64,
    /// Which way its long side goes, in radians clockwise from north.
    pub heading_rad: f64,
    /// How far it reaches from the middle along that and across it, in metres.
    pub half_m: [f64; 2],
    /// How high its top is over the ground in the middle, in metres.
    pub high_m: f64,
    /// How high its edge is over that, in metres.
    pub edge_m: f64,
    /// How large its foot is, as a share of its reach.
    pub foot: f64,
    /// How far the foot is moved to the left of the heading, as a share of its reach
    /// across: the more, the further the other side leans over.
    pub foot_aside: f64,
}

/// The water that stands in a tide pool.
#[derive(Debug, Clone, PartialEq)]
pub struct TidePool {
    /// Its middle, at the height the water stands.
    pub middle: Geodetic,
    /// Its edge, against the clock, at the same height.
    pub edge: Vec<Geodetic>,
}

/// A number from 0 to 1 for each corner of a lattice, the same every time.
fn chance(seed: u32, [x, y, z]: [i64; 3]) -> f64 {
    let mixed = (x.wrapping_mul(0x1f12_3bb5) ^ y.wrapping_mul(0x27d4_eb2f))
        .wrapping_add(z.wrapping_mul(0x1656_67b1))
        .wrapping_add(i64::from(seed) << 32);
    SeededRng::new(mixed as u64).next_f64()
}

/// Smooth lumps from 0 to 1 all through space, `size_m` metres large.
fn lumps(seed: u32, at_m: [f64; 3], size_m: f64) -> f64 {
    let place = at_m.map(|metres| metres / size_m);
    let cell = place.map(|part| part.floor() as i64);
    let share = place.map(|part| smoothstep(0.0, 1.0, part - part.floor()));
    let corner = |x: i64, y: i64, z: i64| {
        let [cx, cy, cz] = cell;
        chance(seed, [cx + x, cy + y, cz + z])
    };
    let row = |y: i64, z: i64| lerp(corner(0, y, z), corner(1, y, z), share[0]);
    let level = |z: i64| lerp(row(0, z), row(1, z), share[1]);
    lerp(level(0), level(1), share[2])
}

/// Large lumps with small ones on them, from 0 to 1.
fn rough(seed: u32, at_m: [f64; 3]) -> f64 {
    let large = lumps(seed, at_m, LUMP_M);
    let small = lumps(seed ^ 0x5bd1, at_m, LUMP_M * 0.37);
    large * 0.7 + small * 0.3
}

/// How far a ledge stands out at a height, in metres, from the middle between the least and
/// the most: hard layers of the rock do, and soft ones are worn back.
fn ledge_m(seed: u32, height_m: f64) -> f64 {
    (lumps(seed ^ 0x9E1, [0.0, 0.0, height_m], LEDGE_M) - 0.5) * LEDGES_M
}

/// A cave as it lies around somebody in it or before it, such as for what is heard there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaveNear {
    /// The nearest of its openings, in the middle between its floor and its ceiling.
    pub mouth: Geodetic,
    /// Its other end there: where it ends in rock, or its other opening.
    pub end: Geodetic,
    /// How long it is, in metres.
    pub long_m: f64,
    /// How wide and how high the nearest opening is, in metres.
    pub mouth_m: [f64; 2],
    /// How far in the place is that was asked for, in metres from the nearest opening; none
    /// for one that is outside.
    pub in_m: Option<f64>,
    /// Whether it ends in rock, and is not open at both ends.
    pub is_shut: bool,
    /// Whether it has a floor of its own. In one without, the sea may go in.
    pub has_floor: bool,
}

/// A section in metres from the tile's south-west corner.
#[derive(Clone, Copy)]
struct Cut {
    at: At,
    /// The way in, and the way to the left of it, of length 1.
    ahead: At,
    left: At,
    /// How far it is from the mouth, and from the nearest opening, in metres.
    along_m: f64,
    in_m: f64,
    of: CaveSection,
}

impl Cut {
    /// A place so far to the left and further in, in metres.
    fn beside(&self, left_m: f64, ahead_m: f64) -> At {
        (
            self.at.0 + self.left.0 * left_m + self.ahead.0 * ahead_m,
            self.at.1 + self.left.1 * left_m + self.ahead.1 * ahead_m,
        )
    }

    /// How high the smooth arch is over the floor so far to the side of its middle.
    fn arch_m(&self, left_m: f64) -> f64 {
        let side = (left_m / self.of.half_m.max(1e-6)).clamp(-1.0, 1.0);
        self.of.high_m * (1.0 - side * side).max(0.0).powf(0.4)
    }

    /// How light it is there, 0 to 1.
    fn light(&self) -> f64 {
        let shut = smoothstep(0.0, LIGHT_REACHES_M, self.in_m);
        lerp(1.0, LIGHT_LEFT, shut)
    }
}

/// Points in a line across, and lines of them.
type Row = Vec<(At, f64)>;
type Rows = Vec<Row>;

impl Cave {
    fn cuts(&self, site: &Site) -> Vec<Cut> {
        let places: Vec<At> = self
            .sections
            .iter()
            .map(|section| site.at(section.at[0], section.at[1]))
            .collect();
        let mut along_m = 0.0;
        let mut cuts: Vec<Cut> = Vec::with_capacity(places.len());
        for (index, (of, at)) in self.sections.iter().zip(&places).enumerate() {
            let before = index
                .checked_sub(1)
                .and_then(|index| places.get(index))
                .unwrap_or(at);
            let after = places.get(index + 1).unwrap_or(at);
            along_m += hypot(at.0 - before.0, at.1 - before.1);
            let way = (after.0 - before.0, after.1 - before.1);
            let long = hypot(way.0, way.1).max(1e-6);
            let ahead = (way.0 / long, way.1 / long);
            cuts.push(Cut {
                at: *at,
                ahead,
                left: (-ahead.1, ahead.0),
                along_m,
                in_m: along_m,
                of: *of,
            });
        }
        if !self.is_shut {
            for cut in &mut cuts {
                cut.in_m = cut.along_m.min(along_m - cut.along_m);
            }
        }
        cuts
    }

    /// The cave between its sections, cut across every so often: the cuts next to `at_m`
    /// along it with the share between them.
    fn between(near: &Cut, far: &Cut, share: f64) -> Cut {
        let mix = |a: f64, b: f64| lerp(a, b, share);
        let pair = |a: At, b: At| (mix(a.0, b.0), mix(a.1, b.1));
        Cut {
            at: pair(near.at, far.at),
            ahead: pair(near.ahead, far.ahead),
            left: pair(near.left, far.left),
            along_m: mix(near.along_m, far.along_m),
            in_m: mix(near.in_m, far.in_m),
            of: CaveSection {
                at: near.of.at,
                half_m: mix(near.of.half_m, far.of.half_m),
                floor_m: mix(near.of.floor_m, far.of.floor_m),
                high_m: mix(near.of.high_m, far.of.high_m),
                thick_m: mix(near.of.thick_m, far.of.thick_m),
            },
        }
    }

    /// What is taken out of the ground of a tile, as counter-clockwise triangles in metres
    /// from its south-west corner: all of it that runs through the room inside.
    pub(crate) fn openings(&self, site: &Site, tile: &TerrainTile) -> Vec<[At; 3]> {
        let mut triangles = Vec::new();
        if !self.has_floor {
            return triangles;
        }
        let ground_m = |at: At| {
            let [_, _, east_m, north_m] = site.reach();
            tile.mesh_height_m(at.0 / east_m, at.1 / north_m)
        };
        for pair in self.cuts(site).windows(2) {
            let [near, far] = pair else { continue };
            let steps = ((far.along_m - near.along_m) / PIECE_M).ceil().max(1.0);
            let mut step = 0.0;
            while step < steps {
                let from = Self::between(near, far, step / steps);
                let to = Self::between(near, far, (step + 1.0) / steps);
                step += 1.0;
                let side = |strip: usize| strip as f64 / STRIPS as f64 * 2.0 - 1.0;
                let across = |cut: &Cut, side: f64| side * (cut.of.half_m + ROUGH_M * 0.5);
                let is_in = |strip: usize| {
                    let (right, left) = (side(strip), side(strip + 1));
                    let corners = [(&from, right), (&to, right), (&to, left), (&from, left)];
                    let found = corners.map(|(cut, side)| {
                        let aside_m = across(cut, side);
                        let over_m = ground_m(cut.beside(aside_m, 0.0)) - cut.of.floor_m;
                        (over_m > 0.0, over_m < cut.arch_m(aside_m) + SPARE_M)
                    });
                    // Some of the piece is over the floor, and some of it under the arch.
                    found.iter().any(|(is_over, _)| *is_over)
                        && found.iter().any(|(_, is_under)| *is_under)
                };
                // Strips side by side are taken out as one.
                let mut begins = None;
                for strip in 0..=STRIPS {
                    if strip < STRIPS && is_in(strip) {
                        begins = begins.or(Some(strip));
                        continue;
                    }
                    let Some(first) = begins.take() else { continue };
                    let (right, left) = (side(first), side(strip));
                    let corners = [(&from, right), (&to, right), (&to, left), (&from, left)];
                    let [a, b, c, d] =
                        corners.map(|(cut, side)| cut.beside(across(cut, side), 0.0));
                    triangles.extend([[a, b, c], [a, c, d]]);
                }
            }
        }
        triangles
    }

    /// What there is of it at a place, as shares of the tile's side.
    pub(crate) fn at(&self, site: &Site, tile: &TerrainTile, u: f64, v: f64) -> Option<InBore> {
        let at = site.at(u, v);
        let cuts = self.cuts(site);
        cuts.windows(2).enumerate().find_map(|(index, pair)| {
            let [near, far] = pair else { return None };
            let way = (far.at.0 - near.at.0, far.at.1 - near.at.1);
            let from = (at.0 - near.at.0, at.1 - near.at.1);
            let long2 = (way.0 * way.0 + way.1 * way.1).max(1e-9);
            let share = (from.0 * way.0 + from.1 * way.1) / long2;
            // A little over the end, for the bends, and as far as it goes behind the last.
            let is_last = self.is_shut && index + 2 == cuts.len();
            let over = if is_last {
                far.of.half_m.min(ENDS_M) / long2.sqrt()
            } else {
                0.05
            };
            if !(-0.05..=1.0 + over).contains(&share) {
                return None;
            }
            let cut = Self::between(near, far, share.clamp(0.0, 1.0));
            let aside_m = (from.1 * way.0 - from.0 * way.1) / long2.sqrt();
            if aside_m.abs() > cut.of.half_m + ROUGH_M {
                return None;
            }
            let floor_m = if self.has_floor {
                cut.of.floor_m
            } else {
                tile.sample_height_m(u, v)
            };
            Some(InBore {
                floor_m,
                ceiling_m: Some(cut.of.floor_m + cut.of.high_m + UNDER_M),
            })
        })
    }

    /// How it lies around a place, given as shares of the tile's side and a height in metres
    /// above the ellipsoid, and how far its nearest opening is, in metres.
    pub(crate) fn near(
        &self,
        site: &Site,
        tile: &TerrainTile,
        [u, v]: [f64; 2],
        height_m: f64,
    ) -> Option<(CaveNear, f64)> {
        let at = site.at(u, v);
        let away_m = |cut: &Cut| hypot(cut.at.0 - at.0, cut.at.1 - at.1);
        let cuts = self.cuts(site);
        let (first, last) = (cuts.first()?, cuts.last()?);
        let is_by_last = !self.is_shut && away_m(last) < away_m(first);
        let (mouth, end) = if is_by_last {
            (last, first)
        } else {
            (first, last)
        };
        let middle = |cut: &Cut| site.place(cut.at, cut.of.floor_m + cut.of.high_m * 0.5);
        let is_in = self
            .at(site, tile, u, v)
            .and_then(|there| there.ceiling_m)
            .is_some_and(|ceiling_m| height_m < ceiling_m);
        let near = CaveNear {
            mouth: middle(mouth),
            end: middle(end),
            long_m: last.along_m,
            mouth_m: [mouth.of.half_m * 2.0, mouth.of.high_m],
            // As the crow flies, which in a cave with bends is a little less than the way.
            in_m: is_in.then(|| away_m(mouth).min(last.along_m)),
            is_shut: self.is_shut,
            has_floor: self.has_floor,
        };
        Some((near, away_m(mouth)))
    }

    /// Where it is, for what has to keep off it: the ends of each stretch that the ground
    /// does not cover, as shares of the tile's side, and how far it reaches from there, in
    /// metres.
    pub(crate) fn reaches(&self) -> impl Iterator<Item = ([f64; 2], [f64; 2], f64)> + '_ {
        self.sections.windows(2).filter_map(|pair| match pair {
            [near, far] if near.thick_m > 0.0 => {
                let wide_m = near.half_m.max(far.half_m) + near.thick_m.max(far.thick_m);
                let out_m = near.thick_m.max(far.thick_m) * (ROUGH_OUT + BULGES * 0.6);
                Some((near.at, far.at, wide_m + out_m))
            }
            _ => None,
        })
    }

    pub(crate) fn write(&self, w: &mut ByteWriter) {
        self.stone.write(w);
        w.varint(u64::from(self.seed));
        w.u8(u8::from(self.has_floor) | u8::from(self.is_shut) << 1);
        w.signed_varint(centimetres(self.leans_m));
        w.varint(self.sections.len() as u64);
        for section in &self.sections {
            for share in section.at {
                w.signed_varint((share * STEPS).round() as i64);
            }
            for metres in [
                section.half_m,
                section.floor_m,
                section.high_m,
                section.thick_m,
            ] {
                w.signed_varint(centimetres(metres));
            }
        }
    }

    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Self, TerrainTileError> {
        let stone = Stone::read(r)?;
        let seed = u32::try_from(r.varint()?).map_err(|_| TerrainTileError::BadRock)?;
        let flags = r.u8()?;
        let leans_m = metres(r)?;
        let count = r.varint()?;
        if !(2..=MAX_SECTIONS).contains(&count) {
            return Err(TerrainTileError::BadRock);
        }
        let mut sections = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let section = CaveSection {
                at: [share(r)?, share(r)?],
                half_m: metres(r)?,
                floor_m: metres(r)?,
                high_m: metres(r)?,
                thick_m: metres(r)?,
            };
            if section.half_m <= 0.0 || section.high_m <= 0.0 || section.thick_m < 0.0 {
                return Err(TerrainTileError::BadRock);
            }
            sections.push(section);
        }
        Ok(Self {
            stone,
            seed,
            has_floor: flags & 1 != 0,
            is_shut: flags & 2 != 0,
            leans_m,
            sections,
        })
    }
}

impl Crag {
    /// How far out it goes each way round, where it would go out by a share of its reach if it
    /// were round.
    fn outline(&self) -> impl Fn(f64, f64) -> f64 + use<> {
        let mut draws = SeededRng::new(u64::from(self.seed) ^ 0x0C2A6);
        let mut next = || draws.range(0.0, TAU);
        let (turns, bays, sides) = ([next(), next()], [next(), next()], [next(), next()]);
        let waves = |turn: f64, [one, other]: [f64; 2], [often, more]: [f64; 2]| {
            (turn * often + one).sin() * 0.6 + (turn * more + other).sin() * 0.4
        };
        let is_pool = self.stone == Stone::TidePool;
        move |turn, share| {
            let even = 1.0 + UNEVEN[0] * waves(turn, turns, [2.0, 3.0]);
            if !is_pool {
                return share * even;
            }
            // The hollow has bays, and the rock round it is narrow here and wide there.
            let hollow = even * (1.0 - POOL_BAYS * 0.5 + POOL_BAYS * waves(turn, bays, [3.0, 5.0]));
            let wide = 0.5 + 0.5 * waves(turn, sides, [1.0, 4.0]);
            let wide = lerp(POOL_SIDES[0], POOL_SIDES[1], wide);
            share.min(POOL_RIM) * hollow + (share - POOL_RIM).max(0.0) * wide
        }
    }

    /// The place so far ahead along its long side and to the left of that, in metres.
    fn place(&self, middle: At, ahead_m: f64, left_m: f64) -> At {
        let (sin, cos) = self.heading_rad.sin_cos();
        (
            middle.0 + sin * ahead_m - cos * left_m,
            middle.1 + cos * ahead_m + sin * left_m,
        )
    }

    /// The water in its hollow, if it is a tide pool.
    pub(crate) fn water(&self, site: &Site) -> Option<TidePool> {
        if self.stone != Stone::TidePool {
            return None;
        }
        let middle = site.at(self.at[0], self.at[1]);
        let height_m = self.base_m + self.high_m - POOL_FULL_TO_M;
        let outline = self.outline();
        let edge = (0..ROUND).map(|step| {
            let turn = TAU * step as f64 / ROUND as f64;
            let share = outline(turn, POOL_WIDE);
            let ahead_m = turn.cos() * share * self.half_m[0];
            let left_m = turn.sin() * share * self.half_m[1];
            site.place(self.place(middle, ahead_m, left_m), height_m)
        });
        Some(TidePool {
            middle: site.place(middle, height_m),
            edge: edge.collect(),
        })
    }

    /// Where its middle is, as shares of the tile's side, and how far it reaches from there,
    /// in metres.
    pub(crate) fn reaches(&self) -> ([f64; 2], f64) {
        let out = match self.stone {
            Stone::TidePool => POOL_RIM * (1.0 + UNEVEN[0]) + 0.35 * POOL_SIDES[1],
            Stone::Sandstone | Stone::Shore => 1.05 + UNEVEN[0],
        };
        (self.at, self.half_m[0].max(self.half_m[1]) * out)
    }

    pub(crate) fn write(&self, w: &mut ByteWriter) {
        self.stone.write(w);
        w.varint(u64::from(self.seed));
        for share in self.at {
            w.signed_varint((share * STEPS).round() as i64);
        }
        let [long_m, wide_m] = self.half_m;
        for hundredths in [
            self.base_m,
            self.heading_rad,
            long_m,
            wide_m,
            self.high_m,
            self.edge_m,
            self.foot,
            self.foot_aside,
        ] {
            w.signed_varint(centimetres(hundredths));
        }
    }

    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Self, TerrainTileError> {
        let crag = Self {
            stone: Stone::read(r)?,
            seed: u32::try_from(r.varint()?).map_err(|_| TerrainTileError::BadRock)?,
            at: [share(r)?, share(r)?],
            base_m: metres(r)?,
            heading_rad: metres(r)?,
            half_m: [metres(r)?, metres(r)?],
            high_m: metres(r)?,
            edge_m: metres(r)?,
            foot: metres(r)?,
            foot_aside: metres(r)?,
        };
        let makes_sense = crag.half_m.iter().all(|metres| *metres > 0.0)
            && crag.edge_m > 0.0
            && crag.high_m > crag.edge_m
            && crag.foot > 0.0;
        if makes_sense {
            Ok(crag)
        } else {
            Err(TerrainTileError::BadRock)
        }
    }
}

fn centimetres(metres: f64) -> i64 {
    (metres * CENTIMETRES_PER_METRE).round() as i64
}

fn metres(r: &mut ByteReader<'_>) -> Result<f64, TerrainTileError> {
    Ok(r.signed_varint()? as f64 / CENTIMETRES_PER_METRE)
}

fn share(r: &mut ByteReader<'_>) -> Result<f64, TerrainTileError> {
    Ok(r.signed_varint()? as f64 / STEPS)
}

/// A colour so light. How light it is is its opacity too, for a renderer that gives the rock
/// a pattern of its own.
fn lit(color: [f64; 3], light: f64) -> [f32; 4] {
    let [red, green, blue] = color.map(|part| (part * light) as f32);
    [red, green, blue, light as f32]
}

/// Adds the rock of a cave: its walls, its floor, its outside and the face round its mouth.
pub(crate) fn add_cave(maker: &mut Maker<'_>, cave: &Cave, site: &Site) {
    let cuts = cave.cuts(site);
    let [rock, floor] = cave.stone.colors();
    let mut inside: Rows = Vec::new();
    let mut outside: Rows = Vec::new();
    let mut floors: Rows = Vec::new();
    let mut lights = Vec::new();
    let bare_cuts = cuts.iter().take_while(|cut| cut.of.thick_m > 0.0).count();
    for (index, cut) in cuts.iter().enumerate() {
        let is_covered_on = bare_cuts < cuts.len();
        let bulges = if is_covered_on {
            (bare_cuts.saturating_sub(index + 1) as f64 / LEVELS_OUT).min(1.0)
        } else {
            1.0
        };
        let CaveSection {
            half_m,
            floor_m,
            high_m,
            thick_m,
            ..
        } = cut.of;
        let thick_m = thick_m.max(COVERED_M);
        // The mouth leans out, the more the higher up, and so does the other end of an arch.
        let leans_m = if index == 0 {
            -cave.leans_m
        } else if index + 1 == cuts.len() && !cave.is_shut {
            cave.leans_m
        } else {
            0.0
        };
        // Both rows begin and end at a foot, which outside goes down into the ground.
        let mut within = Vec::with_capacity(ARCH + 3);
        let mut without = Vec::with_capacity(ARCH + 3);
        for step in 0..=ARCH {
            let turn = PI * step as f64 / ARCH as f64;
            let (across, up) = (-turn.cos(), turn.sin().max(0.0).powf(0.8));
            let up = if step == 0 || step == ARCH { 0.0 } else { up };
            let shape = |half_m: f64, high_m: f64, out_m: f64| {
                let left_m = across * half_m + across * out_m;
                let height_m = floor_m + up * (high_m + out_m);
                (cut.beside(left_m, leans_m * up), height_m)
            };
            let rough_at = |seed: u32, (at, height_m): (At, f64)| {
                rough(cave.seed ^ seed, [at.0, at.1, height_m])
            };
            let smooth = shape(half_m, high_m, 0.0);
            within.push(shape(half_m, high_m, rough_at(1, smooth) * ROUGH_M));
            let wide_m = half_m * (1.0 + FLARE * (1.0 - up) * bulges) + thick_m;
            let smooth = shape(wide_m, high_m + thick_m, 0.0);
            let bulge = lumps(cave.seed ^ 3, [smooth.0.0, smooth.0.1, smooth.1], BULGE_M);
            let out_m = (rough_at(2, smooth) - 0.5) * 2.0 * ROUGH_OUT * thick_m
                + bulge * bulges * BULGES * thick_m
                + ledge_m(cave.seed, smooth.1) * bulges * across.abs();
            without.push(shape(wide_m, high_m + thick_m, out_m));
        }
        if let (Some(first), Some(last)) = (within.first().copied(), within.last().copied()) {
            let middle = cut.beside(0.0, 0.0);
            floors.push(vec![first, (middle, floor_m), last]);
            if !cave.has_floor {
                // Its walls go down to where the ground is.
                let down = |(at, height_m): (At, f64)| (at, height_m - INTO_M);
                within.insert(0, down(first));
                within.push(down(last));
            } else {
                within.insert(0, first);
                within.push(last);
            }
        }
        if let (Some(first), Some(last)) = (without.first().copied(), without.last().copied()) {
            let down = |(at, height_m): (At, f64)| (at, height_m - INTO_M);
            without.insert(0, down(first));
            without.push(down(last));
        }
        inside.push(within);
        outside.push(without);
        lights.push(cut.light());
    }
    let light = |row: usize| lights.get(row).copied().unwrap_or(1.0);
    let in_rock = |row: usize| lit(rock, light(row));
    maker.rows(&inside, true, &in_rock);
    if cave.has_floor {
        maker.rows(&floors, false, &|row| lit(floor, light(row)));
    }
    let bare = lit(rock, 1.0);
    // The outside, and the face of the rock at an open end.
    maker.rows(&outside, false, &|_| bare);
    let face = |maker: &mut Maker<'_>, inner: Option<&Row>, outer: Option<&Row>, is_mouth: bool| {
        let (Some(inner), Some(outer)) = (inner, outer) else {
            return;
        };
        // Rough between the two, and it stands out from the cave.
        let out = if is_mouth { -1.0 } else { 1.0 };
        let ahead = if is_mouth { cuts.first() } else { cuts.last() };
        let ahead = ahead.map_or((0.0, 0.0), |cut| (cut.ahead.0 * out, cut.ahead.1 * out));
        let between = |share: f64| -> Row {
            let corners = outer.iter().zip(inner.iter());
            corners
                .map(|(outer, inner)| {
                    let mix = |a: f64, b: f64| lerp(a, b, share);
                    let place = (mix(outer.0.0, inner.0.0), mix(outer.0.1, inner.0.1));
                    let height_m = mix(outer.1, inner.1);
                    let by_m = FACE_M * rough(cave.seed ^ 4, [place.0, place.1, height_m]);
                    let place = (place.0 + ahead.0 * by_m, place.1 + ahead.1 * by_m);
                    (place, height_m)
                })
                .collect()
        };
        let rows = [outer.clone(), between(0.3), between(0.65), inner.clone()];
        maker.rows(&rows, is_mouth, &|_| bare);
        // The sill under it, from the ground to the floor.
        if let (true, [low_right, ..], [.., low_left], [in_right, ..], [.., in_left]) = (
            cave.has_floor,
            &outer[..],
            &outer[..],
            &inner[..],
            &inner[..],
        ) {
            let [a, b, c, d] = [*low_left, *low_right, *in_right, *in_left];
            maker.quad(if is_mouth { [a, b, c, d] } else { [b, a, d, c] }, bare);
        }
    };
    face(maker, inside.first(), outside.first(), true);
    let Some(last) = cuts.last() else { return };
    if !cave.is_shut {
        face(maker, inside.last(), outside.last(), false);
        return;
    }
    // Rock behind the last section: a little further in, and lower.
    let deep = |row: &Row, by_m: f64| -> Row {
        let to = (
            last.beside(0.0, by_m),
            last.of.floor_m + last.of.high_m * 0.4,
        );
        row.iter()
            .map(|(at, height_m)| {
                let mix = |a: f64, b: f64| lerp(a, b, 0.55);
                let place = (mix(at.0, to.0.0), mix(at.1, to.0.1));
                (place, height_m.min(mix(*height_m, to.1)))
            })
            .collect()
    };
    let shut = |maker: &mut Maker<'_>, row: &Row, by_m: f64, flip: bool, color| {
        let near = deep(row, by_m);
        let end = (
            last.beside(0.0, by_m),
            last.of.floor_m + last.of.high_m * 0.4,
        );
        // Its feet go straight back, to meet the floor.
        let to_end = |corner: &(At, f64)| {
            let is_foot = corner.1 <= last.of.floor_m;
            (end.0, if is_foot { corner.1 } else { end.1 })
        };
        let point: Row = row.iter().map(to_end).collect();
        maker.rows(&[row.clone(), near, point], flip, &|_| color);
    };
    if let Some(row) = inside.last() {
        shut(
            maker,
            row,
            last.of.half_m.min(ENDS_M),
            true,
            in_rock(cuts.len() - 1),
        );
        if let Some(floors) = floors.last().filter(|_| cave.has_floor) {
            let end = (
                last.beside(0.0, last.of.half_m.min(ENDS_M)),
                last.of.floor_m,
            );
            let near = deep(floors, last.of.half_m.min(ENDS_M));
            maker.rows(
                &[floors.clone(), near, vec![end; floors.len()]],
                false,
                &|_| lit(floor, light(cuts.len() - 1)),
            );
        }
    }
    if let Some(row) = outside.last() {
        shut(
            maker,
            row,
            last.of.half_m.min(ENDS_M) + last.of.thick_m.max(COVERED_M),
            false,
            bare,
        );
    }
}

/// Adds a rock that is wider than its foot.
pub(crate) fn add_crag(maker: &mut Maker<'_>, crag: &Crag, site: &Site) {
    let [rock, _] = crag.stone.colors();
    let middle = site.at(crag.at[0], crag.at[1]);
    let [long_m, wide_m] = crag.half_m;
    let (edge_m, over_m) = (crag.edge_m, crag.high_m - crag.edge_m);
    let foot = crag.foot;
    // From the foot up: how far out as a share of the reach, how high, how far the middle is
    // moved aside as a share of what the foot is, and how light it is there.
    let leaning = [
        (foot * 1.1, -INTO_M, 1.0, 0.8),
        (foot, edge_m * 0.15, 1.0, 0.7),
        (foot * 0.94, edge_m * 0.55, 1.0, 0.6),
        (lerp(foot, 1.0, 0.25), edge_m * 0.92, 0.75, 0.5),
        (lerp(foot, 1.0, 0.7), edge_m * 1.02, 0.3, 0.6),
        (0.97, edge_m + over_m * 0.1, 0.0, 0.85),
        (1.0, edge_m + over_m * 0.3, 0.0, 1.0),
        (0.93, edge_m + over_m * 0.58, 0.0, 1.0),
        (0.75, edge_m + over_m * 0.82, 0.0, 1.0),
        (0.42, edge_m + over_m * 0.96, 0.0, 1.0),
        (0.0, crag.high_m, 0.0, 1.0),
    ];
    let (rim_m, floor_m) = (crag.high_m, crag.high_m - POOL_DEEP_M);
    let hollow = [
        (1.15, -INTO_M, 0.0, 0.8),
        (1.05, edge_m * 0.1, 0.0, 0.85),
        (0.99, edge_m * 0.4, 0.0, 1.0),
        (0.92, edge_m * 0.75, 0.0, 1.0),
        (0.85, lerp(edge_m, rim_m, 0.6), 0.0, 1.0),
        (0.79, rim_m, 0.0, 1.0),
        (0.72, rim_m - 0.02, 0.0, 1.0),
        (0.62, lerp(floor_m, rim_m, 0.45), 0.0, 0.85),
        (0.46, floor_m + 0.05, 0.0, 0.7),
        (0.0, floor_m, 0.0, 0.7),
    ];
    let shape = match crag.stone {
        Stone::TidePool => &hollow[..],
        Stone::Sandstone | Stone::Shore => &leaning[..],
    };
    let is_pool = crag.stone == Stone::TidePool;
    let mut levels = Vec::with_capacity(shape.len() * PARTS);
    for (low, high) in shape.iter().zip(shape.iter().skip(1)) {
        for part in 0..PARTS {
            let mix = |a: f64, b: f64| lerp(a, b, part as f64 / PARTS as f64);
            let (share, height_m) = (mix(low.0, high.0), mix(low.1, high.1));
            levels.push((share, height_m, mix(low.2, high.2), mix(low.3, high.3)));
        }
    }
    levels.extend(shape.last());
    let outline = crag.outline();
    let mut rows: Rows = Vec::new();
    for (index, (share, height_m, aside, _)) in levels.iter().enumerate() {
        let roughness = match (is_pool, *share > POOL_RIM) {
            (false, _) => 1.0,
            (true, is_outside) => POOL_ROUGH[usize::from(is_outside)],
        };
        // The rim of a pool is higher here than there, and its foot and hollow are not.
        let rises = if is_pool {
            (1.0 - (share - POOL_RIM).abs() / 0.15).max(0.0)
        } else {
            0.0
        };
        let row = (0..=ROUND).map(|step| {
            // The last is the first again.
            let turn = TAU * (step % ROUND) as f64 / ROUND as f64;
            let (ahead, left) = (turn.cos(), turn.sin());
            let place = |share: f64| {
                let share = outline(turn, share);
                let ahead_m = ahead * share * long_m;
                let left_m = left * share * wide_m + crag.foot_aside * aside * wide_m;
                crag.place(middle, ahead_m, left_m)
            };
            let smooth = place(*share);
            let lump = rough(crag.seed, [smooth.0, smooth.1, *height_m]) - 0.5;
            let is_end = index == 0 || *share == 0.0;
            let grown = if is_end {
                0.0
            } else {
                (lump * 0.4 + ledge_m(crag.seed, *height_m) / wide_m) * roughness
            };
            // Its top is higher here and lower there, and its edge is not.
            let bulge = lumps(crag.seed ^ 3, [smooth.0, smooth.1, 0.0], BULGE_M * 0.6) - 0.5;
            let over = ((height_m - edge_m) / over_m).clamp(0.0, 1.0);
            let up_m =
                bulge * over * UNEVEN[1] * over_m + if is_end { 0.0 } else { lump * 0.14 * over_m };
            let rise = lumps(crag.seed ^ 5, [smooth.0, smooth.1, 0.0], LUMP_M * 0.5);
            let up_m = up_m * roughness + rise * rises * POOL_RISES_M;
            (place(share * (1.0 + grown)), crag.base_m + height_m + up_m)
        });
        rows.push(row.collect());
    }
    let light = |row: usize| levels.get(row).map_or(1.0, |level| level.3);
    // Round about against the clock, and up.
    maker.rows(&rows, true, &|row| lit(rock, light(row)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BasinPart, build_basin_mesh, build_mesh};
    use ow_geo::TileId;
    use ow_math::DVec3;

    const GROUND_M: f64 = 20.0;

    fn site() -> Site {
        Site::of(TileId::containing(15, 0.5935, -2.0682))
    }

    fn share(east_m: f64, north_m: f64) -> [f64; 2] {
        let [_, _, wide_m, deep_m] = site().reach();
        [east_m / wide_m, north_m / deep_m]
    }

    /// A tile whose ground rises by half a metre a metre to the north, from 200 m on.
    fn hillside() -> TerrainTile {
        let [_, _, _, deep_m] = site().reach();
        let heights = (0..67 * 67).map(|index| {
            // One more row on each side.
            let north_m = (f64::from(index / 67) - 1.0) / 64.0 * deep_m;
            (GROUND_M + (north_m - 200.0).max(0.0) * 0.5) as f32
        });
        TerrainTile::new(
            TileId::containing(15, 0.5935, -2.0682),
            65,
            heights.collect(),
            Vec::new(),
        )
        .unwrap()
    }

    /// A cave that goes 24 m north into the hillside from 210 m on.
    fn cave() -> Cave {
        let sections = (0..9).map(|index| {
            let in_m = 3.0 * f64::from(index);
            CaveSection {
                at: share(300.0, 210.0 + in_m),
                half_m: 2.0,
                floor_m: GROUND_M + 5.5,
                high_m: 3.0,
                thick_m: if in_m < 13.0 { 1.2 } else { 0.0 },
            }
        });
        Cave {
            stone: Stone::Sandstone,
            seed: 5,
            has_floor: true,
            is_shut: true,
            leans_m: 0.6,
            sections: sections.collect(),
        }
    }

    fn crag() -> Crag {
        Crag {
            stone: Stone::Sandstone,
            seed: 6,
            at: share(300.0, 100.0),
            base_m: GROUND_M,
            heading_rad: 0.0,
            half_m: [3.0, 3.0],
            high_m: 4.0,
            edge_m: 2.4,
            foot: 0.6,
            foot_aside: 0.28,
        }
    }

    /// The heights at which a line straight up through a place meets a surface, from below
    /// on, and whether the surface faces up there.
    fn met_m(
        positions: &[[f32; 3]],
        indices: &[u32],
        center: DVec3,
        [u, v]: [f64; 2],
    ) -> Vec<(f64, bool)> {
        let site = site();
        let at = site.at(u, v);
        let foot = site.place(at, 0.0).to_ecef();
        let up = (site.place(at, 100.0).to_ecef() - foot).normalize_or(DVec3::Z);
        let corner = |index: u32| {
            let [x, y, z] = positions[index as usize].map(f64::from);
            DVec3::new(x, y, z) + center - foot
        };
        let mut met = Vec::new();
        for triangle in indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(corner);
            let normal = (b - a).cross(c - a);
            let facing = normal.dot(up);
            if facing.abs() < 1e-9 {
                continue;
            }
            let high_m = normal.dot(a) / facing;
            let place = up * high_m;
            let is_inside = [(a, b), (b, c), (c, a)]
                .iter()
                .all(|(from, to)| (*to - *from).cross(place - *from).dot(normal) >= 0.0);
            if is_inside {
                met.push((high_m, facing > 0.0));
            }
        }
        met.sort_by(|a, b| a.0.total_cmp(&b.0));
        met
    }

    fn rock_met_m(part: &BasinPart, center: DVec3, at: [f64; 2]) -> Vec<(f64, bool)> {
        met_m(&part.positions, &part.indices, center, at)
    }

    #[test]
    fn rocks_read_back_and_a_tile_without_them_is_as_it_was() {
        let bare = hillside();
        let tile = bare.clone().with_rocks(vec![cave()], vec![crag()]);
        let bytes = tile.encode();
        assert_eq!((bare.encode()[4], bytes[4]), (1, 5));
        let read = TerrainTile::decode(&bytes).unwrap();
        assert_eq!((read.caves().len(), read.crags().len()), (1, 1));
        let (a, b) = (&tile.caves()[0].sections[4], &read.caves()[0].sections[4]);
        assert!((a.floor_m - b.floor_m).abs() < 0.01 && (a.at[1] - b.at[1]).abs() < 1e-4);
        assert_eq!(read, TerrainTile::decode(&read.encode()).unwrap());
        for short in [1, 9, 40] {
            assert!(TerrainTile::decode(&bytes[..bytes.len() - short]).is_err());
        }
        let mut flat = cave();
        flat.sections[1].high_m = 0.0;
        let bad = bare.with_rocks(vec![flat], Vec::new()).encode();
        assert_eq!(TerrainTile::decode(&bad), Err(TerrainTileError::BadRock));
    }

    #[test]
    fn a_cave_has_a_floor_and_a_ceiling_that_faces_down_all_along() {
        let tile = hillside().with_rocks(vec![cave()], Vec::new());
        let mesh = build_basin_mesh(&tile).unwrap();
        for north_m in [213.0, 218.0, 224.0, 231.0] {
            for east_m in [298.8, 300.3, 301.2] {
                let met = rock_met_m(&mesh.rock, mesh.center, share(east_m, north_m));
                let floor_m = GROUND_M + 5.5;
                assert!((met[0].0 - floor_m).abs() < 0.02 && met[0].1, "{met:?}");
                assert!(met[1].0 > floor_m + 2.0 && !met[1].1, "{met:?}");
                assert!(met.iter().skip(2).all(|(_, faces_up)| *faces_up), "{met:?}");
            }
        }
    }

    #[test]
    fn a_cave_says_where_its_mouth_is_and_how_far_in_somebody_stands() {
        let tile = hillside().with_rocks(vec![cave()], Vec::new());
        let near = |north_m: f64, height_m: f64, within_m: f64| {
            let [u, v] = share(300.0, north_m);
            tile.cave_near(u, v, height_m, within_m)
        };
        let floor_m = GROUND_M + 5.5;
        let deep = near(228.0, floor_m + 1.0, 60.0).unwrap();
        assert!((deep.in_m.unwrap() - 18.0).abs() < 0.1, "{deep:?}");
        assert!((deep.long_m - 24.0).abs() < 0.1 && deep.is_shut, "{deep:?}");
        assert!((deep.mouth.height_m - floor_m - 1.5).abs() < 0.01);
        let apart_m = deep.mouth.to_ecef().distance(deep.end.to_ecef());
        assert!((apart_m - 24.0).abs() < 0.3, "{apart_m}");
        // On the hill over it, and before it.
        assert_eq!(near(228.0, floor_m + 9.0, 60.0).unwrap().in_m, None);
        assert_eq!(near(190.0, GROUND_M, 60.0).unwrap().in_m, None);
        assert_eq!(near(190.0, GROUND_M, 10.0), None);
    }

    #[test]
    fn a_shut_cave_has_no_hole_inside() {
        let tile = hillside().with_rocks(vec![cave()], Vec::new());
        let mesh = build_basin_mesh(&tile).unwrap();
        let corner = |index: u32| {
            let at = mesh.rock.positions[index as usize].map(f64::from);
            at.map(|metres| (metres * 200.0).round() as i64)
        };
        let mut edges = std::collections::HashMap::new();
        for [a, b, c] in mesh.rock.indices.as_chunks::<3>().0 {
            for (from, to) in [(a, b), (b, c), (c, a)] {
                let (from, to) = (corner(*from), corner(*to));
                *edges.entry((from, to)).or_insert(0) += 1;
                *edges.entry((to, from)).or_insert(0) -= 1;
            }
        }
        let site = site();
        let foot = site.place(site.at(0.0, 0.0), 0.0).to_ecef();
        let [u, v] = share(300.0, 226.0);
        let middle = site.place(site.at(u, v), GROUND_M + 7.0).to_ecef();
        let up = (site.place(site.at(0.0, 0.0), 1.0).to_ecef() - foot).normalize_or(DVec3::Z);
        let east = site.place(site.at(1.0, 0.0), 0.0).to_ecef();
        let east = (east - foot).normalize_or(DVec3::X);
        for ((from, _), count) in edges {
            let place =
                DVec3::new(from[0] as f64, from[1] as f64, from[2] as f64) * 0.005 + mesh.center;
            let away = place - middle;
            let is_inside = away.length() < 11.0
                && away.dot(east).abs() < 2.5
                && (-2.0..0.6).contains(&away.dot(up));
            assert!(
                !is_inside || count == 0,
                "an open edge {:.2} m east, {:.2} m north and {:.2} m up from the middle",
                away.dot(east),
                away.dot(up.cross(east)),
                away.dot(up)
            );
        }
    }

    #[test]
    fn the_ground_is_gone_from_the_room_of_a_cave_and_goes_on_over_it() {
        let tile = hillside().with_rocks(vec![cave()], Vec::new());
        let ground = build_mesh(&tile, 0.0, 1.0);
        let met = |north_m: f64| {
            met_m(
                &ground.positions,
                &ground.indices,
                ground.center,
                share(300.3, north_m),
            )
        };
        // In front, where it would lie in the room, and far in.
        assert_eq!(met(208.0).len(), 1);
        assert!(met(214.0).is_empty(), "{:?}", met(214.0));
        assert_eq!(met(230.0).len(), 1);
        let inside = |height_m: f64, north_m: f64| {
            let [u, v] = share(300.0, north_m);
            tile.height_under_m(u, v, height_m)
        };
        let floor_m = GROUND_M + 5.5;
        assert!((inside(floor_m + 0.1, 230.0) - floor_m).abs() < 0.01);
        assert!((inside(GROUND_M + 15.2, 230.0) - GROUND_M - 15.0).abs() < 0.1);
    }

    #[test]
    fn the_ground_beside_a_cave_is_all_there_in_few_pieces() {
        let tile = hillside().with_rocks(vec![cave()], Vec::new());
        let ground = build_mesh(&tile, 0.0, 1.0);
        let whole = build_mesh(&hillside(), 0.0, 1.0);
        // Along the edge between two triangles that the cave cuts, and beside it.
        let [_, _, wide_m, deep_m] = site().reach();
        let cell = [wide_m / 64.0, deep_m / 64.0];
        let row = (222.0 / cell[1]).floor() * cell[1];
        for step in 0..200 {
            let east_m = 303.5 + 0.047 * f64::from(step);
            for north_m in [row, row + 1e-5, row - 1e-5] {
                let at = share(east_m, north_m);
                let there = |mesh: &crate::TerrainMesh| {
                    !met_m(&mesh.positions, &mesh.indices, mesh.center, at).is_empty()
                };
                assert!(there(&ground) || !there(&whole), "{east_m} m east");
            }
        }
        // It is not cut into more pieces than it has to be.
        let more = ground.indices.len() / 3 - whole.indices.len() / 3;
        assert!(more < 700, "{more} more triangles");
    }

    #[test]
    fn no_ground_hangs_into_a_cave() {
        let tile = hillside().with_rocks(vec![cave()], Vec::new());
        let ground = build_mesh(&tile, 0.0, 1.0);
        let mesh = build_basin_mesh(&tile).unwrap();
        for step in 0..60 {
            for side in -7..=7 {
                let at = share(
                    300.03 + 0.25 * f64::from(side),
                    210.9 + 0.37 * f64::from(step),
                );
                let rock = rock_met_m(&mesh.rock, mesh.center, at);
                let over = met_m(&ground.positions, &ground.indices, ground.center, at);
                let (floor, ceiling) = (rock[0].0, rock[1].0);
                let hangs = over
                    .iter()
                    .find(|met| met.0 > floor + 0.03 && met.0 < ceiling - 0.03);
                assert!(hangs.is_none(), "at {side}, {step}: {hangs:?} in {rock:?}");
            }
        }
    }

    #[test]
    fn a_crag_leans_over_more_on_the_side_its_foot_is_moved_from() {
        let tile = hillside().with_rocks(Vec::new(), vec![crag()]);
        let mesh = build_basin_mesh(&tile).unwrap();
        // The foot is moved to the left of north, which is west.
        let under = rock_met_m(&mesh.rock, mesh.center, share(302.0, 100.0));
        assert!(under[0].0 > GROUND_M + 1.8 && !under[0].1, "{under:?}");
        let foot = rock_met_m(&mesh.rock, mesh.center, share(299.0, 100.0));
        assert_eq!(foot.last().map(|met| met.1), Some(true));
        assert!(foot.iter().all(|met| met.0 < GROUND_M || met.1), "{foot:?}");
        let [u, v] = share(302.0, 100.0);
        assert!(tile.is_bare_at(u, v) && !tile.is_bare_at(u, v + 0.02));
    }

    #[test]
    fn a_tide_pool_holds_its_water_in_a_hollow_of_the_rock() {
        let pool = Crag {
            stone: Stone::TidePool,
            at: share(280.0, 100.0),
            half_m: [2.4, 1.8],
            high_m: 0.9,
            edge_m: 0.6,
            foot: 1.0,
            foot_aside: 0.0,
            ..crag()
        };
        let tile = hillside().with_rocks(Vec::new(), vec![pool, crag()]);
        let waters = tile.tide_pools();
        assert_eq!(waters.len(), 1, "a crag that is no pool holds none");
        let level_m = waters[0].middle.height_m;
        assert!((level_m - GROUND_M - 0.78).abs() < 1e-9);
        let mesh = build_basin_mesh(&tile).unwrap();
        let rock_m = |at: Geodetic| {
            let bounds = tile.id().bounds();
            let u = (at.longitude_rad - bounds.west_rad) / bounds.width_rad();
            let v = (at.latitude_rad - bounds.south_rad) / bounds.height_rad();
            let met = rock_met_m(&mesh.rock, mesh.center, [u, v]);
            met.last().expect("no rock there").0
        };
        assert!(rock_m(waters[0].middle) < level_m - 0.2);
        for edge in &waters[0].edge {
            assert!(rock_m(*edge) > level_m, "the water ends under the rim");
        }
        let again = TerrainTile::decode(&tile.encode()).unwrap().tide_pools();
        let away = |(one, other): (&Geodetic, &Geodetic)| one.to_ecef().distance(other.to_ecef());
        let mut moved_m = again[0].edge.iter().zip(&waters[0].edge).map(away);
        assert!(again.len() == 1 && moved_m.all(|metres| metres < 0.05));
    }

    #[test]
    fn normals_agree_with_the_way_the_rock_faces() {
        let tile = hillside().with_rocks(vec![cave()], vec![crag()]);
        let rock = build_basin_mesh(&tile).unwrap().rock;
        let at = |list: &[[f32; 3]], index: u32| {
            let [x, y, z] = list[index as usize].map(f64::from);
            DVec3::new(x, y, z)
        };
        let mut against = 0;
        let triangles = rock.indices.as_chunks::<3>().0;
        for triangle in triangles {
            let [a, b, c] = triangle.map(|index| at(&rock.positions, index));
            let normal = (b - a).cross(c - a);
            let given = triangle.map(|index| at(&rock.normals, index));
            against += usize::from(given.iter().any(|one| one.dot(normal) < 0.0));
        }
        // Where a sharp edge is drawn round, a normal may lean over it.
        assert!(
            against * 50 < triangles.len(),
            "{against} of {}",
            triangles.len()
        );
    }
}
