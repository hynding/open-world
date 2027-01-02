//! Landslides.
//!
//! After days of rain a steep bank beside a road near a player comes down:
//! earth in a heap over the nearer lane, and stones that roll on. Drivers
//! wait and go round it, whoever stands under it is struck, and it is cleared
//! once it has lain its time and nobody is near.

use super::PlayServer;
use super::dig::below::{BankOf, GIVES_MOST};
use super::struck::Oncoming;
use super::town::is_clear_footway;
use crate::play::GroundTiles;
use crate::slide_mesh::mud_edge;
use crate::{ServerContext, spawn_replicated};
use ow_built::RoadKind;
use ow_destruction::{Material, SlideRules};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_sound::NoiseKind;

/// How near and how far from a player a bank that comes down is, in metres.
const NEAR_M: (f64, f64) = (35.0, 130.0);
/// How far apart the places along a road are at which its banks are looked at,
/// in metres.
const LOOKED_AT_EVERY_M: f64 = 8.0;
/// Where a bank begins beside the edge of a road, and where its steepness is
/// taken to, in metres.
const BANK_M: (f64, f64) = (2.0, 14.0);
/// How far from the edge of the road stones break out, in metres.
const BREAKS_OUT_M: (f64, f64) = (5.0, 10.0);
/// How far along the road stones and earth come down, in metres.
const ALONG_M: f64 = 13.0;
/// How fast stones set off, towards the road, in metres per second.
const SETS_OFF_M_S: (f64, f64) = (3.0, 7.0);
/// How fast they turn over at first, in radians per second.
const TURNS_RAD_S: f64 = 2.0;
/// The heap's height and depth, how far into the road from its edge its toe
/// lies, and how deep it starts under the ground, in metres.
const HEAP_HIGH_M: f32 = 1.7;
const HEAP_DEEP_M: f32 = 7.5;
const HEAP_INTO_ROAD_M: f64 = 2.6;
/// How long it takes to come up to its height, in seconds.
const HEAP_COMES_S: f64 = 2.5;
/// A heap becomes solid once nobody is within this of its middle, in metres.
const HEAP_CLEAR_M: f64 = 8.0;
/// How far everybody has gone before it is cleared, in metres.
const CLEARED_BEYOND_M: f64 = 160.0;
/// How many lie about at once, at most.
const MOST: usize = 3;
/// How far apart two are at least, in metres.
const APART_M: f64 = 60.0;
/// How often the chance of one is taken, in ticks.
const CHANCE_EVERY_TICKS: u64 = 120;
/// A stone at least this large across is in a driver's way, in metres.
const IN_THE_WAY_M: f32 = 0.6;
/// How far below what lies there stones that cannot come to rest are left
/// alone, in metres.
const FELL_AWAY_M: f64 = 60.0;
/// How long a player is told, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// How many days before today their rain counts.
const RAIN_DAYS: i64 = 2;
/// How wide mud is where the bank came down, how much wider it becomes for each metre it runs
/// out, and how deep it is in the middle, in metres.
const MUD_WIDE_M: f64 = 9.0;
const MUD_SPREADS: f64 = 1.1;
const MUD_DEEP_M: f32 = 0.3;
/// How far its edge goes under the ground, for none of it to hang over a hollow, in metres.
const MUD_UNDER_M: f64 = 0.04;
/// How often it is drawn anew as it runs, in ticks.
const MUD_EVERY_TICKS: u64 = 15;
/// Mixed into the session's number for its slides.
const SLIDE_SALT: u64 = 0x736c_6964_6573;

/// A request for a landslide near the first player, put in the server's world
/// as a resource by a tool or a check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slip;

/// What landslides have done in a session, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SlideWatch {
    /// How many there have been.
    pub slides: u32,
    /// Where the heaps that lie there now are.
    pub heaps: Vec<Geodetic>,
    /// Where the stones that lie there now are, and how large across in
    /// metres.
    pub stones: Vec<(Geodetic, f64)>,
    /// How much it has rained in three days, in millimetres.
    pub rain_mm: f64,
    /// Where the middle of the mud is that lies there, and how wide it is along the road and
    /// how far across it reaches, in metres.
    pub mud: Vec<(Geodetic, (f64, f64))>,
}

