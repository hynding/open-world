//! Butterflies, bees, dragonflies, moths, lizards, frogs, hummingbirds and bats near the eye.
//!
//! None of them is sent. Which plants, trees and lamps have one follows from their
//! numbers, and where it is from the clock, so that players side by side see the same.

use super::materials::once;
use crate::ClientPorts;
use crate::play::sound::SmallCall;
use ow_built::Tree;
use ow_ecology::{Plant, PlantForm, PlantKind, Season};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_sound::Recipe;
use ow_wildlife::{
    FROG_SHY_M, Frog, LIZARD_SHY_M, Outdoors, Small, Startle, flight, frog, frog_is_back,
    lizard_is_back, lizard_push, lizard_ran_m,
};
use std::collections::{BTreeMap, BTreeSet};

/// How far from the eye they are drawn, in metres, and the most at one time.
pub(crate) const SEEN_WITHIN_M: f64 = 32.0;
const MOST: usize = 90;
/// How often it is looked who lives round the eye, in seconds, and how far the eye
/// goes before it is again, in metres.
const LOOKED_EVERY_S: f64 = 2.0;
const LOOKED_AFTER_M: f64 = 5.0;
/// The share of wild plants a butterfly keeps to, and those a lizard lies beside, and
/// the share of the plants along a creek that have a dragonfly.
const BUTTERFLY_SHARE: f64 = 0.03;
const LIZARD_SHARE: f64 = 0.012;
const DRAGONFLY_SHARE: f64 = 0.06;
/// The share of the plants along a creek that have a frog, and how low the sun is, in radians,
/// when frogs call.
const FROG_SHARE: f64 = 0.14;
const FROGS_CALL_BELOW_RAD: f64 = -0.05;
/// The share of the trees of a town that have butterflies, how many a tree with
/// monarchs has in winter, and how high over the ground they are, in metres.
const TREE_SHARE: f64 = 0.35;
const MONARCHS_AT_TREE: u64 = 5;
const TREE_HEIGHT_M: (f64, f64) = (0.8, 2.4);
/// How much a plant has to be in flower for bees, 0 to 1, the share of those plants that have
/// some, and how many come to each.
const BEES_FROM_BLOOMING: f64 = 0.3;
const BEE_SHARE: f64 = 0.25;
const BEES_AT_PLANT: u64 = 4;
/// How many moths a lamp has, and how far under it they are, in metres.
pub(crate) const LAMPS: usize = 5;
const MOTHS_AT_LAMP: u64 = 6;
const UNDER_LAMP_M: f64 = 0.55;
/// The share of the plants with bees' flowers that have a hummingbird as well, and of the
/// trees of a town that are in flower.
const HUMMINGBIRD_SHARE: f64 = 0.02;
const HUMMINGBIRD_TREES: f64 = 0.5;
/// How much of the crown of such a tree has to be flower, 0 to 1, and how high over the ground
/// the bird is, as a share of the height of the tree and in metres.
const TREE_BLOOMS_FROM: f64 = 0.15;
const HUMMINGBIRD_UP: f64 = 0.45;
const HUMMINGBIRD_UP_M: (f64, f64) = (1.4, 4.5);
/// The share of the lamps that bats hunt over, how many there are, and how high over the
/// lamp the lowest of them flies, in metres.
const BATS_SHARE: f64 = 0.6;
const BATS_AT_LAMP: u64 = 2;
const OVER_LAMP_M: f64 = 0.8;
/// How far over the top of its plant what flies sits, in metres.
const OVER_PLANT_M: f64 = 0.03;
/// How far outside the leaves of its plant a lizard lies, in metres.
const LIZARD_OUT_M: f64 = 0.25;
/// Over how far the slope of the ground under a lizard is taken, in metres.
const SLOPE_OVER_M: f64 = 0.3;
/// How far the throat of a frog is blown up as it is heard to call, 0 to 1, how often a bat is
/// heard, in seconds, and how much higher or lower each of them sounds than others, as a share.
const CALLS_FROM: f64 = 0.5;
const CHIRPS_EVERY_S: f64 = 3.4;
const VOICES_APART: f64 = 0.14;
const CALL_SALT: u64 = 0x6361_6c6c;
/// How large the squares are that tell one tree or lamp from another, in metres.
const PLACE_M: f64 = 3.0;
/// Mixed into a number, so that each use of it draws other lots.
const SALT: u64 = 0x736d_616c_6c21;

/// The colours, linear: a painted lady's, a white's, a blue's, a monarch's, a
/// dragonfly's, a moth's and a lizard's.
const BUTTERFLIES: [[f32; 3]; 4] = [
    [0.72, 0.26, 0.06],
    [0.86, 0.85, 0.74],
    [0.30, 0.42, 0.80],
    [0.85, 0.66, 0.08],
];
const MONARCH: [f32; 3] = [0.90, 0.30, 0.02];
const DARK: [f32; 3] = [0.02, 0.018, 0.016];
const GLASSY: [f32; 3] = [0.55, 0.62, 0.66];
const DRAGONFLY: [f32; 3] = [0.04, 0.22, 0.42];
const BEE: [f32; 3] = [0.40, 0.19, 0.03];
const MOTH: [f32; 3] = [0.52, 0.45, 0.34];
const HUMMINGBIRD: [f32; 3] = [0.05, 0.16, 0.07];
const THROAT: [f32; 3] = [0.55, 0.02, 0.16];
const BREAST: [f32; 3] = [0.34, 0.36, 0.32];
const BAT: [f32; 3] = [0.045, 0.034, 0.028];
const LIZARD: [f32; 3] = [0.20, 0.16, 0.11];
/// The backs of frogs, the red under their legs, and their throats.
const FROGS: [[f32; 3]; 3] = [
    [0.12, 0.105, 0.035],
    [0.17, 0.085, 0.04],
    [0.09, 0.11, 0.05],
];
const FROG_LEGS: [f32; 3] = [0.30, 0.09, 0.04];
const FROG_THROAT: [f32; 3] = [0.55, 0.50, 0.30];

/// A place one of them keeps to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Home {
    pub(crate) kind: Small,
    /// In Earth-centred metres.
    pub(crate) at: DVec3,
    pub(crate) seed: u64,
    /// How the ground there rises to the east and to the north, as metres up for each
    /// metre along. What flies has no use for it.
    pub(crate) rises: (f64, f64),
}

