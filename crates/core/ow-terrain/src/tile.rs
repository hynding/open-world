//! The terrain tile and its file format.

use crate::basin::{Basin, Footing, Fountain, Site, fountain_beside, from_line_m};
use crate::below::{Below, Formation, Lie, formation_in};
use crate::bore::{Bore, InBore};
use crate::rock::{Cave, CaveNear, Crag, TidePool};
use crate::stream::{Stream, StreamAt, StreamRuns};
use ow_geo::{TileId, WGS84_A_M};
use ow_math::DVec3;
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::fmt;

/// The version of the terrain tile file format this crate writes. A tile of which nothing is known
/// below the surface is written as version 5, one without caves and crags too as version 4, one without tunnels too as version 3, one without creeks too as version 2, and one without
/// pools and ponds either as version 1. They are the same but for what they leave out, and are read as well.
pub const TERRAIN_TILE_FORMAT_VERSION: u32 = 6;
/// The version without what lies below the surface.
const WITHOUT_FORMATIONS: u32 = 5;
/// The version without caves and crags.
const WITHOUT_ROCKS: u32 = 4;
/// The version without tunnels.
const WITHOUT_BORES: u32 = 3;
/// The version without creeks.
const WITHOUT_STREAMS: u32 = 2;
/// The version without pools and ponds.
const WITHOUT_BASINS: u32 = 1;
/// The most pools and ponds a tile may have.
const MAX_BASINS: u64 = 4096;
/// The most creeks a tile may have.
const MAX_STREAMS: u64 = 4096;
/// The most tunnels a tile may have.
const MAX_BORES: u64 = 256;
/// The most caves, and the most crags, a tile may have.
const MAX_ROCKS: u64 = 1024;

/// The most places along a side of a tile of which it may be known what lies below.
const MAX_FORMATIONS: usize = 256;
/// How far round a place the surface is looked at to tell how steep it is there, and how far to
/// tell whether it lies in a hollow, in metres.
const SLOPE_M: f64 = 6.0;
const HOLLOW_M: f64 = 24.0;

/// The four bytes every terrain tile file starts with.
const MAGIC: [u8; 4] = *b"OWTT";
/// The fewest samples a side may have: the two edges.
const MIN_SAMPLES: u16 = 2;
/// The most samples a side may have, which bounds the memory a hostile file
/// can make the reader allocate.
const MAX_SAMPLES: u16 = 1025;
/// Heights are stored as whole centimetres.
const CENTIMETRES_PER_METRE: f64 = 100.0;
/// The largest encoded picture a tile may carry, in bytes.
const MAX_IMAGERY_BYTES: usize = 16 * 1024 * 1024;

/// Why a terrain tile could not be made or read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerrainTileError {
    /// The number of samples per side is outside the allowed range.
    BadSampleCount(u32),
    /// The number of heights does not match the number of samples.
    WrongHeightCount {
        /// How many heights the sample count calls for.
        expected: usize,
        /// How many were given.
        found: usize,
    },
    /// A height is not a finite number.
    NonFiniteHeight,
    /// The address in the file is not a valid tile.
    BadAddress,
    /// The picture is larger than a tile may carry.
    ImageryTooLarge(usize),
    /// A pool or a pond makes no sense.
    BadBasin,
    /// A creek makes no sense.
    BadStream,
    /// A tunnel makes no sense.
    BadBore,
    /// A cave or a crag makes no sense.
    BadRock,
    /// What lies below the surface is not given for a square of places, or is unknown.
    BadFormations,
    /// The bytes are not a terrain tile file.
    Wire(WireError),
}

impl fmt::Display for TerrainTileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadSampleCount(count) => {
                write!(
                    f,
                    "{count} samples per side is outside {MIN_SAMPLES} to {MAX_SAMPLES}"
                )
            }
            Self::WrongHeightCount { expected, found } => {
                write!(f, "expected {expected} heights, found {found}")
            }
            Self::NonFiniteHeight => write!(f, "a height is not a finite number"),
            Self::BadAddress => write!(f, "the tile address is not valid"),
            Self::ImageryTooLarge(bytes) => write!(
                f,
                "the picture is {bytes} bytes, more than a tile may carry"
            ),
            Self::BadBasin => write!(f, "a pool or a pond has too few or too many corners"),
            Self::BadStream => write!(f, "a creek has too few or too many points"),
            Self::BadBore => write!(f, "a tunnel makes no sense"),
            Self::BadRock => write!(f, "a cave or a crag makes no sense"),
            Self::BadFormations => write!(f, "what lies below the surface makes no sense"),
            Self::Wire(error) => write!(f, "not a terrain tile: {error}"),
        }
    }
}

