//! Streaming terrain tiles from the geodata port to the renderer.

use crate::ClientPorts;
use crate::blocks::in_blocks;
use crate::earth::rips::murk;
use crate::earth::split_mesh::rough_m;
use crate::earth::tide_pools::RockPiece;
use crate::earth::tiles::{
    Built, LayerStats, Maker, Need, ProblemLog, TileContent, TileInbox, TileLayer,
};
use crate::errands::{self, BroughtMesh};
use crate::opening::{Opening, Skin, open_in};
use crate::play::sound::Creek;
use crate::sea::{PATCH_LEVEL, patch_m, swell_trains};
use crate::steps::Step;
use ow_ecology::{Growth, color_ground};
use ow_geo::{GeoRect, Geodetic, LocalFrame, MEAN_RADIUS_M, TileId};
use ow_math::{DVec3, SeededRng, Transform};
use ow_ocean::RipRules;
use ow_port_codec::CodecPort;
use ow_port_render::{
    BlockFormat, Bluffs, Foam, Grain, InstanceDesc, InstanceHandle, MAX_RIPPLES, MaterialDesc,
    MaterialHandle, MeshData, MeshHandle, MeshPacker, MeshSender, ReadyMesh, RenderError,
    RenderPort, Ripple, Shallows, Swell, TextureData, TextureFormat, TextureHandle,
};
use ow_port_task::TaskId;
use ow_port_telemetry::Severity;
use ow_terrain::{
    BasinMesh, BasinPart, CaveNear, Fountain, StreamMesh, StreamRuns, TerrainTile, TidePool,
    WaterMesh, build_basin_mesh, build_flood_mesh, build_mesh, build_stream_mesh, build_water_mesh,
    fountains_of, skirt_height_m,
};
use ow_viewer::{GroundShape, MapStyle};
use ow_wire::{ByteReader, ByteWriter, WireError};
use ow_world::{QualitySettings, View};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The largest side, in pixels, of a tile picture that will be accepted.
const MAX_PICTURE_SIZE_PX: u32 = 2_048;
/// The colour of ground whose picture is missing or unreadable.
const BARE_GROUND_COLOR: [f32; 4] = [0.42, 0.46, 0.38, 1.0];
/// Ground is rough: it has no mirror-like shine.
const GROUND_ROUGHNESS: f32 = 1.0;
/// How much of its colour ground keeps when it is as damp as it gets, and in how many
/// steps it gets there.
const DAMP_GROUND_SHARE: f32 = 0.78;
const DAMP_STEPS: f64 = 12.0;
/// The coarsest level of tiles with a fine pattern on the ground. Coarser
/// ones are not drawn as near as it is seen.
const GRAIN_FROM_LEVEL: u8 = 14;
/// How much darker or lighter the pattern makes the ground at the most, as a
/// share of its colour.
const GRAIN_DEPTH: f32 = 0.45;
/// How far from the eye the pattern starts to be left out, and where it is
/// gone, in metres.
const GRAIN_FADES_M: [f32; 2] = [40.0, 140.0];
/// The ground is coloured anew when the grass has become greener or drier by
/// this much, as a share of all it can be.
const GRASS_SEEN: f64 = 0.12;
/// How many pictures are painted at once for another kind of map.
const REPAINTED_AT_ONCE: usize = 8;
/// How soon the pictures of tiles already drawn are made anew, against the
/// urgency of tiles that are still to come.
const REPAINT_PRIORITY: f32 = 0.0;
/// Heights are drawn at true scale.
const TRUE_SCALE: f64 = 1.0;
/// How steep the ground is where layers of rock and earth begin to show, and where nothing
/// else is seen, in metres up for each metre along: earth keeps no steeper slope than 32 to 41
/// degrees.
const BLUFFS_FROM: [f32; 2] = [0.62, 0.88];
/// The same for the rock of caves and crags, which nothing grows on: only their floors, and
/// what is as level, are otherwise.
const ROCK_FROM: [f32; 2] = [0.08, 0.3];
/// After how many metres along them what runs along the layers starts anew.
const BLUFFS_REPEAT_M: f64 = 16_384.0;
/// The level of the sea's surface, in metres above the ellipsoid.
const SEA_LEVEL_M: f64 = 0.0;
/// Water is drawn over ground lower than this far above the sea's level,
/// in metres, so it reaches a little way under the shore.
const WATER_REACH_M: f64 = 0.3;
/// The coarsest level whose sea goes up and down with the tide. A tile of it is
/// some 5 km across; in coarser ones the tide would not be seen.
const TIDE_FROM_LEVEL: u8 = 12;
/// The level of the sea between the tides, in metres above the ellipsoid, which
/// the depths under such a tile's water are for.
pub(crate) const MEAN_TIDE_M: f64 = 0.79;
/// Water that goes with the tide is drawn over ground lower than this far above
/// that level, in metres: the highest tides reach 1.4 m over it.
const TIDE_REACH_M: f64 = 1.7;
/// When the sea stands this far above that level, in metres, the land beyond what the tide
/// reaches is flooded: it gets water of its own, made for so many metres more each time it
/// is not enough, and for so many tiles in a frame.
const FLOODS_FROM_M: f64 = 1.5;
const FLOOD_STEP_M: f64 = 1.5;
const FLOODED_AT_ONCE: usize = 2;
/// The ground between so low and so high is drawn as sand the sea has wetted, in
/// metres above the ellipsoid, and it takes so many metres to fade in from below, where
/// the water over it deepens and less light comes down, and from above. It is the same in
/// tiles of every level that has it, or the sea would change its colour from one to the next.
const WET_SAND_M: (f64, f64) = (-20.0, 1.7);
const WET_FADES_M: (f64, f64) = (17.0, 0.7);
/// The coarsest level with such sand. A tile of it is some 40 km across; in coarser ones it
/// would be a pixel wide.
const STRAND_FROM_LEVEL: u8 = 9;
/// Where the sand ends in tiles too coarse to tell a beach from low land behind it, in metres
/// above the ellipsoid.
const COARSE_SAND_TO_M: f64 = -0.2;
/// The colour of that sand, as a picture has it: red, green, blue, and nothing.
const WET_SAND: [f64; 4] = [148.0, 130.0, 104.0, 255.0];
/// Dry sand is so bright a yellow in the picture from above that it looks green under a blue
/// sky. What is brighter than the first of these and as yellow as the second is that sand,
/// as shares of the brightest there is and of the pixel's own brightness.
const BRIGHT_SAND: [f64; 2] = [0.72, 0.84];
const YELLOW_SAND: [f64; 2] = [0.06, 0.14];
/// What is less red than this share of its green is grass and not sand.
const REDDER_THAN_LEAVES: f64 = 0.96;
/// The colour of dry sand where the picture is at its brightest, as a picture has it.
const DRY_SAND: [f64; 3] = [243.0, 214.0, 178.0];
/// Up the beach from the wet sand a pixel is part sea and part sand, and looks green. So far up,
/// from and to, in metres above the ellipsoid, what is as green as this, as shares of its red,
/// is sand too where bright sand is no farther than this, in metres.
const MIXED_UP_TO_M: [f64; 2] = [3.0, 3.8];
/// Down the beach it ends where the colour of wet sand is whole, so far down, from and to, in the
/// same metres. Farther out what the picture shows is the sea.
const MIXED_DOWN_TO_M: [f64; 2] = [-3.0, -0.9];
const MIXED_GREEN: [f64; 2] = [0.9, 0.98];
const SAND_WITHIN_M: f64 = 40.0;
/// And it lies no farther than this from ground as low as the open sea's, in metres.
const MIXED_WITHIN_M: f64 = 100.0;
/// How bright that sand is made, as a share of the brightest there is, and how bright and how
/// yellow a pixel of a beach is at least, as shares of the brightest there is and of its red.
const MIXED_BRIGHT: f64 = 0.74;
const BEACH: (f64, f64) = (0.68, 0.14);
/// It lies no farther than this from ground as low as the open sea's, both in
/// metres.
const SEA_WITHIN_M: f64 = 60.0;
const SEA_BESIDE_M: f64 = -0.9;
/// And it lies farther than this from open sea that has no floor, in metres: out in the
/// bay the heights rise to the surface where the floor that is known ends, and that is
/// no beach.
const NO_FLOOR_WITHIN_M: f64 = 250.0;
/// A change of the tide smaller than this is not worth drawing, in metres.
const TIDE_SEEN_M: f64 = 0.005;
/// Ground this near the sea's level, in metres, with only such ground around
/// it, is open sea in heights that give the sea no floor.
const FLAT_SEA_WITHIN_M: f32 = 0.1;
/// How far under the sea's surface such ground is drawn, beside what keeps it
/// under the water of coarse tiles, and the most it is altogether, in metres.
const FLAT_SEA_DEPTH_M: f64 = 3.0;
const FLAT_SEA_DEPTH_MOST_M: f64 = 300.0;
/// The coarsest level whose sea has a surface of its own. In coarser tiles the cells of the
/// surface are so wide that the ground rises through the middle of them, and the picture of
/// the tile shows the sea.
const WATER_FROM_LEVEL: u8 = 4;
/// The colour of the water's surface: a deep blue-green that lets the
/// ground beneath show through near the shore.
const WATER_COLOR: [f32; 4] = [0.03, 0.17, 0.24, 0.78];
/// The same as it is seen from high up: next to nothing over the sea as the pictures of coarse
/// tiles have it, which is all that is drawn from space. There the ground that slopes into the
/// water and stands out of it is not told from the sea round it.
const WATER_FROM_HIGH: [f32; 4] = [0.01, 0.05, 0.14, 0.12];
/// The heights of the eye in metres between which the one gives way to the other, and in how
/// many steps.
const WATER_FADES_M: (f64, f64) = (20_000.0, 120_000.0);
const WATER_STEPS: f64 = 32.0;
/// Water between the ripples is smooth enough to glint in the sun.
const WATER_ROUGHNESS: f32 = 0.12;
/// The coarsest level of tiles whose water moves with the swell. The
/// vertices of coarser ones are too far apart to follow it.
const SWELL_FROM_LEVEL: u8 = 14;
/// How many terrain samples apart the vertices of water that moves are.
const SWELL_CELL_SAMPLES: u16 = 1;
/// How many terrain samples apart the vertices of other water are.
const FLAT_CELL_SAMPLES: u16 = 4;
/// How far from the eye the swell starts to be left out, and where it is
/// gone, in metres. Past the first the tiles soon become coarse.
const SWELL_FADES_M: [f32; 2] = [700.0, 1_400.0];
/// The depth of water at which a vertex says there is all the room for
/// waves that it can say, in metres.
const SWELL_FULL_DEPTH_M: f64 = 12.0;
/// The wind the ripples are drawn for, in metres per second: a light sea
/// breeze.
pub(crate) const SEA_BREEZE_M_S: f64 = 4.0;
/// The way that wind blows, in radians clockwise from north: onshore at
/// Santa Monica, toward the east-north-east.
pub(crate) const SEA_BREEZE_TOWARD_RAD: f64 = 1.2;
/// The seed of the ripples.
const RIPPLE_SEED: u64 = 0x5EA;
/// How rough the sides and rims of pools are, and still water, 0 to 1.
const BASIN_ROUGHNESS: f32 = 0.7;
const STILL_WATER_ROUGHNESS: f32 = 0.08;
/// The clear water of a pool and the murky water of a pond, as linear red, green and
/// blue, and how much of what is under it it hides.
const POOL_WATER: [f32; 4] = [0.01, 0.2, 0.3, 0.55];
const POND_WATER: [f32; 4] = [0.02, 0.045, 0.035, 0.88];
/// How many times finer than the sea's the ripples on still water are, and how steep
/// they are against those.
const STILL_FINER: f64 = 9.0;
const STILL_STEEPNESS: f32 = 0.45;
/// The colour of the water of creeks, as linear red, green and blue, and how much of the
/// bed under it it hides.
const STREAM_WATER: [f32; 4] = [0.045, 0.075, 0.07, 0.62];
/// How rough the bed of a creek is, 0 to 1, and its water.
const STREAM_BED_ROUGHNESS: f32 = 0.95;
const STREAM_ROUGHNESS: f32 = 0.1;
/// How many metres of a creek one unit of its water's picture coordinates is.
const STREAM_UNIT_M: f32 = 4.0;
/// The ripples that run down a creek: how many waves of each there are in one such unit
/// along it and across it, how steep they are, and the seconds from crest to crest.
const STREAM_RIPPLES: [([f32; 2], f32, f32); 6] = [
    ([3.0, 0.0], 0.1, 1.5),
    ([5.0, 3.0], 0.13, 0.8),
    ([5.0, -4.0], 0.12, 0.85),
    ([9.0, 5.0], 0.12, 0.47),
    ([8.0, -9.0], 0.11, 0.5),
    ([14.0, 2.0], 0.1, 0.31),
];
/// How many radians one of these is behind the one before.
const STREAM_PHASE_RAD: f32 = 1.9;
/// How far off the mouth of a cave is heard, in metres.
const CAVE_HEARD_M: f64 = 90.0;
/// How far off a creek is heard, in metres.
const CREEK_HEARD_M: f64 = 45.0;
/// The water surface over a tile's sea.
#[derive(Clone, Copy)]
struct Water {
    mesh: MeshHandle,
    instance: InstanceHandle,
    place: WaterPlace,
}