/// A lot between 0 and 1 for a number, and a seed.
fn lot_of(number: u64) -> (f64, u64) {
    let mut rng = SeededRng::new(number ^ SALT);
    (rng.next_f64(), rng.next_u64())
}

/// What keeps to a wild plant with the lot `number`.
pub(crate) fn home_at_plant(plant: &Plant, number: u64) -> Option<Home> {
    if plant.felled {
        return None;
    }
    let (lot, seed) = lot_of(number);
    let is_by_creek = matches!(
        plant.kind,
        PlantKind::Cattail | PlantKind::Willow | PlantKind::MuleFat
    );
    let (dragonflies, frogs) = if is_by_creek {
        (DRAGONFLY_SHARE, FROG_SHARE)
    } else {
        (0.0, 0.0)
    };
    let kind = if lot < BUTTERFLY_SHARE {
        Small::Butterfly
    } else if lot < BUTTERFLY_SHARE + LIZARD_SHARE {
        Small::Lizard
    } else if lot < BUTTERFLY_SHARE + LIZARD_SHARE + dragonflies {
        Small::Dragonfly
    } else if lot < BUTTERFLY_SHARE + LIZARD_SHARE + dragonflies + frogs {
        Small::Frog
    } else {
        return None;
    };
    let is_tree = plant.kind.form() == PlantForm::Tree;
    let (out_m, up_m) = match kind {
        Small::Lizard | Small::Frog if is_tree => (0.6, 0.0),
        Small::Lizard | Small::Frog => (plant.radius_m + LIZARD_OUT_M, 0.0),
        _ if is_tree => (plant.radius_m, TREE_HEIGHT_M.0),
        _ => (0.0, plant.height_m * 1.1 + OVER_PLANT_M),
    };
    let turned = SeededRng::new(seed).range(0.0, std::f64::consts::TAU);
    let north_rad = turned.cos() * out_m / ow_geo::MEAN_RADIUS_M;
    let east_rad = turned.sin() * out_m / (ow_geo::MEAN_RADIUS_M * plant.latitude_rad.cos());
    let at = Geodetic::new(
        plant.latitude_rad + north_rad,
        plant.longitude_rad + east_rad,
        plant.base_m + up_m,
    );
    Some(Home {
        kind,
        at: at.to_ecef(),
        seed,
        rises: (0.0, 0.0),
    })
}

/// The bees at a wild plant with the lot `number` in this season, each at a
/// flower of its own.
pub(crate) fn bees_at_plant(plant: &Plant, number: u64, season: &Season) -> Vec<Home> {
    let (lot, seed) = lot_of(number.rotate_left(17));
    let (is_low, is_open) = (
        plant.kind.form() != PlantForm::Tree,
        plant.kind.nectar(season) >= BEES_FROM_BLOOMING,
    );
    if plant.felled || !is_low || !is_open || lot >= BEE_SHARE {
        return Vec::new();
    }
    let bee = |which: u64| {
        let (share, seed) = lot_of(seed.wrapping_add(which));
        let mut rng = SeededRng::new(seed).fork(3);
        let out_m = plant.radius_m * share.sqrt();
        let turned = rng.range(0.0, std::f64::consts::TAU);
        // The flowers are on a rounded top.
        let up_m = plant.height_m * (1.0 - 0.35 * share) + OVER_PLANT_M;
        let north_rad = turned.cos() * out_m / ow_geo::MEAN_RADIUS_M;
        let east_rad = turned.sin() * out_m / (ow_geo::MEAN_RADIUS_M * plant.latitude_rad.cos());
        let at = Geodetic::new(
            plant.latitude_rad + north_rad,
            plant.longitude_rad + east_rad,
            plant.base_m + up_m,
        );
        Home {
            kind: Small::Bee,
            at: at.to_ecef(),
            seed,
            rises: (0.0, 0.0),
        }
    };
    let mut homes: Vec<Home> = (0..BEES_AT_PLANT).map(bee).collect();
    if lot < HUMMINGBIRD_SHARE {
        let over = Geodetic::new(
            plant.latitude_rad,
            plant.longitude_rad,
            plant.base_m + plant.height_m * 0.7,
        );
        homes.push(Home {
            kind: Small::Hummingbird,
            at: over.to_ecef(),
            seed: seed.rotate_left(9),
            rises: (0.0, 0.0),
        });
    }
    homes
}

/// A number for a place in Earth-centred metres. Tiles of another detail have the same tree or
/// lamp some centimetres aside and higher or lower, and it keeps what lives by it.
fn number_of_place(at: DVec3) -> u64 {
    let place = Geodetic::from_ecef(at);
    let squares = |radians: f64| (radians * ow_geo::MEAN_RADIUS_M / PLACE_M).round() as i64 as u64;
    squares(place.latitude_rad) ^ squares(place.longitude_rad).rotate_left(32)
}

/// A tree of the town with something small living by it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Host {
    /// Its foot, in Earth-centred metres.
    pub(crate) foot: DVec3,
    /// What it is, and how large.
    pub(crate) tree: Tree,
}

/// What keeps to a tree of a town on a day counted from the turn of the year.
fn homes_at_tree(host: Host, day_of_year: f64) -> impl Iterator<Item = Home> {
    let Host { foot, tree } = host;
    let number = number_of_place(foot);
    let (lot, seed) = lot_of(number);
    let count = if lot < TREE_SHARE {
        MONARCHS_AT_TREE
    } else {
        0
    };
    let up = foot.normalize_or(DVec3::Y);
    let (hums, turn) = lot_of(number.rotate_left(29));
    let blooms = tree.species.dress(day_of_year).blooming.0 >= TREE_BLOOMS_FROM;
    // It hangs before the outermost flowers, on the side that is its own.
    let bearing_rad = SeededRng::new(turn).range(0.0, std::f64::consts::TAU);
    let aside = LocalFrame::at(Geodetic::from_ecef(foot)).direction_to_world(DVec3::new(
        bearing_rad.sin(),
        0.0,
        -bearing_rad.cos(),
    ));
    let (lowest_m, highest_m) = HUMMINGBIRD_UP_M;
    let up_m = (f64::from(tree.height_m) * HUMMINGBIRD_UP).clamp(lowest_m, highest_m);
    let hummingbird = (blooms && hums < HUMMINGBIRD_TREES).then(|| Home {
        kind: Small::Hummingbird,
        at: foot + up * up_m + aside * f64::from(tree.crown_radius_m),
        seed: seed.rotate_left(9),
        rises: (0.0, 0.0),
    });
    let butterflies = (0..count).map(move |which| {
        let (share, seed) = lot_of(seed.wrapping_add(which));
        Home {
            kind: if which == 0 {
                Small::Butterfly
            } else {
                Small::Monarch
            },
            at: foot + up * (TREE_HEIGHT_M.0 + (TREE_HEIGHT_M.1 - TREE_HEIGHT_M.0) * share),
            seed,
            rises: (0.0, 0.0),
        }
    });
    butterflies.chain(hummingbird)
}

