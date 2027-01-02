//! People at the beach on warm, dry days: umbrellas, low chairs, towels on the sand and
//! those who sit and lie there.
//!
//! None of them is sent. Which square of the sand has somebody on it follows from its number
//! and from how fine the day is, so that players side by side see the same. They are looks
//! alone: nothing runs into them, and nobody can be hurt.

use crate::ClientPorts;
use crate::body::{Fineness, Looks, Pose, body_mesh};
use crate::earth::built::BuiltLayer;
use crate::earth::kelp::{Drawn, GroundM, erase, square_rng};
use crate::earth::kites::Flier;
use crate::earth::lawn::Covers;
use crate::primitives::push_box;
use ow_built::GeoPoint;
use ow_geo::{GeoRect, Geodetic, LocalFrame, MEAN_RADIUS_M};
use ow_math::{DQuat, DVec3, Quat, SeededRng, Transform, Vec3, hypot};
use ow_port_render::{InstanceDesc, MaterialDesc, MaterialHandle, MeshData, RenderPort};
use ow_session::{Appearance, Snapshot, StandIn};
use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// The side of the squares that have at most one group each, in metres, and how much room a
/// group takes round its middle.
const SQUARE_M: f64 = 13.0;
const ROOM_M: f64 = 2.8;
/// How far from the eye groups are drawn and how far the people of one are, in metres, and
/// how many times farther either is kept.
const SEEN_WITHIN_M: f64 = 170.0;
const PEOPLE_WITHIN_M: f64 = 75.0;
const KEEPS: f64 = 1.15;
/// Nobody comes or goes nearer to the eye than this, in metres, unless the day is over.
const SETTLED_WITHIN_M: f64 = 70.0;
/// How many squares are looked over and how many groups are drawn in a frame.
const LOOKED_OVER: usize = 12;
const PER_FRAME: usize = 2;
/// One square in so many is asked in a frame whether what is built on it has changed.
const ASKED_ONE_IN: i64 = 16;
/// The coarsest ground they settle on.
pub(crate) const GROUND_FROM_LEVEL: u8 = 15;
/// Dry sand by the sea is as high as this, in metres above the ellipsoid, and has the sea
/// within this many metres of it.
const DRY_SAND_M: (f64, f64) = (2.3, 5.5);
const SEA_WITHIN_M: f64 = 150.0;
/// Below this the sea is, in metres above the ellipsoid.
const SEA_M: f64 = 0.0;
/// How many ways round the sea is looked for, and in what steps, in metres.
const WAYS: u32 = 16;
const STEP_M: f64 = 15.0;
/// The most the sand rises across a group's place, as a slope.
const STEEPEST: f64 = 0.14;
/// The share of the squares near the water that has a group on the finest day.
const FULLEST: f64 = 0.55;
/// How few come on a working day, as a share of those at the weekend.
const WORKING_DAY: f64 = 0.6;
/// And how few on one while there is no school for weeks.
const HOLIDAY: f64 = 0.92;
/// People come between the first two hours of the day and leave between the last two.
const COME: (f64, f64) = (8.5, 12.0);
const LEAVE: (f64, f64) = (16.5, 19.5);
/// The air is too cold for it at the first and warm enough for everybody at the second, in
/// degrees Celsius. Rain above this, in millimetres an hour, and wind above this, in metres
/// per second, send everybody home.
const WARM_C: (f64, f64) = (15.0, 25.0);
const RAINED_OFF_MM_H: f64 = 0.1;
const BLOWN_OFF_M_S: f64 = 13.0;
/// A sea that stands this far over or under its tides sends the first of them away, and one
/// that stands the second far everybody, in metres.
const DRIVEN_OFF_M: (f64, f64) = (0.3, 1.0);
/// The colours of the cloth, linear.
const CLOTHS: [[f32; 4]; 7] = [
    [0.55, 0.05, 0.05, 1.0],
    [0.04, 0.2, 0.5, 1.0],
    [0.75, 0.5, 0.06, 1.0],
    [0.04, 0.34, 0.3, 1.0],
    [0.65, 0.2, 0.04, 1.0],
    [0.3, 0.08, 0.35, 1.0],
    [0.7, 0.68, 0.62, 1.0],
];
const WHITE: [f32; 4] = [0.75, 0.74, 0.7, 1.0];
const METAL: [f32; 4] = [0.4, 0.4, 0.42, 1.0];
/// The umbrella: how high its rim and its top are, how far it reaches, in metres, and how
/// many panels it has.
const RIM_UP_M: f32 = 1.8;
const TOP_UP_M: f32 = 2.2;
const REACHES_M: f32 = 1.25;
const PANELS: usize = 8;
/// How tall people are, in metres.
const TALL_M: (f64, f64) = (1.58, 1.86);
/// How high the middle of somebody who lies on the sand is, in metres.
const LIES_UP_M: f32 = 0.14;