/// What a sea that stands higher than any tide floods of a tile.
#[derive(Clone, Copy)]
struct Flooded {
    /// How far over the middle of the tide the sea may come for it to be all there is, in
    /// metres.
    reach_m: f64,
    /// Nothing where none of the tile is so low.
    water: Option<Water>,
}

/// Where a water surface lies.
#[derive(Clone, Copy)]
struct WaterPlace {
    /// Its middle between the tides, in Earth-centred metres.
    center: DVec3,
    /// Which way is up there, when it goes with the tide.
    up: Option<DVec3>,
}

impl WaterPlace {
    /// Where the surface is drawn when the tide has the sea at `level_m`.
    fn transform(&self, level_m: f64) -> Transform {
        let up = self.up.unwrap_or(DVec3::ZERO);
        Transform::from_translation(self.center + up * (level_m - MEAN_TIDE_M))
    }
}

/// One tile held by the renderer.
pub(crate) struct DrawnTile {
    mesh: MeshHandle,
    texture: Option<TextureHandle>,
    material: MaterialHandle,
    instance: InstanceHandle,
    /// The place the mesh is measured from, in Earth-centred metres.
    center: DVec3,
    /// The water surface over the tile's sea, when it has any.
    water: Option<Water>,
    /// The water over the rest of it that a storm surge or a tsunami floods.
    flood: Option<Flooded>,
    /// Its pools and ponds: what is solid of them, and their water.
    basins: Vec<(MeshHandle, InstanceHandle)>,
    /// The rock of its caves and crags.
    rock: Option<Rock>,
    /// Its creeks: the beds, and the water of each stage.
    streams: Vec<StreamPart>,
    /// Where its fountains come up.
    fountains: Vec<Fountain>,
    /// The heights, kept for ground queries, and the picture's file.
    tile: TerrainTile,
    /// The grass and the kind of map its picture was painted for.
    painted: (f64, MapStyle),
}

impl DrawnTile {
    /// Whether the ground now looks otherwise than it is drawn.
    /// Whether the surface of its sea is drawn: on a drawn map the colours of the ground
    /// say what is sea and how deep.
    fn has_seen_water(&self) -> bool {
        self.painted.1 == MapStyle::Satellite
    }

    /// The surfaces of its sea: that which it always has, and what is flooded.
    fn waters(&self) -> impl Iterator<Item = Water> + use<> {
        let flood = self.flood.and_then(|flood| flood.water);
        self.water.into_iter().chain(flood)
    }

    fn is_faded(&self, paint: Paint) -> bool {
        let (grass, style) = self.painted;
        self.texture.is_some()
            && (style != paint.style
                || (style == MapStyle::Satellite
                    && (grass - paint.growth.grass).abs() > f64::EPSILON))
    }
}

/// A bed of the creeks of a tile, or their water at one stage.
struct StreamPart {
    mesh: MeshHandle,
    instance: InstanceHandle,
    /// The creeks and the stage it is the water of; none for the beds.
    water: Option<(StreamRuns, usize)>,
}

impl StreamPart {
    /// Whether it is there to be seen when the land is so wet, 0 to 1.
    fn is_there(&self, wet: f64) -> bool {
        self.water
            .is_none_or(|(runs, stage)| runs.stage(wet) == Some(stage))
    }
}

/// Counts describing what the terrain layer holds.
pub type TerrainStats = LayerStats;

/// How many patches of the sea's waves fit across a tile of a level.
fn patches_across(level: u8) -> f64 {
    2.0_f64.powi(i32::from(PATCH_LEVEL) - i32::from(level))
}

/// The larger waves on the water of the tiles of a level: the server's
/// own, so that what floats lies on what is drawn.
fn sea_swell(level: u8) -> Vec<Swell> {
    if level < SWELL_FROM_LEVEL {
        return Vec::new();
    }
    let across = patches_across(level);
    swell_trains()
        .into_iter()
        .map(|train| Swell {
            turns: [train.across_east, train.across_north]
                .map(|turns| (f64::from(turns) * across) as f32),
            share: train.share as f32,
            period_s: train.wave.period_s() as f32,
            phase_rad: train.wave.phase_rad as f32,
        })
        .collect()
}

/// The small waves on the water of the tiles of a level.
///
/// They are made for a tile of [`PATCH_LEVEL`] and go round as many times
/// in a larger one as such tiles fit across it, so the same waves run on
/// over the edges between tiles of any size.
fn sea_ripples(level: u8) -> Vec<Ripple> {
    let across = patches_across(level);
    let sea = ow_ocean::ripples(
        MAX_RIPPLES,
        patch_m(),
        SEA_BREEZE_M_S,
        SEA_BREEZE_TOWARD_RAD,
        RIPPLE_SEED,
    );
    sea.into_iter()
        .map(|train| Ripple {
            turns: [train.across_east, train.across_north]
                .map(|turns| (f64::from(turns) * across) as f32),
            steepness: train.steepness as f32,
            period_s: train.period_s as f32,
            phase_rad: train.phase_rad as f32,
        })
        .collect()
}

/// A mesh ready for the renderer, with the place it is measured from in
/// Earth-centred metres.
struct Placeable {
    mesh: MeshData,
    center: DVec3,
}

impl Placeable {
    /// The memory it takes, in bytes.
    fn bytes(&self) -> u64 {
        self.mesh.packed_bytes(0.0)
    }
}

/// The pools and ponds of a tile: what is solid, the clear water, and the murky.
type Basins = [Placeable; 3];

/// The rock of the caves and crags of a tile as the renderer has it, and as what the camera
/// keeps out of.
struct Rock {
    mesh: MeshHandle,
    instance: InstanceHandle,
    material: MaterialHandle,
    /// The place the corners are measured from, in Earth-centred metres.
    center: DVec3,
    corners: Vec<[f32; 3]>,
    triangles: Vec<u32>,
}

impl Rock {
    /// How far from `from` towards `to` the rock is met first, in metres, both being
    /// Earth-centred.
    fn met_m(&self, from: DVec3, to: DVec3) -> Option<f64> {
        let (start, way) = (from - self.center, to - from);
        let corner = |index: u32| {
            let [x, y, z] = self.corners.get(index as usize).copied()?;
            Some(DVec3::new(f64::from(x), f64::from(y), f64::from(z)))
        };
        let shares = self
            .triangles
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|[a, b, c]| {
                let (a, b, c) = (corner(*a)?, corner(*b)?, corner(*c)?);
                let (one, two, off) = (b - a, c - a, start - a);
                let across = way.cross(two);
                let facing = one.dot(across);
                if facing.abs() < 1e-9 {
                    return None;
                }
                let u = off.dot(across) / facing;
                let turned = off.cross(one);
                let v = way.dot(turned) / facing;
                let share = two.dot(turned) / facing;
                (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&share))
                    .then_some(share)
            });
        shares
            .min_by(f64::total_cmp)
            .map(|share| share * from.distance(to))
    }
}

/// How much room a camera has to have above it and to its sides, in metres: a little more than
/// the corners of what it sees are from it where that begins.
const CAMERA_ROOM_M: f64 = 0.6;

/// The pools and ponds of a tile, ready for the renderer.
fn basins_of(tile: &TerrainTile) -> Option<(Basins, Placeable)> {
    let BasinMesh {
        center,
        solid,
        rock,
        clear,
        murky,
    } = build_basin_mesh(tile)?;
    let (east_m, north_m) = patch_m();
    let share = |of_m: f32, patch_m: f64| of_m * (STILL_FINER / patch_m) as f32;
    let placeable = |part: BasinPart| Placeable {
        center,
        mesh: MeshData {
            positions: part.positions,
            normals: part.normals,
            uvs: part
                .flat_m
                .into_iter()
                .map(|[east, north]| [share(east, east_m), share(north, north_m)])
                .collect(),
            colors: part.colors,
            indices: part.indices,
        },
    };
    // The pattern on rock is laid as that on the ground, whose picture begins in the north.
    let north_m = tile.id().bounds().height_rad() * MEAN_RADIUS_M;
    let mut rock = placeable(rock);
    for uv in &mut rock.mesh.uvs {
        let [east, north] = *uv;
        *uv = [
            east / share(1.0, east_m),
            north_m as f32 - north / share(1.0, patch_m().1),
        ];
    }
    Some(([solid, clear, murky].map(placeable), rock))
}

/// The parts of the creeks of a tile that there are, ready for the renderer.
fn streams_of(tile: &TerrainTile) -> Vec<(Option<(StreamRuns, usize)>, Placeable)> {
    let Some(StreamMesh {
        center,
        bed,
        all_year,
        after_rain,
    }) = build_stream_mesh(tile)
    else {
        return Vec::new();
    };
    let placeable = |part: BasinPart| Placeable {
        center,
        mesh: MeshData {
            positions: part.positions,
            normals: part.normals,
            uvs: part
                .flat_m
                .into_iter()
                .map(|at| at.map(|metres| metres / STREAM_UNIT_M))
                .collect(),
            colors: part.colors,
            indices: part.indices,
        },
    };
    let water = [
        (StreamRuns::AllYear, all_year),
        (StreamRuns::AfterRain, after_rain),
    ]
    .into_iter()
    .flat_map(|(runs, stages)| {
        let numbered = stages.into_iter().enumerate();
        numbered.map(move |(stage, part)| (Some((runs, stage)), part))
    });
    std::iter::once((None, bed))
        .chain(water)
        .filter(|(_, part)| !part.indices.is_empty())
        .map(|(water, part)| (water, placeable(part)))
        .collect()
}

/// Everything there is to a terrain tile before the renderer has it.
pub(crate) struct MadeTile {
    tile: TerrainTile,
    ground: Placeable,
    /// The mesh of the ground made ready for the renderer, which leaves none in `ground`.
    ready: Option<ReadyMesh>,
    water: Option<Placeable>,
    basins: Option<(Basins, Placeable)>,
    streams: Vec<(Option<(StreamRuns, usize)>, Placeable)>,
    fountains: Vec<Fountain>,
    /// The tile's picture, or why it could not be read. `None` when it has
    /// none.
    picture: Option<Result<TextureData, String>>,
    /// The grass and the kind of map that picture was painted for.
    painted: (f64, MapStyle),
    /// The size of the tile's file, in bytes.
    file_bytes: u64,
}

/// For each sample of a square of `side` by `side`, row by row, whether there is one
/// that is so within `reach` samples of it, to either side and up and down.
fn near(side: i32, reach: i32, is_so: &dyn Fn(i32, i32) -> bool) -> Vec<bool> {
    // First along each row, then along each column of what that gives.
    let spread = |is_so: &dyn Fn(i32, i32) -> bool| {
        let mut found = Vec::with_capacity((side * side) as usize);
        for row in 0..side {
            let mut last = (0..reach.min(side)).rev().find(|at| is_so(*at, row));
            for column in 0..side {
                let next = column + reach;
                if next < side && is_so(next, row) {
                    last = Some(next);
                }
                found.push(last.is_some_and(|at| at >= column - reach));
            }
        }
        found
    };
    let at = |found: &[bool], column: i32, row: i32| {
        found
            .get((row * side + column) as usize)
            .is_some_and(|is_so| *is_so)
    };
    let along = spread(is_so);
    // Rows and columns change places for the second, and back again in what it gives.
    let across = spread(&|row, column| at(&along, column, row));
    (0..side * side)
        .map(|index| at(&across, index / side, index % side))
        .collect()
}

/// 0 at the first of two values, 1 at the second and a straight line between.
fn ramp(value: f64, [from, to]: [f64; 2]) -> f64 {
    ((value - from) / (to - from)).clamp(0.0, 1.0)
}

