//! Fire engines that come to burning trees and cars, to gas that leaks and to trees over a road.
//!
//! Somebody reports a fire near a player. A fire engine sets out from out of sight,
//! hurries there with its siren on and stops on the road. Its crew of two take a hose
//! each to the nearest burning trees and put them out one after another, until nothing
//! within reach burns, and drive off. Gas they wet in the same way, until it is shut off.

use super::PlayServer;
use super::damage::Damage;
use super::medics::{CREW_RUNS_M_S, CREW_WALKS_M_S, Medic, from_here, gets_out_at, is_near_enough};
use super::town::apart;
use super::traffic::Service;
use crate::ServerContext;
use ow_destruction::{BrigadeRules, ObjectKind};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_port_telemetry::Severity;
use ow_session::StandIn;
use ow_sound::NoiseKind;

/// What the crew wears.
pub(super) const CREW_COLOR: [f32; 4] = [0.42, 0.3, 0.07, 1.0];
/// How far from a tree they stand to hose it, in metres.
const STANDS_OFF_M: f64 = 7.0;
/// How far from the middle of a fallen tree they kneel to saw it, in metres, and how often and
/// how hard that is heard, in seconds and joules.
const SAWS_FROM_M: f64 = 1.1;
const SAWS_EVERY_S: f64 = 1.0;
/// How often it is looked for fires, in ticks.
const EVERY_TICKS: u64 = 60;
/// A car on fire that came no farther than this since it was looked at last, in metres, stands.
const STANDS_WITHIN_M: f64 = 1.5;
/// The numbers fire engines have, which no place on a lane is likely to have.
const ENGINE_IDS: u64 = 0x6669_7265_0000_0000;

/// What has come of calls for the fire brigade, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BrigadeWatch {
    /// How many fires have been reported in this session.
    pub reported: u32,
    /// How many engines have set out.
    pub sent: u32,
    /// How many have come to where they were wanted.
    pub arrived: u32,
    /// How many trees and cars the crews have put out.
    pub put_out: u32,
    /// Where the engine is, while it is wanted.
    pub engine: Option<Geodetic>,
    /// How many of the crew have water on a fire.
    pub hosing: usize,
}

/// What a crew is needed at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum At {
    /// A burning tree of a tile, by its place in it.
    Tree(TileId, u32),
    /// Gas that leaks, by the number of the leak.
    Gas(u32),
    /// A burning car, by the number of its fire.
    Car(u32),
    /// A tree that lies over a road.
    Fallen,
}

/// Something a crew is needed at, and where.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fire {
    at: At,
    place: Geodetic,
}

/// One of the crew, and what they are at.
struct Firefighter {
    person: Medic,
    /// 1 for the one on the right, and -1 for the one on the left.
    side: f64,
    at: Option<Fire>,
    /// How long they have had water on it, in seconds.
    hosed_s: f64,
}

/// How far a call has come.
enum Stage {
    Reported,
    /// An engine of this number is on its way.
    Coming(u64),
    /// The crew is out.
    Out {
        engine: u64,
        crew: Vec<Firefighter>,
    },
}

/// A fire that has been reported.
struct Call {
    place: Geodetic,
    /// The number of the car that burns, if it is one: it may roll on before it stands.
    car: Option<u32>,
    since_s: f64,
    stage: Stage,
}

/// The call there is and what has come of others.
pub(super) struct Brigade {
    pub(super) rules: BrigadeRules,
    call: Option<Call>,
    /// How long it is until they answer another, in seconds.
    rests_s: f64,
    watch: BrigadeWatch,
}

impl Brigade {
    pub(super) fn new(rules: BrigadeRules) -> Self {
        Self {
            rules,
            call: None,
            rests_s: 0.0,
            watch: BrigadeWatch::default(),
        }
    }
}