/// A bank that can come down.
#[derive(Debug, Clone, Copy)]
struct Bank {
    /// The edge of the road below it, on the ground.
    edge: Geodetic,
    /// The compass direction from it to the road, in radians.
    down_rad: f64,
    /// How steep it is, in metres of rise for each metre.
    steep: f64,
    /// What it is made of.
    of: BankOf,
}

struct Stone {
    body: Option<BodyId>,
    entity: Entity,
    at: Transform,
    velocity: Vec3,
    size: Vec3,
}

/// One landslide that lies there.
struct Slide {
    began_s: f64,
    heap: Entity,
    /// Where the heap's foot is once it has come, and how it is turned.
    lies: Transform,
    middle: Geodetic,
    /// How it is turned, as the compass direction its toe points in radians.
    down_rad: f64,
    solid: Option<BodyId>,
    stones: Vec<Stone>,
    /// How much it had rained in three days when it came down, in millimetres.
    rain_mm: f64,
    mud: Option<Mud>,
    mud_color: [f32; 4],
}

/// Mud that has run out from under a bank.
struct Mud {
    entity: Entity,
    /// Its middle, how it is turned, and half its width along the road and half its depth
    /// across it in metres.
    lies: Transform,
    half_m: (f64, f64),
}

impl Mud {
    /// Whether a place, in Earth-centred metres, is in it.
    fn is_under(&self, at: DVec3) -> bool {
        let from = self
            .lies
            .rotation
            .inverse()
            .rotate((at - self.lies.translation).as_vec3());
        let (x, z) = (
            f64::from(from.x) / self.half_m.0.max(0.1),
            f64::from(from.z) / self.half_m.1.max(0.1),
        );
        from.y.abs() < 1.5 && x.hypot(z) < f64::from(mud_edge(x.atan2(-z) as f32))
    }
}

/// The landslides of a session.
pub(super) struct Slides {
    pub(super) rules: SlideRules,
    lying: Vec<Slide>,
    rng: SeededRng,
    /// Whether a script has asked for one.
    is_asked: bool,
    watch: SlideWatch,
}

impl Slides {
    pub(super) fn new(rules: SlideRules, seed: u64) -> Self {
        Self {
            rules,
            lying: Vec::new(),
            rng: SeededRng::new(seed ^ SLIDE_SALT),
            is_asked: false,
            watch: SlideWatch::default(),
        }
    }

    /// Asks for one near the first player on the next tick. Returns false
    /// when the rules allow none.
    pub(super) fn ask(&mut self) -> bool {
        self.is_asked = self.rules.enabled >= 0.5;
        self.is_asked
    }

    /// The stones, with what they are made of.
    pub(super) fn bodies(&self) -> impl Iterator<Item = (BodyId, Material)> {
        let stones = self.lying.iter().flat_map(|slide| &slide.stones);
        stones.filter_map(|stone| Some((stone.body?, Material::Masonry)))
    }

    /// Whether a place is in mud that has run out from under a bank.
    pub(super) fn is_mud(&self, at: Geodetic) -> bool {
        let mut mud = self
            .lying
            .iter()
            .filter_map(|slide| slide.mud.as_ref())
            .peekable();
        if mud.peek().is_none() {
            return false;
        }
        let at = at.to_ecef();
        mud.any(|mud| mud.is_under(at))
    }

    /// The places a driver keeps out of.
    pub(super) fn in_the_way(&self) -> Vec<Geodetic> {
        let mut places = Vec::new();
        for slide in &self.lying {
            let frame = LocalFrame::at(slide.middle);
            let (sin, cos) = slide.down_rad.sin_cos();
            // Along the toe, which lies in the road.
            let ahead_m = f64::from(HEAP_DEEP_M) * 0.3;
            for share in [-0.35, 0.0, 0.35] {
                let along_m = ALONG_M * share;
                places.push(Geodetic::from_ecef(frame.to_world(DVec3::new(
                    sin * ahead_m + cos * along_m,
                    0.0,
                    sin * along_m - cos * ahead_m,
                ))));
            }
            let stones = slide.stones.iter();
            places.extend(
                stones
                    .filter(|stone| across(stone.size) >= IN_THE_WAY_M)
                    .map(|stone| Geodetic::from_ecef(stone.at.translation)),
            );
        }
        places
    }