/// For each pixel of a picture `across_m` metres wide, whether there is bright sand by it. At
/// the edge of a picture that shows some, there may be more in the next.
fn near_beach(picture: &TextureData, across_m: f64) -> Vec<bool> {
    let side = picture.width as i32;
    if picture.width != picture.height || side == 0 {
        return Vec::new();
    }
    let pixels = picture.pixels.as_chunks::<4>().0;
    let is_beach: Vec<bool> = pixels
        .iter()
        .map(|pixel| {
            let [red, green, blue, _] = pixel.map(f64::from);
            red >= BEACH.0 * 255.0 && red > green && red - blue >= BEACH.1 * red
        })
        .collect();
    if !is_beach.contains(&true) {
        return Vec::new();
    }
    let reach = (SAND_WITHIN_M / across_m * f64::from(side)).ceil().max(1.0) as i32;
    let is_there = |column: i32, row: i32| {
        is_beach
            .get((row * side + column) as usize)
            .is_some_and(|is_beach| *is_beach)
    };
    let mut found = near(side, reach, &is_there);
    let inner = reach..side - reach;
    for (at, found) in found.iter_mut().enumerate() {
        let (column, row) = (at as i32 % side, at as i32 / side);
        *found |= !inner.contains(&column) || !inner.contains(&row);
    }
    found
}

/// Colours the strand of a tile, where the tide comes and goes, as wet sand, and what is part
/// sea in the picture above it as dry sand. The
/// picture from above was taken with the sea over it, and shows water there.
fn color_strand(picture: &mut TextureData, tile: &TerrainTile) {
    let across_m = tile.id().bounds().height_rad() * MEAN_RADIUS_M;
    let last = i32::from(tile.samples().max(2)) - 1;
    let step_m = across_m / f64::from(last);
    let (lowest, _) = tile.height_range_m();
    if tile.id().level < STRAND_FROM_LEVEL || f64::from(lowest) > SEA_BESIDE_M {
        return;
    }
    // Only beside the open sea, for a marsh that lies as low is no strand, nor is
    // the edge of the sea floor.
    let side = last + 1;
    let within = |far_m: f64, is_so: &dyn Fn(i32, i32) -> bool| {
        near(side, (far_m / step_m).ceil().max(1.0) as i32, is_so)
    };
    let is_low = |column: i32, row: i32| f64::from(tile.height_m(column, row)) < SEA_BESIDE_M;
    let by_sea = within(SEA_WITHIN_M, &is_low);
    let by_beach = within(MIXED_WITHIN_M, &is_low);
    let by_no_floor = within(NO_FLOOR_WITHIN_M, &|column, row| {
        (row - 1..=row + 1).all(|row| {
            (column - 1..=column + 1).all(|column| {
                (tile.height_m(column, row) - SEA_LEVEL_M as f32).abs() <= FLAT_SEA_WITHIN_M
            })
        })
    });
    let (from, mut to) = WET_SAND_M;
    let (fades_m, dries_m) = WET_FADES_M;
    if tile.id().level < TIDE_FROM_LEVEL {
        to = COARSE_SAND_TO_M;
    }
    let is_near_beach = near_beach(picture, across_m);
    let (width, height) = (picture.width.max(1), picture.height.max(1));
    let pixels = picture.pixels.as_chunks_mut::<4>().0;
    for (at, pixel) in pixels.iter_mut().enumerate() {
        let (x, y) = (at as u32 % width, at as u32 / width);
        let u = (f64::from(x) + 0.5) / f64::from(width);
        let v = 1.0 - (f64::from(y) + 0.5) / f64::from(height);
        let cell = |share: f64| (share * f64::from(last)).round() as i32;
        let cell = (cell(v) * side + cell(u)) as usize;
        let is_so = |cells: &[bool]| cells.get(cell).is_some_and(|is_so| *is_so);
        if !is_so(&by_beach) || is_so(&by_no_floor) {
            continue;
        }
        let ground_m = tile.sample_height_m(u, v);
        if is_near_beach.get(at).is_some_and(|is_near| *is_near) {
            let [red, green, ..] = pixel.map(f64::from);
            let on_beach = ramp(ground_m, MIXED_DOWN_TO_M).min(1.0 - ramp(ground_m, MIXED_UP_TO_M));
            let share = ramp(green / red.max(1.0), MIXED_GREEN) * on_beach;
            for (channel, sand) in pixel.iter_mut().zip(DRY_SAND) {
                let was = f64::from(*channel);
                *channel = (was + (sand * MIXED_BRIGHT - was) * share).round() as u8;
            }
        }
        if !is_so(&by_sea) {
            continue;
        }
        let wet = ((ground_m - from) / fades_m)
            .min((to - ground_m) / dries_m)
            .clamp(0.0, 1.0);
        for (channel, sand) in pixel.iter_mut().zip(WET_SAND) {
            let was = f64::from(*channel);
            *channel = (was + (sand - was) * wet).round() as u8;
        }
    }
}

/// Gives dry sand its own colour in a picture from above, its light and shade kept.
fn color_dry_sand(picture: &mut TextureData) {
    for pixel in picture.pixels.as_chunks_mut::<4>().0 {
        let [red, green, blue, _] = pixel;
        let was = [*red, *green, *blue].map(f64::from);
        let bright = was[0].max(was[1]) / 255.0;
        if was[0] < was[1] * REDDER_THAN_LEAVES || was[1] < was[2] {
            continue;
        }
        let yellow = (was[0] - was[2]) / was[0].max(1.0);
        let share = ramp(bright, BRIGHT_SAND) * ramp(yellow, YELLOW_SAND);
        for ((channel, was), sand) in [red, green, blue].into_iter().zip(was).zip(DRY_SAND) {
            *channel = (was + (sand * bright - was) * share).round() as u8;
        }
    }
}

/// The picture of a tile as the land looks with this growth, or why it could
/// not be read.
pub(crate) fn picture_of(
    codec: &dyn CodecPort,
    tile: &TerrainTile,
    growth: Growth,
) -> Result<TextureData, String> {
    let mut picture = codec
        .decode_image(tile.imagery(), MAX_PICTURE_SIZE_PX)
        .map_err(|error| error.to_string())?;
    color_ground(&mut picture.pixels, growth);
    color_dry_sand(&mut picture);
    color_strand(&mut picture, tile);
    Ok(picture)
}

/// What the pictures of the ground are painted for.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Paint {
    /// How the land stands.
    growth: Growth,
    /// The kind of map.
    style: MapStyle,
    /// The blocks they are handed to the renderer in, when they are.
    blocks: Option<BlockFormat>,
}

impl Paint {
    fn key(self) -> (f64, MapStyle) {
        (self.growth.grass, self.style)
    }
}

/// The picture of a tile as `paint` says, ready for the renderer, or why it could not be read.
fn painted(codec: &dyn CodecPort, tile: &TerrainTile, paint: Paint) -> Result<TextureData, String> {
    let picture = colored(codec, tile, paint)?;
    Ok(match paint.blocks {
        Some(format) => in_blocks(picture, format),
        None => picture,
    })
}

/// The pixels of the picture of a tile as `paint` says, or why it could not be read.
fn colored(codec: &dyn CodecPort, tile: &TerrainTile, paint: Paint) -> Result<TextureData, String> {
    let mut picture = picture_of(codec, tile, paint.growth)?;
    if paint.style == MapStyle::Satellite {
        return Ok(picture);
    }
    let (width, height) = (picture.width.max(1), picture.height.max(1));
    let bounds = tile.id().bounds();
    let point_m = bounds.height_rad() * MEAN_RADIUS_M / f64::from(height);
    // A row of heights beyond each edge, for the slope at the last points.
    let ground = |x: u32, y: u32| {
        let u = (f64::from(x) + 0.5) / f64::from(width);
        let v = 1.0 - (f64::from(y) - 0.5) / f64::from(height);
        tile.sample_height_m(u.min(1.0), v.clamp(0.0, 1.0))
    };
    // The row to the north of the one that is painted, which is painted first.
    let row = |y: u32| (0..=width).map(|x| ground(x, y)).collect::<Vec<f64>>();
    let mut north = row(0);
    let rows = picture.pixels.chunks_exact_mut(width as usize * 4);
    for (y, pixels) in rows.enumerate() {
        let here = row(y as u32 + 1);
        for ((heights, north_m), pixel) in here
            .windows(2)
            .zip(&north)
            .zip(pixels.as_chunks_mut::<4>().0)
        {
            let [height_m, east_m] = heights else {
                continue;
            };
            let shape = GroundShape {
                height_m: *height_m,
                east_m: *east_m,
                north_m: *north_m,
                point_m,
            };
            if let Some([red, green, blue]) = paint.style.color(&shape) {
                *pixel = [red, green, blue, 255];
            }
        }
        north = here;
    }
    Ok(picture)
}

/// Reads a terrain tile and says how to make everything of it that takes any
/// time: the ground first, and the picture on it last. Where an errand has been
/// sent for those two, it says how to make the rest.
fn make(
    codec: Arc<dyn CodecPort>,
    id: TileId,
    bytes: &[u8],
    paint: Paint,
    errand_sent: bool,
) -> Result<Step<Result<MadeTile, String>>, String> {
    let tile = read(id, bytes)?;
    let file_bytes = bytes.len() as u64;
    // What an errand brings is left out here.
    let nothing = Placeable {
        mesh: MeshData::default(),
        center: DVec3::ZERO,
    };
    let (ground, water) = if errand_sent {
        (nothing, None)
    } else {
        surfaces_of(&tile)
    };
    let made = MadeTile {
        ground,
        ready: None,
        water,
        basins: None,
        streams: Vec::new(),
        fountains: Vec::new(),
        picture: None,
        painted: paint.key(),
        tile,
        file_bytes,
    };
    Ok(Step::more(move || {
        let mut made = made;
        made.basins = basins_of(&made.tile);
        made.streams = streams_of(&made.tile);
        made.fountains = fountains_of(&made.tile);
        Step::more(move || {
            if !errand_sent && !made.tile.imagery().is_empty() {
                made.picture = Some(painted(codec.as_ref(), &made.tile, paint));
            }
            Step::Done(Ok(made))
        })
    }))
}

/// Reads the tile that `id` is the address of.
fn read(id: TileId, bytes: &[u8]) -> Result<TerrainTile, String> {
    let tile = TerrainTile::decode(bytes).map_err(|error| error.to_string())?;
    if tile.id() != id {
        return Err("the tile's own address does not match its file".to_owned());
    }
    Ok(tile)
}

/// The ground of a tile and the sea over it, ready for the renderer.
fn surfaces_of(tile: &TerrainTile) -> (Placeable, Option<Placeable>) {
    let sunk = tile.with_open_sea_sunk(
        SEA_LEVEL_M as f32,
        FLAT_SEA_WITHIN_M,
        flat_sea_depth_m(tile) as f32,
    );
    let drawn = sunk.as_ref().unwrap_or(tile);
    let skirt_m = skirt_height_m(tile.id().level, tile.samples());
    let mesh = build_mesh(drawn, skirt_m, TRUE_SCALE);
    let ground = Placeable {
        center: mesh.center,
        mesh: MeshData {
            positions: mesh.positions,
            normals: mesh.normals,
            uvs: mesh.uvs,
            colors: Vec::new(),
            indices: mesh.indices,
        },
    };
    (ground, water_of(drawn))
}

/// The ways pictures are handed over in blocks, by the number each is sent as.
const BLOCKS: [Option<BlockFormat>; 3] = [None, Some(BlockFormat::Bc1), Some(BlockFormat::Etc2)];

fn blocks_number(blocks: Option<BlockFormat>) -> u8 {
    let number = BLOCKS.iter().position(|one| *one == blocks);
    number.unwrap_or(0) as u8
}

/// What [`ground_errand`] goes by.
fn ground_input(id: TileId, bytes: &[u8], paint: Paint, readies: bool) -> Vec<u8> {
    let mut writer = ByteWriter::new();
    errands::put_tile_id(&mut writer, id);
    writer.bool(readies);
    writer.string(paint.style.name());
    writer.u8(blocks_number(paint.blocks));
    let growth = paint.growth;
    for share in [growth.topsoil, growth.subsoil, growth.grass, growth.scrub] {
        writer.f64(share);
    }
    writer.bytes(bytes);
    writer.into_bytes()
}

