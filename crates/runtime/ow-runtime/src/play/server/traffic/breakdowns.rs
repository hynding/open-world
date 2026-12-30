//! Cars that break down in traffic.
//!
//! Now and then one near a player pulls over to the kerb and stands there, signalling to
//! both sides, with its hood up and steam coming out. Its driver waits beside it. A player
//! can get it going, and else the driver does after a while. Everybody else goes round it.

use super::{Ride, RoadClass, Traffic, TrafficCar, moved_aside};
use crate::play::server::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng, Transform};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_traffic::BreakdownRules;

/// How often it is looked for a car to break down, in ticks.
const LOOK_EVERY_TICKS: u64 = 30;
/// How far from the nearest player one breaks down at the least and the most, and how far
/// off it is best, in metres.
const FROM_PLAYERS_M: (f64, f64) = (35.0, 220.0);
const LIKES_M: f64 = 90.0;
/// How far it has come along its lane by then and how far it has to go to the lane's end at
/// the least, in metres.
const COME_M: f64 = 15.0;
const TO_GO_M: f64 = 55.0;
/// How far from bus stops, in metres.
const FROM_STOPS_M: f64 = 30.0;
/// A car stands when it is slower than this, in metres per second, and does not break down
/// when it is slower than this.
const STANDS_BELOW_M_S: f64 = 0.1;
const GOES_ABOVE_M_S: f64 = 3.0;
/// One that has not come to stand after so long goes on, in seconds.
const PULLS_OVER_WITHIN_S: f64 = 30.0;
/// How far forward from the middle of the car its engine and its driver are, as shares of
/// half its length, and how far beside the car the driver stands, in metres.
const ENGINE_AT: f64 = 0.8;
const DRIVER_AT: f64 = 0.55;
const DRIVER_BESIDE_M: f64 = 0.55;
/// How long word of it is shown, in seconds.
const TOLD_FOR_S: f64 = 5.0;

/// What breakdowns there have been in a session, kept as a resource of the server's world
/// for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BreakdownWatch {
    /// How many cars have broken down.
    pub begun: u32,
    /// Where the engine of the one that stands is, while one does.
    pub stands_at: Option<Geodetic>,
    /// How many players got going.
    pub helped: u32,
    /// How many went on by themselves.
    pub went_on: u32,
}

/// A car that has broken down.
struct Breakdown {
    /// Its number in the traffic.
    car: u64,
    /// How long ago it broke down, in seconds, and how long it has stood.
    since_s: f64,
    stood_s: f64,
    /// What is seen of it but the car: the open hood and the driver. None until it stands.
    shown: Vec<Entity>,
    /// Where its engine is.
    engine: Geodetic,
    /// Who works on it, and for how much longer, in seconds.
    helper: Option<(PeerId, f64)>,
}

/// The breakdowns of a session.
pub(in crate::play::server) struct Breakdowns {
    pub(in crate::play::server) rules: BreakdownRules,
    /// One at a time.
    now: Option<Breakdown>,
    /// When the next is due, in seconds after the start.
    next_s: Option<f64>,
    watch: BreakdownWatch,
}

impl Breakdowns {
    pub(in crate::play::server) fn new(rules: BreakdownRules) -> Self {
        Self {
            rules,
            now: None,
            next_s: None,
            watch: BreakdownWatch::default(),
        }
    }

    /// The one that stands and can be worked on from a place in Earth-centred metres.
    fn in_reach(&self, here: DVec3) -> Option<&Breakdown> {
        self.now.as_ref().filter(|broken| {
            !broken.shown.is_empty()
                && broken.engine.to_ecef().distance(here) < self.rules.reach_m.max(0.0)
        })
    }
}

impl TrafficCar {
    /// Whether it has broken down and stands.
    pub(super) fn stands_broken(&self) -> bool {
        self.is_broken && self.driver.speed_m_s < STANDS_BELOW_M_S
    }

    /// The place so far forward from its middle and so far to its right, in metres.
    fn beside(&self, ahead_m: f64, right_m: f64) -> Geodetic {
        let frame = LocalFrame::at(self.place);
        let (sin, cos) = self.heading_rad.sin_cos();
        let ahead = frame.direction_to_world(DVec3::new(sin, 0.0, -cos));
        let mut at = Geodetic::from_ecef(frame.origin + ahead * ahead_m);
        at.height_m = self.place.height_m + ahead_m * self.slope_rad.tan();
        moved_aside(at, self.heading_rad, right_m)
    }
}