    /// The stones that are on their way down, as whoever is under them meets
    /// them.
    pub(super) fn oncoming(&self, reach_m: f32) -> impl Iterator<Item = Oncoming> {
        let stones = self.lying.iter().flat_map(|slide| &slide.stones);
        stones.map(move |stone| {
            let half_m = across(stone.size) * 0.5 + reach_m;
            Oncoming {
                by: None,
                name: "a falling rock",
                in_traffic: false,
                middle: stone.at.translation,
                rotation: LocalFrame::at_ecef(stone.at.translation)
                    .orientation()
                    .as_quat(),
                velocity: stone.velocity,
                half_m: (half_m, half_m),
            }
        })
    }
}

impl PlayServer {
    /// How much it has rained today and in the two days before, in
    /// millimetres.
    fn rain_of_three_days_mm(&self, seconds: f64) -> f64 {
        let time = self.world_time(seconds);
        let today = self.weather_model.local_day(time);
        let so_far = self.weather_model.local_hour(time) / 24.0;
        let before: f64 = (1..=RAIN_DAYS)
            .map(|days| self.weather_model.day(today - days, true).rain_mm)
            .sum();
        before + self.weather_model.day(today, true).rain_mm * so_far
    }

    /// One tick of the landslides.
    pub(super) fn step_slides(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let asked = context.world.remove_resource::<Slip>().is_some();
        let asked = std::mem::take(&mut self.slides.is_asked) || asked;
        let mut is_due = asked && self.slides.rules.enabled >= 0.5;
        if context.clock.tick().0.is_multiple_of(CHANCE_EVERY_TICKS) {
            let rain_mm = self.rain_of_three_days_mm(seconds);
            self.slides.watch.rain_mm = rain_mm;
            let hours = dt * CHANCE_EVERY_TICKS as f64 / 3600.0;
            // Every bank is taken to give way as easily as the easiest, and most then do not.
            let chance = self.slides.rules.slides_an_hour(rain_mm) * GIVES_MOST * hours;
            is_due |= self.slides.rng.chance(chance) && !self.scenario_brings_its_own();
        }
        if is_due && self.slides.lying.len() < MOST {
            self.bring_a_bank_down(asked, seconds, context);
        }
        self.move_slides(seconds, context);
        if context.clock.tick().0.is_multiple_of(MUD_EVERY_TICKS) {
            self.run_mud(seconds, context);
        }
        self.clear_slides(seconds, context);
        let watch = &mut self.slides.watch;
        let lying = &self.slides.lying;
        watch.heaps = lying.iter().map(|slide| slide.middle).collect();
        watch.mud = lying
            .iter()
            .filter_map(|slide| slide.mud.as_ref())
            .map(|mud| {
                let (wide, deep) = mud.half_m;
                (
                    Geodetic::from_ecef(mud.lies.translation),
                    (wide * 2.0, deep * 2.0),
                )
            })
            .collect();
        watch.stones = lying
            .iter()
            .flat_map(|slide| &slide.stones)
            .map(|stone| {
                let across_m = f64::from(across(stone.size));
                (Geodetic::from_ecef(stone.at.translation), across_m)
            })
            .collect();
        context.world.insert_resource(watch.clone());
    }

