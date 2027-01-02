//! A large race through the streets, which are closed to vehicles for a morning.
//!
//! On one Sunday in a few weeks barriers stand where other streets come in, and hundreds run
//! along the street and back on its other side, the fast ones first and those who walk last. Who
//! is where follows from the time alone. Only those near players are there as figures. A player
//! may join at the line, is clocked, and is told their place at the end.

use super::occasions::parade::Loop;
use super::occasions::{APPEAR_WITHIN_M, Figure, VANISH_BEYOND_M, from_there, nearest_m};
use super::town::festive::Route;
use super::town::market::{is_by_tree, solid_of};
use super::town::race::{clock_text, place_text};
use super::{PlayServer, Player};
use crate::race_arch_mesh::arch_solids;
use crate::{ServerContext, spawn_replicated};
use ow_agents::{StreetRaceRules, StreetRaceTimes};
use ow_entity::{Entity, World};
use ow_geo::Geodetic;
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape, StandIn};
use ow_sound::{Noise, NoiseKind};
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// How often it is looked who and what is near players, in ticks.
const LOOK_EVERY_TICKS: u64 = 20;
/// How far along the street from its first end the line is, in metres, and the most of the street
/// that may be before it, as a share.
const LINE_AT_M: f64 = 55.0;
const LINE_AT_SHARE: f64 = 0.25;
/// How far from the middle of the street the middle of the runners is on either side of it, and
/// how far from that they keep at most, in metres.
const LANE_M: f64 = 2.9;
const ASIDE_M: f64 = 1.9;
/// How near runners are to be to a player to be shown, and how far off they are no more, in
/// metres.
const RUNNERS_WITHIN_M: f64 = 125.0;
const RUNNERS_BEYOND_M: f64 = 145.0;
/// How fast those walk who are home, in metres per second.
const COOLS_DOWN_M_S: f64 = 1.3;
/// The arch over the line: how high and deep it is, in metres, and how much wider than the two
/// ways of the runners.
const ARCH_HIGH_M: f32 = 5.0;
const ARCH_DEEP_M: f32 = 1.1;
const ARCH_WIDER_M: f64 = 2.6;
/// How far on the arch may stand from where it is meant to, where trees are in the way, and how
/// far trees have to be from it, in metres.
const ARCH_ON_M: [f64; 5] = [0.0, 5.0, -5.0, 10.0, -10.0];
const CLEAR_OF_TREES_M: f64 = 1.0;
/// How near the line a player has to be to start, in metres along the street.
const AT_LINE_M: f64 = 5.0;
/// How near the far end of the street a player has to come before they turn, in metres.
const TURNS_WITHIN_M: f64 = 9.0;
/// How many metres along the street there is one table with water.
const TABLE_EVERY_M: f64 = 380.0;
/// Those who watch: how far apart they are along each side and how far outside the kerb they
/// stand, in metres, and the share of the places taken near the line and elsewhere.
const WATCHERS_EVERY_M: f64 = 2.4;
const WATCHERS_ASIDE_M: f64 = 0.9;
const TAKEN_AT_LINE: f64 = 0.7;
const TAKEN_ELSEWHERE: f64 = 0.16;
const LINE_REACHES_M: f64 = 45.0;
/// The shares of them who film, and who jump about.
const FILMS: f64 = 0.15;
const CHEERS: f64 = 0.3;
/// How near to one another two barriers stand at least, in metres.
const BARRIERS_APART_M: f64 = 2.3;
/// How near a closed street a driver is told of it, in metres, and how seldom, in seconds.
const TOLD_WITHIN_M: f64 = 45.0;
const TOLD_EVERY_S: f64 = 120.0;
/// How long what is said is shown, in seconds.
const TOLD_FOR_S: f64 = 8.0;
/// A player who takes longer than this is no longer waited for, in seconds.
const WAITED_FOR_S: f64 = 5_400.0;
/// How often people call out at the line, in seconds.
const CHEER_EVERY_S: f64 = 14.0;
/// The same for the voice from the loudspeakers, in seconds.
const SPEAKS_EVERY_S: f64 = 23.0;
/// Of so many runners one takes a cup of water off each table, and how long it takes to hang a
/// medal round a neck, in ticks.
const THIRSTY_ONE_IN: i64 = 3;
const MEDAL_TICKS: u64 = 75;
/// The share of a race that has set out while the clock stands still.
const STILL_SHARE: f64 = 0.35;
/// The first number under which streets are closed, and how many numbers each street has.
const CLOSED_FROM: u64 = 0x5354_5245_4554_0000;
const CLOSED_EACH: u64 = 0x1_0000;
/// Mixed into a runner's number for where they run and what they wear, and into that of a place
/// beside the street for who is there.
const RUNNER_SALT: u64 = 0x7275_6E6E_6572;
const WATCHER_SALT: u64 = 0x7761_7463_6865;