/// The moths round a lamp, and the bats over it.
fn homes_at_lamp(lamp: DVec3) -> impl Iterator<Item = Home> {
    let (lot, seed) = lot_of(number_of_place(lamp));
    let up = lamp.normalize_or(DVec3::Y);
    let under = up * -UNDER_LAMP_M;
    let bats = if lot < BATS_SHARE { BATS_AT_LAMP } else { 0 };
    let bats = (0..bats).map(move |which| Home {
        kind: Small::Bat,
        at: lamp + up * OVER_LAMP_M,
        seed: seed.rotate_left(11).wrapping_add(which),
        rises: (0.0, 0.0),
    });
    let moths = (0..MOTHS_AT_LAMP).map(move |which| Home {
        kind: Small::Moth,
        at: lamp + under,
        seed: seed.wrapping_add(which),
        rises: (0.0, 0.0),
    });
    moths.chain(bats)
}

/// The same home on the ground as `ground_m` has it, for what lies there.
fn on_ground(home: Home, ground_m: &dyn Fn(f64, f64) -> Option<f64>) -> Option<Home> {
    if !matches!(home.kind, Small::Lizard | Small::Frog) {
        return Some(home);
    }
    let place = Geodetic::from_ecef(home.at);
    let (latitude, longitude) = (place.latitude_rad, place.longitude_rad);
    let step_rad = SLOPE_OVER_M / ow_geo::MEAN_RADIUS_M;
    let height_m = ground_m(latitude, longitude)?;
    let east_m = ground_m(latitude, longitude + step_rad / latitude.cos().max(0.01))?;
    let north_m = ground_m(latitude + step_rad, longitude)?;
    Some(Home {
        at: Geodetic { height_m, ..place }.to_ecef(),
        rises: (
            (east_m - height_m) / SLOPE_OVER_M,
            (north_m - height_m) / SLOPE_OVER_M,
        ),
        ..home
    })
}

/// What has something small living by it.
pub(crate) struct Haunts {
    /// The homes at the wild plants.
    pub(crate) plants: Vec<Home>,
    /// The trees of the town, and the day it is, counted from the turn of the year.
    pub(crate) trees: Vec<Host>,
    pub(crate) day_of_year: f64,
    /// The street lamps that are lit.
    pub(crate) lamps: Vec<DVec3>,
}

/// The small animals round the eye.
#[derive(Debug, Default)]
pub(crate) struct SmallLife {
    homes: Vec<Home>,
    looked: Option<(DVec3, f64)>,
    /// When each lizard that was frightened was, by its seed, in seconds.
    frightened: BTreeMap<u64, f64>,
    /// What made each frog leap that has not come back, by its seed.
    startled: BTreeMap<u64, Startle>,
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    count: usize,
    /// The frogs whose throats were blown up in the frame before, by their seeds.
    blown: BTreeSet<u64>,
    /// When it was drawn last, in seconds of the world's clock.
    before_s: Option<f64>,
    /// What was heard of them since that was last asked.
    calls: Vec<SmallCall>,
}

/// The axes of something that flies or stands: ahead, up and to its right.
#[derive(Clone, Copy)]
struct Axes {
    at: Vec3,
    ahead: Vec3,
    up: Vec3,
    right: Vec3,
}

impl Axes {
    fn facing(at: Vec3, heading_rad: f64) -> Self {
        let (sin, cos) = (heading_rad as f32).sin_cos();
        Self {
            at,
            ahead: Vec3::new(sin, 0.0, -cos),
            up: Vec3::Y,
            right: Vec3::new(cos, 0.0, sin),
        }
    }

    /// The same on ground that rises so to the east and to the north.
    fn lying_on(self, (east, north): (f64, f64)) -> Self {
        let up = Vec3::new(-east as f32, 1.0, north as f32).normalize_or(Vec3::Y);
        let ahead = (self.ahead - up * self.ahead.dot(up)).normalize_or(self.ahead);
        Self {
            ahead,
            up,
            right: ahead.cross(up),
            ..self
        }
    }

    fn point(&self, ahead: f32, up: f32, right: f32) -> Vec3 {
        self.at + self.ahead * ahead + self.up * up + self.right * right
    }
}

fn push_corner(mesh: &mut MeshData, at: Vec3, normal: Vec3, [r, g, b]: [f32; 3]) {
    mesh.positions.push(at.to_array());
    mesh.normals.push(normal.to_array());
    mesh.colors.push([r, g, b, 1.0]);
}

/// Adds a flat wing: its corners from the root round, each so far ahead and so far
/// out as a share of the span, with the colour within and at the edge.
fn push_wing(
    mesh: &mut MeshData,
    axes: &Axes,
    corners: &[(f32, f32)],
    (span_m, side, wings_rad): (f32, f32, f32),
    (within, edge): ([f32; 3], [f32; 3]),
) {
    let (up, out) = wings_rad.sin_cos();
    let normal = axes.up * out - axes.right * (side * up);
    let place = |(ahead, away): (f32, f32)| {
        let away = away * span_m;
        axes.point(ahead * span_m, away * up, side * away * out)
    };
    let first = mesh.positions.len() as u32;
    let count = corners.len() as f32;
    let middle = corners.iter().fold((0.0, 0.0), |sum, at| {
        (sum.0 + at.0 / count, sum.1 + at.1 / count)
    });
    push_corner(mesh, place(middle), normal, within);
    for (number, corner) in corners.iter().enumerate() {
        let color = if number == 0 { within } else { edge };
        push_corner(mesh, place(*corner), normal, color);
    }
    for number in 0..corners.len() as u32 {
        let next = (number + 1) % corners.len() as u32;
        mesh.indices
            .extend([first, first + number + 1, first + next + 1]);
    }
}