    /// The banks near the players that are steep enough.
    fn steep_banks(&self) -> Vec<Bank> {
        let watchers = self.watchers();
        let near = |at: DVec3| {
            let away_m = watchers
                .iter()
                .map(|watcher| watcher.distance(at))
                .fold(f64::INFINITY, f64::min);
            (NEAR_M.0..NEAR_M.1).contains(&away_m)
        };
        let lying: Vec<DVec3> = self
            .slides
            .lying
            .iter()
            .map(|slide| slide.middle.to_ecef())
            .collect();
        let mut found = Vec::new();
        for tile in self.ground.built_tiles() {
            for road in &tile.roads {
                let is_for_cars = matches!(
                    road.kind,
                    RoadKind::Major | RoadKind::Minor | RoadKind::Residential
                );
                if !is_for_cars || !road.bridges.is_empty() {
                    continue;
                }
                let half_m = f64::from(road.width_m) * 0.5;
                // How far it is to the next place to look at. The first is a little
                // way from the junction the road may begin at.
                let mut left_m = LOOKED_AT_EVERY_M;
                for pair in road.points.windows(2) {
                    let [from, to] = pair else {
                        continue;
                    };
                    let place = |point: &ow_built::RoadPoint| {
                        Geodetic::from_degrees(
                            point.point.latitude_deg,
                            point.point.longitude_deg,
                            f64::from(point.height_m),
                        )
                    };
                    let (from, to) = (place(from), place(to));
                    let frame = LocalFrame::at(from);
                    let way = frame.to_local(to.to_ecef());
                    let long_m = way.x.hypot(way.z);
                    let along_rad = way.x.atan2(-way.z);
                    while left_m < long_m {
                        let middle = frame.to_world(way * (left_m / long_m));
                        left_m += LOOKED_AT_EVERY_M;
                        if !near(middle) || lying.iter().any(|at| at.distance(middle) < APART_M) {
                            continue;
                        }
                        for turn in [-1.0, 1.0] {
                            let up_rad = along_rad + turn * std::f64::consts::FRAC_PI_2;
                            found.extend(self.bank_beside(middle, up_rad, half_m));
                        }
                    }
                    left_m -= long_m;
                }
            }
        }
        found
    }

    /// The bank that climbs from the edge of a road in the direction `up_rad`,
    /// if it is steep enough and nothing stands there.
    fn bank_beside(&self, road: DVec3, up_rad: f64, half_m: f64) -> Option<Bank> {
        let frame = LocalFrame::at_ecef(road);
        let out = ow_character::heading_vector(up_rad);
        let ground = |away_m: f64| {
            let at = Geodetic::from_ecef(frame.to_world(out * away_m));
            let height_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
            Some(Geodetic::new(at.latitude_rad, at.longitude_rad, height_m))
        };
        let (foot, top) = (ground(half_m + BANK_M.0)?, ground(half_m + BANK_M.1)?);
        let steep = (top.height_m - foot.height_m) / (BANK_M.1 - BANK_M.0);
        if steep < self.slides.rules.steep_least {
            return None;
        }
        let edge = ground(half_m)?;
        // The road lies at its foot, and nobody has built there.
        let is_level = (edge.height_m - Geodetic::from_ecef(road).height_m).abs() < 2.0;
        let of = BankOf::of(&self.ground_below(ground(half_m + BREAKS_OUT_M.0)?));
        let is_free = [BREAKS_OUT_M.0, BREAKS_OUT_M.1].into_iter().all(|away_m| {
            ground(half_m + away_m).is_some_and(|at| is_clear_footway(&self.town, &self.ground, at))
        });
        (is_level && is_free).then_some(Bank {
            edge,
            down_rad: up_rad + std::f64::consts::PI,
            steep,
            of,
        })
    }