impl std::error::Error for TerrainTileError {}

impl From<WireError> for TerrainTileError {
    fn from(error: WireError) -> Self {
        Self::Wire(error)
    }
}

/// The ground inside one quadtree tile.
///
/// Heights form a square grid whose outer samples lie exactly on the tile's
/// edges, so neighbouring tiles of the same level share their edge heights.
/// Around that grid is one more ring of samples from the neighbouring tiles,
/// used only to light the edges the same way on both sides.
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainTile {
    id: TileId,
    samples: u16,
    heights_m: Vec<f32>,
    imagery: Vec<u8>,
    basins: Vec<Basin>,
    streams: Vec<Stream>,
    bores: Vec<Bore>,
    caves: Vec<Cave>,
    crags: Vec<Crag>,
    /// What was mapped at the middles of equal squares, row by row from the south-west.
    formations: Vec<Formation>,
}

impl TerrainTile {
    /// Makes a tile.
    ///
    /// `samples` is the number of heights along one side of the tile, edges
    /// included. `heights_m` holds `(samples + 2)²` heights above the
    /// ellipsoid in metres, in rows from south to north, each row from west
    /// to east, including the one-sample ring outside the tile. `imagery` is
    /// an encoded picture of the ground with north at the top, or empty.
    pub fn new(
        id: TileId,
        samples: u16,
        heights_m: Vec<f32>,
        imagery: Vec<u8>,
    ) -> Result<Self, TerrainTileError> {
        if !(MIN_SAMPLES..=MAX_SAMPLES).contains(&samples) {
            return Err(TerrainTileError::BadSampleCount(u32::from(samples)));
        }
        let expected = Self::grid_side(samples) * Self::grid_side(samples);
        if heights_m.len() != expected {
            return Err(TerrainTileError::WrongHeightCount {
                expected,
                found: heights_m.len(),
            });
        }
        if heights_m.iter().any(|height| !height.is_finite()) {
            return Err(TerrainTileError::NonFiniteHeight);
        }
        if imagery.len() > MAX_IMAGERY_BYTES {
            return Err(TerrainTileError::ImageryTooLarge(imagery.len()));
        }
        Ok(Self {
            id,
            samples,
            heights_m,
            imagery,
            basins: Vec::new(),
            streams: Vec::new(),
            bores: Vec::new(),
            caves: Vec::new(),
            crags: Vec::new(),
            formations: Vec::new(),
        })
    }

    /// A tile of constant height with no picture, for tests and for open sea.
    pub fn flat(id: TileId, samples: u16, height_m: f32) -> Result<Self, TerrainTileError> {
        let side = Self::grid_side(samples.clamp(MIN_SAMPLES, MAX_SAMPLES));
        Self::new(id, samples, vec![height_m; side * side], Vec::new())
    }

    /// The same tile with pools and ponds in it.
    pub fn with_basins(self, basins: Vec<Basin>) -> Self {
        Self { basins, ..self }
    }

    /// The pools and ponds that are in the tile or reach into it.
    pub fn basins(&self) -> &[Basin] {
        &self.basins
    }

    /// The same tile with creeks in it.
    pub fn with_streams(self, streams: Vec<Stream>) -> Self {
        Self { streams, ..self }
    }

    /// The creeks that run through the tile or near it.
    pub fn streams(&self) -> &[Stream] {
        &self.streams
    }

    /// The same tile with tunnels under it.
    pub fn with_bores(self, bores: Vec<Bore>) -> Self {
        Self { bores, ..self }
    }

    /// The tunnels that are in the tile or reach into it.
    pub fn bores(&self) -> &[Bore] {
        &self.bores
    }

    /// The same tile with caves and crags in it.
    pub fn with_rocks(self, caves: Vec<Cave>, crags: Vec<Crag>) -> Self {
        Self {
            caves,
            crags,
            ..self
        }
    }