impl PlayServer {
    /// The burning trees of the tiles that are held, and the gas that leaks.
    fn emergencies(&self) -> Vec<Fire> {
        self.ground
            .built_tiles()
            .flat_map(|tile| {
                let damage = self.damage.book.tile(tile.id);
                let keys = damage.into_iter().flat_map(|damage| damage.burning());
                keys.filter(|key| key.kind == ObjectKind::Tree)
                    .filter_map(|key| {
                        let tree = tile.trees.get(key.index as usize)?;
                        let (latitude, longitude) = (
                            tree.point.latitude_deg.to_radians(),
                            tree.point.longitude_deg.to_radians(),
                        );
                        let height_m = self.ground.height_m(latitude, longitude)?;
                        Some(Fire {
                            at: At::Tree(tile.id, key.index),
                            place: Geodetic::new(latitude, longitude, height_m),
                        })
                    })
            })
            .chain(self.gas.reported().map(|(number, place)| Fire {
                at: At::Gas(number),
                place,
            }))
            .chain(self.cars_alight().into_iter().map(|(number, place)| Fire {
                at: At::Car(number),
                place,
            }))
            .chain(self.tree_to_saw().map(|place| Fire {
                at: At::Fallen,
                place,
            }))
            .collect()
    }

    /// One tick of the fire brigade.
    pub(super) fn step_brigade(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.brigade.rests_s = (self.brigade.rests_s - dt).max(0.0);
        let looks = context.clock.tick().0.is_multiple_of(EVERY_TICKS);
        let is_ready = self.brigade.rules.enabled >= 0.5 && self.brigade.rests_s <= 0.0;
        if self.brigade.call.is_none() && looks && is_ready {
            self.report_fire(context);
        }
        if let Some(call) = self.brigade.call.take() {
            self.brigade.call = self.answer(call, dt, context);
            if self.brigade.call.is_none() {
                self.brigade.rests_s = self.brigade.rules.rests_s;
                self.brigade.watch.engine = None;
                self.brigade.watch.hosing = 0;
            }
        }
        context.world.insert_resource(self.brigade.watch);
    }

