//! People in the sea off a beach on fine days: some stand in the shallows, some swim along the
//! shore, and surfers sit beyond the breakers, ride them in and paddle out again.
//!
//! None of them is sent. Which square of the sea has somebody in it follows from its number and
//! from how fine the day is, and a surfer takes a wave by their number and the time everybody
//! shares, so that players side by side see much the same. They are looks alone, as the people
//! on the sand are: nothing runs into them, and nobody can be hurt.

use super::bathers::BeachDay;
use super::kelp::{GroundM, square_rng};
use super::materials::once;
use crate::ClientPorts;
use crate::body::{Fineness, Looks, Pose, STROKES_M, body_mesh};
use crate::earth::built::BuiltLayer;
use crate::earth::lawn::Covers;
use crate::play::sound::SmallCall;
use crate::play::{lies_open, rider_on};
use crate::sea::{sea_map, swell_trains, waves};
use crate::surfboard_mesh::push_surfboard;
use ow_built::GeoPoint;
use ow_geo::{GeoRect, Geodetic, LocalFrame, MEAN_RADIUS_M};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3, hypot};
use ow_ocean::{Ocean, SurfRules, SwellTrain};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
    SeaDesc,
};
use ow_session::{Appearance, NetId, Snapshot, StandIn};
use ow_sound::Recipe;
use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// The side of the squares that have at most one person each, in metres.
const SQUARE_M: f64 = 16.0;
/// How far from the eye they are drawn, in metres, how many times farther they are kept, and
/// how near they are made as finely as people get who are not close by.
const SEEN_WITHIN_M: f64 = 170.0;
const KEEPS: f64 = 1.15;
const FINE_WITHIN_M: f64 = 55.0;
/// Nobody comes or goes nearer to the eye than this, in metres, unless the sea is unsafe.
const SETTLED_WITHIN_M: f64 = 60.0;
/// How many squares are looked over in a frame.
const LOOKED_OVER: usize = 12;
/// How many looks that nobody had before are made in a frame. A beach that comes into sight all at
/// once would make a dozen bodies in one.
const LOOKS_MADE: usize = 1;
/// A square is looked over again once the sea stands so much higher or lower, in metres.
const TIDE_M: f64 = 0.25;
/// How deep the sea is where somebody stands in it, where somebody swims, and where surfers wait
/// for a wave, in metres.
const WADES_M: (f64, f64) = (0.5, 1.15);
const SWIMS_M: (f64, f64) = (1.35, 3.2);
const WAITS_M: (f64, f64) = (1.9, 3.0);
/// The share of the squares of each depth that has somebody in it on the finest day.
const SWIMMERS: f64 = 0.3;
const SURFERS: f64 = 0.24;
/// The sand is so near to whoever is in the sea, in metres, and it is looked for in such steps.
const SAND_WITHIN_M: f64 = 160.0;
const SAND_STEP_M: f64 = 20.0;
/// The share of swimmers who swim; the others stay where they are and tread water.
const UNDER_WAY: f64 = 0.55;
/// The way a swimmer goes round, half of how long and of how wide it is, in metres, and how
/// fast they go, in metres per second.
const ROUND_M: (f64, f64) = (12.0, 2.5);
const SWIMS_M_S: f64 = 0.8;
/// How fast a surfer paddles out, in metres per second, and how near the place they wait at is
/// near enough, in metres.
const PADDLES_M_S: f64 = 1.3;
const THERE_M: f64 = 1.2;
/// A wave is taken whose face is so high, in metres, whose middle is so near to either side, and
/// whose crest comes so near behind, in metres.
const TAKES_FACE_M: f64 = 0.4;
const TAKES_ASIDE_M: f64 = 24.0;
const TAKES_WITHIN_M: f64 = 2.0;
/// The share of the waves that a surfer takes.
const TAKES: f64 = 0.5;
/// A ride ends in water this deep, and this far from the middle of the wave, in metres.
const ENDS_M: f64 = 0.85;
const ENDS_ASIDE_M: f64 = 27.0;
/// How fast a surfer goes along the wave, in metres per second.
const TRIMS_M_S: f64 = 2.2;
/// How high the water comes on somebody afloat who is 1.8 m tall, in metres over their feet.
const AFLOAT_M: f32 = 1.73;
/// How tall people are, in metres, and how many looks there are of each sort.
const TALL_M: [f32; 4] = [1.62, 1.7, 1.77, 1.84];
/// How many pictures there are of a stroke, and how many are left out far off.
const STEPS: u64 = 12;
const FAR_STEPS: u64 = 3;
/// A surfboard's width, thickness and length, in metres.
const BOARD_M: Vec3 = Vec3::new(0.55, 0.07, 2.1);
/// How far off people in the sea are heard, in metres, and how high over their feet.
const HEARD_WITHIN_M: f64 = 90.0;
const HEAD_UP_M: f64 = 1.5;
/// How often whoever plays in the shallows shrieks, in seconds.
const SHRIEKS_EVERY_S: f64 = 37.0;
/// What swimmers wear, linear, and the wetsuit of surfers.
const CLOTHS: [[f32; 4]; 4] = [
    [0.55, 0.06, 0.05, 1.0],
    [0.03, 0.16, 0.45, 1.0],
    [0.04, 0.34, 0.3, 1.0],
    [0.7, 0.45, 0.05, 1.0],
];
const WETSUIT: [f32; 4] = [0.02, 0.022, 0.028, 1.0];
/// Mixed into the number of a square, so that it draws lots of its own.
const SALT: u64 = 0x7377_696d_6d65;