    /// Brings one of the banks near the players down, if there is one. One of firm rock mostly
    /// holds, unless one is asked for; the softer then come first.
    fn bring_a_bank_down(&mut self, is_asked: bool, seconds: f64, context: &mut ServerContext<'_>) {
        let banks = self.steep_banks();
        let all: f64 = banks.iter().map(|bank| bank.of.gives).sum();
        let most = if is_asked { all } else { banks.len() as f64 };
        let mut left = self.slides.rng.next_f64() * most;
        let Some(bank) = banks.into_iter().find(|bank| {
            left -= bank.of.gives;
            left <= 0.0
        }) else {
            return;
        };
        let [earth, mud, stone] = bank.of.colors;
        let seed = self.slides.rng.next_u64();
        let frame = LocalFrame::at(bank.edge);
        let turn = DQuat::from_rotation_y(-bank.down_rad);
        let rotation = (frame.orientation() * turn).as_quat();
        let (down, along) = (
            ow_character::heading_vector(bank.down_rad),
            ow_character::heading_vector(bank.down_rad + std::f64::consts::FRAC_PI_2),
        );
        let back_m = f64::from(HEAP_DEEP_M) * 0.5 - HEAP_INTO_ROAD_M;
        let lies =
            Transform::from_translation(frame.to_world(down * -back_m)).with_rotation(rotation);
        let middle = Geodetic::from_ecef(lies.translation);
        let heap = Appearance::Figure {
            kind: StandIn::Heap,
            size: Vec3::new(ALONG_M as f32, HEAP_HIGH_M, HEAP_DEEP_M),
            color: earth,
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        };
        let (heap, _) = spawn_replicated(context.world, sunk(&lies, &frame, 0.0), heap);
        let mut rng = SeededRng::new(seed);
        let sizes = self.slides.rules.stones_of(rng.next_u64(), bank.of.stones);
        let mut stones = Vec::new();
        let is_solid = context.ports.physics.capabilities().collisions;
        for (number, size) in sizes.into_iter().enumerate() {
            let along_m = rng.range(-0.5, 0.5) * ALONG_M;
            // Where nothing can stop them they are put where they would lie.
            let out_m = if is_solid {
                rng.range(BREAKS_OUT_M.0, BREAKS_OUT_M.1)
            } else {
                rng.range(-HEAP_INTO_ROAD_M, 1.0)
            };
            let at = Geodetic::from_ecef(frame.to_world(along * along_m - down * out_m));
            let Some(ground_m) = self.ground.height_m(at.latitude_rad, at.longitude_rad) else {
                continue;
            };
            // One over the other, so that none begins inside another.
            let over_m = if is_solid { 0.25 * number as f64 } else { 0.0 };
            let up_m = ground_m + f64::from(across(size)) * 0.5 + over_m;
            let at = Geodetic::new(at.latitude_rad, at.longitude_rad, up_m).to_ecef();
            let speed_m_s = rng.range(SETS_OFF_M_S.0, SETS_OFF_M_S.1);
            let spin = along * rng.range(-TURNS_RAD_S, TURNS_RAD_S);
            let look = Appearance::Figure {
                kind: StandIn::Stone,
                size,
                color: stone,
                ground_drop: size.y * 0.5,
                dents: ow_session::Dents::NONE,
            };
            let at = Transform::from_translation(at).with_rotation(rotation);
            let (entity, _) = spawn_replicated(context.world, at, look);
            let velocity = frame.direction_to_world(down * speed_m_s).as_vec3();
            let body = is_solid
                .then(|| {
                    let spin = frame.direction_to_world(spin).as_vec3();
                    stone_body(context.ports.physics.as_mut(), at, size, velocity, spin)
                })
                .flatten();
            stones.push(Stone {
                body,
                entity,
                at,
                velocity: Vec3::ZERO,
                size,
            });
        }
        let weighs_kg = f64::from(HEAP_HIGH_M * HEAP_DEEP_M) * ALONG_M * 0.4 * 1_800.0;
        self.noise.make(
            NoiseKind::Broke(Material::Masonry),
            lies.translation,
            weighs_kg * self.nature().gravity_m_s2 * bank.steep,
        );
        self.slides.watch.slides += 1;
        self.tell_everyone("A landslide! Rocks on the road.", seconds + TOLD_FOR_S);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a bank came down with {} stones at {:.5}, {:.5}",
                stones.len(),
                middle.latitude_deg(),
                middle.longitude_deg()
            ),
        );
        self.slides.lying.push(Slide {
            began_s: seconds,
            heap,
            lies,
            middle,
            down_rad: bank.down_rad,
            solid: None,
            stones,
            rain_mm: self.rain_of_three_days_mm(seconds),
            mud: None,
            mud_color: mud,
        });
    }

    /// Has mud run on from under the banks that came down.
    fn run_mud(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        let rules = self.slides.rules;
        for slide in &mut self.slides.lying {
            let out_m = rules.mud_out_m(slide.rain_mm, seconds - slide.began_s);
            // It begins under the heap, half of which it leaves behind.
            let half_m = (
                (MUD_WIDE_M + out_m * MUD_SPREADS) * 0.5,
                (out_m + f64::from(HEAP_DEEP_M) * 0.5) * 0.5,
            );
            let is_done = slide
                .mud
                .as_ref()
                .is_some_and(|mud| half_m.1 - mud.half_m.1 < 1e-3);
            if out_m <= 0.0 || is_done {
                continue;
            }
            let Some(lies) = mud_lies(&self.ground, slide.middle, slide.down_rad, half_m) else {
                continue;
            };
            let size = Vec3::new(half_m.0 as f32, 0.0, half_m.1 as f32) * 2.0
                + Vec3::new(0.0, MUD_DEEP_M, 0.0);
            let look = Appearance::Figure {
                kind: StandIn::Mud,
                size,
                color: slide.mud_color,
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            };
            let entity = match &slide.mud {
                Some(mud) => {
                    if let Some(shown) = context.world.get_mut::<Transform>(mud.entity) {
                        *shown = lies;
                    }
                    if let Some(shown) = context.world.get_mut::<Appearance>(mud.entity) {
                        *shown = look;
                    }
                    mud.entity
                }
                None => {
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "mud runs out over the road at {:.5}, {:.5} after {:.0} mm of rain",
                            slide.middle.latitude_deg(),
                            slide.middle.longitude_deg(),
                            slide.rain_mm
                        ),
                    );
                    spawn_replicated(context.world, lies, look).0
                }
            };
            slide.mud = Some(Mud {
                entity,
                lies,
                half_m,
            });
        }
    }

    /// Moves what is on its way down.
    fn move_slides(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let cars: Vec<DVec3> = self.cars.iter().map(|unit| unit.place.to_ecef()).collect();
        for slide in &mut self.slides.lying {
            let frame = LocalFrame::at(slide.middle);
            let come = ((seconds - slide.began_s) / HEAP_COMES_S).clamp(0.0, 1.0);
            if slide.solid.is_none() {
                if let Some(transform) = context.world.get_mut::<Transform>(slide.heap) {
                    *transform = sunk(&slide.lies, &frame, come);
                }
                let is_free = watchers
                    .iter()
                    .chain(&cars)
                    .all(|at| at.distance(slide.lies.translation) > HEAP_CLEAR_M);
                if come >= 1.0 && is_free {
                    slide.solid = heap_body(context.ports.physics.as_mut(), slide.lies);
                }
            }
            for stone in &mut slide.stones {
                let Some(body) = stone.body else {
                    continue;
                };
                let Ok(state) = context.ports.physics.body_state(body) else {
                    continue;
                };
                stone.velocity = state.linear_velocity;
                stone.at = state.transform;
                if let Some(transform) = context.world.get_mut::<Transform>(stone.entity) {
                    transform.translation = state.transform.translation;
                    transform.rotation = state.transform.rotation;
                }
                let down_m = slide.middle.height_m
                    - Geodetic::from_ecef(state.transform.translation).height_m;
                if down_m > FELL_AWAY_M {
                    let _ = context.ports.physics.remove_body(body);
                    stone.body = None;
                    stone.velocity = Vec3::ZERO;
                }
            }
        }
    }

    /// Clears those that have lain their time once nobody is near.
    fn clear_slides(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let lies_for_s = self.slides.rules.lies_for_s.max(0.0);
        let physics = context.ports.physics.as_mut();
        self.slides.lying.retain_mut(|slide| {
            let is_near = watchers
                .iter()
                .any(|at| at.distance(slide.lies.translation) < CLEARED_BEYOND_M);
            if is_near || seconds - slide.began_s < lies_for_s {
                return true;
            }
            context.world.despawn(slide.heap);
            if let Some(mud) = slide.mud.take() {
                context.world.despawn(mud.entity);
            }
            for stone in slide.stones.drain(..) {
                context.world.despawn(stone.entity);
                if let Some(body) = stone.body {
                    let _ = physics.remove_body(body);
                }
            }
            if let Some(body) = slide.solid.take() {
                let _ = physics.remove_body(body);
            }
            false
        });
    }
}

