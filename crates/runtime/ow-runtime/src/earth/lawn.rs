//! Blades of grass round the camera, wherever the picture of the ground is green, and straw
//! where it is that of dry hills.
//!
//! The ground near the camera is cut into patches about 9 m across, each drawn as one mesh of
//! tufts that have the colour of the picture under them, so that where they end is hard to
//! see. None stand in a building, on a road and what is paved beside it, on the way to a door
//! or in water. They are drawn only here and are nothing to anybody else.

use crate::ClientPorts;
use crate::earth::built::BuiltLayer;
use crate::earth::drives::DriveLayer;
use crate::earth::flora::KnownFineness;
use crate::earth::terrain::{TerrainLayer, picture_of};
use crate::earth::trodden::{PATCH_LEVEL, Pressed, Trodden};
use crate::play::inside_footprint;
use ow_built::{
    Building, GeoPoint, PavedArea, Planting, Road, RoadPoint, planting_at, verge_beside_m,
};
use ow_ecology::{Growth, looks_dry};
use ow_geo::{GeoRect, Geodetic, LocalFrame, MEAN_RADIUS_M, TileId};
use ow_math::{DVec3, SeededRng, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
    TextureData,
};
use ow_world::QualityTier;
use std::collections::{BTreeMap, BTreeSet};

/// The coarsest tile of ground whose picture says where grass grows.
const PICTURE_FROM_LEVEL: u8 = 15;
/// How far from the camera patches are drawn, in metres, at each quality tier, and how many
/// times farther one is kept.
const REACH_M: [f64; 4] = [0.0, 13.0, 21.0, 30.0];
const KEEPS: f64 = 1.2;
/// How high above the ground the camera may be, in metres.
const BELOW_M: f64 = 12.0;
/// How many patches are made in a frame.
const PER_FRAME: usize = 2;
/// How many tufts there are to a square metre, and how many blades to a tuft.
const TUFTS_PER_M2: f64 = 7.0;
const BLADES: usize = 3;
/// The least and the most a blade is long, how wide its foot is, how far from the middle of
/// its tuft it stands, how much it leans out as a share of its length, and how deep its foot
/// is in the ground, in metres.
const LONG_M: (f64, f64) = (0.07, 0.17);
const WIDE_M: f64 = 0.035;
const APART_M: f64 = 0.04;
const LEANS: f64 = 0.45;
const SUNK_M: f64 = 0.015;
/// How far the wind moves a tip at most, in metres.
const SWAY_M: f32 = 0.03;
/// Grass that lies down: how high its tips still are, as a share of its length, how far over the
/// ground at least, in metres, how much of its own way it keeps, and how much brighter its tips
/// are, for more of them is seen.
const LIES_SHARE: f64 = 0.12;
const LIES_OVER_M: f64 = 0.012;
const LIES_APART: f64 = 0.35;
const LIES_BRIGHTER: f32 = 0.25;
/// Where grass lies down more of it is seen than where it stands: how many more blades there are
/// to a tuft then, how far from it they lie and how long they are at least and at most, in
/// metres, how far each turns from the way of the others, in radians, and how bright its foot
/// and its tip are against the ground.
const LAID_BLADES: usize = 20;
const LAID_WITHIN_M: f64 = 0.34;
const LAID_LONG_M: (f64, f64) = (0.1, 0.22);
const LAID_TURNS: f64 = 0.45;
const LAID_TONES: (f32, f32) = (1.15, 1.7);
/// How often a patch that is being walked on is made anew, at most, in frames.
const TRODDEN_EVERY: u32 = 6;
/// How much of a green picture's red and of its blue the green has to be.
const GREENER: (f32, f32) = (1.03, 1.18);
/// The colours of the foot and of the tip against the ground's, and how much two tufts differ.
const TONES: (f32, f32) = (0.55, 1.6);
const UNEVEN: f64 = 0.25;
/// How far off a road and a wall none stands, in metres.
const CLEAR_M: f64 = 0.12;
/// How high over the ground the grass beside a street grows, in metres, and its colour, red,
/// green and blue as linear shares.
const VERGE_OVER_M: f64 = 0.06;
const VERGE_COLOR: [f32; 3] = [0.115, 0.165, 0.045];
/// Straw: how dry the ground has to look, 0 to 1, how high it has to lie over the sea in metres,
/// for beaches look dry too, how many times longer and how wide against grass the blades are, how
/// many there are to a tuft and how many of the tufts there are, and how much brighter it is than the ground, as shares.
const STRAW_FROM: f64 = 0.3;
const STRAW_ABOVE_M: f64 = 8.0;
const STRAW_LONGER: f64 = 2.2;
const STRAW_WIDE: f64 = 0.55;
const STRAW_BLADES: usize = 5;
const STRAW_TUFTS: f64 = 0.55;
const STRAW_BRIGHTER: f32 = 1.25;
/// By how much the grass of the season has to change for the patches to be made anew.
const GRASS_SEEN: f64 = 0.12;