/// What somebody in the sea does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Does {
    Stands,
    Treads,
    Swims,
    /// Sits on their board.
    Waits,
    /// Lies on it and paddles.
    Paddles,
    Rides,
}

/// What somebody looks like: what they do, which of the people they are, how far through a
/// stroke, and whether they are near.
type Look = (Does, usize, u64, bool);

/// Somebody in the sea.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Person {
    /// Where they are or wait, on the floor of the sea.
    at: Geodetic,
    seed: u64,
    is_surfer: bool,
    /// The share of a day from which on they are there.
    from_share: f64,
}

/// What a surfer is at.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Surf {
    Waits,
    /// On a breaker of this number, so many metres to the right of its middle.
    Rides(NetId, f64),
    /// On the way out again, here now.
    Paddles(Geodetic),
}

/// A square that has been looked over.
#[derive(Debug)]
struct Square {
    person: Option<Person>,
    /// How high the sea stood then, in metres, and how fine what is built there was.
    level_m: f64,
    built_level: Option<u8>,
    is_there: bool,
    surf: Surf,
    drawn: Option<(Look, InstanceHandle)>,
}

/// A breaker as it is shown.
#[derive(Debug, Clone, Copy)]
struct Ridge {
    id: NetId,
    at: Transform,
    /// How high its face stands and how thick it is, in metres.
    face_m: f64,
    thick_m: f64,
}

/// What the sea is like.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Water<'a> {
    /// The sea as it is drawn, and the height it stands at, in metres.
    pub sea: &'a SeaDesc,
    pub level_m: f64,
    /// The way the breakers run.
    pub surf: &'a SurfRules,
}

/// The people in the sea round the eye.
#[derive(Debug, Default)]
pub(crate) struct Swimmers {
    squares: BTreeMap<(i64, i64), Square>,
    meshes: BTreeMap<Look, MeshHandle>,
    material: Option<MaterialHandle>,
    trains: Vec<SwellTrain>,
    /// When they were last shown, in seconds of the sea.
    shown_s: f64,
    /// What was heard of them since it was last asked for.
    calls: Vec<SmallCall>,
}

/// The place so many metres east and north of another.
fn beside(at: Geodetic, east_m: f64, north_m: f64) -> Geodetic {
    let narrow = at.latitude_rad.cos().max(0.01);
    Geodetic::new(
        at.latitude_rad + north_m / MEAN_RADIUS_M,
        at.longitude_rad + east_m / (MEAN_RADIUS_M * narrow),
        at.height_m,
    )
}

/// How far one place is east and north of another, in metres.
fn apart_m(from: Geodetic, to: Geodetic) -> (f64, f64) {
    let narrow = from.latitude_rad.cos().max(0.01);
    (
        (to.longitude_rad - from.longitude_rad) * MEAN_RADIUS_M * narrow,
        (to.latitude_rad - from.latitude_rad) * MEAN_RADIUS_M,
    )
}

fn holds((from, to): (f64, f64), value: f64) -> bool {
    (from..to).contains(&value)
}

/// Whoever is in a square of the sea on the finest day, if anybody.
fn person_in(
    (row, column): (i64, i64),
    narrow: f64,
    water: &Water<'_>,
    ground_m: GroundM<'_>,
    is_clear: &dyn Fn(Geodetic) -> bool,
) -> Option<Person> {
    let mut rng = square_rng(row, column, SALT);
    let (surfs, swims) = (rng.next_f64(), rng.next_f64());
    let (up, along) = (rng.range(0.2, 0.8), rng.range(0.2, 0.8));
    let seed = rng.next_u64();
    let latitude = (row as f64 + up) * SQUARE_M / MEAN_RADIUS_M;
    let longitude = (column as f64 + along) * SQUARE_M / (MEAN_RADIUS_M * narrow);
    let floor_m = ground_m(latitude, longitude)?;
    let at = Geodetic::new(latitude, longitude, floor_m);
    let deep_m = water.level_m - floor_m;
    let is_surfer = holds(WAITS_M, deep_m) && surfs < SURFERS;
    let from_share = if is_surfer {
        surfs / SURFERS
    } else {
        swims / SWIMMERS
    };
    if from_share >= 1.0
        || !(is_surfer || holds(WADES_M, deep_m) || holds(SWIMS_M, deep_m))
        || !is_clear(at)
    {
        return None;
    }
    // Off a beach of the open sea, which the waves run up on.
    let toward = water.surf.toward();
    let steps = (SAND_WITHIN_M / SAND_STEP_M) as u32;
    let has_sand = (1..=steps).any(|step| {
        let far_m = f64::from(step) * SAND_STEP_M;
        let to = beside(at, toward.0 * far_m, toward.1 * far_m);
        ground_m(to.latitude_rad, to.longitude_rad).is_some_and(|m| m > water.level_m + 0.5)
    });
    (has_sand && lies_open(at, toward, water.level_m, ground_m)).then_some(Person {
        at,
        seed,
        is_surfer,
        from_share,
    })
}