    /// Reports the burning tree or the gas nearest to a player, if an engine can come to it.
    fn report_fire(&mut self, context: &mut ServerContext<'_>) {
        let rules = self.brigade.rules;
        let near = |place: Geodetic| {
            self.players
                .values()
                .map(|player| apart(player.place, place).0)
                .fold(f64::INFINITY, f64::min)
        };
        let fire = self
            .emergencies()
            .into_iter()
            .map(|fire| (near(fire.place), fire))
            .filter(|(away_m, _)| *away_m <= rules.reported_within_m)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((away_m, fire)) = fire else {
            return;
        };
        if !self.traffic.can_come_near(fire.place, rules.hoses_reach_m) {
            return;
        }
        self.brigade.watch.reported += 1;
        self.brigade.call = Some(Call {
            place: fire.place,
            car: match fire.at {
                At::Car(number) => Some(number),
                _ => None,
            },
            since_s: 0.0,
            stage: Stage::Reported,
        });
        self.tell_near(fire.place, "A fire engine has been called.", context);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "{} {away_m:.0} m from a player was reported, at {:.6}, {:.6}",
                match fire.at {
                    At::Tree(..) => "a burning tree",
                    At::Gas(_) => "a gas leak",
                    At::Car(_) => "a burning car",
                    At::Fallen => "a tree over a road",
                },
                fire.place.latitude_rad.to_degrees(),
                fire.place.longitude_rad.to_degrees()
            ),
        );
    }

    /// Moves a call on by a tick. Returns it unless it is over.
    fn answer(&mut self, mut call: Call, dt: f64, context: &mut ServerContext<'_>) -> Option<Call> {
        let rules = self.brigade.rules;
        call.since_s += dt;
        let looks = context.clock.tick().0.is_multiple_of(EVERY_TICKS);
        match &mut call.stage {
            Stage::Reported => {
                if call.since_s > rules.gives_up_after_s {
                    return None;
                }
                if looks && let Some(number) = call.car {
                    let alight = self.cars_alight().into_iter();
                    let mut here = alight.filter(|(of, _)| *of == number);
                    // The engine is sent to where it stands, not to where it began to smoke.
                    if let Some((_, at)) = here.next()
                        && apart(at, call.place).0 > STANDS_WITHIN_M
                    {
                        call.place = at;
                        return Some(call);
                    }
                }
                if looks && call.since_s >= rules.sets_out_after_s {
                    if self.fires_within_reach(call.place).is_empty() {
                        return None;
                    }
                    if let Some(engine) = self.send_engine(call.place, context) {
                        call.stage = Stage::Coming(engine);
                    }
                }
            }
            Stage::Coming(engine) => {
                let engine = *engine;
                let car = self.traffic.responder(engine);
                self.brigade.watch.engine = car.map(|car| car.place);
                match car {
                    Some(car) if car.is_there || is_near_enough(&car, call.place) => {
                        self.traffic.halt_responder(engine);
                        self.brigade.watch.arrived += 1;
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            &format!(
                                "a fire engine came after {:.0} s and stopped {:.0} m from the fire",
                                call.since_s,
                                apart(car.place, call.place).0
                            ),
                        );
                        let crew = [1.0, -1.0].map(|side| Firefighter {
                            person: self.gets_out(&car, side, CREW_COLOR, context),
                            side,
                            at: None,
                            hosed_s: 0.0,
                        });
                        let radius_m = self.cordons.rules.radius_m;
                        self.close_off(engine, (call.place, radius_m), context);
                        call.stage = Stage::Out {
                            engine,
                            crew: crew.into(),
                        };
                    }
                    Some(_) if call.since_s < rules.gives_up_after_s => {}
                    _ => {
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            "a fire engine did not get through",
                        );
                        self.traffic.dismiss_responder(engine);
                        return None;
                    }
                }
            }
            Stage::Out { engine, crew } => {
                let engine = *engine;
                if self.fight_fire(call.place, engine, crew, dt, context) {
                    for firefighter in crew {
                        context.world.despawn(firefighter.person.entity);
                    }
                    self.open_up(engine, context);
                    self.traffic.dismiss_responder(engine);
                    return None;
                }
            }
        }
        Some(call)
    }

    fn send_engine(&mut self, to: Geodetic, context: &mut ServerContext<'_>) -> Option<u64> {
        let players = self.watchers();
        let shapes = self.traffic_shapes();
        let number = ENGINE_IDS + u64::from(self.brigade.watch.sent);
        let sent = self.traffic.send_responder(
            Service::Fire,
            (number, to.to_ecef(), self.brigade.rules.hoses_reach_m),
            &players,
            &shapes,
            context.world,
            &mut *context.ports.physics,
        )?;
        self.brigade.watch.sent += 1;
        let station = self.traffic.station_for(to);
        if let Some(words) =
            station.map(|(name, _)| format!("A fire engine has set out from {name}."))
        {
            self.tell_near(to, &words, context);
        }
        let from_m = self
            .traffic
            .responder(sent)
            .map_or(0.0, |car| apart(car.place, to).0);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a fire engine set out {from_m:.0} m from a fire"),
        );
        Some(sent)
    }

    /// The burning trees the hoses reach from a place where some burnt.
    fn fires_within_reach(&self, place: Geodetic) -> Vec<Fire> {
        let reach_m = self.brigade.rules.hoses_reach_m;
        let mut fires = self.emergencies();
        fires.retain(|fire| apart(fire.place, place).0 <= reach_m);
        fires
    }

    /// One tick of the crew. Returns whether they are done and back at the engine.
    fn fight_fire(
        &mut self,
        place: Geodetic,
        engine: u64,
        crew: &mut [Firefighter],
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let car = self.traffic.responder(engine);
        let mut fires = self.fires_within_reach(place);
        let (mut hosing, mut back) = (0, 0);
        for firefighter in crew.iter_mut() {
            let person = &mut firefighter.person;
            // On to the nearest one once theirs is out, and not both to one tree
            // while others burn.
            let is_same = |fire: &Fire| {
                let at = firefighter.at;
                at.is_some_and(|other| other.at == fire.at)
            };
            if !fires.iter().any(is_same) {
                let away_m = |fire: &Fire| apart(fire.place, person.place).0;
                firefighter.hosed_s = 0.0;
                firefighter.at = fires
                    .iter()
                    .min_by(|a, b| away_m(a).total_cmp(&away_m(b)))
                    .copied();
            }
            let Some(fire) = firefighter.at else {
                let home = car
                    .as_ref()
                    .map_or(person.place, |car| gets_out_at(car, firefighter.side));
                back += usize::from(person.goes(home, CREW_WALKS_M_S, dt, &self.ground));
                person.show(StandIn::Person, context.world);
                continue;
            };
            if fires.len() > 1 {
                fires.retain(|other| other.at != fire.at);
            }
            let way = LocalFrame::at(person.place).to_local(fire.place.to_ecef());
            let away_m = way.x.hypot(way.z).max(1e-6);
            let stands_off_m = match fire.at {
                At::Fallen => SAWS_FROM_M,
                _ => STANDS_OFF_M,
            };
            if away_m > stands_off_m + 0.5 {
                let share = (away_m - stands_off_m) / away_m;
                let to = from_here(person.place, way.x * share, -way.z * share);
                person.goes(to, CREW_RUNS_M_S, dt, &self.ground);
                person.show(StandIn::Person, context.world);
                continue;
            }
            person.heading_rad = way.x.atan2(-way.z);
            if fire.at == At::Fallen {
                person.show(StandIn::Kneeling, context.world);
                let before_s = firefighter.hosed_s;
                firefighter.hosed_s += dt;
                if (before_s / SAWS_EVERY_S).floor() < (firefighter.hosed_s / SAWS_EVERY_S).floor()
                {
                    // Two who saw at one tree share the saw.
                    self.noise.make(NoiseKind::Saws, fire.place.to_ecef(), 0.0);
                }
                // Each does half of it.
                if self.saws_tree(dt * 0.5, context) {
                    firefighter.at = None;
                    self.tell_near(place, "The fire crew has cleared the tree away.", context);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "a fire crew cleared a fallen tree away",
                    );
                }
                continue;
            }
            hosing += 1;
            person.show(StandIn::Hosing, context.world);
            firefighter.hosed_s += dt;
            match fire.at {
                At::Tree(tile, index) => {
                    if firefighter.hosed_s < self.brigade.rules.douses_s {
                        continue;
                    }
                    let key = Damage::tree_key(index);
                    let mut condition = self.damage.book.condition(tile, key);
                    condition.burning = false;
                    self.damage.book.set(tile, key, condition);
                    self.brigade.watch.put_out += 1;
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "a fire crew put out a tree",
                    );
                }
                At::Gas(number) => {
                    if firefighter.hosed_s < self.gas.rules.shut_off_after_s {
                        continue;
                    }
                    self.gas.shut_off(number);
                    self.tell_near(place, "The fire crew has shut the gas off.", context);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "a fire crew shut the gas off",
                    );
                }
                At::Car(number) => {
                    if firefighter.hosed_s < self.car_fires.rules.douses_s {
                        continue;
                    }
                    self.car_fires.put_out(number);
                    self.brigade.watch.put_out += 1;
                    self.tell_near(place, "The fire crew has put the car out.", context);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "a fire crew put out a car",
                    );
                }
                At::Fallen => {}
            }
            firefighter.at = None;
        }
        self.brigade.watch.hosing = hosing;
        back == crew.len()
    }
}