/// The colours of the shirts, linear.
const SHIRTS: [[f32; 4]; 6] = [
    [0.85, 0.24, 0.03, 1.0],
    [0.02, 0.3, 0.55, 1.0],
    [0.75, 0.68, 0.05, 1.0],
    [0.1, 0.45, 0.16, 1.0],
    [0.7, 0.7, 0.7, 1.0],
    [0.55, 0.05, 0.25, 1.0],
];
const CLOTHES: [[f32; 4]; 5] = [
    [0.45, 0.45, 0.48, 1.0],
    [0.12, 0.2, 0.38, 1.0],
    [0.5, 0.14, 0.14, 1.0],
    [0.3, 0.36, 0.2, 1.0],
    [0.62, 0.58, 0.5, 1.0],
];
const ARCH_CLOTH: [f32; 4] = [0.5, 0.03, 0.05, 1.0];
const BARRIER_COLOR: [f32; 4] = [0.8, 0.28, 0.04, 1.0];
const TABLE_COLOR: [f32; 4] = [0.75, 0.75, 0.72, 1.0];
const WATER_COLOR: [f32; 4] = [0.42, 0.62, 0.75, 1.0];

/// A street that a large race can be held in.
#[derive(Debug, Clone, PartialEq)]
pub struct StreetCourse {
    /// What the street is called.
    pub name: String,
    /// The middle of the street from end to end. Heights do not matter.
    pub middle: Vec<Geodetic>,
    /// How far from there its kerbs are, in metres.
    pub half_wide_m: f64,
}

/// What there is of such a race in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StreetRaceWatch {
    /// Whether streets are closed for one now.
    pub is_on: bool,
    /// Where the line is, where the turn is, and how long the race is, in metres.
    pub line: Option<Geodetic>,
    /// See [`StreetRaceWatch::line`].
    pub turn: Option<Geodetic>,
    /// See [`StreetRaceWatch::line`].
    pub long_m: f64,
    /// Where those are who run or wait to, near players.
    pub runners: Vec<Geodetic>,
    /// How many stand and watch near players.
    pub watching: usize,
    /// Where barriers stand near players.
    pub barriers: Vec<Geodetic>,
    /// Where there are tables with water near players.
    pub tables: Vec<Geodetic>,
    /// How many times a player has started and finished.
    pub started: u32,
    /// See [`StreetRaceWatch::started`].
    pub finished: u32,
}

/// Something that stands there: where, what there is to see, and what one runs into.
struct Stands {
    at: Geodetic,
    entities: Vec<Entity>,
    solid: Option<BodyId>,
    is_table: bool,
    is_barrier: bool,
}

/// A place where something may stand while the streets are closed.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Put {
    Arch,
    Barrier,
    Marshal,
    Table,
    Watcher(u64),
}

/// A street while it is closed.
struct Closed {
    route: Loop,
    /// How far along the street the line is, in metres.
    line_m: f64,
    half_wide_m: f64,
    /// In how many places it is closed.
    places: u64,
    /// What may stand there, where and facing which way, and whether it does.
    puts: Vec<(Put, Geodetic, f64, Option<Stands>)>,
    /// How many tiles of lanes there were when barriers were last looked for.
    tiles: usize,
    runners: BTreeMap<i64, Figure>,
    cheers_in_s: f64,
    /// How long it is until the voice at the line speaks again, in seconds.
    speaks_in_s: f64,
    /// Whether the first had set out when it was last looked.
    has_begun: bool,
}

impl Closed {
    /// How far it is from the line to the turn and back, in metres.
    fn long_m(&self) -> f64 {
        2.0 * (self.route.long_m() - self.line_m) + PI * LANE_M
    }

    /// How far somebody has run from the line who passes a table with water, on the way out and on
    /// the way back, in metres.
    fn cups_m(&self) -> Vec<f64> {
        let round_m = 2.0 * self.route.long_m() + PI * LANE_M;
        tables_m(self.route.long_m())
            .flat_map(|at_m| [at_m - self.line_m, round_m - at_m - self.line_m])
            .collect()
    }

    /// Where somebody is who has run so far from the line, in metres, below 0 before it, and so
    /// far to the right of the middle of the runners.
    fn place(&self, gone_m: f64, aside_m: f64) -> (Geodetic, f64) {
        let (at, way_rad) = self.route.place(self.line_m + gone_m, aside_m);
        (self.route.world(at), way_rad)
    }
}

/// A player in such a race, or one who has been in one.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Entrant {
    course: usize,
    day: i64,
    clock_s: Option<f64>,
    has_turned: bool,
    off_s: f64,
}

/// The large races of a session.
#[derive(Default)]
pub(super) struct StreetRaces {
    pub(super) rules: StreetRaceRules,
    courses: Vec<StreetCourse>,
    now: Vec<Closed>,
    ticks: u64,
    entrants: BTreeMap<PeerId, Entrant>,
    told_s: BTreeMap<PeerId, f64>,
    watch: StreetRaceWatch,
}

impl StreetRaces {
    pub(super) fn new(rules: StreetRaceRules, courses: Vec<StreetCourse>) -> Self {
        Self {
            rules,
            courses,
            ..Self::default()
        }
    }