/// One group in so many has somebody who flies a kite, and one in so many others has built a
/// sand castle.
const KITE_ONE_IN: u64 = 5;
const CASTLE_ONE_IN: u64 = 4;
/// Where the one with the kite stands in the group and where the string is held, in metres.
const FLIER_AT: Vec3 = Vec3::new(0.3, 0.0, -2.3);
const HAND_AT: Vec3 = Vec3::new(0.3, 1.45, -1.95);
/// Where the castle is, and the colour of wet sand, linear.
const CASTLE_AT: Vec3 = Vec3::new(-1.3, 0.0, -2.1);
const WET_SAND: [f32; 4] = [0.3, 0.225, 0.14, 1.0];

/// Whether a group has a kite, by its number.
fn has_kite(seed: u64) -> bool {
    (seed >> 40).is_multiple_of(KITE_ONE_IN)
}

/// Whether a group has a castle, by its number.
fn has_castle(seed: u64) -> bool {
    (seed >> 32).is_multiple_of(CASTLE_ONE_IN)
}

/// What the day is like, for those who may go to the beach.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BeachDay {
    /// The hour by the sun, 0 to 24.
    pub hour: f64,
    /// The day, counted from Thursday 1 January 1970.
    pub day: i64,
    /// How warm the air is, in degrees Celsius.
    pub air_c: f64,
    /// Rain in millimetres an hour, and wind in metres per second.
    pub rain_mm_h: f64,
    pub wind_m_s: f64,
    /// How far a surge or a tsunami has the sea over its tides, in metres: less than nothing
    /// when it has drawn back.
    pub flood_m: f64,
}

impl BeachDay {
    /// The share of the squares by the water with somebody on them.
    fn share(&self) -> f64 {
        let ramp =
            |value: f64, (from, to): (f64, f64)| ((value - from) / (to - from)).clamp(0.0, 1.0);
        if self.rain_mm_h > RAINED_OFF_MM_H || self.wind_m_s > BLOWN_OFF_M_S {
            return 0.0;
        }
        // The first day was a Thursday: the third and the fourth are the weekend.
        let is_weekend = matches!(self.day.rem_euclid(7), 2 | 3);
        let there = ramp(self.hour, COME).min(1.0 - ramp(self.hour, LEAVE));
        let days = if is_weekend {
            1.0
        } else if ow_traffic::is_school_holiday(ow_agents::month_and_day(self.day)) {
            HOLIDAY
        } else {
            WORKING_DAY
        };
        let stay = 1.0 - ramp(self.flood_m.abs(), DRIVEN_OFF_M);
        FULLEST * there * ramp(self.air_c, WARM_C) * days * stay
    }
}

/// What sends swimmers and surfers out of the water: wind, in metres per second.
const TOO_ROUGH_M_S: f64 = 11.0;
/// Surfers come and go between these hours of the day by the sun.
const SURFERS_COME: (f64, f64) = (6.0, 8.0);
const SURFERS_LEAVE: (f64, f64) = (17.0, 18.8);

impl BeachDay {
    /// The share of those who ever swim who are in the sea, 0 to 1.
    pub(crate) fn in_the_water(&self) -> f64 {
        if self.wind_m_s > TOO_ROUGH_M_S {
            return 0.0;
        }
        self.share() / FULLEST
    }

    /// The same of those who surf: they come early and in the cold, and mind a shower less
    /// than lightning.
    pub(crate) fn on_the_waves(&self) -> f64 {
        let ramp =
            |value: f64, (from, to): (f64, f64)| ((value - from) / (to - from)).clamp(0.0, 1.0);
        if self.wind_m_s > TOO_ROUGH_M_S || self.rain_mm_h > SURFERS_MM_H {
            return 0.0;
        }
        let there = ramp(self.hour, SURFERS_COME).min(1.0 - ramp(self.hour, SURFERS_LEAVE));
        there * (1.0 - ramp(self.flood_m.abs(), DRIVEN_OFF_M))
    }
}

/// Rain that sends surfers home, in millimetres an hour.
const SURFERS_MM_H: f64 = 4.0;

/// Whether the sea does what no tide does, so that people leave under one's eyes. `flood_m` is
/// how far it stands over its tides, in metres.
pub(crate) fn is_sea_unsafe(flood_m: f64) -> bool {
    flood_m.abs() > DRIVEN_OFF_M.0
}

/// A place for a group: where, the way to the water in radians clockwise from north, how the
/// sand rises there a metre to the right and a metre back, and its number.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pitch {
    at: Geodetic,
    faces_rad: f64,
    rises: (f64, f64),
    seed: u64,
    /// The share of a day from which on it is taken.
    from_share: f64,
}