/// Makes the surfaces of a tile and the picture on its ground, as the errand
/// that a tile's maker leaves them to.
pub(crate) fn ground_errand(
    input: &[u8],
    codec: &dyn CodecPort,
    meshes: Option<&errands::Meshes>,
) -> Option<Vec<u8>> {
    let mut reader = ByteReader::new(input);
    let id = errands::tile_id(&mut reader)?;
    let readies = reader.bool().ok()?;
    let ready = meshes
        .filter(|_| readies)
        .map(|meshes| (meshes, rough_m(id.level)));
    let style = MapStyle::named(reader.string().ok()?)?;
    let blocks = *BLOCKS.get(usize::from(reader.u8().ok()?))?;
    let growth = Growth {
        topsoil: reader.f64().ok()?,
        subsoil: reader.f64().ok()?,
        grass: reader.f64().ok()?,
        scrub: reader.f64().ok()?,
    };
    let tile = read(id, reader.own_bytes().ok()?).ok()?;
    let (ground, water) = surfaces_of(&tile);
    let mut writer = ByteWriter::new();
    errands::put_for_renderer(&mut writer, (ground.center, ground.mesh), ready);
    writer.bool(water.is_some());
    if let Some(water) = water {
        errands::put_mesh(&mut writer, water.center, &water.mesh);
    }
    let paint = Paint {
        growth,
        style,
        blocks,
    };
    let picture = (!tile.imagery().is_empty()).then(|| painted(codec, &tile, paint));
    writer.u8(match &picture {
        None => 0,
        Some(Err(_)) => 1,
        Some(Ok(_)) => 2,
    });
    match picture {
        None => {}
        Some(Err(why)) => writer.string(&why),
        Some(Ok(picture)) => {
            writer.u32(picture.width);
            writer.u32(picture.height);
            writer.u8(match picture.format {
                TextureFormat::Blocks(format) => blocks_number(Some(format)),
                _ => 0,
            });
            writer.bool(picture.repeat);
            writer.bytes(&picture.pixels);
        }
    }
    Some(writer.into_bytes())
}

/// Adds what [`ground_errand`] brought to a tile.
fn add_ground(
    made: &mut MadeTile,
    brought: &[u8],
    sender: Option<MeshSender>,
) -> Result<(), String> {
    let mut reader = ByteReader::new(brought);
    let (center, mesh) = errands::for_renderer(&mut reader, sender)?;
    let (mesh, ready) = match mesh {
        BroughtMesh::Plain(mesh) => (mesh, None),
        BroughtMesh::Ready(ready) => (MeshData::default(), Some(ready)),
    };
    made.ground = Placeable { mesh, center };
    made.ready = ready;
    add_water_and_picture(made, &mut reader).map_err(|error| error.to_string())
}

fn add_water_and_picture(
    made: &mut MadeTile,
    reader: &mut ByteReader<'_>,
) -> Result<(), WireError> {
    made.water = if reader.bool()? {
        let (center, mesh) = errands::mesh(reader)?;
        Some(Placeable { mesh, center })
    } else {
        None
    };
    made.picture = match reader.u8()? {
        0 => None,
        1 => Some(Err(reader.string()?.to_owned())),
        _ => Some(Ok(TextureData {
            width: reader.u32()?,
            height: reader.u32()?,
            format: (BLOCKS.get(usize::from(reader.u8()?)).copied().flatten())
                .map_or(TextureFormat::Rgba8Srgb, TextureFormat::Blocks),
            repeat: reader.bool()?,
            pixels: reader.own_bytes()?.to_vec(),
        })),
    };
    Ok(())
}

/// How far under the sea's surface the ground of a tile is drawn where its
/// heights are flat at it, in metres. The water's vertices are far apart in a
/// coarse tile, and halfway between two it is this much under the Earth's
/// curve.
fn flat_sea_depth_m(tile: &TerrainTile) -> f64 {
    let across_m = tile.id().bounds().height_rad() * MEAN_RADIUS_M;
    let cell_m = across_m * f64::from(FLAT_CELL_SAMPLES) / f64::from(tile.samples().max(2) - 1);
    // Across the diagonal of a cell.
    let sag_m = 2.0 * cell_m * cell_m / (8.0 * MEAN_RADIUS_M);
    (FLAT_SEA_DEPTH_M + sag_m).min(FLAT_SEA_DEPTH_MOST_M)
}

/// The water surface over a tile's sea. A tile with no ground below the
/// sea's level has none.
fn water_of(tile: &TerrainTile) -> Option<Placeable> {
    // Only ground truly under the sea counts; a shore at the sea's own
    // level is not water.
    let (level_m, reach_m) = if tile.id().level >= TIDE_FROM_LEVEL {
        (MEAN_TIDE_M, TIDE_REACH_M)
    } else {
        (SEA_LEVEL_M, WATER_REACH_M)
    };
    if tile.id().level < WATER_FROM_LEVEL
        || f64::from(tile.height_range_m().0) >= SEA_LEVEL_M - WATER_REACH_M
    {
        return None;
    }
    let cells = water_cells(tile.id().level);
    build_water_mesh(tile, level_m, reach_m, cells).map(|mesh| water_drawn(tile, mesh))
}

/// How many samples apart the vertices of the water of a tile of a level are.
fn water_cells(level: u8) -> u16 {
    if level >= SWELL_FROM_LEVEL {
        SWELL_CELL_SAMPLES
    } else {
        FLAT_CELL_SAMPLES
    }
}

/// Between which depths with the sea between the tides a rip current is seen, in metres.
const MURK_DEPTH_M: std::ops::Range<f32> = -1.6..9.5;

/// The water of a tile as it is drawn.
fn water_drawn(tile: &TerrainTile, mesh: WaterMesh) -> Placeable {
    let moves = tile.id().level >= SWELL_FROM_LEVEL;
    let WaterMesh {
        surface: water,
        depths_m,
    } = mesh;
    // How deep it is and how much room for waves there is at each vertex, for a surface
    // that has them.
    let rips = RipRules::default();
    let colors: Vec<[f32; 4]> = if moves {
        depths_m
            .iter()
            .zip(&water.positions)
            .map(|(depth_m, position)| {
                let share = f64::from(*depth_m) / SWELL_FULL_DEPTH_M;
                let [least, most] = Foam::DEPTHS_M;
                let deep = (*depth_m - least) / (most - least);
                // Green is less where a rip current runs out.
                let murk = if MURK_DEPTH_M.contains(depth_m) {
                    let at = water.center + DVec3::from(position.map(f64::from));
                    murk(&rips, Geodetic::from_ecef(at), f64::from(*depth_m)) as f32
                } else {
                    0.0
                };
                [
                    deep.clamp(0.0, 1.0),
                    1.0 - murk,
                    1.0,
                    share.clamp(0.0, 1.0) as f32,
                ]
            })
            .collect()
    } else {
        Vec::new()
    };
    Placeable {
        center: water.center,
        mesh: MeshData {
            positions: water.positions,
            normals: water.normals,
            uvs: water.uvs,
            colors,
            indices: water.indices,
        },
    }
}

/// The colour of the sea's surface from an eye so many steps of [`WATER_STEPS`] high.
fn water_color(step: u8) -> [f32; 4] {
    let high = (f64::from(step) / WATER_STEPS) as f32;
    std::array::from_fn(|i| WATER_COLOR[i] + (WATER_FROM_HIGH[i] - WATER_COLOR[i]) * high)
}

/// How many steps of [`WATER_STEPS`] an eye at a position in Earth-centred metres is up.
fn water_step(position: DVec3) -> u8 {
    let height_m = position.length() - MEAN_RADIUS_M;
    let (from_m, to_m) = WATER_FADES_M;
    let high = ((height_m - from_m) / (to_m - from_m)).clamp(0.0, 1.0);
    (high * WATER_STEPS).round() as u8
}

/// How terrain tiles are built.
pub(crate) struct TerrainContent {
    /// The material the water of every tile of a level shares, by level,
    /// made when first needed.
    water_materials: BTreeMap<u8, MaterialHandle>,
    /// From how high the sea is seen, in steps of [`WATER_STEPS`].
    water_step: u8,
    /// What every pool and pond is made of, and their water, made when first needed.
    basin_materials: Option<[MaterialHandle; 3]>,
    /// What the beds of creeks are made of, and their water, made when first needed.
    stream_materials: Option<[MaterialHandle; 2]>,
    /// How wet the land is, 0 to 1, for the water in the creeks.
    wet: f64,
    /// How damp the top of the ground looks, 0 to 1.
    damp: f32,
    /// What the pictures of the ground are painted for.
    paint: Paint,
    /// Where the tide has the sea, in metres above the ellipsoid.
    tide_level_m: f64,
}

impl Default for TerrainContent {
    fn default() -> Self {
        Self {
            water_materials: BTreeMap::new(),
            water_step: 0,
            basin_materials: None,
            stream_materials: None,
            wet: 0.0,
            damp: 0.0,
            paint: Paint::default(),
            tide_level_m: MEAN_TIDE_M,
        }
    }
}

impl TerrainContent {
    /// Adds the pools and ponds of a tile. A renderer that refuses them leaves the tile
    /// without.
    fn basins(
        &mut self,
        render: &mut dyn RenderPort,
        basins: Basins,
    ) -> Vec<(MeshHandle, InstanceHandle)> {
        if self.basin_materials.is_none() {
            let solid = MaterialDesc {
                roughness: BASIN_ROUGHNESS,
                double_sided: true,
                ..MaterialDesc::default()
            };
            let mut ripples = sea_ripples(PATCH_LEVEL);
            for train in &mut ripples {
                train.steepness *= STILL_STEEPNESS;
            }
            let water = |base_color: [f32; 4]| MaterialDesc {
                base_color,
                roughness: STILL_WATER_ROUGHNESS,
                alpha_blend: true,
                double_sided: true,
                ripples: ripples.clone(),
                ..MaterialDesc::default()
            };
            let mut make = |material: MaterialDesc| render.create_material(material).ok();
            self.basin_materials =
                match [solid, water(POOL_WATER), water(POND_WATER)].map(&mut make) {
                    [Some(solid), Some(clear), Some(murky)] => Some([solid, clear, murky]),
                    _ => None,
                };
        }
        let Some(materials) = self.basin_materials else {
            return Vec::new();
        };
        basins
            .into_iter()
            .zip(materials)
            .filter(|(part, _)| !part.mesh.indices.is_empty())
            .filter_map(|(part, material)| {
                let mesh = render.create_mesh(part.mesh).ok()?;
                let mut instance =
                    InstanceDesc::new(mesh, material, Transform::from_translation(part.center));
                instance.casts_shadows = false;
                instance.visible = false;
                match render.spawn_instance(instance) {
                    Ok(instance) => Some((mesh, instance)),
                    Err(_) => {
                        let _ = render.destroy_mesh(mesh);
                        None
                    }
                }
            })
            .collect()
    }

    /// Adds the rock of the caves and crags of a tile. A renderer that refuses it leaves the
    /// tile without.
    fn rock(render: &mut dyn RenderPort, id: TileId, rock: Placeable) -> Option<Rock> {
        if rock.mesh.indices.is_empty() {
            return None;
        }
        let center = rock.center;
        let (corners, triangles) = (rock.mesh.positions.clone(), rock.mesh.indices.clone());
        let mesh = render.create_mesh(rock.mesh).ok()?;
        let grain = grain_of(id, center, false).map(|grain| Grain {
            // Its places are in metres.
            metres_per_uv: [1.0; 2],
            bluffs: grain.bluffs.map(|bluffs| Bluffs {
                steep: ROCK_FROM,
                ..bluffs
            }),
            ..grain
        });
        let material = render.create_material(MaterialDesc {
            roughness: GROUND_ROUGHNESS,
            double_sided: true,
            grain,
            ..MaterialDesc::default()
        });
        let Ok(material) = material else {
            let _ = render.destroy_mesh(mesh);
            return None;
        };
        let instance = render.spawn_instance(InstanceDesc {
            mesh,
            material,
            transform: Transform::from_translation(center),
            casts_shadows: true,
            visible: false,
        });
        let Ok(instance) = instance else {
            let _ = render.destroy_material(material);
            let _ = render.destroy_mesh(mesh);
            return None;
        };
        Some(Rock {
            mesh,
            instance,
            material,
            center,
            corners,
            triangles,
        })
    }