/// The breakers that are shown.
fn ridges(snapshot: &Snapshot) -> Vec<Ridge> {
    let breaker = |entity: &ow_session::ReplicatedEntity| match entity.appearance {
        Appearance::Figure {
            kind: StandIn::Breaker,
            size,
            ..
        } => Some(Ridge {
            id: entity.id,
            at: entity.transform,
            face_m: f64::from(size.y),
            thick_m: f64::from(size.z).max(0.1),
        }),
        _ => None,
    };
    snapshot.entities.iter().filter_map(breaker).collect()
}

impl Ridge {
    /// Where a place is from the middle of the crest, in metres to the right and ahead.
    fn off_crest_m(&self, at: DVec3) -> (f64, f64) {
        let own = self.at.rotation.inverse() * (at - self.at.translation).as_vec3();
        (f64::from(own.x), -f64::from(own.z))
    }

    /// How far it lifts what floats at a place, in metres.
    fn lifts_m(&self, at: DVec3) -> f64 {
        let (aside_m, ahead_m) = self.off_crest_m(at);
        let off = ahead_m / (self.thick_m * 0.5);
        if off.abs() >= 1.0 || aside_m.abs() > ENDS_ASIDE_M {
            return 0.0;
        }
        self.face_m * (0.5 + 0.5 * (off * std::f64::consts::PI).cos())
    }
}

/// Somebody who looks so.
fn mesh_of((does, who, step, is_near): Look) -> MeshData {
    let mut mesh = MeshData::default();
    let tall_m = TALL_M.get(who).copied().unwrap_or(1.75);
    let own = Looks::of(who as u64 * 17 + 5);
    let (shirt, looks) = match does {
        Does::Stands | Does::Treads | Does::Swims => {
            (CLOTHS[who % CLOTHS.len()], own.for_the_beach())
        }
        _ => (WETSUIT, own.in_suit().in_helmet(false)),
    };
    let turns_rad = (step as f64 / STEPS as f64 * TAU) as f32;
    let water_m = AFLOAT_M * tall_m / 1.8;
    let (pose, floor_m) = match does {
        Does::Stands => (Pose::wading(), 0.0),
        Does::Treads => (Pose::swimming(0.0, 0.0), 0.0),
        Does::Swims => (Pose::swimming(SWIMS_M_S as f32 + 0.2, turns_rad), 0.0),
        Does::Waits => (Pose::astride(), 0.0),
        Does::Paddles => (Pose::swimming(1.0, turns_rad), 0.24),
        Does::Rides => (Pose::of(StandIn::Surfer), BOARD_M.y),
    };
    match does {
        Does::Rides => push_surfboard(&mut mesh, BOARD_M, 0.0),
        Does::Waits | Does::Paddles => {
            push_surfboard(&mut mesh, BOARD_M, water_m - BOARD_M.y * 0.4);
        }
        _ => {}
    }
    let fineness = if is_near {
        Fineness::Middle
    } else {
        Fineness::Far
    };
    body_mesh(&mut mesh, tall_m, floor_m, (shirt, looks), &pose, fineness);
    // A board has places on a picture where a body has none.
    mesh.uvs.clear();
    mesh
}

fn level_of(built: Option<&BuiltLayer>, (latitude, longitude): (f64, f64)) -> Option<u8> {
    built.and_then(|built| built.level_at(latitude, longitude))
}

/// Somebody who stands at a place and looks a way, in radians clockwise from north.
fn placed(at: Geodetic, heading_rad: f64) -> Transform {
    let frame = LocalFrame::at(at);
    let turned = frame.orientation() * DQuat::from_rotation_y(-heading_rad);
    Transform::from_translation(frame.origin).with_rotation(turned.as_quat())
}

impl Person {
    fn who(&self) -> usize {
        (self.seed >> 8) as usize % TALL_M.len()
    }

    /// How high the feet of this person are when the water is at a height, in metres.
    fn afloat_m(&self, water_m: f64) -> f64 {
        let tall_m = TALL_M.get(self.who()).copied().unwrap_or(1.75);
        water_m - f64::from(AFLOAT_M * tall_m / 1.8)
    }