/// What grass does not grow on and nobody sits on.
#[derive(Default)]
pub(crate) struct Covers {
    /// The outlines of buildings and of what is paved, as longitudes and latitudes in degrees.
    outlines: Vec<Vec<(f64, f64)>>,
    /// The middles of roads, each with how far the road reaches to each side, in metres.
    lines: Vec<(GeoPoint, GeoPoint, f64)>,
    /// Those of them that have a planted strip on both sides.
    planted: Vec<Beside>,
}

/// A straight piece of a road with a planted strip on both sides.
struct Beside {
    road: Road,
    /// Which of `Covers::lines` it is.
    line: usize,
    /// How long the road is, how far along it the piece begins and how long that is, and how
    /// far from its middle the strip begins and ends, in metres.
    long_m: f64,
    from_m: f64,
    piece_m: f64,
    strip_m: (f64, f64),
}

/// How far a place is from a line between two others, in metres, on its left if above 0, and
/// how far along the line it is, as a share of it.
fn beside(at: GeoPoint, a: GeoPoint, b: GeoPoint) -> (f64, f64) {
    let east = MEAN_RADIUS_M.to_radians() * at.latitude_deg.to_radians().cos();
    let north = MEAN_RADIUS_M.to_radians();
    let from = |place: GeoPoint| {
        (
            (place.longitude_deg - at.longitude_deg) * east,
            (place.latitude_deg - at.latitude_deg) * north,
        )
    };
    let (a, b) = (from(a), from(b));
    let way = (b.0 - a.0, b.1 - a.1);
    let square = (way.0 * way.0 + way.1 * way.1).max(1e-9);
    let share = (-(a.0 * way.0 + a.1 * way.1) / square).clamp(0.0, 1.0);
    let foot = (a.0 + way.0 * share, a.1 + way.1 * share);
    let is_left = way.1 * foot.0 - way.0 * foot.1 > 0.0;
    let away_m = ow_math::hypot(foot.0, foot.1);
    (if is_left { away_m } else { -away_m }, share)
}

/// Whether a run of points comes near an area, by the box they lie in.
fn touches(area: &GeoRect, points: impl Iterator<Item = GeoPoint> + Clone) -> bool {
    let least = |of: fn(GeoPoint) -> f64| {
        let points = points.clone();
        points.map(of).fold(f64::INFINITY, f64::min).to_radians()
    };
    let most = |of: fn(GeoPoint) -> f64| {
        let points = points.clone();
        points
            .map(of)
            .fold(f64::NEG_INFINITY, f64::max)
            .to_radians()
    };
    least(|at| at.longitude_deg) <= area.east_rad
        && most(|at| at.longitude_deg) >= area.west_rad
        && least(|at| at.latitude_deg) <= area.north_rad
        && most(|at| at.latitude_deg) >= area.south_rad
}

impl Covers {
    pub(crate) fn add(&mut self, area: &GeoRect, buildings: &[Building], roads: &[Road]) {
        for building in buildings {
            if touches(area, building.footprint.iter().copied()) {
                self.outline(&building.footprint);
            }
        }
        for road in roads {
            let reach_m = road.reaches_m() + CLEAR_M;
            let wide = area.expanded(reach_m / MEAN_RADIUS_M / area.south_rad.cos().max(0.1));
            let comes_near = |pair: &[RoadPoint]| match pair {
                [a, b] => touches(&wide, [a, b].map(|it| it.point).into_iter()),
                _ => false,
            };
            if !road.points.windows(2).any(comes_near) {
                continue;
            }
            let strip_m = verge_beside_m(road.kind);
            let pieces: Vec<f64> = road
                .points
                .windows(2)
                .map(|pair| match pair {
                    [a, b] => beside(a.point, b.point, b.point).0.abs(),
                    _ => 0.0,
                })
                .collect();
            let mut from_m = 0.0;
            for (pair, piece_m) in road.points.windows(2).zip(&pieces) {
                if let [a, b] = pair
                    && touches(&wide, [a.point, b.point].into_iter())
                {
                    if let Some((near_m, far_m)) = strip_m {
                        let half_m = f64::from(road.width_m) * 0.5;
                        self.planted.push(Beside {
                            road: road.clone(),
                            line: self.lines.len(),
                            long_m: pieces.iter().sum(),
                            from_m,
                            piece_m: *piece_m,
                            strip_m: (half_m + near_m, half_m + far_m),
                        });
                    }
                    self.lines.push((a.point, b.point, reach_m));
                }
                from_m += piece_m;
            }
        }
    }

    /// Takes in what is paved among the areas of a tile: car parks, aprons and runways.
    fn pave(&mut self, area: &GeoRect, areas: &[PavedArea]) {
        for paved in areas.iter().filter(|paved| !paved.kind.is_grass()) {
            if touches(area, paved.outline.iter().map(|at| at.point)) {
                let corners: Vec<GeoPoint> = paved.outline.iter().map(|at| at.point).collect();
                self.outline(&corners);
            }
        }
    }