impl Traffic {
    /// The car that breaks down next, if there is one that can near the players.
    fn to_break_down(&self, players: &[DVec3]) -> Option<u64> {
        let mut best: Option<(f64, u64)> = None;
        for car in &self.cars {
            // An electric one has no engine to steam, and that of a van is not looked into.
            let is_ordinary = car.ride == Ride::Car
                && !car.kind.is_electric()
                && !car.kind.is_large()
                && car.errand.is_none()
                && car.wreck_s.is_none()
                && car.turn.is_none()
                && car.passing.is_none()
                && !car.rounding
                && !car.is_flat
                && car.driver.speed_m_s > GOES_ABOVE_M_S;
            let Some(lane) = self.lanes.get(&car.tile).and_then(|l| l.get(car.lane)) else {
                continue;
            };
            let gone_m = lane.gone_m(car.driver.along_m);
            let has_room = lane.class != RoadClass::Motorway
                && lane.index + 1 == lane.of
                && gone_m > COME_M
                && lane.left_m(car.driver.along_m) > TO_GO_M
                && !Self::is_closed(&self.closed, lane, (car.tile, car.lane), car.driver.along_m)
                && lane
                    .bus_stops
                    .iter()
                    .all(|stop_m| (stop_m - gone_m).abs() > FROM_STOPS_M);
            if !is_ordinary || !has_room {
                continue;
            }
            let here = car.place.to_ecef();
            let away_m = players
                .iter()
                .map(|player| player.distance(here))
                .fold(f64::INFINITY, f64::min);
            let off_m = (away_m - LIKES_M).abs();
            if (FROM_PLAYERS_M.0..FROM_PLAYERS_M.1).contains(&away_m)
                && best.is_none_or(|(least_m, _)| off_m < least_m)
            {
                best = Some((off_m, car.id));
            }
        }
        best.map(|(_, id)| id)
    }
}