    /// Whether they take the wave that comes now.
    fn takes_wave(&self, seconds: f64, surf: &SurfRules) -> bool {
        let wave = (seconds / surf.period_s.max(1.0)).round() as u64;
        SeededRng::new(self.seed).fork(wave).next_f64() < TAKES
    }
}

impl Square {
    /// Goes on with what a surfer is at for `dt` seconds.
    fn surfs(
        &mut self,
        person: &Person,
        ridges: &[Ridge],
        water: &Water<'_>,
        ground_m: GroundM<'_>,
        dt: f64,
    ) {
        let on_water = |at: Geodetic| Geodetic {
            height_m: water.level_m,
            ..at
        };
        match self.surf {
            Surf::Waits => {
                let here = on_water(person.at).to_ecef();
                let coming = ridges.iter().find_map(|ridge| {
                    let (aside_m, ahead_m) = ridge.off_crest_m(here);
                    let (rides_m, _) = rider_on(ridge.face_m);
                    (ridge.face_m >= TAKES_FACE_M
                        && aside_m.abs() < TAKES_ASIDE_M
                        && (ahead_m - rides_m).abs() < TAKES_WITHIN_M * 0.5)
                        .then_some((ridge.id, aside_m))
                });
                if let Some((id, aside_m)) = coming
                    && person.takes_wave(water.sea.seconds, water.surf)
                {
                    self.surf = Surf::Rides(id, aside_m);
                }
            }
            Surf::Rides(id, aside_m) => {
                let way = if person.seed.is_multiple_of(2) {
                    1.0
                } else {
                    -1.0
                };
                let aside_m = aside_m + way * TRIMS_M_S * dt;
                let Some(ridge) = ridges.iter().find(|ridge| ridge.id == id) else {
                    self.surf = Surf::Paddles(person.at);
                    return;
                };
                let at = Geodetic::from_ecef(ridge.rider(aside_m, 0.0).translation);
                let deep_m = ground_m(at.latitude_rad, at.longitude_rad)
                    .map_or(0.0, |floor_m| water.level_m - floor_m);
                self.surf = if deep_m < ENDS_M || aside_m.abs() > ENDS_ASIDE_M {
                    Surf::Paddles(on_water(at))
                } else {
                    Surf::Rides(id, aside_m)
                };
            }
            Surf::Paddles(at) => {
                let (east_m, north_m) = apart_m(at, person.at);
                let far_m = hypot(east_m, north_m);
                self.surf = if far_m < THERE_M {
                    Surf::Waits
                } else {
                    let share = (PADDLES_M_S * dt / far_m).min(1.0);
                    Surf::Paddles(beside(at, east_m * share, north_m * share))
                };
            }
        }
    }