    fn outline(&mut self, corners: &[GeoPoint]) {
        let corners = corners.iter();
        self.outlines.push(
            corners
                .map(|at| (at.longitude_deg, at.latitude_deg))
                .collect(),
        );
    }

    pub(crate) fn hides(&self, at: GeoPoint) -> bool {
        self.lines
            .iter()
            .any(|(a, b, reach_m)| beside(at, *a, *b).0.abs() < *reach_m)
            || self.is_in_outline(at)
    }

    fn is_in_outline(&self, at: GeoPoint) -> bool {
        self.outlines
            .iter()
            .any(|outline| inside_footprint(outline, (at.longitude_deg, at.latitude_deg)))
    }

    /// Whether a place is on the grass between the kerb and the pavement of a street.
    fn is_on_verge(&self, at: GeoPoint) -> bool {
        let is_grass = |strip: &Beside| {
            let (a, b, _) = self.lines.get(strip.line)?;
            let (aside_m, share) = beside(at, *a, *b);
            let grows_m = strip.strip_m.0 + CLEAR_M..strip.strip_m.1 - CLEAR_M;
            // Past its ends a place is as far off, but not beside it.
            let is_beside = share > 0.0 && share < 1.0;
            if !is_beside || !grows_m.contains(&aside_m.abs()) {
                return None;
            }
            let along = (strip.from_m + strip.piece_m * share) / strip.long_m.max(1e-6);
            let planting = planting_at(&strip.road, strip.long_m, along, aside_m > 0.0);
            // Another road there has its own surface over it.
            let is_crossed = || {
                self.lines.iter().any(|(from, to, reach_m)| {
                    let is_own = strip.road.points.iter().any(|point| point.point == *from)
                        && strip.road.points.iter().any(|point| point.point == *to);
                    !is_own && beside(at, *from, *to).0.abs() < *reach_m
                })
            };
            Some(planting == Planting::Grass && !is_crossed())
        };
        self.planted.iter().find_map(is_grass).unwrap_or(false) && !self.is_in_outline(at)
    }
}

/// The colour of a picture at a place, `u` from the west and `v` from the south, both 0 to 1,
/// between its pixels: red, green and blue, 0 to 255.
fn color_at(picture: &TextureData, u: f64, v: f64) -> Option<[f32; 3]> {
    let (width, height) = (picture.width as usize, picture.height as usize);
    let place = |share: f64, side: usize| {
        let at = (share * side as f64 - 0.5).clamp(0.0, (side.max(1) - 1) as f64);
        (
            at as usize,
            (at as usize + 1).min(side.max(1) - 1),
            at.fract() as f32,
        )
    };
    let ((x0, x1, x), (y0, y1, y)) = (place(u, width), place(1.0 - v, height));
    let pixels = picture.pixels.as_chunks::<4>().0;
    let mut color = [0.0; 3];
    for (column, row, share) in [
        (x0, y0, (1.0 - x) * (1.0 - y)),
        (x1, y0, x * (1.0 - y)),
        (x0, y1, (1.0 - x) * y),
        (x1, y1, x * y),
    ] {
        let pixel = pixels.get(row * width + column)?;
        for (sum, channel) in color.iter_mut().zip(pixel) {
            *sum += f32::from(*channel) * share;
        }
    }
    Some(color)
}

/// A channel of a colour, from 0 to 255, as the linear one it stands for, 0 to 1.
fn linear(channel: f32) -> f32 {
    let share = channel / 255.0;
    if share <= 0.040_45 {
        share / 12.92
    } else {
        ((share + 0.055) / 1.055).powf(2.4)
    }
}

/// A colour from 0 to 255 as the linear one it stands for, 0 to 1, or nothing where it is not
/// that of grass.
fn grassy([red, green, blue]: [f32; 3]) -> Option<[f32; 3]> {
    let is_green = green >= red * GREENER.0 && green >= blue * GREENER.1;
    is_green.then(|| [red, green, blue].map(linear))
}

/// What grows at a place.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sward {
    /// The height of the ground, in metres above the ellipsoid.
    height_m: f64,
    /// The linear colour of the blades, red, green and blue.
    color: [f32; 3],
    /// Whether it is the straw of dry hills, and not green grass.
    is_straw: bool,
}

/// A tuft: where it stands, which way its first blade leans and how long that is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tuft {
    place: GeoPoint,
    sward: Sward,
    turn_rad: f32,
    long_m: f32,
    tone: f32,
}