/// How far from a wedding or a clean-up they keep, in metres.
const FROM_HELD_M: f64 = 17.0;

/// A square that has been looked over.
#[derive(Debug)]
struct Square {
    /// The place in it, if it has one.
    pitch: Option<Pitch>,
    /// How fine what is built there was when it was looked over.
    built_level: Option<u8>,
    is_taken: bool,
    /// What is drawn, and whether with its people.
    drawn: Option<(Drawn, bool)>,
}

/// The people on the beach round the camera.
#[derive(Debug, Default)]
pub(crate) struct Bathers {
    squares: BTreeMap<(i64, i64), Square>,
    material: Option<MaterialHandle>,
    /// Places to keep clear, each with how far round it, in metres.
    clear: Vec<(Geodetic, f64)>,
    /// Where a wedding or a clean-up is held now, in Earth-centred metres.
    held: Vec<DVec3>,
    frame: i64,
}

/// The way to the nearest sea from a place and how far it is, in radians and metres.
fn way_to_sea(at: Geodetic, ground_m: GroundM<'_>) -> Option<(f64, f64)> {
    let narrow = at.latitude_rad.cos().max(0.01);
    let steps = (SEA_WITHIN_M / STEP_M) as u32;
    (1..=steps).find_map(|step| {
        let away_m = f64::from(step) * STEP_M;
        let (mut east, mut north) = (0.0, 0.0);
        for way in 0..WAYS {
            let (sin, cos) = (f64::from(way) / f64::from(WAYS) * TAU).sin_cos();
            let bed_m = ground_m(
                at.latitude_rad + cos * away_m / MEAN_RADIUS_M,
                at.longitude_rad + sin * away_m / (MEAN_RADIUS_M * narrow),
            );
            if bed_m.is_some_and(|bed_m| bed_m < SEA_M) {
                east += sin;
                north += cos;
            }
        }
        (hypot(east, north) > 0.1).then(|| (east.atan2(north), away_m))
    })
}

/// The place for a group in a square, if there is one. `is_clear` says whether nothing is
/// built or paved at a place.
fn pitch_in(
    (row, column): (i64, i64),
    narrow: f64,
    ground_m: GroundM<'_>,
    is_clear: &dyn Fn(Geodetic) -> bool,
) -> Option<Pitch> {
    let mut rng = square_rng(row, column, SALT);
    let from_share = rng.next_f64();
    if from_share > FULLEST {
        return None;
    }
    let inside = |rng: &mut SeededRng| {
        let spare = ROOM_M / SQUARE_M;
        rng.range(spare, 1.0 - spare)
    };
    let latitude = (row as f64 + inside(&mut rng)) * SQUARE_M / MEAN_RADIUS_M;
    let longitude = (column as f64 + inside(&mut rng)) * SQUARE_M / (MEAN_RADIUS_M * narrow);
    let height_m = ground_m(latitude, longitude)?;
    if !(DRY_SAND_M.0..DRY_SAND_M.1).contains(&height_m) {
        return None;
    }
    let at = Geodetic::new(latitude, longitude, height_m);
    let (to_sea_rad, sea_m) = way_to_sea(at, ground_m)?;
    // Fewer the farther from the water.
    let from_share = from_share / (1.2 - sea_m / SEA_WITHIN_M).min(1.0);
    let faces_rad = to_sea_rad + rng.range(-0.25, 0.25);
    let beside = |right_m: f64, back_m: f64| {
        let (sin, cos) = faces_rad.sin_cos();
        let (east, north) = (cos * right_m - sin * back_m, -sin * right_m - cos * back_m);
        Geodetic::new(
            latitude + north / MEAN_RADIUS_M,
            longitude + east / (MEAN_RADIUS_M * narrow),
            height_m,
        )
    };
    let corners = [(ROOM_M, 0.0), (-ROOM_M, 0.0), (0.0, ROOM_M), (0.0, -ROOM_M)];
    let mut heights = [0.0; 4];
    for (height, (right_m, back_m)) in heights.iter_mut().zip(corners) {
        let corner = beside(right_m, back_m);
        *height = ground_m(corner.latitude_rad, corner.longitude_rad)?;
        if !is_clear(corner) {
            return None;
        }
    }
    let rises = (
        (heights[0] - heights[1]) / (ROOM_M * 2.0),
        (heights[2] - heights[3]) / (ROOM_M * 2.0),
    );
    (is_clear(at) && hypot(rises.0, rises.1) < STEEPEST).then(|| Pitch {
        at,
        faces_rad,
        rises,
        seed: rng.next_u64(),
        from_share,
    })
}

const SALT: u64 = 0x6265_6163_6865;

fn level_of(built: Option<&BuiltLayer>, (latitude, longitude): (f64, f64)) -> Option<u8> {
    built.and_then(|built| built.level_at(latitude, longitude))
}

