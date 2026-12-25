//! People knocked down by cars, getting up, and the people who run.
//!
//! A car that reaches someone on the street knocks them down. They are
//! thrown the way the car was going, lie where they come to rest, get
//! up and walk back to where they were going. Nobody is killed. The
//! people near enough to see it run, and whoever was driving is fined.
//! All of it is in the `conflict` rules and can be switched off.

use super::{Person, Town, apart, offset};
use crate::ServerContext;
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use ow_agents::{Composure, ConflictRules, Thrown};
use ow_entity::World;
use ow_geo::Geodetic;
use ow_inventory::money_text;
use ow_math::{DQuat, DVec3, Quat, Transform, Vec3};
use ow_port_telemetry::Severity;

/// How far past a car's sides and ends someone is still struck by it,
/// in metres: about half a person.
const BODY_REACH_M: f32 = 0.35;
/// How far above and below a car's middle someone's feet may be and
/// still be struck, in metres.
const FEET_WITHIN_M: f32 = 1.6;
/// How far off the ground someone lying down is drawn, in metres: half
/// the depth of a body.
const LYING_LIFT_M: f64 = 0.2;
/// How near where they were going someone walking back must come to
/// carry on as before, in metres.
const BACK_WITHIN_M: f64 = 0.3;
/// How long a driver is told what they did, in seconds.
const TOLD_FOR_S: f64 = 8.0;
/// How often the watch kept for checks and tools is brought up to
/// date, in ticks.
pub(super) const WATCH_EVERY_TICKS: u64 = 30;

/// What has happened to the people of a session, kept as a resource of
/// the server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ConflictWatch {
    /// How many times someone has been knocked down in this session.
    pub knocked: u32,
    /// How many people are on the ground or getting up now.
    pub down: usize,
    /// How many people are running from something now.
    pub fleeing: usize,
    /// How many people are out on the streets.
    pub people: usize,
    /// What drivers have been fined in this session, in cents.
    pub fines_cents: i64,
    /// Where the people on their feet are.
    pub standing: Vec<Geodetic>,
    /// Where the people on the ground or getting up are.
    pub lying: Vec<Geodetic>,
    /// How far the last person to come to rest was thrown, in metres.
    pub last_thrown_m: f64,
}

/// A moving car as the people in its way meet it.
pub(in crate::play::server) struct Oncoming {
    /// The car's number.
    pub(in crate::play::server) car: usize,
    /// Where its middle is, in Earth-centred metres.
    pub(in crate::play::server) middle: DVec3,
    /// Which way it is turned.
    pub(in crate::play::server) rotation: Quat,
    /// How it is moving, in metres per second in the world's frame.
    pub(in crate::play::server) velocity: Vec3,
}

/// Someone knocked down: which car did it, where, and how fast it was
/// going in metres per second.
struct Knocked {
    car: usize,
    at: Geodetic,
    speed_m_s: f64,
}

impl Person {
    /// Where they are in their road's frame: metres east and north.
    pub(super) fn local(&self) -> (f64, f64) {
        let local = self.frame.to_local(self.place.to_ecef());
        (local.x, -local.z)
    }

    /// Draws them where they are: upright, or flat on their back.
    fn draw(&self, world: &mut World) {
        let Some(transform) = world.get_mut::<Transform>(self.entity) else {
            return;
        };
        if self.composure.is_flat() {
            let mut place = self.place;
            place.height_m += LYING_LIFT_M;
            let upright = PlayServer::person_transform(place, self.heading_rad);
            let back = DQuat::from_rotation_x(std::f64::consts::FRAC_PI_2).as_quat();
            *transform = upright.with_rotation(upright.rotation * back);
        } else {
            *transform = PlayServer::person_transform(self.place, self.heading_rad);
        }
    }
}