    /// What is seen of somebody now: how they look and where.
    fn shows(
        &self,
        person: &Person,
        (ridges, water, ocean): (&[Ridge], &Water<'_>, &Ocean),
        is_near: bool,
    ) -> Option<(Look, Transform)> {
        let seconds = water.sea.seconds;
        // How high the water is at a place.
        let water_m = |at: Geodetic| {
            let (east, north) = sea_map(at);
            let deep_m = (water.level_m - person.at.height_m).max(0.0);
            let here = Geodetic {
                height_m: water.level_m,
                ..at
            };
            let lifted_m = ridges.iter().map(|ridge| ridge.lifts_m(here.to_ecef()));
            ocean.height_over_m(east, north, seconds, deep_m) + lifted_m.fold(0.0, f64::max)
        };
        let step_of = |gone_m: f64| {
            let step = (gone_m / f64::from(STROKES_M) * STEPS as f64) as u64 % STEPS;
            if is_near {
                step
            } else {
                step / FAR_STEPS * FAR_STEPS
            }
        };
        let who = person.who();
        let own_s = seconds + (person.seed % 997) as f64;
        let toward_rad = water.surf.toward_deg.to_radians();
        // They turn a little to one side and the other.
        let looks_about_rad = 0.7 * (own_s * 0.11).sin();
        let afloat = |does: Does, at: Geodetic, heading_rad: f64, step: u64| {
            let height_m = person.afloat_m(water_m(at));
            let place = placed(Geodetic { height_m, ..at }, heading_rad);
            Some(((does, who, step, is_near), place))
        };
        if person.is_surfer {
            return match self.surf {
                // With their eyes on the sea that the waves come from.
                Surf::Waits => {
                    let heading_rad = toward_rad + TAU * 0.5 + looks_about_rad * 0.5;
                    afloat(Does::Waits, person.at, heading_rad, 0)
                }
                Surf::Paddles(at) => {
                    let (east_m, north_m) = apart_m(at, person.at);
                    let heading_rad = east_m.atan2(north_m);
                    let step = step_of(own_s * PADDLES_M_S);
                    afloat(Does::Paddles, at, heading_rad, step)
                }
                Surf::Rides(id, aside_m) => {
                    let ridge = ridges.iter().find(|ridge| ridge.id == id)?;
                    let way = if person.seed.is_multiple_of(2) {
                        1.0
                    } else {
                        -1.0
                    };
                    let yaw_rad = way * (TRIMS_M_S / water.surf.speed_m_s.max(0.1)).atan();
                    let place = ridge.rider(aside_m, yaw_rad);
                    Some(((Does::Rides, who, 0, is_near), place))
                }
            };
        }
        if water.level_m - person.at.height_m < WADES_M.1 {
            let heading_rad = (person.seed >> 16) as f64 % TAU + looks_about_rad;
            return Some((
                (Does::Stands, who, 0, is_near),
                placed(person.at, heading_rad),
            ));
        }
        let goes = SeededRng::new(person.seed).next_f64() < UNDER_WAY;
        if !goes {
            let heading_rad = (person.seed >> 16) as f64 % TAU + looks_about_rad;
            return afloat(Does::Treads, person.at, heading_rad, 0);
        }
        // Round and round, along the shore and back.
        let (long_m, wide_m) = ROUND_M;
        let gone_m = own_s * SWIMS_M_S;
        let (sin, cos) = (gone_m / hypot(long_m, wide_m) * std::f64::consts::SQRT_2).sin_cos();
        let (along, across) = (toward_rad + TAU * 0.25, toward_rad);
        let from = |along_m: f64, across_m: f64| {
            (
                along.sin() * along_m + across.sin() * across_m,
                along.cos() * along_m + across.cos() * across_m,
            )
        };
        let (east_m, north_m) = from(cos * long_m, sin * wide_m);
        let way = from(-sin * long_m, cos * wide_m);
        let at = beside(person.at, east_m, north_m);
        afloat(Does::Swims, at, way.0.atan2(way.1), step_of(gone_m))
    }
}

impl Ridge {
    /// Where whoever rides it is, so many metres to the right of its middle, turned so far to
    /// the right of the way it runs, in radians.
    fn rider(&self, aside_m: f64, yaw_rad: f64) -> Transform {
        let (ahead_m, up_m) = rider_on(self.face_m);
        // The middle of a ridge is half of its face over the sea, near enough.
        let own = DVec3::new(aside_m, up_m - self.face_m * 0.5, -ahead_m);
        let turned = self.at.rotation * DQuat::from_rotation_y(-yaw_rad).as_quat();
        Transform::from_translation(self.at.transform_point(own.as_vec3())).with_rotation(turned)
    }
}

impl Swimmers {
    /// What was heard of them since this was last asked.
    pub(crate) fn take_calls(&mut self) -> Vec<SmallCall> {
        std::mem::take(&mut self.calls)
    }

    /// How many are drawn, and how many of them are surfers.
    pub(crate) fn count(&self) -> (usize, usize) {
        let there = self
            .squares
            .values()
            .filter(|square| square.drawn.is_some());
        let surfers = there.clone().filter(|square| {
            let person = square.person;
            person.is_some_and(|person| person.is_surfer)
        });
        (there.count(), surfers.count())
    }

    /// How many are on a wave.
    pub(crate) fn riding(&self) -> usize {
        let rides =
            |square: &&Square| matches!(square.surf, Surf::Rides(..)) && square.drawn.is_some();
        self.squares.values().filter(rides).count()
    }