/// How far from what stands on the sand people keep, in metres.
const BESIDE_M: f64 = 1.0;

/// Adds a flat piece that is seen from both sides.
fn push_cloth(mesh: &mut MeshData, corners: [Vec3; 4], color: [f32; 4]) {
    let [a, b, c, d] = corners;
    let normal = (c - a).cross(d - b).normalize_or(Vec3::Y);
    for (corners, normal) in [([a, b, c, d], normal), ([a, d, c, b], normal * -1.0)] {
        let first = mesh.positions.len() as u32;
        for corner in corners {
            mesh.positions.push(corner.to_array());
            mesh.normals.push(normal.to_array());
            mesh.colors.push(color);
        }
        mesh.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
}

fn push_umbrella(mesh: &mut MeshData, foot: Vec3, color: [f32; 4]) {
    let pole = Vec3::new(0.035, TOP_UP_M, 0.035);
    push_box(mesh, foot + Vec3::Y * (TOP_UP_M * 0.5), pole, METAL);
    let top = foot + Vec3::Y * TOP_UP_M;
    let rim = |panel: usize| {
        let (sin, cos) = (panel as f32 / PANELS as f32 * std::f32::consts::TAU).sin_cos();
        foot + Vec3::new(sin * REACHES_M, RIM_UP_M, cos * REACHES_M)
    };
    for panel in 0..PANELS {
        let color = if panel.is_multiple_of(2) {
            color
        } else {
            WHITE
        };
        let (from, to) = (rim(panel), rim(panel + 1));
        push_cloth(mesh, [top, from, (from + to) * 0.5, to], color);
        // The edge hangs down a little.
        let down = Vec3::Y * -0.12;
        push_cloth(mesh, [from, from + down, to + down, to], color);
    }
}

/// Adds a low chair whose seat is over `at`, facing -Z.
fn push_chair(mesh: &mut MeshData, at: Vec3, color: [f32; 4]) {
    let across = |aside: f32, up: f32, back: f32| at + Vec3::new(aside, up, back);
    let half = 0.27;
    for (from, to) in [((0.3, -0.3), (0.2, 0.14)), ((0.2, 0.14), (0.8, 0.46))] {
        let corners = [
            across(-half, from.0, from.1),
            across(half, from.0, from.1),
            across(half, to.0, to.1),
            across(-half, to.0, to.1),
        ];
        push_cloth(mesh, corners, color);
    }
    for side in [-half, half] {
        push_box(
            mesh,
            across(side, 0.02, 0.05),
            Vec3::new(0.03, 0.03, 0.75),
            METAL,
        );
        push_box(
            mesh,
            across(side, 0.16, -0.3),
            Vec3::new(0.03, 0.3, 0.03),
            METAL,
        );
        push_box(
            mesh,
            across(side, 0.22, 0.3),
            Vec3::new(0.03, 0.42, 0.03),
            METAL,
        );
        push_box(
            mesh,
            across(side, 0.44, 0.02),
            Vec3::new(0.05, 0.03, 0.62),
            METAL,
        );
    }
}

/// Adds a round tower of sand, narrower at its top, with a pointed heap on it.
fn push_tower(mesh: &mut MeshData, foot: Vec3, (wide, high): (f32, f32)) {
    const SIDES: usize = 6;
    let rings = [
        (1.0, 0.0),
        (0.78, 0.72),
        (0.9, 0.74),
        (0.86, 0.84),
        (0.0, 1.0),
    ];
    let at = |(out, up): (f32, f32), side: usize| {
        let (sin, cos) = (side as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        foot + Vec3::new(sin * wide * out, high * up, cos * wide * out)
    };
    for pair in rings.windows(2) {
        let [low, top] = pair else { continue };
        for side in 0..SIDES {
            let corners = [
                at(*low, side),
                at(*low, side + 1),
                at(*top, side + 1),
                at(*top, side),
            ];
            push_cloth(mesh, corners, WET_SAND);
        }
    }
}

/// Adds a castle of sand: walls round a keep with a tower at each corner, and the bucket it was
/// made with.
fn push_castle(mesh: &mut MeshData, at: Vec3, bucket: [f32; 4]) {
    push_tower(mesh, at, (0.17, 0.46));
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        push_tower(mesh, at + Vec3::new(x * 0.32, 0.0, z * 0.32), (0.1, 0.3));
        // The wall to the next one round.
        let middle = Vec3::new((x - z) * 0.16, 0.08, (x + z) * 0.16);
        let size = if x == z {
            Vec3::new(0.09, 0.16, 0.55)
        } else {
            Vec3::new(0.55, 0.16, 0.09)
        };
        push_box(mesh, at + middle, size, WET_SAND);
    }
    let stands = at + Vec3::new(0.62, 0.1, 0.1);
    push_box(mesh, stands, Vec3::new(0.16, 0.2, 0.16), bucket);
}

/// Adds somebody `tall_m` high in a pose, moved by `place` from where they would stand.
fn push_person(
    mesh: &mut MeshData,
    (seed, tall_m): (u64, f32),
    pose: &Pose,
    place: &dyn Fn(Vec3) -> Vec3,
    turned: Quat,
) {
    let looks = Looks::of(seed).for_the_beach();
    let shirt = CLOTHS[(seed >> 8) as usize % CLOTHS.len()];
    let begins = mesh.positions.len();
    let fineness = Fineness::Middle;
    body_mesh(mesh, tall_m, 0.0, (shirt, looks), pose, fineness);
    for position in mesh.positions.iter_mut().skip(begins) {
        *position = place(turned.rotate(Vec3::from_array(*position))).to_array();
    }
    for normal in mesh.normals.iter_mut().skip(begins) {
        *normal = turned.rotate(Vec3::from_array(*normal)).to_array();
    }
}

/// A group in a frame of its own: X to the right, Y up, and the water towards -Z.
fn group_mesh(pitch: &Pitch, with_people: bool) -> MeshData {
    let mut mesh = MeshData::default();
    let mut rng = SeededRng::new(pitch.seed);
    let mut cloth = || CLOTHS[rng.index(CLOTHS.len())];
    let (canopy, towel, chair) = (cloth(), cloth(), cloth());
    let has_umbrella = rng.chance(0.75);
    if has_umbrella {
        push_umbrella(&mut mesh, Vec3::new(0.1, 0.0, 0.35), canopy);
    }
    let person = |rng: &mut SeededRng| (rng.next_u64(), rng.range(TALL_M.0, TALL_M.1) as f32);
    let chairs = if rng.chance(0.7) { 1 + rng.index(2) } else { 0 };
    for number in 0..chairs {
        let at = Vec3::new(-0.45 + number as f32 * 0.9, 0.0, -0.1);
        push_chair(&mut mesh, at, chair);
        let (who, sits) = (person(&mut rng), rng.chance(0.75));
        if sits && with_people {
            let place = |own: Vec3| own + at;
            push_person(&mut mesh, who, &Pose::lounging(), &place, Quat::IDENTITY);
        }
    }
    let towels = if chairs == 0 { 2 } else { rng.index(2) };
    for number in 0..towels {
        let at = Vec3::new(1.75 - number as f32 * 2.9, 0.0, rng.range(-0.3, 0.3) as f32);
        let corner = |aside: f32, along: f32| at + Vec3::new(aside * 0.46, 0.035, along * 0.95);
        let corners = [
            corner(-1.0, 1.0),
            corner(1.0, 1.0),
            corner(1.0, -1.0),
            corner(-1.0, -1.0),
        ];
        push_cloth(&mut mesh, corners, if number == 0 { towel } else { canopy });
        let (who, lies) = (person(&mut rng), rng.chance(0.7));
        if lies && with_people {
            // On their back, with their feet to the water.
            let middle = Vec3::new(0.0, LIES_UP_M, who.1 * 0.5);
            let place = |own: Vec3| own + at + Vec3::new(middle.x, middle.y, -middle.z);
            let turned = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            push_person(&mut mesh, who, &Pose::standing(), &place, turned);
        }
    }
    if rng.chance(0.5) {
        let at = Vec3::new(-1.25, 0.17, 0.5);
        push_box(&mut mesh, at, Vec3::new(0.5, 0.3, 0.32), canopy);
        push_box(
            &mut mesh,
            at + Vec3::Y * 0.17,
            Vec3::new(0.53, 0.05, 0.35),
            WHITE,
        );
    }
    // Too small to be seen from where the people are not.
    if has_castle(pitch.seed) && with_people {
        push_castle(&mut mesh, CASTLE_AT, towel);
    }
    if has_kite(pitch.seed) && with_people {
        // With their back to the water, for by day the wind comes from there.
        let turned = Quat::from_rotation_y(std::f32::consts::PI);
        let place = |own: Vec3| own + FLIER_AT;
        push_person(
            &mut mesh,
            person(&mut rng),
            &Pose::filming(),
            &place,
            turned,
        );
    }
    // Boxes have places on a picture, and nothing else here has any.
    mesh.uvs.clear();
    // All of it follows the sand.
    let (right, back) = (pitch.rises.0 as f32, pitch.rises.1 as f32);
    for [x, y, z] in &mut mesh.positions {
        *y += *x * right + *z * back;
    }
    mesh
}

impl Bathers {
    /// None come within so many metres of these places.
    pub(crate) fn keeping_clear(clear: Vec<(Geodetic, f64)>) -> Self {
        Self {
            clear,
            ..Self::default()
        }
    }

    /// Leaves the room to those who hold something on the beach now, as `snapshot` shows it.
    pub(crate) fn make_room(&mut self, snapshot: &Snapshot) {
        let held = snapshot.entities.iter().filter(|entity| {
            let Appearance::Figure { kind, .. } = entity.appearance else {
                return false;
            };
            matches!(kind, StandIn::CleanUpTent | StandIn::Wedding)
        });
        self.held.clear();
        self.held
            .extend(held.map(|entity| entity.transform.translation));
    }

    /// How many groups are drawn.
    pub(crate) fn count(&self) -> usize {
        self.squares
            .values()
            .filter(|square| square.drawn.is_some())
            .count()
    }

    /// Those who are there now with a kite.
    pub(crate) fn fliers(&self) -> Vec<Flier> {
        let there = self.squares.values().filter(|square| {
            let shown = square.drawn.as_ref();
            shown.is_some_and(|(_, with_people)| *with_people)
        });
        there
            .filter_map(|square| square.pitch)
            .filter(|pitch| has_kite(pitch.seed))
            .map(|pitch| Flier {
                seed: pitch.seed,
                hand: stands_at(&pitch).transform_point(HAND_AT),
            })
            .collect()
    }

    /// Shows those round `eye`, in Earth-centred metres, on such a day. `ground_m` knows only
    /// ground that is as fine as it gets.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        day: BeachDay,
        built: Option<&BuiltLayer>,
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        let place = Geodetic::from_ecef(eye);
        // The same squares for everyone near: the grid narrows by whole tenths of a degree.
        let band = (place.latitude_rad.to_degrees() * 10.0).round() / 10.0;
        let narrow = band.to_radians().cos().max(0.01);
        let square_of = |radians: f64| radians * MEAN_RADIUS_M / SQUARE_M;
        let (row, column) = (
            square_of(place.latitude_rad),
            square_of(place.longitude_rad * narrow),
        );
        let middle_of = |(row, column): (i64, i64)| {
            (
                (row as f64 + 0.5) * SQUARE_M / MEAN_RADIUS_M,
                (column as f64 + 0.5) * SQUARE_M / (MEAN_RADIUS_M * narrow),
            )
        };
        let away_m = |(its_row, its_column): (i64, i64)| {
            let north = (its_row as f64 + 0.5 - row) * SQUARE_M;
            let east = (its_column as f64 + 0.5 - column) * SQUARE_M;
            hypot(north, east)
        };
        // A few squares a frame are asked whether what is built on them has arrived since.
        self.frame += 1;
        let frame = self.frame;
        self.squares.retain(|id, square| {
            let middle = middle_of(*id);
            let is_asked = (id.0 + id.1 + frame).rem_euclid(ASKED_ONE_IN) == 0;
            let is_near = away_m(*id) < SEEN_WITHIN_M * KEEPS
                && (!is_asked || level_of(built, middle) == square.built_level);
            if !is_near {
                erase_square(render, square);
            }
            is_near
        });
        // Far over the sand or far inland there is nobody to see.
        let share = day.share();
        if place.height_m > SEEN_WITHIN_M || (share <= 0.0 && self.count() == 0) {
            return;
        }
        let reach = (SEEN_WITHIN_M / SQUARE_M).ceil() as i64;
        let (middle_row, middle_column) = (row.floor() as i64, column.floor() as i64);
        let mut unknown: Vec<(i64, i64)> = (middle_row - reach..=middle_row + reach)
            .flat_map(|row| {
                (middle_column - reach..=middle_column + reach).map(move |column| (row, column))
            })
            .filter(|id| away_m(*id) < SEEN_WITHIN_M && !self.squares.contains_key(id))
            .collect();
        unknown.sort_by(|a, b| away_m(*a).total_cmp(&away_m(*b)));
        for id in unknown.into_iter().take(LOOKED_OVER) {
            let (latitude, longitude) = middle_of(id);
            // The sand and the sea within reach of it have to be known.
            let is_known = (-1..=1).all(|north| {
                (-1..=1).all(|east| {
                    let latitude = latitude + f64::from(north) * SEA_WITHIN_M / MEAN_RADIUS_M;
                    let aside_rad = SEA_WITHIN_M / (MEAN_RADIUS_M * narrow);
                    ground_m(latitude, longitude + f64::from(east) * aside_rad).is_some()
                })
            });
            if !is_known {
                continue;
            }
            // What is built there takes long to gather, and is asked about only on dry sand: an
            // eye that flies over the town comes by a dozen other squares a frame.
            let stands = OnceCell::new();
            let standing = || {
                // What stands on the sand, and how far it reaches, in metres.
                let mut stand: Vec<(GeoPoint, f64)> = Vec::new();
                let mut covers = Covers::default();
                let area = GeoRect {
                    west_rad: longitude,
                    south_rad: latitude,
                    east_rad: longitude,
                    north_rad: latitude,
                }
                .expanded(SQUARE_M / MEAN_RADIUS_M / narrow);
                if let Some(built) = built {
                    built.built_in(&area, &mut |buildings, roads| {
                        covers.add(&area, buildings, roads);
                    });
                    built.outdoor_things_in(&area, &mut |at, reach_m| stand.push((at, reach_m)));
                }
                (covers, stand)
            };
            let is_clear = |at: Geodetic| {
                let (covers, stand) = stands.get_or_init(standing);
                let flat =
                    GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees());
                let off_m = |other: &GeoPoint| {
                    let east = (other.longitude_deg - flat.longitude_deg) * narrow;
                    let north = other.latitude_deg - flat.latitude_deg;
                    hypot(east, north).to_radians() * MEAN_RADIUS_M
                };
                !covers.hides(flat)
                    && (stand.iter()).all(|(other, reach_m)| off_m(other) > reach_m + BESIDE_M)
                    && self.clear.iter().all(|(middle, far_m)| {
                        let level = Geodetic {
                            height_m: at.height_m,
                            ..*middle
                        };
                        level.to_ecef().distance(at.to_ecef()) > *far_m
                    })
            };
            let pitch = pitch_in(id, narrow, ground_m, &is_clear);
            let square = Square {
                pitch,
                built_level: level_of(built, (latitude, longitude)),
                is_taken: pitch.is_some_and(|pitch| pitch.from_share < share),
                drawn: None,
            };
            self.squares.insert(id, square);
        }
        let mut made = 0;
        let material = self.material_in(render);
        for (id, square) in &mut self.squares {
            let Some(pitch) = square.pitch else { continue };
            let far_m = away_m(*id);
            if far_m > SETTLED_WITHIN_M || share <= 0.0 || is_sea_unsafe(day.flood_m) {
                square.is_taken = pitch.from_share < share;
            }
            let at = pitch.at.to_ecef();
            let has_room = self.held.iter().all(|held| held.distance(at) > FROM_HELD_M);
            if !square.is_taken || !has_room {
                erase_square(render, square);
                continue;
            }
            let had_people = square.drawn.as_ref().is_some_and(|(_, people)| *people);
            let people = far_m < PEOPLE_WITHIN_M * if had_people { KEEPS } else { 1.0 };
            let is_right = square.drawn.is_some() && had_people == people;
            if is_right || made == PER_FRAME {
                continue;
            }
            let Some(material) = material else { continue };
            made += 1;
            erase_square(render, square);
            square.drawn = draw(render, &pitch, people, material).map(|drawn| (drawn, people));
        }
    }

    fn material_in(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            let cloth = MaterialDesc {
                roughness: 0.85,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(cloth).ok();
        }
        self.material
    }
}