impl Town {
    /// Knocks down whoever a moving car has reached.
    fn knock(
        &mut self,
        cars: &[Oncoming],
        half_size: (f32, f32),
        rules: &ConflictRules,
    ) -> Vec<Knocked> {
        let mut knocked = Vec::new();
        for car in cars {
            let speed_m_s = f64::from(car.velocity.length());
            if speed_m_s < rules.knock_least_m_s {
                continue;
            }
            let to_car = car.rotation.inverse();
            for person in &mut self.people {
                if !person.composure.can_be_knocked() {
                    continue;
                }
                let offset = to_car * (person.place.to_ecef() - car.middle).as_vec3();
                let struck = offset.x.abs() < half_size.0 + BODY_REACH_M
                    && offset.z.abs() < half_size.1 + BODY_REACH_M
                    && offset.y.abs() < FEET_WITHIN_M;
                if !struck || !person.composure.knock(speed_m_s, rules) {
                    continue;
                }
                let moving = person.frame.direction_to_local(car.velocity.as_dvec3());
                let (east, north) = person.local();
                person.thrown = Some(Thrown::new(
                    (east, north, person.place.height_m),
                    (moving.x, -moving.z, 0.0),
                    rules,
                ));
                // They land facing the way they were thrown.
                person.heading_rad = moving.x.atan2(-moving.z);
                knocked.push(Knocked {
                    car: car.car,
                    at: person.place,
                    speed_m_s,
                });
            }
        }
        knocked
    }

    /// Sets the people within `within_m` metres of `at` running away
    /// from it along their roads. Returns how many started to run.
    pub(super) fn frighten(&mut self, at: Geodetic, within_m: f64) -> usize {
        let rules = self.conflict;
        let mut ran = 0;
        for person in &mut self.people {
            if apart(at, person.place).0 > within_m {
                continue;
            }
            let started = person.composure.frighten(&rules);
            if !person.composure.is_fleeing() {
                continue;
            }
            ran += usize::from(started);
            // Whichever way along the road leads away.
            let Some((_, facing)) = person.walker.place(&person.line) else {
                continue;
            };
            // Someone in the middle of the road runs on across it.
            if person.crossing.is_some_and(|crossing| crossing.walking) {
                continue;
            }
            person.crossing = None;
            let trouble = person.frame.to_local(at.to_ecef());
            let (east, north) = person.local();
            let away = (east - trouble.x, north + trouble.z);
            if away.0 * facing.sin() + away.1 * facing.cos() < 0.0 {
                person.walker.turn_back();
            }
        }
        ran
    }

    /// The ground moved under everyone: those on their feet fall when
    /// `fall` is set, or else run for `run_seconds` when `run` is.
    /// Returns how many fell and how many ran.
    pub(in crate::play::server) fn shaken(
        &mut self,
        fall: bool,
        run: bool,
        run_seconds: f64,
        world: &mut World,
    ) -> (usize, usize) {
        let rules = self.conflict;
        let (mut fell, mut ran) = (0, 0);
        for person in &mut self.people {
            if fall && person.composure.fall(&rules) {
                fell += 1;
                person.draw(world);
            } else if run && person.composure.startle(run_seconds) {
                ran += 1;
            }
        }
        (fell, ran)
    }

    /// Moves the people who are down, getting up or walking back.
    /// Returns how far each person who came to rest in this step was
    /// thrown, in metres.
    fn step_knocked(
        &mut self,
        dt: f64,
        ground: &GroundTiles,
        world: &mut World,
        rules: &ConflictRules,
    ) -> Vec<f64> {
        let mut landed = Vec::new();
        for person in &mut self.people {
            let before = person.composure;
            person.composure.pass(dt, rules);
            if let Some(mut thrown) = person.thrown {
                let under = ground
                    .surface_m(
                        person.place.latitude_rad,
                        person.place.longitude_rad,
                        person.place.height_m,
                    )
                    .unwrap_or(person.place.height_m);
                let still = thrown.step(dt, under, rules);
                person.place = offset(&person.frame, thrown.at.0, thrown.at.1, thrown.at.2);
                person.thrown = (!still).then_some(thrown);
                if still {
                    landed.push((thrown.at.0 - thrown.from.0).hypot(thrown.at.1 - thrown.from.1));
                }
                person.draw(world);
            } else if person.composure == Composure::Returning {
                // Straight back to their place beside the road.
                let Some((target, heading)) = person.walker.place(&person.line) else {
                    person.composure = Composure::Calm;
                    continue;
                };
                let (east, north) = person.local();
                let (to_east, to_north) = (target.0 - east, target.1 - north);
                let left = to_east.hypot(to_north);
                let step = person.walker.speed_m_s.max(0.1) * dt;
                if left <= BACK_WITHIN_M.max(step) {
                    person.composure = Composure::Calm;
                    person.heading_rad = heading;
                } else {
                    let (east, north) =
                        (east + to_east / left * step, north + to_north / left * step);
                    let mut place = offset(&person.frame, east, north, person.place.height_m);
                    if let Some(height) =
                        ground.surface_m(place.latitude_rad, place.longitude_rad, place.height_m)
                    {
                        place.height_m = height;
                    }
                    person.place = place;
                    person.heading_rad = to_east.atan2(to_north);
                }
                person.draw(world);
            } else if before != person.composure {
                // Got up, or lay down without being thrown.
                person.draw(world);
            }
        }
        landed
    }