/// The tufts of a patch. `ground` gives what grows at a place, or nothing where nothing does.
fn tufts_of(patch: TileId, ground: &dyn Fn(GeoPoint) -> Option<Sward>) -> Vec<Tuft> {
    let bounds = patch.bounds();
    let (east_m, north_m) = (
        bounds.width_rad() * MEAN_RADIUS_M * bounds.south_rad.cos(),
        bounds.height_rad() * MEAN_RADIUS_M,
    );
    let mut rng = SeededRng::new(u64::from(patch.x) << 32 | u64::from(patch.y));
    let tufts = (0..(east_m * north_m * TUFTS_PER_M2) as usize).filter_map(|_| {
        let (u, v) = (rng.next_f64(), rng.next_f64());
        let (turn, tone) = (
            rng.range(0.0, std::f64::consts::TAU),
            rng.range(1.0 - UNEVEN, 1.0 + UNEVEN) as f32,
        );
        let long_m = rng.range(LONG_M.0, LONG_M.1);
        let is_thin = rng.next_f64() > STRAW_TUFTS;
        let place = GeoPoint::new(
            (bounds.west_rad + bounds.width_rad() * u).to_degrees(),
            (bounds.south_rad + bounds.height_rad() * v).to_degrees(),
        );
        let sward = ground(place).filter(|sward| !(sward.is_straw && is_thin))?;
        Some(Tuft {
            place,
            sward,
            turn_rad: turn as f32,
            long_m: long_m as f32,
            tone,
        })
    });
    tufts.collect()
}

/// Lays the blades round a tuft flat where somebody has gone over them. Each of them goes by
/// its own place, so that a track has an edge.
fn lay_blades(
    mesh: &mut MeshData,
    tuft: &Tuft,
    middle: DVec3,
    frame: &LocalFrame,
    pressed_at: &dyn Fn(GeoPoint) -> Pressed,
) {
    let near = |(east_m, south_m): (f64, f64)| {
        let at = Geodetic::from_ecef(frame.to_world(middle + DVec3::new(east_m, 0.0, south_m)));
        pressed_at(GeoPoint::new(at.longitude_deg(), at.latitude_deg()))
    };
    let r = LAID_WITHIN_M;
    let round = [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)];
    if round.iter().all(|at| near(*at).down <= 0.0) {
        return;
    }
    let mut rng = SeededRng::new(u64::from(tuft.turn_rad.to_bits()));
    for blade in 0..LAID_BLADES {
        let aside = (rng.range(-r, r), rng.range(-r, r));
        let (turns, long_m) = (
            rng.range(-LAID_TURNS, LAID_TURNS),
            rng.range(LAID_LONG_M.0, LAID_LONG_M.1),
        );
        let pressed = near(aside);
        // The more it is trodden the more of them lie there.
        let needs = (blade as f32 + 0.5) / LAID_BLADES as f32;
        if pressed.down <= needs {
            continue;
        }
        let way_rad = pressed.way_rad + turns;
        let way = DVec3::new(way_rad.sin(), 0.0, -way_rad.cos());
        let side = way.cross(DVec3::Y) * (WIDE_M * 0.5);
        let foot = middle + DVec3::new(aside.0, LIES_OVER_M, aside.1);
        let first = mesh.positions.len() as u32;
        for (corner, tone) in [
            (foot - side, LAID_TONES.0),
            (foot + side, LAID_TONES.0),
            (foot + way * long_m, LAID_TONES.1),
        ] {
            mesh.positions.push(corner.as_vec3().to_array());
            mesh.normals.push([0.0, 1.0, 0.0]);
            let [red, green, blue] = tuft
                .sward
                .color
                .map(|channel| (channel * tone * tuft.tone).min(1.0));
            mesh.colors.push([red, green, blue, 0.0]);
        }
        mesh.indices
            .extend([0, 1, 2, 0, 2, 1].map(|corner| first + corner));
    }
}

/// The blades of some tufts. `pressed_at` says how far down the grass is at a place.
fn blades_of(
    tufts: &[Tuft],
    frame: &LocalFrame,
    pressed_at: &dyn Fn(GeoPoint) -> Pressed,
) -> MeshData {
    let mut mesh = MeshData::default();
    for tuft in tufts {
        let (sward, place, tone) = (tuft.sward, tuft.place, tuft.tone);
        let color = sward.color;
        let long_m = f64::from(tuft.long_m);
        let (long_m, wide_m, blades) = if sward.is_straw {
            (long_m * STRAW_LONGER, WIDE_M * STRAW_WIDE, STRAW_BLADES)
        } else {
            (long_m, WIDE_M, BLADES)
        };
        let at = Geodetic::from_degrees(place.latitude_deg, place.longitude_deg, sward.height_m);
        let middle = frame.to_local(at.to_ecef());
        let pressed = pressed_at(place);
        let down = f64::from(pressed.down);
        let lies = DVec3::new(pressed.way_rad.sin(), 0.0, -pressed.way_rad.cos());
        let up_m = long_m * (1.0 - down * (1.0 - LIES_SHARE)) + LIES_OVER_M * down;
        let own = 1.0 - down * (1.0 - LIES_APART);
        let (tip_tone, sways) = (
            TONES.1 * (1.0 + LIES_BRIGHTER * pressed.down),
            1.0 - pressed.down,
        );
        lay_blades(&mut mesh, tuft, middle, frame, pressed_at);
        for blade in 0..blades {
            let turn =
                f64::from(tuft.turn_rad) + blade as f64 / blades as f64 * std::f64::consts::TAU;
            let out = DVec3::new(turn.cos(), 0.0, turn.sin());
            let aside = DVec3::new(-out.z, 0.0, out.x) * (wide_m * 0.5);
            let foot = middle + out * APART_M - DVec3::Y * SUNK_M;
            let tip = foot
                + DVec3::Y * (up_m + SUNK_M)
                + out * (long_m * (LEANS + down * (1.0 - LEANS)) * own)
                + lies * (long_m * down);
            // A blade that lies along its own foot would be seen from its edge.
            let aside = aside * own + lies.cross(DVec3::Y) * (wide_m * 0.5 * down);
            let first = mesh.positions.len() as u32;
            for (corner, share, sways) in [
                (foot - aside, TONES.0, 0.0),
                (foot + aside, TONES.0, 0.0),
                (tip, tip_tone, sways),
            ] {
                mesh.positions.push(corner.as_vec3().to_array());
                // Lit as the ground is, so that a lawn is as bright as its picture.
                mesh.normals.push([0.0, 1.0, 0.0]);
                let [red, green, blue] = color.map(|channel| (channel * share * tone).min(1.0));
                mesh.colors.push([red, green, blue, sways]);
            }
            // Seen from both sides.
            mesh.indices
                .extend([0, 1, 2, 0, 2, 1].map(|corner| first + corner));
        }
    }
    mesh
}