    /// Whether there is a street for one.
    pub(super) fn has_courses(&self) -> bool {
        !self.courses.is_empty()
    }

    /// Where there are tables with water.
    pub(super) fn tables(&self) -> impl Iterator<Item = Geodetic> + '_ {
        let puts = self.now.iter().flat_map(|closed| &closed.puts);
        puts.filter_map(|put| put.3.as_ref())
            .filter(|stands| stands.is_table)
            .map(|stands| stands.at)
    }
}

/// How far somebody has run who set out so long ago, in seconds, below 0 before they do, at a
/// pace in metres per second, or nothing once they are gone: how far from the line, in metres.
fn gone_m(
    rules: &StreetRaceRules,
    since_s: f64,
    pace_m_s: f64,
    (long_m, before_m): (f64, f64),
) -> Option<f64> {
    if since_s < 0.0 {
        let back_m = -since_s * rules.waits_m_s.max(0.05);
        return (back_m < before_m).then_some(-back_m - 1.0);
    }
    let run_m = since_s * pace_m_s - 1.0;
    if run_m <= long_m {
        return Some(run_m);
    }
    let on_m = (since_s - (long_m + 1.0) / pace_m_s) * COOLS_DOWN_M_S;
    (on_m < before_m).then_some(long_m + on_m)
}

impl Stands {
    fn clear(self, physics: &mut dyn PhysicsPort, world: &mut World) {
        for entity in self.entities {
            world.despawn(entity);
        }
        if let Some(body) = self.solid {
            let _ = physics.remove_body(body);
        }
    }
}

impl PlayServer {
    /// How many hours of the day go by in a second of play.
    fn hours_a_second(&self) -> f64 {
        if self.time_rules.fixed_hour >= 0.0 {
            0.0
        } else {
            self.time_rules.speed.max(0.0) / 3_600.0
        }
    }

    /// When those of the race of this morning set out.
    fn street_race_times(&self, seconds: f64) -> StreetRaceTimes {
        let hour = self.local_hours(seconds).rem_euclid(24.0);
        let rules = &self.street_race.rules;
        rules.times(hour, seconds, self.hours_a_second())
    }

    /// One tick of the races through the streets.
    pub(super) fn step_street_race(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if !self.street_race.has_courses() {
            return;
        }
        self.street_race.ticks += 1;
        let seconds = context.clock.simulated_seconds();
        if self.street_race.ticks % LOOK_EVERY_TICKS == 1 {
            self.look_at_street_race(seconds, context);
        }
        if !self.street_race.now.is_empty() {
            self.runners_go_on(dt, seconds, context);
            self.tell_of_closed_streets(seconds);
        }
        self.players_run_on(dt, seconds, context);
        context
            .world
            .insert_resource(self.street_race.watch.clone());
    }

    /// Closes the streets and opens them again, and puts out what is near players.
    fn look_at_street_race(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        let hours = self.local_hours(seconds);
        let phase = self
            .street_race
            .rules
            .phase(hours, self.weather.outdoor_share());
        if phase.is_none() {
            self.open_race_streets(context);
            return;
        }
        if self.street_race.now.is_empty() {
            self.close_race_streets(context);
        }
        let mut now = std::mem::take(&mut self.street_race.now);
        for closed in &mut now {
            self.find_barriers(closed);
            self.set_race_things(closed, context);
            self.choose_runners(closed, seconds, context);
        }
        self.street_race.now = now;
        self.note_street_race();
    }

    fn note_street_race(&mut self) {
        let race = &mut self.street_race;
        let puts = || race.now.iter().flat_map(|closed| &closed.puts);
        let up = || puts().filter_map(|put| Some((put.0, put.3.as_ref()?)));
        let is_watcher = |put: &Put| matches!(put, Put::Watcher(_));
        race.watch.is_on = !race.now.is_empty();
        race.watch.watching = up().filter(|(put, _)| is_watcher(put)).count();
        let barriers = up().filter(|(_, stands)| stands.is_barrier);
        race.watch.barriers = barriers.map(|(_, stands)| stands.at).collect();
        let tables = up().filter(|(_, stands)| stands.is_table);
        race.watch.tables = tables.map(|(_, stands)| stands.at).collect();
        let first = race.now.first();
        race.watch.line = first.map(|closed| closed.place(0.0, -LANE_M).0);
        race.watch.turn = first.map(|closed| {
            let (at, _) = closed.route.middle(closed.route.long_m());
            closed.route.world(at)
        });
        race.watch.long_m = first.map_or(0.0, Closed::long_m);
    }

    fn open_race_streets(&mut self, context: &mut ServerContext<'_>) {
        for (number, closed) in (0_u64..).zip(std::mem::take(&mut self.street_race.now)) {
            let number = CLOSED_FROM + number * CLOSED_EACH;
            self.traffic.open_street(number, closed.places);
            for (_, _, _, stands) in closed.puts {
                if let Some(stands) = stands {
                    stands.clear(context.ports.physics.as_mut(), context.world);
                }
            }
            for figure in closed.runners.into_values() {
                context.world.despawn(figure.entity);
            }
            if self.street_race.now.is_empty() {
                self.note_street_race();
                self.street_race.watch.runners.clear();
            }
        }
    }