impl PlayServer {
    /// One tick of the breakdowns.
    pub(in crate::play::server) fn step_breakdowns(
        &mut self,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.breakdowns.rules;
        let seconds = context.clock.simulated_seconds();
        let tick = context.clock.tick().0;
        let due_s = *self
            .breakdowns
            .next_s
            .get_or_insert_with(|| seconds + rules.next_in_s(tick));
        if let Some(broken) = self.breakdowns.now.take() {
            self.breakdowns.now = self.stand_broken(broken, dt, context);
            if self.breakdowns.now.is_none() {
                self.breakdowns.next_s = Some(seconds + rules.next_in_s(tick));
            }
        } else if rules.enabled >= 0.5
            && seconds >= due_s
            && tick.is_multiple_of(LOOK_EVERY_TICKS)
            && !self.scenario_brings_its_own()
        {
            let players = self.watchers();
            let chosen = self.traffic.to_break_down(&players);
            if let Some(car) = self
                .traffic
                .cars
                .iter_mut()
                .find(|car| Some(car.id) == chosen)
                .filter(|car| !Self::is_ceded(&self.ceded, car.place.to_ecef()))
            {
                car.is_broken = true;
                self.breakdowns.watch.begun += 1;
                self.breakdowns.now = Some(Breakdown {
                    car: car.id,
                    since_s: 0.0,
                    stood_s: 0.0,
                    shown: Vec::new(),
                    engine: car.place,
                    helper: None,
                });
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a car breaks down at {:.5}, {:.5}",
                        car.place.latitude_deg(),
                        car.place.longitude_deg()
                    ),
                );
            }
        }
        let standing = self.breakdowns.now.as_ref();
        self.breakdowns.watch.stands_at = standing
            .filter(|broken| !broken.shown.is_empty())
            .map(|broken| broken.engine);
        context.world.insert_resource(self.breakdowns.watch);
    }

    /// One tick of a car that has broken down. Returns it while it has.
    fn stand_broken(
        &mut self,
        mut broken: Breakdown,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Breakdown> {
        let rules = self.breakdowns.rules;
        let size = self.person_size();
        let car = self
            .traffic
            .cars
            .iter_mut()
            .find(|car| car.id == broken.car);
        // It went out of sight, or somebody ran into it so hard that it is a wreck.
        let Some(car) = car.filter(|car| car.wreck_s.is_none()) else {
            clear(&mut broken, context.world);
            return None;
        };
        broken.since_s += dt;
        if broken.shown.is_empty() {
            if !car.stands_broken() {
                car.is_broken = broken.since_s < PULLS_OVER_WITHIN_S;
                return car.is_broken.then_some(broken);
            }
            let (half_wide_m, half_long_m) = car.half_m;
            broken.engine = car.beside(half_long_m * ENGINE_AT, 0.0);
            let looks = (
                context.world.get::<Transform>(car.entity).copied(),
                context.world.get::<Appearance>(car.entity).cloned(),
            );
            if let (
                Some(at),
                Some(Appearance::Figure {
                    size,
                    color,
                    ground_drop,
                    ..
                }),
            ) = looks
            {
                let hood = Appearance::Figure {
                    kind: StandIn::OpenHood,
                    size,
                    color,
                    ground_drop,
                    dents: ow_session::Dents::NONE,
                };
                broken
                    .shown
                    .push(spawn_replicated(context.world, at, hood).0);
            }
            let mut rng = SeededRng::new(car.id);
            let mut shade = || rng.range(0.05, 0.5) as f32;
            let driver = Appearance::Figure {
                kind: StandIn::Person,
                size,
                color: [shade(), shade(), shade(), 1.0],
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            };
            let stands = car.beside(half_long_m * DRIVER_AT, half_wide_m + DRIVER_BESIDE_M);
            // They look at the engine.
            let faces_rad = car.heading_rad - std::f64::consts::FRAC_PI_4;
            let place = Self::person_transform(stands, faces_rad);
            broken
                .shown
                .push(spawn_replicated(context.world, place, driver).0);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "it stands at the kerb with its hood up at {:.5}, {:.5}",
                    broken.engine.latitude_deg(),
                    broken.engine.longitude_deg()
                ),
            );
            return Some(broken);
        }
        broken.stood_s += dt;
        // Whoever works on it has to stay with it.
        let mut goes_for = None;
        if let Some((peer, left_s)) = broken.helper.as_mut() {
            *left_s -= dt;
            let is_done = *left_s <= 0.0;
            let peer = *peer;
            let is_there = self.players.get(&peer).is_some_and(|player| {
                can_help(player)
                    && player.place.to_ecef().distance(broken.engine.to_ecef()) < rules.reach_m
            });
            if !is_there {
                broken.helper = None;
            } else if is_done {
                goes_for = Some(peer);
            }
        }
        if goes_for.is_none() && broken.stood_s < rules.stands_s {
            return Some(broken);
        }
        car.is_broken = false;
        clear(&mut broken, context.world);
        let Some(player) = goes_for.and_then(|peer| self.players.get_mut(&peer)) else {
            self.breakdowns.watch.went_on += 1;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "its driver got a car that had broken down going again",
            );
            return None;
        };
        let cents = rules.thanks_cents();
        player.inventory.money_cents += cents;
        let thanks = if cents > 0 {
            format!(" The driver gave you {}.", money_text(cents))
        } else {
            String::new()
        };
        player.said = Some((
            format!("The car runs again.{thanks}"),
            context.clock.simulated_seconds() + TOLD_FOR_S,
        ));
        self.breakdowns.watch.helped += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "a player got a car that had broken down going again",
        );
        None
    }

    /// What to say to a player who could get a car going, or is about to.
    pub(in crate::play::server) fn breakdown_prompt(
        &self,
        peer: PeerId,
        player: &Player,
    ) -> Option<String> {
        let broken = self
            .breakdowns
            .in_reach(player.place.to_ecef())
            .filter(|_| can_help(player))?;
        Some(match broken.helper {
            Some((helper, _)) if helper == peer => "You look at the engine".to_owned(),
            Some(_) => return None,
            None => "Press E to help get the car going".to_owned(),
        })
    }

    /// Has a player work on the car within reach that has broken down. Returns whether there
    /// was one.
    pub(in crate::play::server) fn help_driver(&mut self, peer: PeerId, seconds: f64) -> bool {
        let Some(player) = self.players.get_mut(&peer).filter(|p| can_help(p)) else {
            return false;
        };
        let here = player.place.to_ecef();
        if self.breakdowns.in_reach(here).is_none() {
            return false;
        }
        let takes_s = self.breakdowns.rules.takes_s.max(0.0);
        let Some(broken) = self
            .breakdowns
            .now
            .as_mut()
            .filter(|broken| broken.helper.is_none())
        else {
            return false;
        };
        broken.helper = Some((peer, takes_s));
        player.said = Some((
            "A hose has come off. You put it back on.".to_owned(),
            seconds + takes_s,
        ));
        true
    }
}

/// Whether a player is on their feet and able to work on a car.
fn can_help(player: &Player) -> bool {
    player.driving.is_none()
        && player.riding.is_none()
        && player.air.is_none()
        && player.character.is_alive()
        && !player.composure.is_down()
}

/// Takes away the hood and the driver.
fn clear(broken: &mut Breakdown, world: &mut World) {
    for entity in broken.shown.drain(..) {
        world.despawn(entity);
    }
}