    /// Adds the creeks of a tile. A renderer that refuses them leaves the tile without.
    fn streams(
        &mut self,
        render: &mut dyn RenderPort,
        parts: Vec<(Option<(StreamRuns, usize)>, Placeable)>,
    ) -> Vec<StreamPart> {
        if parts.is_empty() {
            return Vec::new();
        }
        if self.stream_materials.is_none() {
            let trains = STREAM_RIPPLES.iter().zip(0_u8..);
            let bed = render.create_material(MaterialDesc {
                roughness: STREAM_BED_ROUGHNESS,
                double_sided: true,
                ..MaterialDesc::default()
            });
            let water = render.create_material(MaterialDesc {
                base_color: STREAM_WATER,
                roughness: STREAM_ROUGHNESS,
                alpha_blend: true,
                double_sided: true,
                ripples: trains
                    .map(|((turns, steepness, period_s), index)| Ripple {
                        turns: *turns,
                        steepness: *steepness,
                        period_s: *period_s,
                        phase_rad: f32::from(index) * STREAM_PHASE_RAD,
                    })
                    .collect(),
                ..MaterialDesc::default()
            });
            self.stream_materials = bed.ok().zip(water.ok()).map(|(bed, water)| [bed, water]);
        }
        let Some([bed, wet]) = self.stream_materials else {
            return Vec::new();
        };
        parts
            .into_iter()
            .filter_map(|(water, part)| {
                let mesh = render.create_mesh(part.mesh).ok()?;
                let material = if water.is_some() { wet } else { bed };
                let mut instance =
                    InstanceDesc::new(mesh, material, Transform::from_translation(part.center));
                instance.casts_shadows = false;
                instance.visible = false;
                match render.spawn_instance(instance) {
                    Ok(instance) => Some(StreamPart {
                        mesh,
                        instance,
                        water,
                    }),
                    Err(_) => {
                        let _ = render.destroy_mesh(mesh);
                        None
                    }
                }
            })
            .collect()
    }

    /// Adds the water surface over a tile's sea. A renderer that refuses it
    /// leaves the tile without, which is not worth losing the ground for.
    fn water(
        &mut self,
        render: &mut dyn RenderPort,
        level: u8,
        water: Placeable,
    ) -> Option<(Water, u64)> {
        let material = match self.water_materials.get(&level) {
            Some(material) => *material,
            None => {
                let (east_m, north_m) = patch_m();
                let material = render
                    .create_material(MaterialDesc {
                        base_color: water_color(self.water_step),
                        roughness: WATER_ROUGHNESS,
                        alpha_blend: true,
                        double_sided: true,
                        ripples: sea_ripples(level),
                        swell: sea_swell(level),
                        swell_room_m: ow_ocean::room_for_waves_m(SWELL_FULL_DEPTH_M) as f32,
                        swell_fades_m: SWELL_FADES_M,
                        foam: Some(Foam {
                            share: 1.0,
                            metres_per_uv: [east_m, north_m]
                                .map(|metres| (metres * patches_across(level)) as f32),
                        }),
                        ..MaterialDesc::default()
                    })
                    .ok()?;
                self.water_materials.insert(level, material);
                material
            }
        };
        let bytes = water.bytes();
        let center = water.center;
        let up = (level >= TIDE_FROM_LEVEL).then(|| LocalFrame::at(Geodetic::from_ecef(center)).up);
        let mesh = render.create_mesh(water.mesh).ok()?;
        let place = WaterPlace { center, up };
        match render.spawn_instance(InstanceDesc {
            mesh,
            material,
            transform: place.transform(self.tide_level_m),
            casts_shadows: false,
            visible: false,
        }) {
            Ok(instance) => Some((
                Water {
                    mesh,
                    instance,
                    place,
                },
                bytes,
            )),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
                None
            }
        }
    }
}

/// The fine pattern of the ground of a tile whose mesh is measured from `center`, if it is
/// seen from near. Some of it `is_under` the sea, or none.
fn grain_of(id: TileId, center: DVec3, is_under: bool) -> Option<Grain> {
    let middle = Geodetic::from_ecef(center);
    let north_m = TileId::size_rad(id.level) * MEAN_RADIUS_M;
    let east_m = north_m * id.bounds().center().latitude_rad.cos();
    (id.level >= GRAIN_FROM_LEVEL && east_m > 0.0).then_some(Grain {
        metres_per_uv: [east_m as f32, north_m as f32],
        depth: GRAIN_DEPTH,
        fades_m: GRAIN_FADES_M,
        slabs: None,
        bluffs: Some(Bluffs {
            up: LocalFrame::at(middle).up.as_vec3().to_array(),
            foot_m: middle.height_m as f32,
            steep: BLUFFS_FROM,
            from_m: [f64::from(id.x) * east_m, f64::from(id.y) * north_m]
                .map(|metres| metres.rem_euclid(BLUFFS_REPEAT_M) as f32),
        }),
        shallows: is_under.then(|| shallows_of(id, middle)),
    })
}

/// How the net of light that the waves throw on the floor of the sea lies on a tile whose mesh
/// is measured from `middle`: so that it goes on over its edges.
fn shallows_of(id: TileId, middle: Geodetic) -> Shallows {
    let bounds = id.bounds();
    // The same all about: it narrows to the north by whole tenths of a degree.
    let band = (bounds.center().latitude_rad.to_degrees() * 10.0).round() / 10.0;
    let narrow = band.to_radians().cos().max(0.01);
    let long_m = TileId::size_rad(id.level) * MEAN_RADIUS_M;
    let from_m = |metres: f64| metres.rem_euclid(f64::from(Shallows::REPEAT_M)) as f32;
    Shallows {
        up: LocalFrame::at(middle).up.as_vec3().to_array(),
        foot_m: (middle.height_m - MEAN_TIDE_M) as f32,
        metres_per_uv: [(long_m * narrow) as f32, long_m as f32],
        // The picture begins at the western and at the northern edge.
        from_m: [
            from_m(bounds.west_rad * MEAN_RADIUS_M * narrow),
            from_m(-bounds.north_rad * MEAN_RADIUS_M),
        ],
    }
}

/// The colour over the picture of a tile, or instead of one, where the ground is so damp,
/// 0 to 1.
fn ground_color(has_picture: bool, damp: f32) -> [f32; 4] {
    let [red, green, blue, hides] = if has_picture {
        [1.0; 4]
    } else {
        BARE_GROUND_COLOR
    };
    let left = 1.0 + (DAMP_GROUND_SHARE - 1.0) * damp;
    [red * left, green * left, blue * left, hides]
}

/// The material of the ground of a tile with a picture, or without, so damp, 0 to 1, of which
/// some is under the sea, or none.
fn ground_material(
    (id, center, is_under): (TileId, DVec3, bool),
    texture: Option<TextureHandle>,
    damp: f32,
) -> MaterialDesc {
    MaterialDesc {
        base_color: ground_color(texture.is_some(), damp),
        base_color_texture: texture,
        roughness: GROUND_ROUGHNESS,
        grain: grain_of(id, center, is_under),
        ..MaterialDesc::default()
    }
}

/// Puts a new picture on a tile that is drawn. The tile stays as it was if
/// the renderer refuses.
fn repaint(
    render: &mut dyn RenderPort,
    id: TileId,
    drawn: &mut DrawnTile,
    is_shown: bool,
    (picture, damp): (TextureData, f32),
) {
    let Ok(texture) = render.create_texture(picture) else {
        return;
    };
    let Ok(material) = render.create_material(ground_material(
        (id, drawn.center, drawn.water.is_some()),
        Some(texture),
        damp,
    )) else {
        let _ = render.destroy_texture(texture);
        return;
    };
    let Ok(instance) = render.spawn_instance(InstanceDesc {
        mesh: drawn.mesh,
        material,
        transform: Transform::from_translation(drawn.center),
        casts_shadows: false,
        visible: is_shown,
    }) else {
        let _ = render.destroy_material(material);
        let _ = render.destroy_texture(texture);
        return;
    };
    let _ = render.despawn_instance(std::mem::replace(&mut drawn.instance, instance));
    let _ = render.destroy_material(std::mem::replace(&mut drawn.material, material));
    if let Some(old) = drawn.texture.replace(texture) {
        let _ = render.destroy_texture(old);
    }
}

impl TileContent for TerrainContent {
    type Made = MadeTile;
    // Ground is quick to make; the number of tiles a frame is limit enough.
    const BYTES_IN_FRAME: usize = usize::MAX;
    type Drawn = DrawnTile;

    fn maker(
        &self,
        ports: &ClientPorts,
        id: TileId,
        errand_sent: bool,
        _held: Option<&Self::Drawn>,
    ) -> Maker<MadeTile> {
        let (codec, paint) = (Arc::clone(&ports.codec), self.paint);
        Box::new(move |bytes| {
            make(codec, id, bytes, paint, errand_sent).unwrap_or_else(|why| Step::Done(Err(why)))
        })
    }

    fn errand(&self, id: TileId, bytes: &[u8], readies: bool) -> (&'static str, Vec<u8>) {
        let input = ground_input(id, bytes, self.paint, readies);
        (errands::GROUND, input)
    }

    fn join(made: &mut MadeTile, brought: &[u8], sender: Option<MeshSender>) -> Result<(), String> {
        add_ground(made, brought, sender)
            .map_err(|error| format!("its ground did not come: {error}"))
    }

    fn pack(
        id: TileId,
        mut made: MadeTile,
        openings: Vec<Opening>,
        packer: MeshPacker,
    ) -> Step<MadeTile> {
        if made.ready.is_some() {
            return Step::Done(made);
        }
        Step::more(move || {
            let mut mesh = std::mem::take(&mut made.ground.mesh);
            let skin = Skin {
                center: made.ground.center,
                positions: &mut mesh.positions,
                normals: &mut mesh.normals,
                colors: &mut mesh.colors,
                uvs: &mut mesh.uvs,
                indices: &mut mesh.indices,
            };
            open_in(&openings, skin);
            made.ready = Some(packer(mesh, rough_m(id.level)));
            Step::Done(made)
        })
    }

    fn is_ready(&mut self, _ports: &mut ClientPorts, _inbox: &mut TileInbox) -> bool {
        true
    }

    fn place(
        &mut self,
        ports: &mut ClientPorts,
        id: TileId,
        made: MadeTile,
        problems: &mut ProblemLog,
    ) -> Result<Built<DrawnTile>, String> {
        let MadeTile {
            tile,
            ground,
            ready,
            water,
            basins,
            streams,
            fountains,
            picture,
            painted,
            file_bytes,
        } = made;
        let ready = ready.unwrap_or_else(|| ReadyMesh::plain(ground.mesh, rough_m(id.level)));
        let mut size = ready.bytes() + file_bytes;
        let (low, high) = tile.height_range_m();
        let failed = |error: RenderError| error.to_string();
        let picture = match picture {
            Some(Err(error)) => {
                let message = format!(
                    "picture of tile {}/{}/{} unreadable: {error}",
                    id.level, id.x, id.y
                );
                problems.log(ports.telemetry.as_mut(), Severity::Warning, &message);
                None
            }
            Some(Ok(picture)) => Some(picture),
            None => None,
        };
        let render = ports.render.as_mut();
        let mesh_handle = render.create_ready_mesh(ready).map_err(failed)?;
        let texture = match picture {
            Some(picture) => {
                size += picture.held_bytes();
                match render.create_texture(picture) {
                    Ok(handle) => Some(handle),
                    Err(error) => {
                        let _ = render.destroy_mesh(mesh_handle);
                        return Err(failed(error));
                    }
                }
            }
            None => None,
        };
        let release = |render: &mut dyn RenderPort| {
            if let Some(texture) = texture {
                let _ = render.destroy_texture(texture);
            }
            let _ = render.destroy_mesh(mesh_handle);
        };
        let material = match render.create_material(ground_material(
            (id, ground.center, water.is_some()),
            texture,
            self.damp,
        )) {
            Ok(handle) => handle,
            Err(error) => {
                release(render);
                return Err(failed(error));
            }
        };
        let instance = match render.spawn_instance(InstanceDesc {
            mesh: mesh_handle,
            material,
            transform: Transform::from_translation(ground.center),
            casts_shadows: false,
            visible: false,
        }) {
            Ok(handle) => handle,
            Err(error) => {
                let _ = render.destroy_material(material);
                release(render);
                return Err(failed(error));
            }
        };
        let water = water
            .and_then(|water| self.water(render, id.level, water))
            .map(|(water, bytes)| {
                size += bytes;
                water
            });
        let (basins, rock) = basins.map_or_else(Default::default, |(basins, rock)| {
            size += basins.iter().map(Placeable::bytes).sum::<u64>() + rock.bytes();
            (self.basins(render, basins), Self::rock(render, id, rock))
        });
        size += streams.iter().map(|(_, part)| part.bytes()).sum::<u64>();
        let streams = self.streams(render, streams);
        Ok(Built {
            drawn: DrawnTile {
                mesh: mesh_handle,
                texture,
                material,
                instance,
                center: ground.center,
                water,
                flood: None,
                basins,
                rock,
                streams,
                fountains,
                tile,
                painted,
            },
            bytes: size,
            low_m: f64::from(low),
            high_m: f64::from(high),
        })
    }