    /// What has happened to the people, for checks and tools.
    fn conflict_watch(&self) -> ConflictWatch {
        ConflictWatch {
            knocked: self.knocked,
            down: self.people.iter().filter(|p| p.composure.is_down()).count(),
            fleeing: self
                .people
                .iter()
                .filter(|p| p.composure.is_fleeing())
                .count(),
            people: self.people.len(),
            fines_cents: self.fines_cents,
            standing: self
                .people
                .iter()
                .filter(|person| !person.composure.is_down())
                .map(|person| person.place)
                .collect(),
            lying: self
                .people
                .iter()
                .filter(|person| person.composure.is_down())
                .map(|person| person.place)
                .collect(),
            last_thrown_m: self.last_thrown_m,
        }
    }
}

impl PlayServer {
    /// One tick of people being knocked down, lying, getting up and
    /// running.
    pub(in crate::play::server) fn step_knocks(
        &mut self,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.town.conflict;
        let cars: Vec<Oncoming> = self
            .cars
            .iter()
            .enumerate()
            .filter_map(|(car, unit)| {
                let state = context.ports.physics.body_state(unit.body).ok()?;
                Some(Oncoming {
                    car,
                    middle: state.transform.translation,
                    rotation: state.transform.rotation,
                    velocity: state.linear_velocity,
                })
            })
            .collect();
        let half_size = (
            (self.car_rules.width_m * 0.5) as f32,
            (self.car_rules.length_m * 0.5) as f32,
        );
        let knocked = self.town.knock(&cars, half_size, &rules);
        let now = context.clock.simulated_seconds();
        for blow in knocked {
            self.town.knocked += 1;
            let ran = self.town.frighten(blow.at, rules.flee_within_m);
            let fine_cents = (rules.fine_dollars.max(0.0) * 100.0).round() as i64;
            let peer = self.cars.get(blow.car).and_then(|unit| unit.driver);
            let follows = match peer {
                Some(peer) => self.offend(peer, self.town.law.knock_heat, context),
                None => "",
            };
            let driver = peer.and_then(|peer| self.players.get_mut(&peer));
            let fined = if let (Some(player), true) = (driver, fine_cents > 0) {
                // A fine is owed whether or not it can be paid.
                player.inventory.money_cents -= fine_cents;
                player.said = Some((
                    format!(
                        "You knocked someone down. Fine: {}.{follows}",
                        money_text(fine_cents)
                    ),
                    now + TOLD_FOR_S,
                ));
                self.town.fines_cents += fine_cents;
                format!("; the driver was fined {}", money_text(fine_cents))
            } else {
                String::new()
            };
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a car at {:.0} m/s knocked someone down; {ran} people ran{fined}; \
                     {} knocked down in this session",
                    blow.speed_m_s, self.town.knocked
                ),
            );
        }
        for thrown_m in self
            .town
            .step_knocked(dt, &self.ground, context.world, &rules)
        {
            self.town.last_thrown_m = thrown_m;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("someone knocked down came to rest {thrown_m:.0} m on"),
            );
        }
        self.town.watch_ticks += 1;
        if self.town.watch_ticks.is_multiple_of(WATCH_EVERY_TICKS) {
            context.world.insert_resource(self.town.conflict_watch());
        }
    }
}