/// Adds a body along an axis: four-sided, thickest at `thick_at` of the way.
fn push_body(
    mesh: &mut MeshData,
    axes: &Axes,
    (from, to, thick_at): (f32, f32, f32),
    thick_m: f32,
    color: [f32; 3],
) {
    let first = mesh.positions.len() as u32;
    let waist = from + (to - from) * thick_at;
    push_corner(mesh, axes.point(from, 0.0, 0.0), axes.up, color);
    push_corner(mesh, axes.point(to, 0.0, 0.0), axes.up, color);
    for (up, right) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
        let at = axes.point(waist, up * thick_m, right * thick_m);
        push_corner(mesh, at, axes.up * up + axes.right * right, color);
    }
    for side in 0..4 {
        let (this, next) = (first + 2 + side, first + 2 + (side + 1) % 4);
        mesh.indices
            .extend([first, this, next, first + 1, next, this]);
    }
}

/// The front and the hind wing of a butterfly.
const FORE: [(f32, f32); 5] = [
    (0.02, 0.02),
    (0.30, 0.36),
    (0.27, 0.5),
    (0.10, 0.46),
    (-0.04, 0.24),
];
const HIND: [(f32, f32); 5] = [
    (0.0, 0.02),
    (-0.03, 0.30),
    (-0.16, 0.38),
    (-0.30, 0.26),
    (-0.22, 0.06),
];
/// The front and the hind wing of a dragonfly.
const FRONT_BLADE: [(f32, f32); 4] = [(0.08, 0.02), (0.15, 0.46), (0.10, 0.5), (0.03, 0.12)];
const HIND_BLADE: [(f32, f32); 4] = [(0.0, 0.02), (-0.02, 0.44), (-0.09, 0.45), (-0.10, 0.12)];

/// The narrow wing of a hummingbird, and the long bent one of a bat.
const HUM_WING: [(f32, f32); 6] = [
    (0.05, 0.05),
    (0.09, 0.2),
    (0.06, 0.38),
    (-0.02, 0.5),
    (-0.05, 0.34),
    (-0.04, 0.1),
];
const BAT_WING: [(f32, f32); 9] = [
    (0.07, 0.03),
    (0.16, 0.19),
    (0.11, 0.36),
    (-0.03, 0.5),
    (-0.02, 0.4),
    (-0.11, 0.33),
    (-0.06, 0.25),
    (-0.14, 0.17),
    (-0.1, 0.03),
];
/// The ears of a bat, each as a wing that stands on its head.
const BAT_EAR: [(f32, f32); 3] = [(0.02, 0.0), (0.012, 0.085), (-0.018, 0.0)];

/// The line along a hummingbird from the root of its tail to the tip of its bill, as it hangs
/// upright: how far ahead, how far up, and how thick to each side, as shares of its span.
const HUM_LINE: [(f32, f32, f32); 12] = [
    (-0.125, -0.27, 0.018),
    (-0.085, -0.17, 0.05),
    (-0.03, -0.06, 0.08),
    (0.02, 0.05, 0.09),
    (0.065, 0.14, 0.075),
    (0.095, 0.2, 0.055),
    (0.115, 0.25, 0.066),
    (0.15, 0.29, 0.064),
    (0.195, 0.305, 0.036),
    (0.215, 0.308, 0.011),
    (0.3, 0.317, 0.008),
    (0.42, 0.33, 0.003),
];
/// Where along that line its throat and its bill begin.
const HUM_THROAT: usize = 5;
const HUM_BILL: usize = 9;
const HUM_CORNERS: usize = 8;
/// Its tail from its root, as a wing of its own: how far down and how far out.
const HUM_TAIL: [(f32, f32); 4] = [(0.0, 0.0), (-0.2, 0.05), (-0.17, 0.13), (-0.02, 0.02)];
/// Where its wings are as well, as a share of how far up they are: nobody can follow them.
const HUM_BLUR: f32 = -0.45;