    fn close_race_streets(&mut self, context: &mut ServerContext<'_>) {
        let rules = self.street_race.rules;
        let stops_m = self.cordons.rules.stops_before_m.max(0.0);
        for (number, course) in (0_u64..).zip(self.street_race.courses.clone()) {
            let route = Route {
                middle: course.middle.clone(),
                lane_m: LANE_M,
                is_clear: true,
            };
            let Some(route) = Loop::new(&route) else {
                continue;
            };
            let long_m = route.long_m();
            let radius_m = course.half_wide_m.max(LANE_M) + rules.beyond_kerb_m.max(0.0);
            let places = (long_m / radius_m).ceil().max(1.0) as u64;
            let along = (0..=places).map(|place| {
                let (at, _) = route.middle(long_m * place as f64 / places as f64);
                route.world(at)
            });
            let number = CLOSED_FROM + number * CLOSED_EACH;
            self.traffic
                .close_street(number, along, (radius_m, stops_m));
            let line_m = LINE_AT_M.min(long_m * LINE_AT_SHARE);
            let mut closed = Closed {
                route,
                line_m,
                half_wide_m: course.half_wide_m,
                places: places + 1,
                puts: Vec::new(),
                tiles: 0,
                runners: BTreeMap::new(),
                cheers_in_s: 0.0,
                speaks_in_s: 0.0,
                has_begun: true,
            };
            closed.puts = places_beside(&closed);
            let what = format!("{} is closed for a race, which starts", course.name);
            Self::log_occasion(&what, closed.place(0.0, -LANE_M).0, context);
            self.street_race.now.push(closed);
        }
    }

    /// Finds where barriers stand, once the streets that lead there are known.
    fn find_barriers(&self, closed: &mut Closed) {
        let tiles = self.traffic.lane_tiles();
        if closed.tiles == tiles {
            return;
        }
        closed.tiles = tiles;
        let within_m = closed.half_wide_m + self.street_race.rules.beyond_kerb_m.max(0.0);
        let route = &closed.route;
        let is_closed = |at: DVec3| {
            let (off_m, _) = route.nearest(Geodetic::from_ecef(at));
            off_m < within_m
        };
        for (at, out_rad) in self.traffic.mouths(is_closed) {
            let here = at.to_ecef();
            let is_new = closed.puts.iter().all(|(put, other, ..)| {
                *put != Put::Barrier || other.to_ecef().distance(here) > BARRIERS_APART_M
            });
            if is_new {
                closed.puts.push((Put::Barrier, at, out_rad, None));
                // Somebody stands beside the first of each street and lets nobody through.
                let has_marshal = closed.puts.iter().any(|(put, other, ..)| {
                    *put == Put::Marshal && other.to_ecef().distance(here) < 14.0
                });
                if !has_marshal {
                    let by = from_there(at, out_rad, (1.7, -0.6));
                    closed.puts.push((Put::Marshal, by, out_rad, None));
                }
            }
        }
    }

    /// Puts out what is near players and takes away what is not.
    fn set_race_things(&self, closed: &mut Closed, context: &mut ServerContext<'_>) {
        let players = self.watchers();
        let half_wide_m = closed.half_wide_m;
        for (put, at, faces_rad, stands) in &mut closed.puts {
            let away_m = nearest_m(&players, self.standing(*at).unwrap_or(*at).to_ecef());
            if stands.is_some() {
                if away_m > VANISH_BEYOND_M
                    && let Some(stands) = stands.take()
                {
                    stands.clear(context.ports.physics.as_mut(), context.world);
                }
                continue;
            }
            if away_m < APPEAR_WITHIN_M && !Self::is_ceded(&self.ceded, at.to_ecef()) {
                *stands = self.race_thing(*put, (*at, *faces_rad), half_wide_m, context);
            }
        }
    }

    /// A place on the ground there, if that has arrived.
    fn standing(&self, at: Geodetic) -> Option<Geodetic> {
        let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
        let height_m = self
            .ground
            .surface_m(at.latitude_rad, at.longitude_rad, ground_m)?;
        Some(Geodetic { height_m, ..at })
    }