    fn set_visible(&mut self, render: &mut dyn RenderPort, drawn: &DrawnTile, visible: bool) {
        let _ = render.set_instance_visible(drawn.instance, visible);
        for water in drawn.waters() {
            let is_seen = visible && drawn.has_seen_water();
            let _ = render.set_instance_visible(water.instance, is_seen);
        }
        for (_, instance) in &drawn.basins {
            let _ = render.set_instance_visible(*instance, visible);
        }
        if let Some(rock) = &drawn.rock {
            let _ = render.set_instance_visible(rock.instance, visible);
        }
        for part in &drawn.streams {
            let is_seen = visible && part.is_there(self.wet);
            let _ = render.set_instance_visible(part.instance, is_seen);
        }
    }

    fn release(&mut self, render: &mut dyn RenderPort, drawn: &DrawnTile) {
        // Each handle was created by this layer and is released once, so a
        // failure here could only mean the renderer already dropped it.
        let _ = render.despawn_instance(drawn.instance);
        for water in drawn.waters() {
            let _ = render.despawn_instance(water.instance);
            let _ = render.destroy_mesh(water.mesh);
        }
        for (mesh, instance) in &drawn.basins {
            let _ = render.despawn_instance(*instance);
            let _ = render.destroy_mesh(*mesh);
        }
        if let Some(rock) = &drawn.rock {
            let _ = render.despawn_instance(rock.instance);
            let _ = render.destroy_material(rock.material);
            let _ = render.destroy_mesh(rock.mesh);
        }
        for part in &drawn.streams {
            let _ = render.despawn_instance(part.instance);
            let _ = render.destroy_mesh(part.mesh);
        }
        let _ = render.destroy_material(drawn.material);
        if let Some(texture) = drawn.texture {
            let _ = render.destroy_texture(texture);
        }
        let _ = render.destroy_mesh(drawn.mesh);
    }
}

/// Streams one terrain layer: asks the geodata port for the tiles the view
/// needs, builds them a few per frame, and frees them when memory runs short.
pub struct TerrainLayer {
    tiles: TileLayer<TerrainContent>,
    paint: Paint,
    /// The tiles whose pictures are being made anew, and what they are painted for.
    repainting: Vec<(TaskId, TileId, (f64, MapStyle))>,
    /// The holes in the ground.
    openings: Vec<Opening>,
}

impl TerrainLayer {
    /// A layer that has asked for nothing yet. `layer` and `state` name the
    /// tileset, such as `terrain` and `base`. A tileset with no terrain for
    /// `state` is drawn with its `base` terrain.
    pub fn new(layer: &str, state: &str, settings: QualitySettings) -> Self {
        Self {
            tiles: TileLayer::new(
                layer,
                state,
                Some(crate::earth::BASE_STATE),
                Need::Required,
                settings,
                TerrainContent::default(),
            ),
            paint: Paint::default(),
            repainting: Vec::new(),
            openings: Vec::new(),
        }
    }

    /// Has the ground be open where these say, and nowhere else.
    pub(crate) fn set_openings(&mut self, openings: &[Opening]) {
        if self.openings != openings {
            self.openings = openings.to_vec();
            self.tiles.set_openings(openings);
        }
    }

    /// Has the pictures of the ground handed to the renderer in blocks, in the tiles made from
    /// now on.
    pub(crate) fn set_blocks(&mut self, blocks: Option<BlockFormat>) {
        self.paint.blocks = blocks;
        let paint = self.paint;
        self.tiles.rework_content(|content| content.paint = paint);
    }

    /// Says how the land stands, for the colour of the ground. The tiles
    /// already drawn are coloured anew one after another.
    pub(crate) fn set_growth(&mut self, growth: Growth) {
        // Before there is anything drawn the first growth told is the one.
        let is_new = self.tiles.finest_level_held().is_none();
        if is_new || (growth.grass - self.paint.growth.grass).abs() >= GRASS_SEEN {
            self.paint.growth = growth;
            let paint = self.paint;
            self.tiles.rework_content(|content| content.paint = paint);
        }
    }

    /// Says what kind of map the ground is drawn as. The tiles already drawn are painted
    /// anew, those that are seen first.
    pub(crate) fn set_style(&mut self, style: MapStyle) {
        if style != self.paint.style {
            self.paint.style = style;
            let paint = self.paint;
            self.tiles.rework_content(|content| content.paint = paint);
        }
    }

    /// Shows the sea as it looks from `step` steps up.
    fn tint_water(&mut self, render: &mut dyn RenderPort, step: u8) {
        self.tiles.rework_content(|content| {
            if content.water_step == step {
                return;
            }
            content.water_step = step;
            for material in content.water_materials.values() {
                let _ = render.set_material_look(*material, water_color(step), WATER_ROUGHNESS);
            }
        });
    }

    /// Has the ground look as damp as `wetness` says, 0 to 1: the wetter, the darker.
    pub(crate) fn dampen(&mut self, render: &mut dyn RenderPort, wetness: f64) {
        let damp = ((wetness.clamp(0.0, 1.0) * DAMP_STEPS).round() / DAMP_STEPS) as f32;
        let mut has_changed = false;
        self.tiles.rework_content(|content| {
            has_changed = content.damp != damp;
            content.damp = damp;
        });
        if !has_changed {
            return;
        }
        self.tiles.rework(|_, _, drawn, _| {
            let color = ground_color(drawn.texture.is_some(), damp);
            let _ = render.set_material_look(drawn.material, color, GROUND_ROUGHNESS);
        });
    }

    /// Says how wet the land is, 0 to 1, for the water in the creeks.
    pub(crate) fn set_wet(&mut self, render: &mut dyn RenderPort, wet: f64) {
        let has_changed = |from: f64| {
            [StreamRuns::AllYear, StreamRuns::AfterRain]
                .iter()
                .any(|runs| runs.stage(from) != runs.stage(wet))
        };
        self.tiles.rework(|content, _, drawn, is_shown| {
            if !has_changed(content.wet) {
                return;
            }
            for part in &drawn.streams {
                let is_seen = is_shown && part.is_there(wet);
                let _ = render.set_instance_visible(part.instance, is_seen);
            }
        });
        self.tiles.rework_content(|content| content.wet = wet);
    }

    /// The nearest creek with water in it that is heard at a place, when the land is so
    /// wet, 0 to 1.
    pub(crate) fn creek_near(
        &self,
        latitude_rad: f64,
        longitude_rad: f64,
        wet: f64,
    ) -> Option<Creek> {
        let level = self.level_at(latitude_rad, longitude_rad)?;
        let id = TileId::containing(level, latitude_rad, longitude_rad);
        let tile = &self.tiles.get(id)?.tile;
        let bounds = id.bounds();
        let at = [
            (longitude_rad - bounds.west_rad) / bounds.width_rad(),
            (latitude_rad - bounds.south_rad) / bounds.height_rad(),
        ];
        let runs_now = |runs: StreamRuns| runs.stage(wet).is_some();
        let ([u, v], runs) = tile.stream_near(at, CREEK_HEARD_M, &runs_now)?;
        let height_m = tile.sample_height_m(u, v);
        Some(Creek {
            place: Geodetic::new(
                bounds.south_rad + bounds.height_rad() * v,
                bounds.west_rad + bounds.width_rad() * u,
                height_m,
            )
            .to_ecef(),
            stage: runs.stage(wet)?,
            is_in: tile
                .stream_at(at[0], at[1])
                .is_some_and(|stream| stream.is_wet(wet)),
        })
    }

    /// Has the sea near the coast drawn where the tide has it, `level_m` metres
    /// above the ellipsoid.
    pub(crate) fn set_tide(&mut self, render: &mut dyn RenderPort, level_m: f64) {
        self.tiles.rework(|content, _, drawn, _| {
            if (content.tide_level_m - level_m).abs() < TIDE_SEEN_M {
                return;
            }
            for water in drawn.waters().filter(|water| water.place.up.is_some()) {
                let _ =
                    render.set_instance_transform(water.instance, water.place.transform(level_m));
            }
        });
        self.tiles.rework_content(|content| {
            if (content.tide_level_m - level_m).abs() >= TIDE_SEEN_M {
                content.tide_level_m = level_m;
            }
        });
        self.flood(render, level_m - MEAN_TIDE_M);
    }

    /// Has the land the sea has come over when it stands `over_m` metres above the middle of
    /// the tide drawn under water, and dry again once it has gone back.
    fn flood(&mut self, render: &mut dyn RenderPort, over_m: f64) {
        let floods = over_m > FLOODS_FROM_M;
        let mut left = FLOODED_AT_ONCE;
        self.tiles.rework(|content, id, drawn, is_shown| {
            let has = drawn.flood.is_some_and(|flood| flood.reach_m >= over_m);
            if id.level < TIDE_FROM_LEVEL || (floods && (has || !is_shown || left == 0)) {
                return;
            }
            if let Some(water) = drawn.flood.take().and_then(|flood| flood.water) {
                let _ = render.despawn_instance(water.instance);
                let _ = render.destroy_mesh(water.mesh);
            }
            if !floods {
                return;
            }
            let reach_m = (over_m / FLOOD_STEP_M).ceil() * FLOOD_STEP_M + TIDE_SEEN_M;
            let had_m = drawn.water.map(|_| TIDE_REACH_M);
            let is_low = f64::from(drawn.tile.height_range_m().0) < MEAN_TIDE_M + reach_m;
            let mesh = is_low
                .then(|| {
                    let cells = water_cells(id.level);
                    build_flood_mesh(&drawn.tile, MEAN_TIDE_M, (had_m, reach_m), cells)
                })
                .flatten()
                .map(|mesh| water_drawn(&drawn.tile, mesh));
            left -= usize::from(mesh.is_some());
            let water = mesh.and_then(|mesh| content.water(render, id.level, mesh));
            if let Some((water, _)) = water {
                let _ = render.set_instance_visible(water.instance, drawn.has_seen_water());
            }
            drawn.flood = Some(Flooded {
                reach_m,
                water: water.map(|(water, _)| water),
            });
        });
    }

    /// Takes the pictures that were being made and starts on the next: of the tiles that
    /// are shown first. The seasons take their time, and one is made at once for them.
    fn repaint_faded(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox) {
        while let Some((job, output)) = inbox.take_job(|id| {
            let mut jobs = self.repainting.iter();
            jobs.any(|(job, _, _)| *job == id).then_some(id)
        }) {
            let Some(at) = self.repainting.iter().position(|(id, _, _)| *id == job) else {
                break;
            };
            let (_, repainted, key) = self.repainting.swap_remove(at);
            let picture = output.downcast::<Result<TextureData, String>>();
            let mut picture = picture.ok().and_then(|picture| picture.ok());
            self.tiles.rework(|content, id, drawn, is_shown| {
                if id == repainted {
                    // One that failed is not tried again for this paint.
                    drawn.painted = key;
                    if let Some(picture) = picture.take() {
                        let render = ports.render.as_mut();
                        repaint(render, id, drawn, is_shown, (picture, content.damp));
                    }
                    for water in drawn.waters() {
                        let is_seen = is_shown && drawn.has_seen_water();
                        let render = ports.render.as_mut();
                        let _ = render.set_instance_visible(water.instance, is_seen);
                    }
                }
            });
        }
        let paint = self.paint;
        let is_other_map = |drawn: &DrawnTile| drawn.painted.1 != paint.style;
        let mut faded: Vec<(bool, bool, TileId)> = self
            .tiles
            .held()
            .filter(|(id, drawn, _)| {
                drawn.is_faded(paint) && self.repainting.iter().all(|(_, busy, _)| busy != id)
            })
            .map(|(id, drawn, is_shown)| (is_other_map(drawn), is_shown, id))
            .collect();
        faded.sort_by_key(|(is_other, is_shown, id)| (!is_other, !is_shown, *id));
        for (is_other, _, id) in faded {
            let most = if is_other { REPAINTED_AT_ONCE } else { 1 };
            if self.repainting.len() >= most {
                break;
            }
            let held = self.tiles.held().find(|(held, _, _)| *held == id);
            let Some(tile) = held.map(|(_, drawn, _)| drawn.tile.clone()) else {
                continue;
            };
            let codec = Arc::clone(&ports.codec);
            let job = ports.task.spawn(
                REPAINT_PRIORITY,
                Box::new(move || Box::new(painted(codec.as_ref(), &tile, paint))),
            );
            self.repainting.push((job, id, paint.key()));
        }
    }