    /// The same tile with what a geologic map has in it, at the middles of equal squares in rows
    /// from south to north, each from west to east. There are as many rows as columns.
    pub fn with_formations(self, formations: Vec<Formation>) -> Result<Self, TerrainTileError> {
        let side = formations.len().isqrt();
        if side * side != formations.len() || side > MAX_FORMATIONS {
            return Err(TerrainTileError::BadFormations);
        }
        Ok(Self { formations, ..self })
    }

    /// What a geologic map has in the tile, as for [`TerrainTile::with_formations`], or nothing
    /// if none was read.
    pub fn formations(&self) -> &[Formation] {
        &self.formations
    }

    /// What lies below a point inside the tile, given as for [`TerrainTile::sample_height_m`],
    /// if a geologic map has something there.
    pub fn below_at(&self, u: f64, v: f64) -> Option<Below> {
        let bounds = self.id.bounds();
        let (latitude_rad, longitude_rad) = (
            bounds.south_rad + bounds.height_rad() * v,
            bounds.west_rad + bounds.width_rad() * u,
        );
        let (formation, varies) =
            formation_in(&self.formations, &bounds, (latitude_rad, longitude_rad))?;
        let (high_m, wide_m) = (
            bounds.height_rad() * WGS84_A_M,
            bounds.width_rad() * WGS84_A_M * latitude_rad.cos().max(0.01),
        );
        let at = |east_m: f64, north_m: f64| {
            self.sample_height_m(u + east_m / wide_m, v + north_m / high_m)
        };
        let rises = ow_math::hypot(
            at(SLOPE_M, 0.0) - at(-SLOPE_M, 0.0),
            at(0.0, SLOPE_M) - at(0.0, -SLOPE_M),
        ) / (2.0 * SLOPE_M);
        let round_m =
            (at(HOLLOW_M, 0.0) + at(-HOLLOW_M, 0.0) + at(0.0, HOLLOW_M) + at(0.0, -HOLLOW_M)) / 4.0;
        let lie = Lie {
            rises,
            hollow_m: round_m - at(0.0, 0.0),
        };
        Some(Below::new(formation, lie, varies))
    }

    /// The caves and arches of rock in the tile.
    pub fn caves(&self) -> &[Cave] {
        &self.caves
    }

    /// The rocks in the tile that are wider than their foot.
    pub fn crags(&self) -> &[Crag] {
        &self.crags
    }