    fn race_thing(
        &self,
        put: Put,
        (at, faces_rad): (Geodetic, f64),
        half_wide_m: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Stands> {
        let person = self.person_size();
        let physics = context.ports.physics.as_mut();
        let world = &mut *context.world;
        let mut stands = Stands {
            at: self.standing(at)?,
            entities: Vec::new(),
            solid: None,
            is_table: false,
            is_barrier: false,
        };
        let solid = match put {
            Put::Arch => {
                let wide_m = (2.0 * (LANE_M + ASIDE_M) + ARCH_WIDER_M).min(half_wide_m * 2.0);
                let size = Vec3::new(wide_m as f32, ARCH_HIGH_M, ARCH_DEEP_M);
                // Where no tree is in the way of a leg.
                let found = ARCH_ON_M.into_iter().find_map(|on_m| {
                    let at = self.standing(from_there(at, faces_rad, (0.0, on_m)))?;
                    let is_free = [-0.5, 0.5].into_iter().all(|side| {
                        let leg = from_there(at, faces_rad, (side * wide_m, 0.0));
                        !is_by_tree(&self.ground, leg, CLEAR_OF_TREES_M)
                    });
                    is_free.then_some(at)
                });
                stands.at = found.unwrap_or(stands.at);
                let look = (StandIn::RaceArch, size, ARCH_CLOTH);
                let arch = Figure::new(world, look, (stands.at, faces_rad));
                stands.entities.push(arch.entity);
                arch_solids(size).to_vec()
            }
            Put::Marshal => {
                let look = (StandIn::Directing, person, BARRIER_COLOR);
                let marshal = Figure::new(world, look, (stands.at, faces_rad));
                stands.entities.push(marshal.entity);
                Vec::new()
            }
            Put::Watcher(number) => {
                let has_room = !is_by_tree(&self.ground, stands.at, CLEAR_OF_TREES_M * 0.8)
                    && self.is_clear_of_buildings(stands.at, 0.6);
                if !has_room {
                    return None;
                }
                let mut rng = SeededRng::new(number).fork(WATCHER_SALT);
                let kind = match rng.next_f64() {
                    share if share < FILMS => StandIn::Filming,
                    share if share < FILMS + CHEERS => StandIn::Dancing,
                    _ => StandIn::Person,
                };
                let look = (kind, person, CLOTHES[rng.index(CLOTHES.len())]);
                let watcher = Figure::new(world, look, (stands.at, faces_rad));
                stands.entities.push(watcher.entity);
                Vec::new()
            }
            Put::Barrier => {
                stands.is_barrier = true;
                let barrier = (Prop::RoadBarrier, BARRIER_COLOR, 0.0, 0.0);
                let (entity, size) = prop_there(world, (stands.at, faces_rad), barrier);
                stands.entities.push(entity);
                vec![(Vec3::Y * (size.y * 0.5), size)]
            }
            Put::Table => {
                if is_by_tree(&self.ground, stands.at, CLEAR_OF_TREES_M + 0.5) {
                    return None;
                }
                stands.is_table = true;
                let table = (Prop::StallTable, TABLE_COLOR, 0.0, 0.0);
                let (entity, size) = prop_there(world, (stands.at, faces_rad), table);
                stands.entities.push(entity);
                for aside_m in [-0.9, -0.5, -0.1, 0.3, 0.7] {
                    let cups = (Prop::CupStack, WATER_COLOR, aside_m, size.y);
                    let (entity, _) = prop_there(world, (stands.at, faces_rad), cups);
                    stands.entities.push(entity);
                }
                vec![(Vec3::Y * (size.y * 0.5), size)]
            }
        };
        if !solid.is_empty() {
            stands.solid = solid_of(physics, stands.at, faces_rad, &solid);
        }
        Some(stands)
    }

    /// The share of the race that has set out when somebody does, from 0 to 1.
    fn share_at(times: StreetRaceTimes, at_s: f64) -> f64 {
        let long_s = times.last_s - times.first_s;
        if long_s.is_finite() {
            ((at_s - times.first_s) / long_s.max(1e-3)).clamp(0.0, 1.0)
        } else {
            STILL_SHARE
        }
    }

    /// Finds who runs near players: those who come near are put there, and those who are far
    /// off are taken away.
    fn choose_runners(&self, closed: &mut Closed, seconds: f64, context: &mut ServerContext<'_>) {
        let rules = self.street_race.rules;
        let times = self.street_race_times(seconds);
        let players = self.watchers();
        let long = (closed.long_m(), closed.line_m);
        let person = self.person_size();
        // Whoever set out longer ago than this is gone.
        let home_s = long.0 / rules.slowest_m_s.max(0.3) + long.1 / COOLS_DOWN_M_S;
        let waits_s = long.1 / rules.waits_m_s.max(0.05);
        let first = ((seconds - home_s).max(times.first_s) / rules.gap_s()).ceil() as i64;
        let last = ((seconds + waits_s).min(times.last_s) / rules.gap_s()).floor() as i64;
        let most = rules.shown.clamp(0.0, 400.0) as usize;
        let mut near = Vec::new();
        for who in first..=last {
            let at_s = rules.sets_out_s(who);
            let pace = rules.pace_m_s(who, Self::share_at(times, at_s));
            let Some(gone_m) = gone_m(&rules, seconds - at_s, pace, long) else {
                continue;
            };
            let (at, heading_rad) = closed.place(gone_m, aside_m(who));
            let Some(at) = self.standing(at) else {
                continue;
            };
            let away_m = nearest_m(&players, at.to_ecef());
            let is_there = closed.runners.contains_key(&who);
            let within_m = if is_there {
                RUNNERS_BEYOND_M
            } else {
                RUNNERS_WITHIN_M
            };
            if away_m < within_m && !Self::is_ceded(&self.ceded, at.to_ecef()) {
                near.push((who, at, heading_rad, away_m));
            }
        }
        near.sort_by(|a, b| a.3.total_cmp(&b.3));
        near.truncate(most);
        closed.runners.retain(|who, figure| {
            let stays = near.iter().any(|one| one.0 == *who);
            if !stays {
                context.world.despawn(figure.entity);
            }
            stays
        });
        for (who, at, heading_rad, _) in near {
            closed.runners.entry(who).or_insert_with(|| {
                let shirt = SeededRng::new(who.unsigned_abs())
                    .fork(RUNNER_SALT)
                    .index(SHIRTS.len());
                let look = (StandIn::Person, person, SHIRTS[shirt]);
                Figure::new(context.world, look, (at, heading_rad))
            });
        }
    }

    /// Moves those who run near players on, and has people call out at the line.
    fn runners_go_on(&mut self, dt: f64, seconds: f64, context: &mut ServerContext<'_>) {
        let rules = self.street_race.rules;
        let times = self.street_race_times(seconds);
        let mut places = Vec::new();
        for closed in &mut self.street_race.now {
            let long = (closed.long_m(), closed.line_m);
            let mut runners = std::mem::take(&mut closed.runners);
            let cups_m = closed.cups_m();
            let is_near = !closed.runners.is_empty() || !runners.is_empty();
            runners.retain(|who, figure| {
                let at_s = rules.sets_out_s(*who);
                let pace = rules.pace_m_s(*who, Self::share_at(times, at_s));
                let Some(in_m) = gone_m(&rules, seconds - at_s, pace, long) else {
                    context.world.despawn(figure.entity);
                    return false;
                };
                let (at, heading_rad) = closed.place(in_m, aside_m(*who));
                figure.goes(at, heading_rad, &self.ground, context.world);
                places.push(figure.place);
                let Some(was_m) = gone_m(&rules, seconds - dt - at_s, pace, long) else {
                    return true;
                };
                let has_passed = |mark_m: &f64| (was_m..in_m).contains(mark_m);
                let feet = figure.place.to_ecef();
                // The mat at the line reads whoever sets out or comes home.
                if [0.0, long.0].iter().any(has_passed) {
                    self.noise.make(NoiseKind::MatBeeps, feet, 0.0);
                }
                let is_thirsty = who.rem_euclid(THIRSTY_ONE_IN) == 0;
                if is_thirsty && cups_m.iter().any(has_passed) {
                    self.noise.make(NoiseKind::CupTaken, feet, 0.0);
                }
                true
            });
            closed.runners = runners;
            let has_begun = times.first_s <= seconds;
            let line = closed.place(0.0, -LANE_M).0.to_ecef();
            closed.speaks_in_s -= dt;
            if is_near && closed.speaks_in_s <= 0.0 {
                closed.speaks_in_s = SPEAKS_EVERY_S;
                self.noise.make(NoiseKind::RaceVoice, line, 0.0);
            }
            if has_begun && !closed.has_begun {
                self.noise.make(NoiseKind::AirHorn, line, 0.0);
                closed.cheers_in_s = 0.0;
            }
            closed.has_begun = has_begun;
            closed.cheers_in_s -= dt;
            if has_begun && closed.cheers_in_s <= 0.0 {
                closed.cheers_in_s = CHEER_EVERY_S;
                self.noise.make(NoiseKind::Cheer, line, 0.0);
            }
        }
        self.street_race.watch.runners = places;
    }

    /// Tells drivers who come near a closed street why it is.
    fn tell_of_closed_streets(&mut self, seconds: f64) {
        let race = &mut self.street_race;
        race.told_s
            .retain(|_, told_s| seconds - *told_s < TOLD_EVERY_S);
        for (peer, player) in &mut self.players {
            if player.driving.is_none() || race.told_s.contains_key(peer) {
                continue;
            }
            let is_near = race
                .now
                .iter()
                .any(|closed| closed.route.nearest(player.place).0 < TOLD_WITHIN_M);
            if is_near {
                race.told_s.insert(*peer, seconds);
                let said = "This street is closed to cars this morning, for a race.";
                player.said = Some((said.to_owned(), seconds + TOLD_FOR_S));
            }
        }
    }

    /// The race whose line a player stands at who could run it, if they do.
    fn street_race_to_join(&self, peer: PeerId, player: &Player, day: i64) -> Option<usize> {
        if !Self::is_on_own_feet(player) {
            return None;
        }
        let entrant = self.street_race.entrants.get(&peer);
        if entrant.is_some_and(|entrant| entrant.clock_s.is_some() || entrant.day == day) {
            return None;
        }
        self.street_race.now.iter().position(|closed| {
            let (off_m, along_m) = closed.route.nearest(player.place);
            off_m < closed.half_wide_m && (along_m - closed.line_m).abs() < AT_LINE_M
        })
    }

    /// What a player in such a race, or at its line, is told.
    pub(super) fn street_race_prompt(
        &self,
        peer: PeerId,
        player: &Player,
        seconds: f64,
    ) -> Option<String> {
        let race = &self.street_race;
        if race.now.is_empty() {
            return None;
        }
        if let Some(entrant) = race.entrants.get(&peer)
            && let Some(clock_s) = entrant.clock_s
        {
            let closed = race.now.get(entrant.course)?;
            let (_, along_m) = closed.route.nearest(player.place);
            let clock = clock_text(clock_s);
            return Some(if entrant.has_turned {
                let left_m = (along_m - closed.line_m).max(0.0);
                format!("Race {clock}. {left_m:.0} m to the finish")
            } else {
                let left_m = (closed.route.long_m() - along_m).max(0.0);
                format!("Race {clock}. {left_m:.0} m down the street to the turn")
            });
        }
        let times = self.street_race_times(seconds);
        let closed =
            race.now
                .get(self.street_race_to_join(peer, player, self.film_day(seconds))?)?;
        if seconds < times.first_s {
            let hour = self.local_hours(seconds).rem_euclid(24.0);
            let minutes = ((race.rules.from_hour - hour) * 60.0).ceil().max(1.0);
            return Some(if minutes < 2.0 {
                "The race starts in 1 minute".to_owned()
            } else {
                format!("The race starts in {minutes:.0} minutes")
            });
        }
        if seconds > times.last_s {
            return None;
        }
        let pay = money_text(race.rules.result(0, 1.0, 0.0).cents);
        let long_m = closed.long_m();
        Some(format!(
            "Press E to run the street race, {long_m:.0} m. The first gets {pay}"
        ))
    }

    /// The use key at the line of such a race. Returns whether it was for that.
    pub(super) fn use_street_race(&mut self, peer: PeerId, seconds: f64) -> bool {
        let times = self.street_race_times(seconds);
        if !(times.first_s..=times.last_s).contains(&seconds) {
            return false;
        }
        let day = self.film_day(seconds);
        let joins = self
            .players
            .get(&peer)
            .and_then(|player| self.street_race_to_join(peer, player, day));
        let Some(course) = joins else {
            return false;
        };
        let entrant = Entrant {
            course,
            day,
            clock_s: Some(0.0),
            has_turned: false,
            off_s: 0.0,
        };
        self.street_race.entrants.insert(peer, entrant);
        self.street_race.watch.started += 1;
        if let Some(player) = self.players.get_mut(&peer) {
            let feet = player.place.to_ecef();
            self.noise.make(NoiseKind::MatBeeps, feet, 0.0);
            let said = "Go! Down the street to the turn, and back on the other side.";
            player.said = Some((said.to_owned(), seconds + TOLD_FOR_S));
        }
        true
    }

    /// One tick of the players who run.
    fn players_run_on(&mut self, dt: f64, seconds: f64, context: &mut ServerContext<'_>) {
        let rules = self.street_race.rules;
        let race = &mut self.street_race;
        race.entrants
            .retain(|peer, _| self.players.contains_key(peer));
        for (peer, entrant) in &mut race.entrants {
            let (Some(clock_s), Some(player)) = (entrant.clock_s, self.players.get_mut(peer))
            else {
                continue;
            };
            let clock_s = clock_s + dt;
            entrant.clock_s = Some(clock_s);
            let Some(closed) = race.now.get(entrant.course) else {
                entrant.clock_s = None;
                let said = "The race is over, and the streets are open again.";
                player.said = Some((said.to_owned(), seconds + TOLD_FOR_S));
                continue;
            };
            let (off_m, along_m) = closed.route.nearest(player.place);
            let is_off = off_m > rules.off_street_m;
            entrant.off_s = if is_off { entrant.off_s + dt } else { 0.0 };
            let is_out = !Self::is_on_own_feet(player)
                || entrant.off_s > rules.off_for_s
                || clock_s > WAITED_FOR_S;
            let said = if is_out {
                entrant.clock_s = None;
                "You have left the race.".to_owned()
            } else if !entrant.has_turned && along_m > closed.route.long_m() - TURNS_WITHIN_M {
                entrant.has_turned = true;
                "That is the turn. Now back to the line!".to_owned()
            } else if entrant.has_turned && along_m <= closed.line_m {
                entrant.clock_s = None;
                race.watch.finished += 1;
                let result = rules.result(entrant.day, closed.long_m(), clock_s);
                let (place, clock) = (place_text(result.place), clock_text(clock_s));
                let mut told = format!("{place} of {} in {clock}.", result.of);
                if result.cents > 0 {
                    told.push_str(&format!(" Here is {}.", money_text(result.cents)));
                } else {
                    told.push_str(" Well run!");
                }
                told.push_str(" Here is your medal.");
                let feet = player.place.to_ecef();
                self.noise.make(NoiseKind::MatBeeps, feet, 0.0);
                let medal = Noise {
                    kind: NoiseKind::MedalHangs,
                    at: feet,
                    energy_j: 0.0,
                };
                self.noise.make_later(medal, MEDAL_TICKS);
                let money = &mut player.inventory.money_cents;
                *money = money.saturating_add(result.cents);
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("a player finished a race through the streets: {told}"),
                );
                told
            } else {
                continue;
            };
            player.said = Some((said, seconds + TOLD_FOR_S));
        }
    }
}