/// A patch that is drawn, and how fine what it was made from was.
struct Patch {
    held: Option<(MeshHandle, InstanceHandle)>,
    fineness: KnownFineness,
    triangles: usize,
    /// What grows on it, and where the middle of it is.
    tufts: Vec<Tuft>,
    frame: LocalFrame,
    /// How often what was walked on had changed when it was made, and how long ago that was, in
    /// frames.
    version: u32,
    made_ago: u32,
}

/// What the grass goes by: the ground, what is built on it and the ways to the houses.
pub(crate) type Layers<'a> = (&'a TerrainLayer, &'a BuiltLayer, &'a DriveLayer);

/// The grass round the camera.
pub(crate) struct LawnLayer {
    patches: BTreeMap<TileId, Patch>,
    /// The pictures of the ground near the camera, or nothing for one that cannot be read.
    pictures: BTreeMap<TileId, Option<TextureData>>,
    material: Option<MaterialHandle>,
    reach_m: f64,
    growth: Option<Growth>,
    waiting: usize,
    /// The grass that has been walked on.
    pub(crate) trodden: Trodden,
}

impl Default for LawnLayer {
    fn default() -> Self {
        Self {
            patches: BTreeMap::new(),
            pictures: BTreeMap::new(),
            material: None,
            reach_m: REACH_M[QualityTier::High as usize],
            growth: None,
            waiting: 0,
            trodden: Trodden::default(),
        }
    }
}

impl LawnLayer {
    /// Sets how far the grass reaches for a quality tier.
    pub(crate) fn set_tier(&mut self, tier: QualityTier) {
        self.reach_m = REACH_M[tier as usize];
    }

    /// Whether every patch in reach is drawn.
    pub(crate) fn is_settled(&self) -> bool {
        self.waiting == 0
    }

    /// How many triangles are drawn.
    pub(crate) fn triangles(&self) -> usize {
        self.patches.values().map(|patch| patch.triangles).sum()
    }

    /// Takes all of it away.
    pub(crate) fn clear(&mut self, render: &mut dyn RenderPort) {
        for (_, patch) in std::mem::take(&mut self.patches) {
            release(render, &patch);
        }
        self.pictures.clear();
        self.waiting = 0;
    }

    /// The patches in reach of an eye, nearest first.
    fn wanted(&self, eye: Geodetic, above_m: f64) -> Vec<TileId> {
        if self.reach_m <= 0.0 || above_m.is_nan() || above_m > BELOW_M {
            return Vec::new();
        }
        let wide_rad = self.reach_m * KEEPS / MEAN_RADIUS_M / eye.latitude_rad.cos().max(0.1);
        let here = GeoRect {
            west_rad: eye.longitude_rad,
            south_rad: eye.latitude_rad,
            east_rad: eye.longitude_rad,
            north_rad: eye.latitude_rad,
        }
        .expanded(wide_rad);
        let (x0, y0, x1, y1) = TileId::range_covering(PATCH_LEVEL, &here);
        let mut wanted: Vec<(f64, TileId)> = (y0..=y1)
            .flat_map(|y| (x0..=x1).filter_map(move |x| TileId::new(PATCH_LEVEL, x, y)))
            .filter_map(|patch| {
                let (latitude, longitude) =
                    patch.bounds().clamp(eye.latitude_rad, eye.longitude_rad);
                let east = (longitude - eye.longitude_rad) * eye.latitude_rad.cos();
                let away_m = ow_math::hypot(latitude - eye.latitude_rad, east) * MEAN_RADIUS_M;
                let keeps = if self.patches.contains_key(&patch) {
                    KEEPS
                } else {
                    1.0
                };
                (away_m < self.reach_m * keeps).then_some((away_m, patch))
            })
            .collect();
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        wanted.into_iter().map(|(_, patch)| patch).collect()
    }