    /// Shows those round `eye`, in Earth-centred metres, on such a day.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        snapshot: &Snapshot,
        eye: DVec3,
        (day, water): (BeachDay, Water<'_>),
        built: Option<&BuiltLayer>,
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        let dt = (water.sea.seconds - self.shown_s).clamp(0.0, 0.5);
        self.shown_s = water.sea.seconds;
        let place = Geodetic::from_ecef(eye);
        // The same squares for everyone near: the grid narrows by whole tenths of a degree.
        let band = (place.latitude_rad.to_degrees() * 10.0).round() / 10.0;
        let narrow = band.to_radians().cos().max(0.01);
        let (row, column) = (
            place.latitude_rad * MEAN_RADIUS_M / SQUARE_M,
            place.longitude_rad * narrow * MEAN_RADIUS_M / SQUARE_M,
        );
        let away_m = |(its_row, its_column): (i64, i64)| {
            let north = (its_row as f64 + 0.5 - row) * SQUARE_M;
            let east = (its_column as f64 + 0.5 - column) * SQUARE_M;
            hypot(north, east)
        };
        let middle_of = |(row, column): (i64, i64)| {
            (
                (row as f64 + 0.5) * SQUARE_M / MEAN_RADIUS_M,
                (column as f64 + 0.5) * SQUARE_M / (MEAN_RADIUS_M * narrow),
            )
        };
        let shares = (day.in_the_water(), day.on_the_waves());
        let is_over = shares.0 <= 0.0 && shares.1 <= 0.0;
        let is_high = place.height_m > SEEN_WITHIN_M;
        self.squares.retain(|id, square| {
            let stays = !is_high
                && !is_over
                && away_m(*id) < SEEN_WITHIN_M * KEEPS
                && (square.level_m - water.level_m).abs() < TIDE_M
                && square.built_level == level_of(built, middle_of(*id));
            if !stays {
                goes(render, square);
            }
            stays
        });
        if is_high || is_over {
            self.forget_looks(render);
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
            // Whether there is sand ashore of it has to be known.
            let toward = water.surf.toward();
            let middle = Geodetic::new(latitude, longitude, 0.0);
            let ashore = beside(middle, toward.0 * SAND_WITHIN_M, toward.1 * SAND_WITHIN_M);
            let is_known = ground_m(latitude, longitude).is_some()
                && ground_m(ashore.latitude_rad, ashore.longitude_rad).is_some();
            if !is_known {
                continue;
            }
            // What is built there is gone through only where somebody could be in the sea at all:
            // most squares round a player in the town have none of it.
            let built_over = || {
                let mut covers = Covers::default();
                let Some(built) = built else {
                    return covers;
                };
                let area = GeoRect {
                    west_rad: longitude,
                    south_rad: latitude,
                    east_rad: longitude,
                    north_rad: latitude,
                }
                .expanded(SQUARE_M * 2.0 / MEAN_RADIUS_M / narrow);
                built.built_in(&area, &mut |buildings, roads| {
                    covers.add(&area, buildings, roads);
                });
                covers
            };
            let covers = OnceCell::new();
            // Nobody swims among the piles of a pier.
            let is_clear = |at: Geodetic| {
                let covers: &Covers = covers.get_or_init(built_over);
                [(0.0, 0.0), (8.0, 0.0), (-8.0, 0.0), (0.0, 8.0), (0.0, -8.0)]
                    .into_iter()
                    .all(|(east_m, north_m)| {
                        let at = beside(at, east_m, north_m);
                        !covers.hides(GeoPoint::new(
                            at.longitude_rad.to_degrees(),
                            at.latitude_rad.to_degrees(),
                        ))
                    })
            };
            let person = person_in(id, narrow, &water, ground_m, &is_clear);
            let square = Square {
                person,
                level_m: water.level_m,
                built_level: level_of(built, (latitude, longitude)),
                is_there: person.is_some_and(|person| person.is_there(shares)),
                surf: Surf::Waits,
                drawn: None,
            };
            self.squares.insert(id, square);
        }

        if self.trains.is_empty() {
            self.trains = swell_trains();
        }
        let mut ocean = Ocean::calm(water.level_m);
        ocean.waves = waves(&self.trains, f64::from(water.sea.swell_m));
        let ridges = ridges(snapshot);
        let cloth = MaterialDesc {
            roughness: 0.6,
            ..MaterialDesc::default()
        };
        let Some(material) = once(&mut self.material, render, cloth) else {
            return;
        };
        let mut made = 0;
        for (id, square) in &mut self.squares {
            let Some(person) = square.person else {
                continue;
            };
            let far_m = away_m(*id);
            if far_m > SETTLED_WITHIN_M || super::bathers::is_sea_unsafe(day.flood_m) {
                square.is_there = person.is_there(shares);
            }
            if !square.is_there {
                goes(render, square);
                square.surf = Surf::Waits;
                continue;
            }
            let was = (square.surf, square.drawn.map(|(look, _)| look));
            if person.is_surfer {
                square.surfs(&person, &ridges, &water, ground_m, dt);
            }
            let is_near = far_m < FINE_WITHIN_M;
            let shown = square.shows(&person, (&ridges, &water, &ocean), is_near);
            let Some((look, place)) = shown else {
                goes(render, square);
                continue;
            };
            if far_m < HEARD_WITHIN_M {
                let now = (square.surf, look);
                let call = person.heard(was, now, (self.shown_s - dt, self.shown_s));
                self.calls.extend(call.map(|recipe| SmallCall {
                    recipe,
                    at: place.translation + place.translation.normalize_or(DVec3::Y) * HEAD_UP_M,
                    pitch: person.voice(recipe),
                }));
            }
            if let Some((_, instance)) = square.drawn.filter(|(was, _)| *was == look) {
                let _ = render.set_instance_transform(instance, place);
                continue;
            }
            let mesh = match self.meshes.get(&look) {
                Some(mesh) => *mesh,
                None if made >= LOOKS_MADE => {
                    // Until its turn comes, whoever is there goes on in the look they have.
                    if let Some((_, instance)) = square.drawn {
                        let _ = render.set_instance_transform(instance, place);
                    }
                    continue;
                }
                None => {
                    made += 1;
                    // Whoever cannot be drawn is left out.
                    let Ok(mesh) = render.create_mesh(mesh_of(look)) else {
                        continue;
                    };
                    self.meshes.insert(look, mesh);
                    mesh
                }
            };
            goes(render, square);
            let spawned = render.spawn_instance(InstanceDesc::new(mesh, material, place));
            square.drawn = spawned.ok().map(|instance| (look, instance));
        }
        if self.squares.values().all(|square| square.drawn.is_none()) {
            self.forget_looks(render);
        }
    }