/// How far to the right of the middle of the runners one of a number keeps, in metres.
fn aside_m(who: i64) -> f64 {
    let mut rng = SeededRng::new(who.unsigned_abs()).fork(RUNNER_SALT);
    // One after another they take turns from side to side, so that those who wait stand in rows.
    let row = who.rem_euclid(4) as f64 / 1.5 - 1.0;
    row * (ASIDE_M - 0.3) + rng.range(-0.3, 0.3)
}

/// Puts one thing at a place: which, in which colour, how far to the right of it in metres, and
/// how high its foot is over the ground, in metres.
fn prop_there(
    world: &mut World,
    (at, faces_rad): (Geodetic, f64),
    (prop, color, aside_m, foot_m): (Prop, [f32; 4], f64, f32),
) -> (Entity, Vec3) {
    let size = prop.size_m();
    let mut there = from_there(at, faces_rad, (aside_m, 0.0));
    there.height_m = at.height_m + f64::from(foot_m + size.y * 0.5);
    let look = Appearance::Primitive {
        shape: PrimitiveShape::Prop(prop),
        size,
        color,
    };
    let place = PlayServer::person_transform(there, faces_rad);
    (spawn_replicated(world, place, look).0, size)
}

/// How far along a street that is so long the tables with water stand, in metres.
fn tables_m(long_m: f64) -> impl Iterator<Item = f64> {
    let tables = (long_m / TABLE_EVERY_M).ceil().max(1.0);
    (0..tables as u32).map(move |table| long_m * (f64::from(table) + 0.55) / tables)
}