/// Adds a hummingbird, which hangs upright on wings too fast to see.
fn push_hummingbird(mesh: &mut MeshData, axes: &Axes, wings_rad: f32) {
    let span_m = Small::Hummingbird.span_m() as f32;
    let shoulders = Axes {
        at: axes.point(0.02 * span_m, 0.11 * span_m, 0.0),
        ..*axes
    };
    let tail = Axes {
        at: axes.point(-0.12 * span_m, -0.24 * span_m, 0.0),
        ahead: (axes.up + axes.ahead * 0.55).normalize_or(axes.up),
        up: (axes.up * 0.55 - axes.ahead).normalize_or(axes.up),
        ..*axes
    };
    for side in [-1.0, 1.0] {
        for wings_rad in [wings_rad, wings_rad * HUM_BLUR] {
            let blur = (GLASSY, GLASSY);
            push_wing(mesh, &shoulders, &HUM_WING, (span_m, side, wings_rad), blur);
        }
        let green = (HUMMINGBIRD, DARK);
        push_wing(mesh, &tail, &HUM_TAIL, (span_m, side, 0.0), green);
    }
    let first = mesh.positions.len() as u32;
    let last = HUM_LINE.len() - 1;
    for (number, &(ahead, up, thick)) in HUM_LINE.iter().enumerate() {
        let (before, after) = (
            HUM_LINE[number.max(1) - 1],
            HUM_LINE[(number + 1).min(last)],
        );
        let along = axes.ahead * (after.0 - before.0) + axes.up * (after.1 - before.1);
        let along = along.normalize_or(axes.up);
        // Its back is on this side of the line, its breast on the other.
        let back = axes.right.cross(along);
        for corner in 0..HUM_CORNERS {
            let round = corner as f32 / HUM_CORNERS as f32 * std::f32::consts::TAU;
            let (aside, behind) = round.sin_cos();
            let out = back * behind + axes.right * aside;
            let at = axes.point(ahead * span_m, up * span_m, 0.0) + out * (thick * span_m);
            let color = if number >= HUM_BILL {
                DARK
            } else if behind > -0.1 {
                HUMMINGBIRD
            } else if number >= HUM_THROAT {
                THROAT
            } else {
                BREAST
            };
            push_corner(mesh, at, out, color);
        }
    }
    let around = HUM_CORNERS as u32;
    for ring in 0..last as u32 {
        for corner in 0..around {
            let next = (corner + 1) % around;
            let (a, b) = (first + ring * around + corner, first + ring * around + next);
            let (c, d) = (a + around, b + around);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    // Its eyes, and the white spot behind each.
    for side in [-1.0, 1.0] {
        for (ahead, half, color) in [(0.165, 0.017, DARK), (0.135, 0.01, BREAST)] {
            let first = mesh.positions.len() as u32;
            for (along, over) in [(-half, 0.0), (0.0, half), (half, 0.0), (0.0, -half)] {
                let at = axes.point(
                    (ahead + along) * span_m,
                    (0.3 + over) * span_m,
                    side * 0.064 * span_m,
                );
                push_corner(mesh, at, axes.right * side, color);
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
        }
    }
}

/// Adds something with wings.
fn push_winged(mesh: &mut MeshData, kind: Small, seed: u64, axes: &Axes, wings_rad: f32) {
    let span_m = kind.span_m() as f32;
    let (wings, colors, body): (&[&[(f32, f32)]], _, _) = match kind {
        Small::Dragonfly => (
            &[&FRONT_BLADE, &HIND_BLADE],
            (GLASSY, GLASSY),
            (-0.75, 0.22, 0.85, DRAGONFLY),
        ),
        Small::Moth => (
            &[&FORE, &HIND],
            (MOTH, MOTH.map(|c| c * 0.7)),
            (-0.3, 0.2, 0.6, MOTH),
        ),
        Small::Bat => (
            &[&BAT_WING],
            (BAT, BAT.map(|c| c * 0.7)),
            (-0.14, 0.15, 0.6, BAT),
        ),
        Small::Bee => (&[&FORE], (GLASSY, GLASSY), (-0.42, 0.24, 0.55, BEE)),
        Small::Monarch => (&[&FORE, &HIND], (MONARCH, DARK), (-0.25, 0.2, 0.6, DARK)),
        _ => {
            let paint = BUTTERFLIES[(seed % BUTTERFLIES.len() as u64) as usize];
            let edge = paint.map(|channel| channel * 0.35);
            (&[&FORE, &HIND], (paint, edge), (-0.22, 0.18, 0.6, DARK))
        }
    };
    for side in [-1.0, 1.0] {
        for wing in wings {
            push_wing(mesh, axes, wing, (span_m, side, wings_rad), colors);
        }
    }
    let (from, to, thick_at, color) = body;
    let thick_m = span_m
        * match kind {
            Small::Bee => 0.13,
            Small::Bat => 0.055,
            _ => 0.035,
        };
    if kind == Small::Bat {
        let head = (0.08 * span_m, 0.22 * span_m, 0.4);
        push_body(mesh, axes, head, span_m * 0.045, color);
        for side in [-1.0, 1.0] {
            let ears = Axes {
                at: axes.point(0.14 * span_m, 0.025 * span_m, side * 0.022 * span_m),
                ..*axes
            };
            push_wing(mesh, &ears, &BAT_EAR, (span_m, side, 1.25), (BAT, BAT));
        }
    }
    push_body(
        mesh,
        axes,
        (from * span_m, to * span_m, thick_at),
        thick_m,
        color,
    );
}

/// Adds a lizard pushed so far up on its front legs, 0 to 1.
fn push_lizard(mesh: &mut MeshData, axes: &Axes, pushed: f32) {
    let long = Small::Lizard.span_m() as f32;
    let up = long * (0.055 + 0.10 * pushed);
    let front = long * 0.32;
    let back = Axes {
        at: axes.point(0.0, long * 0.05, 0.0),
        ahead: (axes.ahead * front + axes.up * (up - long * 0.05)).normalize_or(axes.ahead),
        ..*axes
    };
    let belly = LIZARD.map(|channel| channel * 1.5);
    push_body(
        mesh,
        &back,
        (-long * 0.12, front, 0.45),
        long * 0.055,
        LIZARD,
    );
    // The head, and the tail along the ground.
    push_body(
        mesh,
        &back,
        (front * 0.82, front * 1.42, 0.45),
        long * 0.04,
        belly,
    );
    push_body(
        mesh,
        &back,
        (-long * 0.6, long * 0.0, 0.8),
        long * 0.032,
        LIZARD,
    );
    for (ahead, side) in [(0.22, -1.0), (0.22, 1.0), (-0.06, -1.0), (-0.06, 1.0)] {
        let first = mesh.positions.len() as u32;
        let hip = back.point(long * ahead, 0.0, side * long * 0.04);
        for at in [
            hip + axes.ahead * (long * 0.02),
            hip - axes.ahead * (long * 0.02),
            axes.point(long * (ahead + 0.03), 0.004, side * long * 0.15),
        ] {
            push_corner(mesh, at, axes.up, LIZARD);
        }
        mesh.indices.extend([first, first + 1, first + 2]);
    }
}

/// How the frog of a home is now. It leaps from anyone at a place in `people`.
fn frog_now(
    startled: &mut BTreeMap<u64, Startle>,
    home: &Home,
    seconds: f64,
    day: &Outdoors,
    people: &[DVec3],
) -> Option<Frog> {
    let is_dark = day.sun_rad < FROGS_CALL_BELOW_RAD;
    let known = startled.get(&home.seed).copied();
    let now = frog(home.seed, seconds, known.as_ref(), is_dark)?;
    if known.is_some_and(|startle| !frog_is_back(&startle, seconds)) {
        return Some(now);
    }
    let frame = LocalFrame::at(Geodetic::from_ecef(home.at));
    let from = people
        .iter()
        .map(|one| frame.to_local(*one))
        .map(|one| (now.at_m.0 - one.x, now.at_m.1 + one.z, one.y))
        .filter(|(east, north, up)| east.hypot(*north) < FROG_SHY_M && up.abs() < FROG_SHY_M)
        .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
    if let Some((east, north, _)) = from {
        startled.insert(
            home.seed,
            Startle {
                since_s: seconds,
                from_m: now.at_m,
                away_rad: east.atan2(north),
            },
        );
    }
    Some(now)
}

/// Adds a frog, which sits with its head up on folded hind legs or stretches them behind it in a
/// leap.
fn push_frog(mesh: &mut MeshData, axes: &Axes, now: &Frog, seed: u64) {
    let long = Small::Frog.span_m() as f32;
    let color = FROGS[(seed % FROGS.len() as u64) as usize];
    let (stretched, throat) = (now.stretched as f32, now.throat as f32);
    let leans = 0.55 * (1.0 - stretched);
    let body = Axes {
        at: axes.point(-0.05 * long, long * 0.2, 0.0),
        ahead: (axes.ahead + axes.up * leans).normalize_or(axes.ahead),
        up: (axes.up - axes.ahead * leans).normalize_or(axes.up),
        ..*axes
    };
    push_body(
        mesh,
        &body,
        (-long * 0.32, long * 0.36, 0.45),
        long * 0.19,
        color,
    );
    push_body(
        mesh,
        &body,
        (long * 0.05, long * 0.47, 0.5),
        long * 0.15,
        color,
    );
    // Its throat swells under its chin, and its eyes stand up from its head.
    let under = Axes {
        at: body.point(long * 0.25, -long * (0.07 + 0.05 * throat), 0.0),
        ..body
    };
    let blown = long * (0.09 + 0.13 * throat);
    push_body(mesh, &under, (-blown, blown, 0.5), blown, FROG_THROAT);
    for side in [-1.0, 1.0] {
        let eye = Axes {
            at: body.point(long * 0.27, long * 0.13, side * long * 0.09),
            ..body
        };
        push_body(
            mesh,
            &eye,
            (-long * 0.045, long * 0.045, 0.5),
            long * 0.045,
            DARK,
        );
        // The thigh, the shank and the long foot: folded beside it, or out behind it.
        let folded = [
            (-0.22, 0.12, 0.14),
            (0.08, 0.1, 0.27),
            (-0.26, 0.05, 0.22),
            (0.02, 0.01, 0.31),
        ];
        let out = [
            (-0.28, 0.14, 0.1),
            (-0.55, 0.12, 0.17),
            (-0.85, 0.1, 0.12),
            (-1.1, 0.07, 0.15),
        ];
        let joint = |at: usize| {
            let (a, b): ((f32, f32, f32), (f32, f32, f32)) = (folded[at], out[at]);
            let mix = |a: f32, b: f32| (a + (b - a) * stretched) * long;
            axes.point(mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2) * side)
        };
        for (part, (thick, paint)) in [(0.055, color), (0.042, FROG_LEGS), (0.022, color)]
            .into_iter()
            .enumerate()
        {
            push_limb(
                mesh,
                (joint(part), joint(part + 1)),
                axes.up,
                thick * long,
                paint,
            );
        }
        let hand = axes.point(
            long * (0.2 + 0.1 * stretched),
            long * 0.01,
            side * long * 0.17,
        );
        let shoulder = body.point(long * 0.14, -long * 0.03, side * long * 0.12);
        push_limb(mesh, (shoulder, hand), axes.up, long * 0.03, color);
    }
}

/// Adds a limb from one place to another.
fn push_limb(
    mesh: &mut MeshData,
    (from, to): (Vec3, Vec3),
    up: Vec3,
    thick_m: f32,
    color: [f32; 3],
) {
    let ahead = (to - from).normalize_or(Vec3::X);
    let right = ahead.cross(up).normalize_or(Vec3::Z);
    let axes = Axes {
        at: from,
        ahead,
        up: right.cross(ahead),
        right,
    };
    push_body(mesh, &axes, (0.0, from.distance(to), 0.3), thick_m, color);
}

/// The call of the animal with the lot `seed`.
fn call_of(recipe: Recipe, seed: u64, at: DVec3) -> SmallCall {
    let mut rng = SeededRng::new(seed).fork(CALL_SALT);
    SmallCall {
        recipe,
        at,
        pitch: rng.range(1.0 - VOICES_APART, 1.0 + VOICES_APART) as f32,
    }
}

/// Whether a bat is heard to hunt between two moments of the world's clock, in seconds.
fn chirps(home: &Home, before_s: f64, seconds: f64) -> bool {
    let from_s = SeededRng::new(home.seed).fork(CALL_SALT).next_f64() * CHIRPS_EVERY_S;
    let turn = |at_s: f64| ((at_s + from_s) / CHIRPS_EVERY_S).floor();
    turn(seconds) > turn(before_s)
}

impl SmallLife {
    /// What was heard of them since this was last asked.
    pub(crate) fn take_calls(&mut self) -> Vec<SmallCall> {
        std::mem::take(&mut self.calls)
    }

    /// How many are drawn.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Whether it is time to look who lives round `eye`.
    pub(crate) fn wants_a_look(&self, eye: DVec3, seconds: f64) -> bool {
        self.looked.is_none_or(|(at, when)| {
            at.distance(eye) > LOOKED_AFTER_M || !(0.0..LOOKED_EVERY_S).contains(&(seconds - when))
        })
    }

    /// Takes in what has something living by it round `eye`, on ground as high as
    /// `ground_m` says for a latitude and a longitude in radians.
    pub(crate) fn look(
        &mut self,
        eye: DVec3,
        seconds: f64,
        haunts: Haunts,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) {
        self.looked = Some((eye, seconds));
        let day = haunts.day_of_year;
        let trees = haunts.trees.into_iter();
        let trees = trees.flat_map(|host| homes_at_tree(host, day));
        let lamps = haunts.lamps.into_iter().flat_map(homes_at_lamp);
        let mut homes: Vec<(f64, Home)> = haunts
            .plants
            .into_iter()
            .chain(trees)
            .chain(lamps)
            .filter(|home| home.at.distance(eye) < SEEN_WITHIN_M * 1.2)
            .filter_map(|home| on_ground(home, ground_m))
            .map(|home| (home.at.distance(eye), home))
            .filter(|(away_m, _)| *away_m < SEEN_WITHIN_M)
            .collect();
        homes.sort_by(|a, b| a.0.total_cmp(&b.0));
        homes.truncate(MOST);
        self.homes = homes.into_iter().map(|(_, home)| home).collect();
        self.frightened
            .retain(|_, when| !lizard_is_back(seconds - *when));
        self.startled
            .retain(|_, startle| !frog_is_back(startle, seconds));
    }

    /// Draws them as they are at `seconds` of the world's clock on a day like `day`.
    /// Lizards run from anyone at a place in `people`.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        day: &Outdoors,
        seconds: f64,
        people: &[DVec3],
    ) {
        let render = ports.render.as_mut();
        self.clear(render);
        let before_s = self.before_s.replace(seconds);
        // Not when the clock is set to another time.
        let since = before_s.filter(|before_s| (0.0..1.0).contains(&(seconds - before_s)));
        let blown = std::mem::take(&mut self.blown);
        let Some(first) = self.homes.first() else {
            return;
        };
        let middle = LocalFrame::at(Geodetic::from_ecef(first.at));
        let mut mesh = MeshData::default();
        let mut count = 0;
        for home in &self.homes {
            let (lot, _) = lot_of(home.seed);
            if lot >= home.kind.about(day) {
                continue;
            }
            let way = flight(home.kind, home.seed, seconds);
            let (east, up, north) = way.at_m;
            let at = middle.to_local(home.at).as_vec3()
                + Vec3::new(east as f32, up as f32, -north as f32);
            let mut axes = Axes::facing(at, way.heading_rad);
            if home.kind == Small::Hummingbird {
                push_hummingbird(&mut mesh, &axes, way.wings_rad as f32);
                count += 1;
                continue;
            }
            if home.kind == Small::Frog {
                let sat = !self.startled.contains_key(&home.seed);
                if let Some(now) = frog_now(&mut self.startled, home, seconds, day, people) {
                    let (east, north) = now.at_m;
                    let (up_east, up_north) = home.rises;
                    let up = now.over_m + east * up_east + north * up_north;
                    let at = middle.to_local(home.at).as_vec3()
                        + Vec3::new(east as f32, up as f32, -north as f32);
                    let axes = Axes::facing(at, now.heading_rad).lying_on(home.rises);
                    push_frog(&mut mesh, &axes, &now, home.seed);
                    let calls = now.throat > CALLS_FROM && self.blown.insert(home.seed);
                    let recipe = if sat && self.startled.contains_key(&home.seed) {
                        Some(Recipe::Drip)
                    } else {
                        (calls && !blown.contains(&home.seed)).then_some(Recipe::Ribbit)
                    };
                    self.calls
                        .extend(recipe.map(|recipe| call_of(recipe, home.seed, home.at)));
                    count += 1;
                }
                continue;
            }
            if home.kind == Small::Bat && since.is_some_and(|since| chirps(home, since, seconds)) {
                let at = middle.to_world(at.as_dvec3());
                self.calls.push(call_of(Recipe::BatChirps, home.seed, at));
            }
            if home.kind != Small::Lizard {
                push_winged(&mut mesh, home.kind, home.seed, &axes, way.wings_rad as f32);
                count += 1;
                continue;
            }
            let near = people.iter().any(|at| at.distance(home.at) < LIZARD_SHY_M);
            let when = match self.frightened.get(&home.seed) {
                Some(when) => Some(*when),
                None if near => {
                    self.frightened.insert(home.seed, seconds);
                    Some(seconds)
                }
                None => None,
            };
            let ran_m = when.map_or(Some(0.0), |when| lizard_ran_m(seconds - when));
            let Some(ran_m) = ran_m else {
                continue;
            };
            let pushed = if when.is_some() {
                0.0
            } else {
                lizard_push(home.seed, seconds)
            };
            axes = axes.lying_on(home.rises);
            axes.at += axes.ahead * ran_m as f32;
            push_lizard(&mut mesh, &axes, pushed as f32);
            count += 1;
        }
        if count == 0 {
            return;
        }
        let Some(material) = self.material(render) else {
            return;
        };
        let Ok(mesh) = render.create_mesh(mesh) else {
            return;
        };
        let at = Transform::from_translation(middle.origin)
            .with_rotation(middle.orientation().as_quat());
        let mut desc = InstanceDesc::new(mesh, material, at);
        desc.casts_shadows = false;
        match render.spawn_instance(desc) {
            Ok(instance) => {
                self.drawn = Some((mesh, instance));
                self.count = count;
            }
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }

    fn material(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        once(
            &mut self.material,
            render,
            MaterialDesc {
                roughness: 0.8,
                double_sided: true,
                ..MaterialDesc::default()
            },
        )
    }

    fn clear(&mut self, render: &mut dyn RenderPort) {
        self.count = 0;
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::{GeoPoint, TreeSpecies};

    const NOON: Outdoors = Outdoors {
        air_c: 24.0,
        wind_m_s: 2.0,
        rain_mm_h: 0.0,
        sun_rad: 0.9,
        day_of_year: 150.0,
    };

    fn lizard() -> Home {
        Home {
            kind: Small::Lizard,
            at: Geodetic::from_degrees(34.05, -118.55, 200.0).to_ecef(),
            seed: 7,
            rises: (0.0, 0.0),
        }
    }

    fn haunts(plants: Vec<Home>, lamps: Vec<DVec3>) -> Haunts {
        Haunts {
            plants,
            trees: Vec::new(),
            day_of_year: NOON.day_of_year,
            lamps,
        }
    }

    #[test]
    fn a_lizard_lies_there_until_someone_comes_and_is_back_later() {
        let mut ports = ClientPorts::null();
        let mut life = SmallLife::default();
        let home = lizard();
        let mut count = |seconds: f64, people: &[DVec3]| {
            let ground_m = |_: f64, _: f64| Some(200.0);
            life.look(home.at, seconds, haunts(vec![home], Vec::new()), &ground_m);
            life.update(&mut ports, &NOON, seconds, people);
            life.count()
        };
        assert_eq!(count(10.0, &[]), 1);
        assert_eq!(count(11.0, &[home.at]), 1);
        assert_eq!(count(13.0, &[home.at]), 0);
        assert_eq!(count(20.0, &[]), 0);
        assert_eq!(count(60.0, &[]), 1);
    }

    #[test]
    fn a_frog_leaps_from_whoever_comes_and_is_back_later() {
        let mut ports = ClientPorts::null();
        let mut life = SmallLife::default();
        let home = Home {
            kind: Small::Frog,
            ..lizard()
        };
        let night = Outdoors {
            sun_rad: -0.5,
            air_c: 15.0,
            ..NOON
        };
        let mut count = |seconds: f64, people: &[DVec3]| {
            let ground_m = |_: f64, _: f64| Some(200.0);
            life.look(home.at, seconds, haunts(vec![home], Vec::new()), &ground_m);
            life.update(&mut ports, &night, seconds, people);
            life.count()
        };
        assert_eq!(count(10.0, &[]), 1);
        assert_eq!(count(11.0, &[home.at]), 1);
        assert_eq!(count(11.5, &[home.at]), 1, "it is in the air");
        assert_eq!(count(14.0, &[]), 0);
        assert_eq!(count(60.0, &[]), 1);
    }

    #[test]
    fn a_frog_is_drawn_whole_sitting_and_in_a_leap() {
        for stretched in [0.0, 1.0] {
            let mut mesh = MeshData::default();
            let now = Frog {
                at_m: (0.0, 0.0),
                over_m: 0.0,
                heading_rad: 0.0,
                stretched,
                throat: 1.0 - stretched,
            };
            push_frog(&mut mesh, &Axes::facing(Vec3::ZERO, 0.0), &now, 1);
            assert_eq!(mesh.validate(), Ok(()));
            let lowest = mesh.positions.iter().map(|at| at[1]).fold(1.0, f32::min);
            assert!(lowest > -0.012, "{lowest}");
        }
    }

    #[test]
    fn moths_are_round_a_lamp_at_night_and_not_by_day() {
        let mut ports = ClientPorts::null();
        let mut life = SmallLife::default();
        let lamp = lizard().at;
        life.look(lamp, 0.0, haunts(Vec::new(), vec![lamp]), &|_, _| None);
        life.update(&mut ports, &NOON, 0.0, &[]);
        assert_eq!(life.count(), 0);
        let night = Outdoors {
            sun_rad: -0.6,
            ..NOON
        };
        life.update(&mut ports, &night, 0.1, &[]);
        assert_eq!(life.count(), MOTHS_AT_LAMP as usize);
    }

    #[test]
    fn hummingbirds_come_to_trees_in_flower_and_hang_outside_the_crown() {
        let birds = |species: TreeSpecies, day_of_year: f64| -> Vec<(DVec3, Home)> {
            let along = (0..40).map(|which| 34.01 + f64::from(which) * 1e-4);
            let hosts = along.map(|latitude_deg| Host {
                foot: Geodetic::from_degrees(latitude_deg, -118.47, 30.0).to_ecef(),
                tree: Tree {
                    point: GeoPoint {
                        latitude_deg,
                        longitude_deg: -118.47,
                    },
                    base_m: 30.0,
                    height_m: 9.0,
                    crown_radius_m: 3.5,
                    species,
                },
            });
            hosts
                .flat_map(|host| homes_at_tree(host, day_of_year).map(move |it| (host.foot, it)))
                .filter(|(_, home)| home.kind == Small::Hummingbird)
                .collect()
        };
        assert!(birds(TreeSpecies::FanPalm, 157.0).is_empty());
        assert!(birds(TreeSpecies::Jacaranda, 330.0).is_empty());
        let there = birds(TreeSpecies::Jacaranda, 157.0);
        let (foot, home) = there[0];
        let coarser = foot + foot.normalize_or(DVec3::Y) * 0.4;
        assert_eq!(number_of_place(foot), number_of_place(coarser));
        assert!(home.seed != there[1].1.seed);
        assert!((10..30).contains(&there.len()), "{}", there.len());
        for (foot, home) in there {
            let away_m = home.at.distance(foot);
            assert!((away_m - 3.5_f64.hypot(9.0 * HUMMINGBIRD_UP)).abs() < 0.01);
        }
    }

    #[test]
    fn bees_come_to_what_is_in_flower_and_not_to_berries() {
        let season = |day_of_year: f64| Season {
            day_of_year,
            ..Season::SPRING
        };
        let bees = |kind: PlantKind, day_of_year: f64| -> usize {
            let plant = Plant {
                kind,
                number: 1,
                latitude_rad: 0.594,
                longitude_rad: -2.069,
                base_m: 100.0,
                height_m: 0.8,
                radius_m: 0.6,
                rises: [0.0; 2],
                own: 0.5,
                felled: false,
            };
            let homes =
                (0..200).flat_map(|number| bees_at_plant(&plant, number, &season(day_of_year)));
            let at = Geodetic::new(0.594, -2.069, 100.5).to_ecef();
            homes.filter(|home| home.at.distance(at) < 1.2).count()
        };
        let plants = bees(PlantKind::SandVerbena, 170.0) / BEES_AT_PLANT as usize;
        assert!((30..75).contains(&plants), "{plants} of 200 have bees");
        assert_eq!(bees(PlantKind::SandVerbena, 340.0), 0);
        assert_eq!(bees(PlantKind::Toyon, 350.0), 0);
        assert!(bees(PlantKind::Buckwheat, 190.0) > 0);
        assert_eq!(bees(PlantKind::Buckwheat, 330.0), 0);
    }

    #[test]
    fn each_is_drawn_whole_and_no_larger_than_it_is() {
        for kind in [
            Small::Butterfly,
            Small::Monarch,
            Small::Dragonfly,
            Small::Moth,
            Small::Bee,
            Small::Lizard,
        ] {
            let mut mesh = MeshData::default();
            let axes = Axes::facing(Vec3::ZERO, 0.7);
            if kind == Small::Lizard {
                push_lizard(&mut mesh, &axes, 1.0);
            } else {
                push_winged(&mut mesh, kind, 3, &axes, 0.4);
            }
            assert!(mesh.validate().is_ok());
            let far = mesh
                .positions
                .iter()
                .map(|at| Vec3::from_array(*at).length())
                .fold(0.0, f32::max);
            let span_m = kind.span_m() as f32;
            assert!((0.35..0.8).contains(&(far / span_m)), "{kind:?} {far}");
        }
    }
}