fn erase_square(render: &mut dyn RenderPort, square: &mut Square) {
    let mut drawn = square.drawn.take().map(|(drawn, _)| drawn);
    erase(render, &mut drawn);
}

/// How a group is placed in the world.
fn stands_at(pitch: &Pitch) -> Transform {
    let frame = LocalFrame::at(pitch.at);
    let turned = frame.orientation() * DQuat::from_rotation_y(-pitch.faces_rad);
    Transform::from_translation(frame.origin).with_rotation(turned.as_quat())
}

fn draw(
    render: &mut dyn RenderPort,
    pitch: &Pitch,
    people: bool,
    material: MaterialHandle,
) -> Option<Drawn> {
    let mesh = render.create_mesh(group_mesh(pitch, people)).ok()?;
    let at = stands_at(pitch);
    match render.spawn_instance(InstanceDesc::new(mesh, material, at)) {
        Ok(instance) => Some((mesh, instance)),
        Err(_) => {
            let _ = render.destroy_mesh(mesh);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ground that rises from the water in the west, a metre in twenty-five, seen from
    /// 60 metres inland.
    fn shore(_: f64, longitude_rad: f64) -> Option<f64> {
        let inland_m = (longitude_rad - (-118.5_f64).to_radians()) * MEAN_RADIUS_M * 0.829;
        Some(inland_m * 0.04)
    }

    const FINE: BeachDay = BeachDay {
        hour: 13.0,
        day: 2,
        air_c: 27.0,
        rain_mm_h: 0.0,
        wind_m_s: 3.0,
        flood_m: 0.0,
    };

    fn eye(inland_m: f64) -> DVec3 {
        let longitude_deg = -118.5 + (inland_m / (MEAN_RADIUS_M * 0.829)).to_degrees();
        Geodetic::from_degrees(34.0, longitude_deg, inland_m * 0.04 + 1.7).to_ecef()
    }

    fn there(bathers: &mut Bathers, inland_m: f64, day: BeachDay) -> usize {
        let mut ports = ClientPorts::null();
        for _ in 0..90 {
            bathers.update(&mut ports, eye(inland_m), day, None, &shore);
        }
        bathers.count()
    }

    #[test]
    fn people_go_to_the_beach_when_it_is_fine() {
        let count = |day: BeachDay| there(&mut Bathers::default(), 80.0, day);
        let fine = count(FINE);
        assert!((40..160).contains(&fine), "{fine} groups");
        assert_eq!(count(FINE), fine, "the same for whoever looks");
        assert!(count(BeachDay { day: 4, ..FINE }) < fine * 3 / 4);
        assert!(
            count(BeachDay {
                air_c: 19.0,
                ..FINE
            }) < fine / 2
        );
        for no_beach_day in [
            BeachDay { hour: 23.0, ..FINE },
            BeachDay {
                rain_mm_h: 1.0,
                ..FINE
            },
            BeachDay {
                air_c: 12.0,
                ..FINE
            },
            BeachDay {
                wind_m_s: 16.0,
                ..FINE
            },
        ] {
            assert_eq!(count(no_beach_day), 0, "{no_beach_day:?}");
        }
        assert_eq!(there(&mut Bathers::default(), 900.0, FINE), 0);
    }

    #[test]
    fn those_near_stay_while_the_beach_empties_and_leave_in_the_rain() {
        let mut bathers = Bathers::default();
        let fine = there(&mut bathers, 80.0, FINE);
        let late = there(&mut bathers, 80.0, BeachDay { hour: 19.0, ..FINE });
        assert!(late > 0 && late < fine * 2 / 3, "{late} of {fine}");
        let wet = BeachDay {
            rain_mm_h: 3.0,
            ..FINE
        };
        assert_eq!(there(&mut bathers, 80.0, wet), 0);
    }

    #[test]
    fn a_sea_that_comes_up_or_draws_back_empties_the_beach_little_by_little() {
        for way in [1.0, -1.0] {
            let mut bathers = Bathers::default();
            let left = [0.2, 0.7, 1.2].map(|flood_m| {
                let day = BeachDay {
                    flood_m: flood_m * way,
                    ..FINE
                };
                there(&mut bathers, 80.0, day)
            });
            assert!(left[0] > left[1] && left[1] > 0, "{left:?}");
            assert_eq!(left[2], 0);
        }
    }

    #[test]
    fn none_come_where_it_is_kept_clear() {
        let court = Geodetic::from_ecef(eye(80.0));
        let mut bathers = Bathers::keeping_clear(vec![(court, 60.0)]);
        there(&mut bathers, 80.0, FINE);
        let mut found = 0;
        for pitch in bathers.squares.values().filter_map(|square| square.pitch) {
            found += 1;
            assert!(pitch.at.to_ecef().distance(court.to_ecef()) > 59.0);
            assert!((DRY_SAND_M.0..DRY_SAND_M.1).contains(&pitch.at.height_m));
            // The water is in the west.
            assert!(
                (pitch.faces_rad.sin() + 1.0).abs() < 0.1,
                "{}",
                pitch.faces_rad
            );
        }
        assert!(found > 5, "{found}");
    }

    #[test]
    fn they_leave_the_room_to_a_wedding() {
        let mut ports = ClientPorts::null();
        let mut bathers = Bathers::default();
        let mut count = |bathers: &mut Bathers| {
            for _ in 0..90 {
                bathers.update(&mut ports, eye(80.0), FINE, None, &shore);
            }
            bathers.count()
        };
        let all = count(&mut bathers);
        let mut drawn = bathers.squares.values().filter(|it| it.drawn.is_some());
        let at = drawn.find_map(|square| square.pitch).unwrap().at;
        bathers.held = vec![at.to_ecef()];
        assert!(count(&mut bathers) < all);
        bathers.make_room(&Snapshot::default());
        assert_eq!(count(&mut bathers), all);
    }

    #[test]
    fn a_group_is_whole_stands_on_the_sand_and_keeps_to_its_room() {
        for seed in 0..60 {
            let pitch = Pitch {
                at: Geodetic::from_degrees(34.0, -118.5, 3.0),
                faces_rad: 0.0,
                rises: (0.0, 0.0),
                seed,
                from_share: 0.0,
            };
            let (empty, full) = (group_mesh(&pitch, false), group_mesh(&pitch, true));
            assert_eq!(full.validate(), Ok(()));
            assert!(empty.triangle_count() <= full.triangle_count());
            assert!(empty.triangle_count() < 400, "{}", empty.triangle_count());
            for [x, y, z] in &full.positions {
                assert!((-0.12..2.3).contains(y), "{y} of {seed}");
                assert!(x.hypot(*z) < 3.2, "{x} {z} of {seed}");
            }
        }
    }
}