    /// Has `pace` times as many tiles taken in with a frame as the settings say.
    pub(crate) fn set_pace(&mut self, pace: usize) {
        self.tiles.set_pace(pace);
    }

    /// Changes the quality settings, for example when the player picks
    /// another tier.
    pub fn set_settings(&mut self, settings: QualitySettings) {
        self.tiles.set_settings(settings);
    }

    /// What the layer holds, as of the last update.
    pub fn stats(&self) -> TerrainStats {
        self.tiles.stats()
    }

    /// The credit that must be shown for the data, once the index has
    /// arrived.
    pub fn attribution(&self) -> Option<&str> {
        self.tiles.index().map(|index| index.attribution.as_str())
    }

    /// True once the index has arrived and nothing is being fetched or
    /// built: what is drawn is the best the tileset has for the view.
    pub fn is_settled(&self) -> bool {
        !self.tiles.has_failed() && self.tiles.is_settled() && self.repainting.is_empty()
    }

    /// Whether the source of the tiles could not be reached when last asked.
    pub fn is_cut_off(&self) -> bool {
        self.tiles.is_cut_off()
    }

    /// Whether the finest ground there is at a place has been built.
    pub(crate) fn has_finest_at(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        self.tiles.has_finest_at(latitude_rad, longitude_rad)
    }

    /// True when the tileset's index could not be read, so nothing will
    /// ever be drawn.
    pub fn has_failed(&self) -> bool {
        self.tiles.has_failed()
    }