/// Where mud lies that has run out from the middle of a heap whose toe points `down_rad`, a
/// compass direction in radians, when it is twice `half_m` metres large along the road and
/// across it: on the ground, and tilted as that is. `None` where the ground has not arrived.
fn mud_lies(
    ground: &GroundTiles,
    heap: Geodetic,
    down_rad: f64,
    half_m: (f64, f64),
) -> Option<Transform> {
    let frame = LocalFrame::at(heap);
    let (down, along) = (
        ow_character::heading_vector(down_rad),
        ow_character::heading_vector(down_rad + std::f64::consts::FRAC_PI_2),
    );
    let on_ground = |out_m: f64, along_m: f64| {
        let at = Geodetic::from_ecef(frame.to_world(down * out_m + along * along_m));
        let height_m = ground.floor_m(at.latitude_rad, at.longitude_rad, heap.height_m + 1.0)?;
        Some(frame.to_local(Geodetic { height_m, ..at }.to_ecef()))
    };
    let out_m = half_m.1;
    // It leans as the ground does over its outer half, which is what is seen.
    let across = on_ground(out_m * 1.8, 0.0)? - on_ground(out_m, 0.0)?;
    let side = on_ground(out_m, half_m.0 * 0.7)? - on_ground(out_m, -half_m.0 * 0.7)?;
    let up = across.cross(side);
    let up = if up.y < 0.0 { up * -1.0 } else { up }.normalize_or(DVec3::Y);
    let turned = DQuat::leaning_to(up) * DQuat::from_rotation_y(-down_rad);
    let middle = on_ground(out_m, 0.0)? - DVec3::new(0.0, MUD_UNDER_M, 0.0);
    Some(
        Transform::from_translation(frame.to_world(middle))
            .with_rotation((frame.orientation() * turned).as_quat()),
    )
}