    /// Runs one frame for an eye at `eye`, in Earth-centred metres, on ground that looks as
    /// `growth` has it.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        growth: Growth,
        layers: Layers<'_>,
    ) {
        let (terrain, built, drives) = layers;
        let eye = Geodetic::from_ecef(eye);
        let is_faded = |drawn: Growth| (drawn.grass - growth.grass).abs() >= GRASS_SEEN;
        if self.growth.is_none_or(is_faded) {
            self.clear(ports.render.as_mut());
            self.growth = Some(growth);
        }
        let above_m = terrain
            .ground_height_m(eye.latitude_rad, eye.longitude_rad)
            .map_or(f64::NAN, |ground| eye.height_m - ground);
        let wanted = self.wanted(eye, above_m);
        let kept: BTreeSet<TileId> = wanted.iter().copied().collect();
        let gone: Vec<TileId> = self
            .patches
            .keys()
            .filter(|patch| !kept.contains(patch))
            .copied()
            .collect();
        for patch in gone {
            if let Some(patch) = self.patches.remove(&patch) {
                release(ports.render.as_mut(), &patch);
            }
        }
        if wanted.is_empty() {
            self.pictures.clear();
        }
        let mut made = 0;
        self.waiting = 0;
        for id in wanted {
            let middle = id.bounds().center();
            let (latitude, longitude) = (middle.latitude_rad, middle.longitude_rad);
            let was = self.patches.get(&id).map(|patch| patch.fineness.2);
            let bounds = id.bounds();
            let fineness = (
                terrain.level_at(latitude, longitude).unwrap_or(0),
                built.level_at(latitude, longitude).unwrap_or(0),
                // The ways to houses that were changed have to be known first.
                was.filter(|_| !drives.is_up_to(built)).unwrap_or_else(|| {
                    built.renewals_in(&bounds.expanded(bounds.height_rad() * 4.0))
                }),
            );
            if fineness.0 < PICTURE_FROM_LEVEL
                || self
                    .patches
                    .get(&id)
                    .is_some_and(|patch| patch.fineness == fineness)
            {
                continue;
            }
            if made == PER_FRAME {
                self.waiting += 1;
                continue;
            }
            made += 1;
            let patch = self.make(ports, id, fineness, layers);
            if let Some(old) = self.patches.insert(id, patch) {
                release(ports.render.as_mut(), &old);
            }
        }
    }

    fn make(
        &mut self,
        ports: &mut ClientPorts,
        id: TileId,
        fineness: KnownFineness,
        (terrain, built, drives): Layers<'_>,
    ) -> Patch {
        let area = id.bounds();
        let growth = self.growth.unwrap_or(Growth::SPRING);
        let mut covers = Covers::default();
        // A house stands in one tile, and may reach over its edge.
        built.built_in(&area.expanded(area.height_rad() * 4.0), &mut |of, roads| {
            covers.add(&area, of, roads);
        });
        built.paved_in(&area, &mut |areas| covers.pave(&area, areas));
        for way in drives.ways() {
            if touches(&area, way.corners.into_iter()) {
                covers.outline(&way.corners);
            }
        }
        let mut tiles = Vec::new();
        terrain.ground_in(&area, &mut |tile| {
            if tile.id().level == fineness.0 {
                self.pictures.entry(tile.id()).or_insert_with(|| {
                    let has_one = !tile.imagery().is_empty();
                    has_one
                        .then(|| picture_of(ports.codec.as_ref(), tile, growth).ok())
                        .flatten()
                });
                tiles.push(tile.clone());
            }
        });
        let ground = |at: GeoPoint| {
            let (latitude, longitude) =
                (at.latitude_deg.to_radians(), at.longitude_deg.to_radians());
            if covers.is_on_verge(at) {
                let ground_m = terrain.ground_height_m(latitude, longitude)?;
                return Some(Sward {
                    height_m: ground_m + VERGE_OVER_M,
                    color: VERGE_COLOR,
                    is_straw: false,
                });
            }
            let tile = tiles.iter().find(|tile| {
                TileId::containing(tile.id().level, latitude, longitude) == tile.id()
            })?;
            let bounds = tile.id().bounds();
            let (u, v) = (
                (longitude - bounds.west_rad) / bounds.width_rad(),
                (latitude - bounds.south_rad) / bounds.height_rad(),
            );
            let picture = self.pictures.get(&tile.id())?.as_ref()?;
            let seen = color_at(picture, u, v)?;
            let green = grassy(seen);
            // Bare earth in a yard is no hill.
            let is_straw =
                green.is_none() && covers.outlines.is_empty() && looks_dry(seen) >= STRAW_FROM;
            let straw = || seen.map(|channel| linear(channel) * STRAW_BRIGHTER);
            let color = green.or_else(|| is_straw.then(straw))?;
            let is_wet = tile.basin_at(u, v).is_some() || tile.stream_at(u, v).is_some();
            if is_wet || tile.is_bare_at(u, v) || covers.hides(at) {
                return None;
            }
            let height_m = terrain.ground_height_m(latitude, longitude)?;
            (!is_straw || height_m > STRAW_ABOVE_M).then_some(Sward {
                height_m,
                color,
                is_straw,
            })
        };
        let middle = area.center();
        let frame = LocalFrame::at(Geodetic::new(
            middle.latitude_rad,
            middle.longitude_rad,
            terrain
                .ground_height_m(middle.latitude_rad, middle.longitude_rad)
                .unwrap_or(0.0),
        ));
        let tufts = tufts_of(id, &ground);
        let mesh = blades_of(&tufts, &frame, &|at| self.trodden.at(id, at));
        let triangles = mesh.triangle_count();
        Patch {
            held: self.spawn(ports.render.as_mut(), mesh, &frame),
            fineness,
            triangles,
            tufts,
            frame,
            version: self.trodden.version(id),
            made_ago: 0,
        }
    }

    /// Draws one patch anew on which the grass has been pressed down or has stood up since.
    pub(crate) fn show_trodden(&mut self, render: &mut dyn RenderPort) {
        let mut stalest: Option<(u32, TileId)> = None;
        for (id, patch) in &mut self.patches {
            patch.made_ago = patch.made_ago.saturating_add(1);
            let is_due = patch.made_ago >= TRODDEN_EVERY
                && patch.version != self.trodden.version(*id)
                && !patch.tufts.is_empty();
            if is_due && stalest.is_none_or(|(ago, _)| patch.made_ago > ago) {
                stalest = Some((patch.made_ago, *id));
            }
        }
        let Some((_, id)) = stalest else {
            return;
        };
        let Some(mut patch) = self.patches.remove(&id) else {
            return;
        };
        let mesh = blades_of(&patch.tufts, &patch.frame, &|at| self.trodden.at(id, at));
        let held = self.spawn(render, mesh, &patch.frame);
        release(render, &patch);
        patch.held = held;
        patch.version = self.trodden.version(id);
        patch.made_ago = 0;
        self.patches.insert(id, patch);
    }

    fn spawn(
        &mut self,
        render: &mut dyn RenderPort,
        mesh: MeshData,
        frame: &LocalFrame,
    ) -> Option<(MeshHandle, InstanceHandle)> {
        if mesh.indices.is_empty() {
            return None;
        }
        if self.material.is_none() {
            let blades = MaterialDesc {
                roughness: 1.0,
                sway_m: SWAY_M,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(blades).ok();
        }
        let material = self.material?;
        let mesh = render.create_mesh(mesh).ok()?;
        let instance = render.spawn_instance(InstanceDesc {
            mesh,
            material,
            transform: Transform {
                translation: frame.origin,
                rotation: frame.orientation().as_quat(),
                ..Transform::default()
            },
            casts_shadows: false,
            visible: true,
        });
        if instance.is_err() {
            let _ = render.destroy_mesh(mesh);
        }
        Some((mesh, instance.ok()?))
    }
}