    /// Lets go of what they look like, once nobody is drawn.
    fn forget_looks(&mut self, render: &mut dyn RenderPort) {
        for (_, mesh) in std::mem::take(&mut self.meshes) {
            let _ = render.destroy_mesh(mesh);
        }
    }
}

impl Person {
    /// What is heard of them between two moments of the sea, in seconds: a stroke each time an arm
    /// comes round, a whoop from whoever is up on a wave, a splash as it ends, and now and then a
    /// shriek from the shallows. `was` and `now` are how they rode and what they looked like.
    fn heard(
        &self,
        was: (Surf, Option<Look>),
        now: (Surf, Look),
        (from_s, until_s): (f64, f64),
    ) -> Option<Recipe> {
        let rides = |surf: Surf| matches!(surf, Surf::Rides(..));
        match (rides(was.0), rides(now.0)) {
            // Not everybody whoops.
            (false, true) => return (self.seed % 5 < 3).then_some(Recipe::Whoops),
            (true, false) => return Some(Recipe::Splash),
            _ => {}
        }
        let (does, _, step, _) = now.1;
        match does {
            Does::Swims | Does::Paddles => {
                let (was_does, _, was_step, _) = was.1?;
                let arm = |step: u64| step * 2 / STEPS;
                (was_does == does && arm(was_step) != arm(step)).then_some(Recipe::Stroke)
            }
            Does::Stands => {
                let turn =
                    |seconds: f64| ((seconds + (self.seed % 991) as f64) / SHRIEKS_EVERY_S).floor();
                let is_young = (self.seed >> 8).is_multiple_of(3);
                (is_young && turn(until_s) > turn(from_s)).then_some(Recipe::Shrieks)
            }
            _ => None,
        }
    }

    /// How fast what is heard of them is played: each has a voice and a stroke of their own.
    fn voice(&self, recipe: Recipe) -> f32 {
        let own = (self.seed >> 20) % 100;
        match recipe {
            Recipe::Splash => 1.0,
            _ => 0.86 + 0.28 * own as f32 / 100.0,
        }
    }