/// How large something is along its longest side, in metres.
fn across(size: Vec3) -> f32 {
    size.x.max(size.y).max(size.z)
}

/// Where a heap is when a share of it has come: it wells up out of the ground.
fn sunk(lies: &Transform, frame: &LocalFrame, come: f64) -> Transform {
    let under_m = f64::from(HEAP_HIGH_M) * (1.0 - come);
    Transform {
        translation: lies.translation - frame.up * under_m,
        ..*lies
    }
}

/// Makes a stone that moves.
fn stone_body(
    physics: &mut dyn PhysicsPort,
    at: Transform,
    size: Vec3,
    velocity: Vec3,
    spin: Vec3,
) -> Option<BodyId> {
    let mut desc = BodyDesc::new(BodyKind::Dynamic, at);
    desc.linear_velocity = velocity;
    desc.angular_velocity = spin;
    desc.angular_damping = 0.8;
    let body = physics.create_body(desc).ok()?;
    // Its corners are off, so the box is a little smaller than it.
    let mut collider = ColliderDesc::new(Shape::Cuboid {
        half_extents_m: size * 0.45,
    });
    collider.density_kg_m3 = Material::Masonry.density_kg_m3() as f32;
    collider.friction = 0.5;
    if physics.add_collider(body, collider).is_err() {
        let _ = physics.remove_body(body);
        return None;
    }
    Some(body)
}

/// Makes a heap solid: three slabs, the higher the smaller.
fn heap_body(physics: &mut dyn PhysicsPort, lies: Transform) -> Option<BodyId> {
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Static, lies))
        .ok()?;
    for (up_to, wide, deep) in [(0.3, 0.85, 0.8), (0.6, 0.65, 0.55), (0.9, 0.35, 0.3)] {
        let half = Vec3::new(
            ALONG_M as f32 * wide,
            HEAP_HIGH_M * up_to,
            HEAP_DEEP_M * deep,
        ) * 0.5;
        let mut collider = ColliderDesc::new(Shape::Cuboid {
            half_extents_m: half,
        });
        collider.offset_m = Vec3::new(0.0, half.y, HEAP_DEEP_M * (0.95 - deep) * 0.5);
        let _ = physics.add_collider(body, collider);
    }
    Some(body)
}