fn release(render: &mut dyn RenderPort, patch: &Patch) {
    if let Some((mesh, instance)) = patch.held {
        let _ = render.despawn_instance(instance);
        let _ = render.destroy_mesh(mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::{RoadKind, RoadPoint};
    use ow_port_render::TextureFormat;

    const LAWN: [f32; 3] = [98.0, 118.0, 62.0];

    fn patch() -> TileId {
        TileId::containing(
            PATCH_LEVEL,
            34.04_f64.to_radians(),
            -118.51_f64.to_radians(),
        )
    }

    #[test]
    fn grass_grows_where_the_ground_is_green_and_nothing_covers_it() {
        let id = patch();
        let middle = id.bounds().center();
        let frame = LocalFrame::at(Geodetic::new(
            middle.latitude_rad,
            middle.longitude_rad,
            30.0,
        ));
        let sward = Sward {
            height_m: 30.0,
            color: grassy(LAWN).unwrap(),
            is_straw: false,
        };
        let grown = |ground: &dyn Fn(GeoPoint) -> Option<Sward>| {
            blades_of(&tufts_of(id, ground), &frame, &|_| Pressed::default())
        };
        let all = grown(&|_| Some(sward));
        assert_eq!(all.validate(), Ok(()));
        assert_eq!(all, grown(&|_| Some(sward)));
        assert!((500..4_500).contains(&all.triangle_count()));
        for at in &all.positions {
            assert!((-0.05..0.2).contains(&at[1]), "{at:?}");
        }
        // A road along the patch's middle takes some of it.
        let bounds = id.bounds();
        let point = |longitude: f64| RoadPoint {
            point: GeoPoint::new(longitude.to_degrees(), middle.latitude_rad.to_degrees()),
            height_m: 30.0,
        };
        let road = Road {
            points: vec![point(bounds.west_rad), point(bounds.east_rad)],
            width_m: 4.0,
            kind: RoadKind::Path,
            ..Road::default()
        };
        let mut covers = Covers::default();
        covers.add(&bounds, &[], &[road]);
        let beside = grown(&|at| (!covers.hides(at)).then_some(sward));
        let left = beside.triangle_count() as f64 / all.triangle_count() as f64;
        assert!((0.4..0.7).contains(&left), "{left} is left beside a path");
        for at in &beside.positions {
            assert!(at[2].abs() > 2.0, "{at:?} is on the path");
        }
        assert!(grown(&|_| None).indices.is_empty());
        // Straw on a hill stands higher and thinner.
        let straw = Sward {
            is_straw: true,
            ..sward
        };
        let straw = grown(&|_| Some(straw));
        let left = straw.triangle_count() as f64 / all.triangle_count() as f64;
        assert!((0.7..1.1).contains(&left), "{left} as many on a hill");
        let highest = straw.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        assert!((0.25..0.45).contains(&highest), "{highest} m high");
        // What was walked on lies to the north, hardly over the ground.
        let flat = blades_of(&tufts_of(id, &|_| Some(sward)), &frame, &|_| Pressed {
            down: 1.0,
            way_rad: 0.0,
        });
        assert_eq!(flat.validate(), Ok(()));
        let highest = flat.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        assert!((0.01..0.05).contains(&highest), "{highest} m high");
        let blades = flat.positions.as_chunks::<3>().0;
        let lie_north = blades
            .iter()
            .filter(|[a, b, tip]| tip[2] < (a[2] + b[2]) * 0.5);
        assert!(lie_north.count() * 10 > blades.len() * 9);
    }

    #[test]
    fn grass_grows_beside_a_street_with_houses_where_the_strip_is_planted_with_it() {
        let area = patch().bounds();
        let middle = area.center();
        let (latitude, longitude) = (
            middle.latitude_rad.to_degrees(),
            middle.longitude_rad.to_degrees(),
        );
        let east = MEAN_RADIUS_M.to_radians() * middle.latitude_rad.cos();
        let north = MEAN_RADIUS_M.to_radians();
        let point = |east_m: f64| RoadPoint {
            point: GeoPoint::new(longitude + east_m / east, latitude),
            height_m: 30.0,
        };
        let road = Road {
            points: vec![point(-200.0), point(0.0), point(200.0)],
            width_m: 8.0,
            kind: RoadKind::Residential,
            ..Road::default()
        };
        let mut covers = Covers::default();
        covers.add(&area.expanded(1e-4), &[], std::slice::from_ref(&road));
        let grows = |east_m: f64, north_m: f64| {
            covers.is_on_verge(GeoPoint::new(
                longitude + east_m / east,
                latitude + north_m / north,
            ))
        };
        let (from_m, to_m) = verge_beside_m(RoadKind::Residential).unwrap();
        let on = 4.0 + f64::midpoint(from_m, to_m);
        let mut green = 0;
        for place in 0..40 {
            let east_m = f64::from(place) * 10.0 - 196.0;
            for side in [-1.0, 1.0] {
                let share = (east_m + 200.0) / 400.0;
                let is_grass = planting_at(&road, 400.0, share, side > 0.0) == Planting::Grass;
                green += u32::from(is_grass);
                assert_eq!(grows(east_m, on * side), is_grass, "{east_m} {side}");
                assert!(!grows(east_m, (4.0 + from_m - 0.1) * side));
                assert!(!grows(east_m, (4.0 + to_m + 0.1) * side));
            }
        }
        assert!((30..70).contains(&green), "{green} of 80");
        // Nothing grows on the road past where it ends.
        assert!(!grows(200.0 + on, 0.0));
    }

    #[test]
    fn only_green_is_grass() {
        assert!(grassy(LAWN).is_some());
        for other in [
            [166.0, 150.0, 120.0],
            [152.0, 147.0, 138.0],
            [40.0, 60.0, 80.0],
        ] {
            assert!(grassy(other).is_none(), "{other:?}");
        }
    }

    #[test]
    fn a_picture_is_read_between_its_pixels_from_the_south_west() {
        let picture = TextureData {
            width: 2,
            height: 2,
            format: TextureFormat::Rgba8Srgb,
            // Its top row is the north.
            pixels: vec![
                0, 0, 0, 255, 200, 0, 0, 255, 0, 100, 0, 255, 200, 100, 0, 255,
            ],
            repeat: false,
        };
        assert_eq!(color_at(&picture, 0.0, 0.0), Some([0.0, 100.0, 0.0]));
        assert_eq!(color_at(&picture, 1.0, 1.0), Some([200.0, 0.0, 0.0]));
        assert_eq!(color_at(&picture, 0.5, 0.5), Some([100.0, 50.0, 0.0]));
    }
}