    /// The height of the ground above the ellipsoid at a place, in metres,
    /// from the finest tile loaded there. `None` where nothing is loaded.
    pub fn ground_height_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
        self.ground_under_m(latitude_rad, longitude_rad, f64::INFINITY)
    }

    /// Gives the height of the ground as it is drawn, in metres above the ellipsoid, for what
    /// is laid on it, by latitude and longitude in radians. It is made for many places that
    /// lie close together.
    pub(crate) fn drawn_height_m(&self) -> impl Fn(f64, f64) -> Option<f64> {
        let finest = self.tiles.finest_level_held();
        let last: Cell<Option<(&TerrainTile, GeoRect)>> = Cell::new(None);
        move |latitude_rad: f64, longitude_rad: f64| {
            if let Some((tile, bounds)) = last.get()
                && (bounds.south_rad..bounds.north_rad).contains(&latitude_rad)
                && (bounds.west_rad..bounds.east_rad).contains(&longitude_rad)
            {
                let u = (longitude_rad - bounds.west_rad) / bounds.width_rad();
                let v = (latitude_rad - bounds.south_rad) / bounds.height_rad();
                return Some(tile.mesh_height_m(u, v));
            }
            let (tile, u, v) = self.finest_at(latitude_rad, longitude_rad)?;
            // There may be a finer one next to one that is not of the finest.
            if Some(tile.id().level) == finest {
                last.set(Some((tile, tile.id().bounds())));
            }
            Some(tile.mesh_height_m(u, v))
        }
    }

    /// The height of the ground, but in a tunnel that of its roadway, for whoever is `near_m`
    /// metres high.
    pub(crate) fn ground_under_m(
        &self,
        latitude_rad: f64,
        longitude_rad: f64,
        near_m: f64,
    ) -> Option<f64> {
        let (tile, u, v) = self.finest_at(latitude_rad, longitude_rad)?;
        let height_m = tile.height_under_m(u, v, near_m);
        let at = Geodetic::new(latitude_rad, longitude_rad, height_m);
        let deep_m = self.openings.iter().find_map(|opening| opening.deep_m(at));
        Some(height_m - deep_m.unwrap_or(0.0))
    }

    /// Whether a place is in a tunnel, under its ceiling.
    pub(crate) fn is_in_tunnel(&self, at: Geodetic) -> bool {
        self.finest_at(at.latitude_rad, at.longitude_rad)
            .and_then(|(tile, u, v)| tile.bore_at(u, v)?.ceiling_m)
            .is_some_and(|ceiling_m| at.height_m < ceiling_m)
    }

    /// The cave a place is in, or the nearest that is near enough to be heard.
    pub(crate) fn cave_near(&self, at: Geodetic) -> Option<CaveNear> {
        let (tile, u, v) = self.finest_at(at.latitude_rad, at.longitude_rad)?;
        tile.cave_near(u, v, at.height_m, CAVE_HEARD_M)
    }

    /// How far from one place on the way to another the rock of a cave or a crag is met, in
    /// metres, if it is.
    pub(crate) fn rock_between(&self, from: Geodetic, to: Geodetic) -> Option<f64> {
        let finest = self.tiles.finest_level_held()?;
        let (tile, ..) = self.finest_at(from.latitude_rad, from.longitude_rad)?;
        let level = tile.id().level.min(finest);
        let mut ids =
            [from, to].map(|at| TileId::containing(level, at.latitude_rad, at.longitude_rad));
        if ids[0] == ids[1] {
            return self.rock_met_m(ids[0], from, to);
        }
        ids.sort_unstable();
        ids.into_iter()
            .filter_map(|id| self.rock_met_m(id, from, to))
            .min_by(f64::total_cmp)
    }

    /// The same for a camera that goes from one place to the other: it has to have room above
    /// it and to its sides as well, for under a low arch it goes along close to the rock.
    pub(crate) fn rock_before_camera(&self, from: Geodetic, to: Geodetic) -> Option<f64> {
        self.rock_near(from)?;
        let frame = LocalFrame::at(to);
        let (start, end) = (from.to_ecef(), to.to_ecef());
        let across = (end - start).cross(frame.up).normalize_or(frame.east) * CAMERA_ROOM_M;
        let above = frame.up * CAMERA_ROOM_M;
        [DVec3::ZERO, above, across, across * -1.0]
            .into_iter()
            .filter_map(|aside| self.rock_between(from, Geodetic::from_ecef(end + aside)))
            .min_by(f64::total_cmp)
    }

    /// The rock of the caves and crags of the finest tile at a place, if there is any.
    fn rock_near(&self, at: Geodetic) -> Option<&Rock> {
        let (tile, ..) = self.finest_at(at.latitude_rad, at.longitude_rad)?;
        self.tiles.get(tile.id())?.rock.as_ref()
    }

    fn rock_met_m(&self, id: TileId, from: Geodetic, to: Geodetic) -> Option<f64> {
        let rock = self.tiles.get(id)?.rock.as_ref()?;
        rock.met_m(from.to_ecef(), to.to_ecef())
    }

    /// The rock of caves and crags within some metres of an eye, piece by piece, and the tide
    /// pools there.
    pub(crate) fn rock_pieces_near(
        &self,
        eye: DVec3,
        within_m: f64,
    ) -> (Vec<RockPiece>, Vec<TidePool>) {
        let at = Geodetic::from_ecef(eye);
        let Some((finest, ..)) = self.finest_at(at.latitude_rad, at.longitude_rad) else {
            return Default::default();
        };
        let (level, area) = (finest.id().level, GeoRect::around(at, within_m));
        let (mut pieces, mut pools) = (Vec::new(), Vec::new());
        for (id, drawn, _) in self.tiles.held() {
            // A coarser tile that is held as well has the same rock.
            if id.level != level || !id.bounds().intersects(&area) {
                continue;
            }
            let Some(rock) = &drawn.rock else { continue };
            let from = eye - rock.center;
            let corner = |index: u32| {
                let corner = rock.corners.get(index as usize).copied()?;
                Some(DVec3::from_array(corner.map(f64::from)))
            };
            let tile_seed = u64::from(id.x) << 32 | u64::from(id.y);
            for (number, [a, b, c]) in rock.triangles.as_chunks::<3>().0.iter().enumerate() {
                let (Some(a), Some(b), Some(c)) = (corner(*a), corner(*b), corner(*c)) else {
                    continue;
                };
                // No piece is much larger than a metre or two.
                if a.distance(from) < within_m {
                    pieces.push(RockPiece {
                        corners: [a, b, c].map(|corner| corner + rock.center),
                        seed: SeededRng::new(tile_seed).fork(number as u64).next_u64(),
                    });
                }
            }
            let mut near = drawn.tile.tide_pools();
            near.retain(|pool| pool.middle.to_ecef().distance(eye) < within_m);
            pools.append(&mut near);
        }
        (pieces, pools)
    }

    /// The lamps in the tunnels no further from an eye than `within_m`, the nearest first
    /// and at most `most`, in Earth-centred metres.
    pub(crate) fn tunnel_lamps_near(&self, eye: DVec3, within_m: f64, most: usize) -> Vec<DVec3> {
        let at = Geodetic::from_ecef(eye);
        let Some((tile, _, _)) = self.finest_at(at.latitude_rad, at.longitude_rad) else {
            return Vec::new();
        };
        let mut lamps = tile.tunnel_lamps();
        lamps.retain(|lamp| lamp.distance(eye) < within_m);
        lamps.sort_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)));
        lamps.truncate(most);
        lamps
    }

    /// The finest tile loaded at a place, and where in it that is, as shares of its sides
    /// from its south-west corner.
    fn finest_at(&self, latitude_rad: f64, longitude_rad: f64) -> Option<(&TerrainTile, f64, f64)> {
        let finest = self.tiles.finest_level_held()?;
        (0..=finest).rev().find_map(|level| {
            let id = TileId::containing(level, latitude_rad, longitude_rad);
            let drawn = self.tiles.get(id)?;
            let bounds = id.bounds();
            let u = (longitude_rad - bounds.west_rad) / bounds.width_rad();
            let v = (latitude_rad - bounds.south_rad) / bounds.height_rad();
            Some((&drawn.tile, u, v))
        })
    }

    /// Gives `take` every tile held that touches an area.
    pub(crate) fn ground_in(&self, area: &GeoRect, take: &mut dyn FnMut(&TerrainTile)) {
        for (id, drawn, _) in self.tiles.held() {
            if id.bounds().intersects(area) {
                take(&drawn.tile);
            }
        }
    }

    /// The fountains nearer to a place in Earth-centred metres than `within_m`: where
    /// each comes up, in Earth-centred metres, and how much room it has, in metres.
    pub(crate) fn fountains_near(&self, at: DVec3, within_m: f64) -> Vec<(DVec3, f64)> {
        let mut near: Vec<(DVec3, f64)> = Vec::new();
        for (_, drawn, _) in self.tiles.held() {
            for fountain in &drawn.fountains {
                let place = fountain.place.to_ecef();
                // A coarser tile that is held as well has the same ones.
                if place.distance(at) < within_m
                    && !near.iter().any(|(other, _)| other.distance(place) < 1.0)
                {
                    near.push((place, fountain.room_m));
                }
            }
        }
        near
    }

    /// The level of the finest tile loaded at a place.
    pub(crate) fn level_at(&self, latitude_rad: f64, longitude_rad: f64) -> Option<u8> {
        (0..=self.tiles.finest_level_held()?).rev().find(|level| {
            let id = TileId::containing(*level, latitude_rad, longitude_rad);
            self.tiles.get(id).is_some()
        })
    }

    /// Runs one frame of streaming for `view`, taking this layer's answers
    /// from `inbox`. `error_scale` multiplies the allowed screen error; pass
    /// the governor's scale, or 1 for the tier's own detail.
    pub fn update(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        view: &View,
        error_scale: f64,
    ) {
        self.tint_water(ports.render.as_mut(), water_step(view.position));
        self.tiles.update(ports, inbox, view, error_scale);
        self.repaint_faded(ports, inbox);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sea_is_as_painted_from_space_and_as_ever_from_the_shore() {
        let up = |height_m: f64| water_step(DVec3::new(0.0, 0.0, MEAN_RADIUS_M + height_m));
        assert_eq!(water_color(up(2.0)), WATER_COLOR);
        assert_eq!(water_color(up(11_000.0)), WATER_COLOR);
        let [.., half] = water_color(up(70_000.0));
        assert!(half < WATER_COLOR[3] && half > WATER_FROM_HIGH[3]);
        let far = water_color(up(700_000.0));
        assert!(
            far.iter()
                .zip(WATER_FROM_HIGH)
                .all(|(a, b)| (a - b).abs() < 1e-6)
        );
    }

    #[test]
    fn the_net_of_light_on_the_sea_floor_goes_on_over_the_edges_of_tiles() {
        let id = TileId::containing(PATCH_LEVEL, 0.594, -2.068);
        let lies = |id: TileId, u: f32, v: f32| {
            let one = shallows_of(id, id.bounds().center());
            [(u, 0), (v, 1)].map(|(at, side)| at * one.metres_per_uv[side] + one.from_m[side])
        };
        let same = |one: [f32; 2], other: [f32; 2]| {
            for (one, other) in one.into_iter().zip(other) {
                let off = (one - other).rem_euclid(Shallows::REPEAT_M);
                assert!(off.min(Shallows::REPEAT_M - off) < 0.02, "{one} {other}");
            }
        };
        let bounds = id.bounds();
        let middle = bounds.center();
        let beside = |latitude, longitude| TileId::containing(PATCH_LEVEL, latitude, longitude);
        let wide = bounds.east_rad - bounds.west_rad;
        let east = beside(middle.latitude_rad, middle.longitude_rad + wide);
        same(lies(id, 1.0, 0.3), lies(east, 0.0, 0.3));
        let south = beside(middle.latitude_rad - wide, middle.longitude_rad);
        same(lies(id, 0.6, 1.0), lies(south, 0.6, 0.0));
    }

    #[test]
    fn the_same_waves_run_over_the_edge_of_any_tile() {
        let ripples = sea_ripples(PATCH_LEVEL);
        assert_eq!(ripples.len(), MAX_RIPPLES);
        for ripple in &ripples {
            assert_eq!(ripple.turns.map(f32::fract), [0.0, 0.0]);
        }
        for coarser in 1..=2_u8 {
            for (one, other) in ripples.iter().zip(sea_ripples(PATCH_LEVEL - coarser)) {
                let times = f32::from(1_u16 << coarser);
                assert_eq!(one.turns.map(|turns| turns * times), other.turns);
                assert_eq!(one.period_s, other.period_s);
            }
        }
    }

    #[test]
    fn what_is_near_is_found_to_every_side() {
        let is_so = |column: i32, row: i32| (column, row) == (2, 5) || (column, row) == (8, 0);
        let found = near(9, 2, &is_so);
        for row in 0..9 {
            for column in 0..9 {
                let is_near = [(2, 5), (8, 0)]
                    .into_iter()
                    .any(|(x, y): (i32, i32)| (x - column).abs() <= 2 && (y - row).abs() <= 2);
                assert_eq!(
                    found[(row * 9 + column) as usize],
                    is_near,
                    "{column}, {row}"
                );
            }
        }
    }

    #[test]
    fn the_edge_of_the_sea_floor_is_no_beach() {
        const SAMPLES: u16 = 17;
        let id = TileId::containing(PATCH_LEVEL, 0.594, -2.068);
        let side = usize::from(SAMPLES) + 2;
        // Without a floor in the west, and a floor from the middle on.
        let heights = (0..side * side)
            .map(|at| if at % side < 9 { 0.0 } else { -40.0 })
            .collect();
        let tile = TerrainTile::new(id, SAMPLES, heights, Vec::new()).unwrap();
        let mut picture = TextureData {
            width: 64,
            height: 64,
            pixels: [10, 20, 90, 255].repeat(64 * 64),
            format: ow_port_render::TextureFormat::Rgba8Srgb,
            repeat: false,
        };
        let before = picture.pixels.clone();
        color_strand(&mut picture, &tile);
        assert_eq!(picture.pixels, before);
    }

    #[test]
    fn what_is_part_sea_on_a_beach_is_sand_and_a_lawn_by_the_water_stays() {
        const SAMPLES: u16 = 17;
        let id = TileId::containing(PATCH_LEVEL, 0.594, -2.068);
        let side = usize::from(SAMPLES) + 2;
        // From the sea in the west up to land in the east.
        let heights = (0..side * side)
            .map(|at| (at % side) as f32 * 1.5 - 12.0)
            .collect();
        let tile = TerrainTile::new(id, SAMPLES, heights, Vec::new()).unwrap();
        let green = [104, 116, 84, 255];
        let colored = |inland: [u8; 4]| {
            let row = |_| (0..64).flat_map(move |x| if x < 36 { green } else { inland });
            let mut picture = TextureData {
                width: 64,
                height: 64,
                pixels: (0..64).flat_map(row).collect(),
                format: ow_port_render::TextureFormat::Rgba8Srgb,
                repeat: false,
            };
            color_strand(&mut picture, &tile);
            let at = |x: usize| {
                let pixel = &picture.pixels[(32 * 64 + x) * 4..][..4];
                [pixel[0], pixel[1], pixel[2]].map(f64::from)
            };
            (at(33), at(12))
        };
        let (by_beach, deep) = colored([230, 205, 168, 255]);
        let (by_lawn, _) = colored(green);
        assert!(by_beach[0] > by_beach[1] * 1.08, "{by_beach:?}");
        assert_eq!(by_lawn, [104.0, 116.0, 84.0]);
        assert!(deep[0] > deep[1], "wet sand under the water: {deep:?}");
    }

    #[test]
    fn the_floor_of_the_sea_has_no_sand_along_the_edges_of_a_tile_with_a_beach() {
        const SAMPLES: u16 = 17;
        const SIDE: usize = 64;
        let id = TileId::containing(PATCH_LEVEL, 0.594, -2.068);
        // Deep all over but for a beach in the east.
        let heights = (0..19 * 19)
            .map(|at| if at % 19 > 15 { 1.0 } else { -30.0 })
            .collect();
        let tile = TerrainTile::new(id, SAMPLES, heights, Vec::new()).unwrap();
        let sea = [20, 40, 90, 255];
        let mut picture = TextureData {
            width: SIDE as u32,
            height: SIDE as u32,
            pixels: (0..SIDE * SIDE)
                .flat_map(|at| {
                    if at % SIDE > 58 {
                        [230, 205, 168, 255]
                    } else {
                        sea
                    }
                })
                .collect(),
            format: ow_port_render::TextureFormat::Rgba8Srgb,
            repeat: false,
        };
        color_strand(&mut picture, &tile);
        let pixels = picture.pixels.as_chunks::<4>().0;
        for (column, row) in [(0, 32), (1, 5), (30, 0), (30, 63), (30, 32)] {
            assert_eq!(
                pixels[row * SIDE + column],
                sea,
                "column {column}, row {row}"
            );
        }
    }

    /// The middle of the picture of a tile near the coast whose ground is at
    /// `middle_m` there and falls to the west to `west_m`, blue all over before.
    fn middle_of_strand(west_m: f32, middle_m: f32) -> [u8; 4] {
        middle_of_strand_at(PATCH_LEVEL, west_m, middle_m)
    }

    /// The same in a tile of a level.
    fn middle_of_strand_at(level: u8, west_m: f32, middle_m: f32) -> [u8; 4] {
        const SAMPLES: u16 = 17;
        const PIXELS: u32 = 33;
        let tile = TerrainTile::new(
            TileId::containing(level, 0.594, -2.068),
            SAMPLES,
            (0..19 * 19)
                .map(|at| (at % 19 - 1) as f32 / 8.0)
                .map(|along| west_m + (middle_m - west_m) * along)
                .collect(),
            Vec::new(),
        )
        .unwrap();
        let mut picture = TextureData {
            width: PIXELS,
            height: PIXELS,
            format: ow_port_render::TextureFormat::Rgba8Srgb,
            pixels: [20, 40, 90, 255].repeat((PIXELS * PIXELS) as usize),
            repeat: false,
        };
        color_strand(&mut picture, &tile);
        let middle = (PIXELS * PIXELS / 2 * 4) as usize;
        [0, 1, 2, 3].map(|channel| picture.pixels[middle + channel])
    }

    #[test]
    fn a_tile_is_the_same_when_another_draws_its_ground() {
        let id = TileId::containing(PATCH_LEVEL, 0.594, -2.068);
        let heights = |sea: bool| {
            let height = move |at| {
                if sea && at % 19 < 9 {
                    -9.0
                } else {
                    at as f32 * 0.1
                }
            };
            (0..19 * 19).map(height).collect()
        };
        let growth = Growth {
            topsoil: 0.5,
            subsoil: 0.6,
            grass: 0.7,
            scrub: 0.8,
        };
        // On land, by the sea, with a picture that cannot be read, and on a drawn map.
        let satellite = MapStyle::Satellite;
        for (sea, picture, style) in [
            (false, vec![], satellite),
            (true, vec![], satellite),
            (false, vec![1, 2, 3], satellite),
            (false, vec![1, 2, 3], MapStyle::Terrain),
        ] {
            let paint = Paint {
                growth,
                style,
                blocks: Some(BlockFormat::Bc1),
            };
            let bytes = TerrainTile::new(id, 17, heights(sea), picture)
                .unwrap()
                .encode();
            let made = |errand_sent| {
                let codec = Arc::new(ow_null::NullCodec);
                let made = make(codec, id, &bytes, paint, errand_sent).unwrap();
                made.finish().unwrap()
            };
            let (whole, mut apart) = (made(false), made(true));
            let input = ground_input(id, &bytes, paint, false);
            let render = ow_null::NullRender::new();
            let meshes = (render.mesh_packer(), render.mesh_sender().unwrap());
            let errand = |input: &[u8]| ground_errand(input, &ow_null::NullCodec, Some(&meshes));
            let brought = errand(&input).unwrap();
            TerrainContent::join(&mut apart, &brought, None).unwrap();
            let surface = |it: &Placeable| (it.center, it.mesh.clone());
            assert_eq!(surface(&apart.ground), surface(&whole.ground));
            assert_eq!(
                apart.water.as_ref().map(surface),
                whole.water.as_ref().map(surface)
            );
            assert_eq!(apart.picture, whole.picture);
            assert_eq!(apart.painted, whole.painted);
            assert!(TerrainContent::join(&mut apart, &brought[..50], None).is_err());
            // The same again, made ready for the renderer there and here.
            let ready = errand(&ground_input(id, &bytes, paint, true)).unwrap();
            let [there, here] = [ready, brought].map(|brought| {
                let mut made = made(true);
                TerrainContent::join(&mut made, &brought, Some(meshes.1)).unwrap();
                let was_ready = made.ready.is_some();
                let made = TerrainContent::pack(id, made, Vec::new(), meshes.0).finish();
                (was_ready, made.ready.unwrap().bytes(), made.ground.center)
            });
            assert!(there.0 && !here.0);
            assert_eq!((there.1, there.2), (here.1, here.2));
        }
    }

    #[test]
    fn dry_sand_is_no_longer_yellow_and_roofs_and_straw_stay_as_they_are() {
        let after = |color: [u8; 3]| {
            let mut picture = TextureData {
                width: 1,
                height: 1,
                pixels: vec![color[0], color[1], color[2], 255],
                format: ow_port_render::TextureFormat::Rgba8Srgb,
                repeat: false,
            };
            color_dry_sand(&mut picture);
            [picture.pixels[0], picture.pixels[1], picture.pixels[2]]
        };
        let [red, green, blue] = after([252, 238, 186]);
        assert!(f64::from(red) > f64::from(green) * 1.12 && green > blue + 25);
        let [red, green, _] = after([246, 250, 205]);
        assert!(red > green + 20, "{red} {green}");
        for stays in [
            [250, 246, 240],
            [170, 150, 110],
            [90, 120, 60],
            [210, 220, 235],
        ] {
            assert_eq!(after(stays), stays);
        }
    }

    #[test]
    fn the_strand_is_sand_where_the_picture_shows_the_sea() {
        let [red, _, blue, _] = middle_of_strand(-6.0, 0.4);
        assert!(red > 130 && blue < 110, "{red} {blue}");
        // Less so the deeper it is, for divers.
        let [deeper, _, _, _] = middle_of_strand(-20.0, -12.0);
        assert!((60..100).contains(&deeper), "{deeper}");
        // It is the same in the tiles seen from farther away, so that no edge between two
        // tiles shows in the sea.
        for level in STRAND_FROM_LEVEL..PATCH_LEVEL {
            assert_eq!(
                middle_of_strand_at(level, -20.0, -12.0),
                middle_of_strand(-20.0, -12.0)
            );
        }
        // But the coarsest leave low land by the sea alone, and coarser ones all.
        let low_land = middle_of_strand_at(STRAND_FROM_LEVEL, -6.0, 0.4);
        assert_eq!(low_land, [20, 40, 90, 255]);
        let coarser = middle_of_strand_at(STRAND_FROM_LEVEL - 1, -20.0, -12.0);
        assert_eq!(coarser, [20, 40, 90, 255]);
        // The land behind the beach, the deep sea and a marsh stay as they are.
        for (west_m, middle_m) in [(-6.0, 3.0), (-40.0, -24.0), (0.2, 0.6)] {
            let kept = middle_of_strand(west_m, middle_m);
            assert_eq!(kept, [20, 40, 90, 255], "{west_m} {middle_m}");
        }
    }
}