    /// Where the rock of caves and crags is seen over the ground: the ends of a stretch of
    /// it, as shares of the tile's side, and how far it reaches from there, in metres.
    pub fn rock_reaches(&self) -> impl Iterator<Item = ([f64; 2], [f64; 2], f64)> + '_ {
        let crags = self.crags.iter().map(Crag::reaches);
        self.caves
            .iter()
            .flat_map(Cave::reaches)
            .chain(crags.map(|(at, reach_m)| (at, at, reach_m)))
    }

    /// What there is of a cave at a point inside the tile, given as for
    /// [`TerrainTile::sample_height_m`], if one is there.
    pub fn cave_at(&self, u: f64, v: f64) -> Option<InBore> {
        if self.caves.is_empty() {
            return None;
        }
        let site = Site::of(self.id);
        self.caves
            .iter()
            .find_map(|cave| cave.at(&site, self, u, v))
    }

    /// The cave whose nearest opening is nearest to a point inside the tile, given as for
    /// [`TerrainTile::sample_height_m`], and to a height in metres above the ellipsoid, if one
    /// is nearer than `within_m` metres. One that the place is in comes before all others.
    pub fn cave_near(&self, u: f64, v: f64, height_m: f64, within_m: f64) -> Option<CaveNear> {
        if self.caves.is_empty() {
            return None;
        }
        let site = Site::of(self.id);
        let near = self
            .caves
            .iter()
            .filter_map(|cave| cave.near(&site, self, [u, v], height_m))
            .filter(|(near, away_m)| near.in_m.is_some() || *away_m < within_m);
        let sorted = near.min_by(|(a, a_m), (b, b_m)| {
            let is_out = |near: &CaveNear| near.in_m.is_none();
            is_out(a).cmp(&is_out(b)).then(a_m.total_cmp(b_m))
        });
        sorted.map(|(near, _)| near)
    }

    /// The water of the tide pools in the tile.
    pub fn tide_pools(&self) -> Vec<TidePool> {
        let site = Site::of(self.id);
        (self.crags.iter())
            .filter_map(|crag| crag.water(&site))
            .collect()
    }

    /// What there is of a tunnel or a cave at a point inside the tile, given as for
    /// [`TerrainTile::sample_height_m`], if one is there.
    pub fn bore_at(&self, u: f64, v: f64) -> Option<InBore> {
        if self.bores.is_empty() {
            return self.cave_at(u, v);
        }
        let site = Site::of(self.id);
        self.bores
            .iter()
            .find_map(|bore| bore.at(&site, u, v))
            .or_else(|| self.cave_at(u, v))
    }

    /// Whether the ground is gone, or covered with rock, at a point inside the tile, given as
    /// for [`TerrainTile::sample_height_m`]: nothing grows there.
    pub fn is_bare_at(&self, u: f64, v: f64) -> bool {
        if self.bore_at(u, v).is_some_and(|bore| {
            bore.ceiling_m
                .is_none_or(|ceiling_m| self.sample_height_m(u, v) < ceiling_m)
        }) {
            return true;
        }
        if self.caves.is_empty() && self.crags.is_empty() {
            return false;
        }
        let site = Site::of(self.id);
        let at = site.at(u, v);
        self.rock_reaches().any(|(a, b, reach_m)| {
            let (a, b) = (site.at(a[0], a[1]), site.at(b[0], b[1]));
            from_line_m(at, a, b) < reach_m
        })
    }

    /// What there is to stand on at a point inside the tile, given as for
    /// [`TerrainTile::sample_height_m`], for whoever is `near_m` metres high: the roadway
    /// of a tunnel or the floor of a cave if they are in it, or else the ground. In metres above the ellipsoid.
    pub fn height_under_m(&self, u: f64, v: f64, near_m: f64) -> f64 {
        match self.bore_at(u, v) {
            Some(bore) if bore.ceiling_m.is_none_or(|top_m| near_m < top_m) => bore.floor_m,
            _ => self.sample_height_m(u, v),
        }
    }

    /// The lamps of the tunnels that reach into the tile, in Earth-centred metres.
    pub fn tunnel_lamps(&self) -> Vec<DVec3> {
        let site = Site::of(self.id);
        let lamps = self.bores.iter().flat_map(|bore| bore.lamps(&site));
        lamps
            .map(|(at, height_m, _)| site.place(at, height_m).to_ecef())
            .collect()
    }

    /// Which creek's bed a point inside the tile is in, given as for
    /// [`TerrainTile::sample_height_m`], if it is in one.
    pub fn stream_at(&self, u: f64, v: f64) -> Option<StreamAt> {
        if self.streams.is_empty() {
            return None;
        }
        let site = Site::of(self.id);
        self.streams
            .iter()
            .find_map(|stream| stream.at(&site, u, v))
    }

    /// The nearest place in the middle of a creek that runs as `is_wanted` says, within
    /// so many metres of a point inside the tile, as shares of its side as in
    /// [`Stream::points`], and how that creek runs.
    pub fn stream_near(
        &self,
        at: [f64; 2],
        within_m: f64,
        is_wanted: &dyn Fn(StreamRuns) -> bool,
    ) -> Option<([f64; 2], StreamRuns)> {
        let site = Site::of(self.id);
        let near = self
            .streams
            .iter()
            .filter(|stream| is_wanted(stream.runs))
            .filter_map(|stream| Some((stream.nearest(&site, at)?, stream.runs)))
            .min_by(|(a, _), (b, _)| a.1.total_cmp(&b.1));
        near.filter(|((_, away_m), _)| *away_m < within_m)
            .map(|((place, _), runs)| (place, runs))
    }

    /// What there is to stand on at a point inside the tile, given as for
    /// [`TerrainTile::sample_height_m`], if that is in a pool or a pond or on its rim.
    pub fn basin_at(&self, u: f64, v: f64) -> Option<Footing> {
        if self.basins.is_empty() {
            return None;
        }
        let site = Site::of(self.id);
        self.basins
            .iter()
            .find_map(|basin| basin.footing_at(&site, u, v))
    }

    /// The fountain whose water has an edge within `within_m` metres of a point inside the
    /// tile, given as for [`TerrainTile::sample_height_m`]. `None` in the water itself.
    pub fn fountain_beside(&self, u: f64, v: f64, within_m: f64) -> Option<Fountain> {
        fountain_beside(self, (u, v), within_m)
    }

    /// The side of the stored grid, ring included.
    fn grid_side(samples: u16) -> usize {
        usize::from(samples) + 2
    }

    /// The tile's address.
    pub fn id(&self) -> TileId {
        self.id
    }

    /// The number of heights along one side of the tile, edges included.
    pub fn samples(&self) -> u16 {
        self.samples
    }

    /// The encoded picture of the ground, or an empty slice when there is none.
    pub fn imagery(&self) -> &[u8] {
        &self.imagery
    }

    /// The height in metres at a column and row of the tile's own grid, where
    /// column 0 is the west edge and row 0 the south edge. Columns and rows
    /// from -1 to `samples` are valid; the outermost are the ring. Anything
    /// further out is clamped to the ring.
    pub fn height_m(&self, column: i32, row: i32) -> f32 {
        let side = Self::grid_side(self.samples);
        let clamp = |value: i32| {
            usize::try_from(value.saturating_add(1).max(0)).map_or(0, |index| index.min(side - 1))
        };
        self.heights_m
            .get(clamp(row) * side + clamp(column))
            .copied()
            .unwrap_or(0.0)
    }

    /// The height in metres at a point inside the tile, by blending the four
    /// nearest samples. `u` runs from 0 at the west edge to 1 at the east,
    /// and `v` from 0 at the south edge to 1 at the north.
    pub fn sample_height_m(&self, u: f64, v: f64) -> f64 {
        let ([a, b, c, d], (fx, fy)) = self.square_at(u, v);
        let south = a * (1.0 - fx) + b * fx;
        let north = d * (1.0 - fx) + c * fx;
        south * (1.0 - fy) + north * fy
    }

    /// The height in metres of the mesh of the tile at a point inside it, given as for
    /// [`TerrainTile::sample_height_m`]. Between samples the two differ by a little, for the
    /// mesh has two flat triangles where the other has a curved square.
    pub fn mesh_height_m(&self, u: f64, v: f64) -> f64 {
        let ([a, b, c, d], (fx, fy)) = self.square_at(u, v);
        if fx > fy {
            a + (b - a) * fx + (c - b) * fy
        } else {
            a + (d - a) * fy + (c - d) * fx
        }
    }

    /// The heights in metres of the samples round a point, against the clock from the
    /// south-west, and how far from the first the point is to the east and north, as shares.
    fn square_at(&self, u: f64, v: f64) -> ([f64; 4], (f64, f64)) {
        let last = f64::from(self.samples - 1);
        let x = u.clamp(0.0, 1.0) * last;
        let y = v.clamp(0.0, 1.0) * last;
        let (column, row) = (x.floor().min(last - 1.0), y.floor().min(last - 1.0));
        let shares = (x - column, y - row);
        let (column, row) = (column as i32, row as i32);
        let corners = [(0, 0), (1, 0), (1, 1), (0, 1)]
            .map(|(c, r)| f64::from(self.height_m(column + c, row + r)));
        (corners, shares)
    }

    /// The lowest and highest heights inside the tile, in metres.
    pub fn height_range_m(&self) -> (f32, f32) {
        let mut range = (f32::INFINITY, f32::NEG_INFINITY);
        for row in 0..i32::from(self.samples) {
            for column in 0..i32::from(self.samples) {
                let height = self.height_m(column, row);
                range = (range.0.min(height), range.1.max(height));
            }
        }
        range
    }

    /// The tile with its open sea `by_m` metres deep, for sources that give
    /// the sea no floor: they are flat at its surface, `level_m`. A sample is
    /// open sea when it is within `within_m` of that and none of the eight
    /// around it is higher than that. `None` when the tile has no such sample. All in metres.
    pub fn with_open_sea_sunk(&self, level_m: f32, within_m: f32, by_m: f32) -> Option<Self> {
        let last = i32::from(self.samples);
        let is_low = |column: i32, row: i32| self.height_m(column, row) <= level_m + within_m;
        let mut any = false;
        let heights_m = (-1..=last)
            .flat_map(|row| (-1..=last).map(move |column| (column, row)))
            .map(|(column, row)| {
                let height_m = self.height_m(column, row);
                let is_sea = height_m >= level_m - within_m
                    && (row - 1..=row + 1)
                        .all(|row| (column - 1..=column + 1).all(|column| is_low(column, row)));
                any |= is_sea;
                if is_sea { height_m - by_m } else { height_m }
            })
            .collect();
        any.then(|| Self {
            heights_m,
            ..self.clone()
        })
    }

    /// Writes the tile in the terrain tile file format. Heights are rounded
    /// to the centimetre.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in MAGIC {
            w.u8(byte);
        }
        let version = if !self.formations.is_empty() {
            TERRAIN_TILE_FORMAT_VERSION
        } else if !(self.caves.is_empty() && self.crags.is_empty()) {
            WITHOUT_FORMATIONS
        } else if !self.bores.is_empty() {
            WITHOUT_ROCKS
        } else if !self.streams.is_empty() {
            WITHOUT_BORES
        } else if !self.basins.is_empty() {
            WITHOUT_STREAMS
        } else {
            WITHOUT_BASINS
        };
        w.varint(u64::from(version));
        w.u8(self.id.level);
        w.varint(u64::from(self.id.x));
        w.varint(u64::from(self.id.y));
        w.varint(u64::from(self.samples));
        // Neighbouring heights are close, so each is stored as its difference
        // from the one before, which takes one or two bytes instead of four.
        let mut previous = 0_i64;
        for height in &self.heights_m {
            let centimetres = (f64::from(*height) * CENTIMETRES_PER_METRE).round() as i64;
            w.signed_varint(centimetres - previous);
            previous = centimetres;
        }
        w.bytes(&self.imagery);
        if version >= WITHOUT_STREAMS {
            w.varint(self.basins.len() as u64);
            for basin in &self.basins {
                basin.write(&mut w);
            }
        }
        if version >= WITHOUT_BORES {
            w.varint(self.streams.len() as u64);
            for stream in &self.streams {
                stream.write(&mut w);
            }
        }
        if version >= WITHOUT_ROCKS {
            w.varint(self.bores.len() as u64);
            for bore in &self.bores {
                bore.write(&mut w);
            }
        }
        if version >= WITHOUT_FORMATIONS {
            w.varint(self.caves.len() as u64);
            for cave in &self.caves {
                cave.write(&mut w);
            }
            w.varint(self.crags.len() as u64);
            for crag in &self.crags {
                crag.write(&mut w);
            }
        }
        if version >= TERRAIN_TILE_FORMAT_VERSION {
            // Neighbours are mostly alike, so each run of them is written once.
            w.varint(self.formations.len().isqrt() as u64);
            for run in self.formations.chunk_by(|a, b| a == b) {
                w.u8(run.first().copied().unwrap_or_default().number());
                w.varint(run.len() as u64);
            }
        }
        w.into_bytes()
    }

    /// Reads a tile, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, TerrainTileError> {
        let mut r = ByteReader::new(bytes);
        for expected in MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic.into());
            }
        }
        let version = r.varint()?;
        let is_older = (WITHOUT_BASINS..=WITHOUT_FORMATIONS)
            .map(u64::from)
            .any(|older| older == version);
        if !is_older && version != u64::from(TERRAIN_TILE_FORMAT_VERSION) {
            return Err(
                WireError::UnsupportedVersion(version.min(u64::from(u32::MAX)) as u32).into(),
            );
        }
        let level = r.u8()?;
        let x = u32::try_from(r.varint()?).map_err(|_| TerrainTileError::BadAddress)?;
        let y = u32::try_from(r.varint()?).map_err(|_| TerrainTileError::BadAddress)?;
        let id = TileId::new(level, x, y).ok_or(TerrainTileError::BadAddress)?;
        let samples = r.varint()?;
        let samples = u16::try_from(samples)
            .ok()
            .filter(|count| (MIN_SAMPLES..=MAX_SAMPLES).contains(count))
            .ok_or(TerrainTileError::BadSampleCount(
                samples.min(u64::from(u32::MAX)) as u32,
            ))?;
        let count = Self::grid_side(samples) * Self::grid_side(samples);
        if r.remaining() < count {
            // Every height takes at least one byte.
            return Err(WireError::UnexpectedEnd.into());
        }
        let mut heights_m = Vec::with_capacity(count);
        let mut previous = 0_i64;
        for _ in 0..count {
            previous = previous.saturating_add(r.signed_varint()?);
            heights_m.push((previous as f64 / CENTIMETRES_PER_METRE) as f32);
        }
        let imagery = r.bytes()?.to_vec();
        let mut basins = Vec::new();
        if version >= u64::from(WITHOUT_STREAMS) {
            let count = r.varint()?;
            if count > MAX_BASINS {
                return Err(TerrainTileError::BadBasin);
            }
            for _ in 0..count {
                basins.push(Basin::read(&mut r)?);
            }
        }
        let mut streams = Vec::new();
        if version >= u64::from(WITHOUT_BORES) {
            let count = r.varint()?;
            if count > MAX_STREAMS {
                return Err(TerrainTileError::BadStream);
            }
            for _ in 0..count {
                streams.push(Stream::read(&mut r)?);
            }
        }
        let mut bores = Vec::new();
        if version >= u64::from(WITHOUT_ROCKS) {
            let count = r.varint()?;
            if count > MAX_BORES {
                return Err(TerrainTileError::BadBore);
            }
            for _ in 0..count {
                bores.push(Bore::read(&mut r)?);
            }
        }
        let (mut caves, mut crags) = (Vec::new(), Vec::new());
        if version >= u64::from(WITHOUT_FORMATIONS) {
            let count = r.varint()?;
            if count > MAX_ROCKS {
                return Err(TerrainTileError::BadRock);
            }
            for _ in 0..count {
                caves.push(Cave::read(&mut r)?);
            }
            let count = r.varint()?;
            if count > MAX_ROCKS {
                return Err(TerrainTileError::BadRock);
            }
            for _ in 0..count {
                crags.push(Crag::read(&mut r)?);
            }
        }
        let mut formations = Vec::new();
        if version >= u64::from(TERRAIN_TILE_FORMAT_VERSION) {
            let side = usize::try_from(r.varint()?).unwrap_or(usize::MAX);
            if side > MAX_FORMATIONS {
                return Err(TerrainTileError::BadFormations);
            }
            let count = side * side;
            while formations.len() < count {
                let of = Formation::from_number(r.u8()?).ok_or(TerrainTileError::BadFormations)?;
                let run = usize::try_from(r.varint()?).unwrap_or(usize::MAX);
                if run == 0 || run > count - formations.len() {
                    return Err(TerrainTileError::BadFormations);
                }
                formations.resize(formations.len() + run, of);
            }
        }
        Self::new(id, samples, heights_m, imagery)?
            .with_basins(basins)
            .with_streams(streams)
            .with_bores(bores)
            .with_rocks(caves, crags)
            .with_formations(formations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hill(id: TileId, samples: u16) -> TerrainTile {
        let side = usize::from(samples) + 2;
        let heights = (0..side * side)
            .map(|index| {
                let (column, row) = ((index % side) as f32, (index / side) as f32);
                120.0 + 35.5 * (column * 0.3).sin() + 12.25 * (row * 0.2).cos()
                    - 0.07 * column * row
            })
            .collect();
        TerrainTile::new(id, samples, heights, vec![1, 2, 3, 4]).unwrap()
    }

    #[test]
    fn only_open_sea_is_sunk() {
        let id = TileId::new(12, 1, 2).unwrap();
        // The three westernmost columns are flat sea, the rest a slope.
        let heights = (0..49)
            .map(|index| {
                if index % 7 < 3 {
                    0.05
                } else {
                    (index % 7) as f32
                }
            })
            .collect();
        let tile = TerrainTile::new(id, 5, heights, vec![7]).unwrap();
        let sunk = tile.with_open_sea_sunk(0.0, 0.1, 3.0).unwrap();
        for row in -1..=5 {
            assert!((sunk.height_m(-1, row) + 2.95).abs() < 1e-6);
            assert!((sunk.height_m(0, row) + 2.95).abs() < 1e-6);
            // The shore is as it was.
            for column in 1..=5 {
                assert_eq!(sunk.height_m(column, row), tile.height_m(column, row));
            }
        }
        assert_eq!(sunk.imagery(), tile.imagery());
        let land = TerrainTile::flat(id, 5, 0.2).unwrap();
        assert_eq!(land.with_open_sea_sunk(0.0, 0.1, 3.0), None);
    }

    #[test]
    fn a_tile_survives_encoding_to_the_centimetre() {
        let tile = hill(TileId::new(12, 1399, 2822).unwrap(), 65);
        let bytes = tile.encode();
        let back = TerrainTile::decode(&bytes).unwrap();
        assert_eq!(back.id(), tile.id());
        assert_eq!(back.samples(), 65);
        assert_eq!(back.imagery(), &[1, 2, 3, 4]);
        for row in -1..=65 {
            for column in -1..=65 {
                assert!((back.height_m(column, row) - tile.height_m(column, row)).abs() <= 0.0051);
            }
        }
        // Encoding what was decoded changes nothing more.
        assert_eq!(back.encode(), bytes);
        assert!(
            bytes.len() < 67 * 67 * 3,
            "delta coding keeps tiles small: {}",
            bytes.len()
        );
    }

    #[test]
    fn what_lies_below_survives_encoding_and_is_found_again() {
        let id = TileId::new(15, 11_199, 22_578).unwrap();
        let mut formations = vec![Formation::Terrace; 64];
        for square in formations.iter_mut().skip(32) {
            *square = Formation::Slate;
        }
        formations[0] = Formation::Unmapped;
        let plain = hill(id, 33);
        let tile = plain.clone().with_formations(formations).unwrap();
        let bytes = tile.encode();
        assert!(bytes.len() < plain.encode().len() + 16);
        let back = TerrainTile::decode(&bytes).unwrap();
        assert_eq!(back.formations(), tile.formations());
        assert_eq!(back.encode(), bytes);
        for cut in 0..bytes.len() {
            assert!(TerrainTile::decode(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        assert_eq!(tile.below_at(0.05, 0.05), None);
        assert_eq!(
            tile.below_at(0.6, 0.2).unwrap().formation,
            Formation::Terrace
        );
        let below = tile.below_at(0.6, 0.8).unwrap();
        assert_eq!(below.formation, Formation::Slate);
        assert!(below.rock.is_some());
        assert_eq!(plain.below_at(0.6, 0.8), None);
        assert_eq!(
            plain.with_formations(vec![Formation::Sand; 5]),
            Err(TerrainTileError::BadFormations)
        );
    }

    #[test]
    fn heights_are_sampled_between_grid_points() {
        let id = TileId::new(4, 3, 3).unwrap();
        let mut heights = vec![0.0_f32; 16];
        // The tile's own 2 by 2 grid sits inside the ring.
        heights[5] = 10.0;
        heights[6] = 20.0;
        heights[9] = 30.0;
        heights[10] = 40.0;
        let tile = TerrainTile::new(id, 2, heights, Vec::new()).unwrap();
        assert_eq!(tile.height_m(0, 0), 10.0);
        assert_eq!(tile.height_m(1, 1), 40.0);
        assert!((tile.sample_height_m(0.5, 0.5) - 25.0).abs() < 1.0e-9);
        assert!((tile.sample_height_m(1.0, 0.0) - 20.0).abs() < 1.0e-9);
        assert!((tile.sample_height_m(7.0, -3.0) - 20.0).abs() < 1.0e-9);
        assert_eq!(tile.height_range_m(), (10.0, 40.0));
    }

    #[test]
    fn bad_tiles_are_refused() {
        let id = TileId::ROOTS[0];
        assert_eq!(
            TerrainTile::new(id, 1, vec![0.0; 9], Vec::new()),
            Err(TerrainTileError::BadSampleCount(1))
        );
        assert!(matches!(
            TerrainTile::new(id, 3, vec![0.0; 9], Vec::new()),
            Err(TerrainTileError::WrongHeightCount {
                expected: 25,
                found: 9
            })
        ));
        assert_eq!(
            TerrainTile::new(id, 2, vec![f32::NAN; 16], Vec::new()),
            Err(TerrainTileError::NonFiniteHeight)
        );
    }

    #[test]
    fn malformed_files_are_refused_without_panicking() {
        let bytes = hill(TileId::new(3, 2, 1).unwrap(), 9).encode();
        assert!(TerrainTile::decode(b"nope").is_err());
        for cut in 0..bytes.len() {
            assert!(TerrainTile::decode(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        let mut wrong_version = bytes.clone();
        wrong_version[4] = 9;
        assert!(matches!(
            TerrainTile::decode(&wrong_version),
            Err(TerrainTileError::Wire(WireError::UnsupportedVersion(9)))
        ));
        // A file that claims a huge grid must not allocate one.
        let mut huge = b"OWTT".to_vec();
        huge.extend([1, 0, 0, 0, 0x81, 0x08]);
        assert!(TerrainTile::decode(&huge).is_err());
    }
}