    /// Whether they are in the sea when such shares of swimmers and of surfers are.
    fn is_there(&self, (swimmers, surfers): (f64, f64)) -> bool {
        self.from_share < if self.is_surfer { surfers } else { swimmers }
    }
}

fn goes(render: &mut dyn RenderPort, square: &mut Square) {
    if let Some((_, instance)) = square.drawn.take() {
        let _ = render.despawn_instance(instance);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::{Dents, ReplicatedEntity};

    /// A sea floor that rises the way the breakers run, one metre in forty, and is at the sea's
    /// level at 34 degrees north, 118.5 west.
    fn shore(latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
        let from = Geodetic::from_degrees(34.0, -118.5, 0.0);
        let (east_m, north_m) = apart_m(from, Geodetic::new(latitude_rad, longitude_rad, 0.0));
        let (along_m, _) = SurfRules::default().along_across_m(east_m, north_m);
        Some(along_m / 40.0)
    }

    const FINE: BeachDay = BeachDay {
        hour: 13.0,
        day: 2,
        air_c: 27.0,
        rain_mm_h: 0.0,
        wind_m_s: 3.0,
        flood_m: 0.0,
    };

    fn at(along_m: f64, across_m: f64) -> Geodetic {
        let (east_m, north_m) = SurfRules::default().place_m(along_m, across_m);
        beside(Geodetic::from_degrees(34.0, -118.5, 0.0), east_m, north_m)
    }

    /// Breakers side by side with their crests so far along the way they run.
    fn breakers(along_m: f64) -> Snapshot {
        let surf = SurfRules::default();
        let face_m = surf.face_m(-along_m / 40.0);
        let one = |number: u32| {
            let mut place = at(along_m, (f64::from(number) - 3.0) * 50.0);
            place.height_m = face_m * 0.5;
            ReplicatedEntity {
                id: NetId(u64::from(number) + 7),
                transform: placed(place, surf.toward_deg.to_radians()),
                appearance: Appearance::Figure {
                    kind: StandIn::Breaker,
                    size: Vec3::new(70.0, face_m as f32, 9.0),
                    color: [0.0; 4],
                    ground_drop: 0.0,
                    dents: Dents::NONE,
                },
                guise: None,
            }
        };
        Snapshot {
            entities: (0..7).map(one).collect(),
            ..Snapshot::default()
        }
    }

    fn look(
        (ports, swimmers): (&mut ClientPorts, &mut Swimmers),
        day: BeachDay,
        snapshot: &Snapshot,
        seconds: f64,
    ) {
        let sea = SeaDesc {
            seconds,
            swell_m: 0.5,
            ..SeaDesc::default()
        };
        let surf = SurfRules::default();
        let water = Water {
            sea: &sea,
            level_m: 0.0,
            surf: &surf,
        };
        let eye = Geodetic {
            height_m: 2.0,
            ..at(-50.0, 0.0)
        };
        swimmers.update(ports, snapshot, eye.to_ecef(), (day, water), None, &shore);
    }

    fn there(day: BeachDay) -> (usize, usize) {
        let (mut ports, mut swimmers) = (ClientPorts::null(), Swimmers::default());
        for frame in 0..120 {
            let seconds = 100.0 + f64::from(frame) / 30.0;
            let looks = swimmers.meshes.len();
            look(
                (&mut ports, &mut swimmers),
                day,
                &Snapshot::default(),
                seconds,
            );
            // However many come into sight, a frame makes few bodies.
            assert!(swimmers.meshes.len() <= looks + LOOKS_MADE);
        }
        swimmers.count()
    }

    #[test]
    fn people_swim_on_fine_days_and_surfers_come_on_cold_ones_too() {
        let (all, surfers) = there(FINE);
        assert!((12..90).contains(&all), "{all}");
        assert!((3..30).contains(&surfers), "{surfers}");
        assert_eq!(there(FINE), (all, surfers), "the same for whoever looks");
        let cold = there(BeachDay {
            air_c: 13.0,
            ..FINE
        });
        assert!(cold.0 == cold.1 && cold.1 > 0, "{cold:?}");
        let night = BeachDay { hour: 23.0, ..FINE };
        let flood = BeachDay {
            flood_m: 1.5,
            ..FINE
        };
        assert_eq!((there(night), there(flood)), ((0, 0), (0, 0)));
    }

    #[test]
    fn surfers_ride_a_wave_in_and_paddle_out_again() {
        let (mut ports, mut swimmers) = (ClientPorts::null(), Swimmers::default());
        let mut most = 0;
        let mut deepest_m = f64::NEG_INFINITY;
        for frame in 0..4_800 {
            let seconds = 100.0 + f64::from(frame) / 30.0;
            // One breaker after another, from deep water to the sand.
            let along_m = -190.0 + (seconds * 5.0).rem_euclid(185.0);
            look(
                (&mut ports, &mut swimmers),
                FINE,
                &breakers(along_m),
                seconds,
            );
            most = most.max(swimmers.riding());
            for square in swimmers.squares.values() {
                if let (Surf::Rides(..), Some(person)) = (square.surf, square.person) {
                    assert!(person.is_surfer);
                }
                if let Surf::Paddles(at) = square.surf {
                    deepest_m = deepest_m.max(-shore(at.latitude_rad, at.longitude_rad).unwrap());
                }
            }
        }
        assert!(most >= 1);
        assert!(deepest_m > 0.5, "{deepest_m}");
    }

    #[test]
    fn nobody_floats_over_the_water_or_hangs_under_it() {
        for (who, tall_m) in TALL_M.iter().enumerate() {
            for does in [Does::Treads, Does::Swims, Does::Waits, Does::Paddles] {
                let mesh = mesh_of((does, who, 0, true));
                let water_m = AFLOAT_M * tall_m / 1.8;
                let highest = mesh.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
                let over_m = highest - water_m;
                let (least, most) = match does {
                    Does::Waits => (0.7, 1.1),
                    Does::Treads => (0.1, 0.5),
                    _ => (0.02, 0.75),
                };
                assert!((least..most).contains(&over_m), "{does:?} {over_m}");
            }
        }
    }

    #[test]
    fn they_are_heard_as_they_swim_and_ride() {
        let person = Person {
            at: at(-60.0, 0.0),
            seed: 1,
            is_surfer: true,
            from_share: 0.0,
        };
        let look = |does: Does, step: u64| (does, 0, step, true);
        let (waits, rides) = (Surf::Waits, Surf::Rides(NetId(3), 0.0));
        let heard = |was: (Surf, Look), now: (Surf, Look)| {
            person.heard((was.0, Some(was.1)), now, (10.0, 10.1))
        };
        let sits = (waits, look(Does::Waits, 0));
        let stands = (rides, look(Does::Rides, 0));
        assert_eq!(heard(sits, stands), Some(Recipe::Whoops));
        assert_eq!(heard(stands, stands), None);
        assert_eq!(heard(stands, sits), Some(Recipe::Splash));
        let swims = |step: u64| (waits, look(Does::Swims, step));
        let strokes = (0..STEPS)
            .filter(|step| heard(swims(*step), swims((*step + 1) % STEPS)) == Some(Recipe::Stroke));
        assert_eq!(strokes.count(), 2, "one for each arm");
    }
}