/// What may stand along a street: the arch, tables with water, and those who watch.
fn places_beside(closed: &Closed) -> Vec<(Put, Geodetic, f64, Option<Stands>)> {
    let route = &closed.route;
    let long_m = route.long_m();
    let at = |along_m: f64, right_m: f64| {
        let (middle, way_rad) = route.middle(along_m);
        let (sin, cos) = way_rad.sin_cos();
        let at = (middle.0 + cos * right_m, middle.1 - sin * right_m);
        (route.world(at), way_rad)
    };
    let (line, way_rad) = at(closed.line_m, 0.0);
    let mut puts = vec![(Put::Arch, line, way_rad, None)];
    for along_m in tables_m(long_m) {
        let (table, way_rad) = at(along_m, 0.0);
        puts.push((Put::Table, table, way_rad + PI * 0.5, None));
    }
    let watch_m = closed.half_wide_m + WATCHERS_ASIDE_M;
    for step in 0..(long_m / WATCHERS_EVERY_M) as u64 {
        for side in [-1.0, 1.0] {
            let number = step * 2 + u64::from(side > 0.0);
            let mut rng = SeededRng::new(number ^ WATCHER_SALT);
            let along_m = (step as f64 + rng.range(0.1, 0.9)) * WATCHERS_EVERY_M;
            let taken = if (along_m - closed.line_m).abs() < LINE_REACHES_M {
                TAKEN_AT_LINE
            } else {
                TAKEN_ELSEWHERE
            };
            if rng.chance(taken) {
                let (place, way_rad) = at(along_m, side * (watch_m + rng.range(0.0, 0.7)));
                let faces_rad = way_rad - side * PI * 0.5 + rng.range(-0.3, 0.3);
                puts.push((Put::Watcher(number), place, faces_rad, None));
            }
        }
    }
    puts
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: (f64, f64) = (2_000.0, 50.0);

    #[test]
    fn a_runner_waits_runs_and_walks_off_without_a_leap() {
        let rules = StreetRaceRules::default();
        let at = |since_s: f64| gone_m(&rules, since_s, 4.0, LONG);
        assert_eq!(at(-500.0), None, "not there yet");
        assert_eq!(at(600.0), None, "gone home");
        let mut was_m = at(-110.0).unwrap();
        for step in 0..6_800 {
            let Some(now_m) = at(f64::from(step) * 0.1 - 110.0) else {
                break;
            };
            assert!((0.0..0.45).contains(&(now_m - was_m)), "{was_m} {now_m}");
            was_m = now_m;
        }
        assert!(was_m > LONG.0 + 45.0, "{was_m}");
    }

    #[test]
    fn those_who_wait_stand_beside_one_another() {
        let rules = StreetRaceRules::default();
        let spot = |who: i64| {
            let back_m = gone_m(&rules, -rules.sets_out_s(who), 4.0, LONG).unwrap();
            (back_m, aside_m(who))
        };
        for (one, other) in (1..16).flat_map(|one| (one + 1..16).map(move |other| (one, other))) {
            let (a, b) = (spot(one), spot(other));
            assert!(
                (a.0 - b.0).hypot(a.1 - b.1) > 0.6,
                "{one} {a:?}, {other} {b:?}"
            );
        }
    }
}
