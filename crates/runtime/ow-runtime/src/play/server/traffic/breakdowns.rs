//! Cars that break down in traffic.
//!
//! Now and then one near a player pulls over to the kerb and stands there, signalling to
//! both sides, while its driver waits beside it. A hose has come off the engine, the tank is
//! empty or a tyre is flat. A player with what it takes can put that right, or tow the car to
//! where it is seen to, and else the driver goes on after a while. Everybody else goes round
//! it.

use super::towing::Tow;
use super::{Ride, RoadClass, Traffic, TrafficCar, moved_aside};
use crate::play::server::parts::show_parts;
use crate::play::server::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::{Catalogue, Effect, Inventory, Item, money_text};
use ow_math::{DVec3, SeededRng, Transform};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
use ow_traffic::{BreakdownRules, Fault, cruising_w};
use ow_vehicles::{CarKind, ElectricRules, FuelRules, Held, Parts, car_part};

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
/// Where the wheel is that has a flat tyre: the last one, at the kerb's side, how far back from
/// the middle of the car as a share of half its length. Whoever changes it or fills the tank
/// works there, this far beside the car, in metres.
const WHEEL_AT: f64 = -0.6;
const FLAT_WHEEL: usize = car_part::WHEELS + 3;
const WORKS_BESIDE_M: f64 = 0.4;
/// How far a car leans to a flat tyre, and how far it is raised on the jack there, in radians
/// to the right and backwards.
const SAGS_RAD: (f64, f64) = (0.035, 0.014);
const JACKED_RAD: (f64, f64) = (-0.05, -0.02);
/// Where the jack and the wheel that came off lie, as how far back from the middle of the car
/// as a share of half its length and how far beside it, in metres.
const JACK_AT: (f64, f64) = (-0.28, 0.12);
const WHEEL_LIES_AT: (f64, f64) = (-0.95, 0.75);
/// What is left in a tank that is as good as empty, and what a driver who waited for help has
/// in it then, as shares of a full one.
const FUMES: f64 = 0.002;
const BROUGHT: f64 = 0.15;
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
    /// What is wrong with the one that has broken down, while one has.
    pub fault: Option<Fault>,
    /// How many players took on a hook, and how many of them they brought to where they
    /// were seen to.
    pub hooked: u32,
    /// See [`BreakdownWatch::hooked`].
    pub towed: u32,
}

/// A car that has broken down.
struct Breakdown {
    /// Its number in the traffic.
    car: u64,
    fault: Fault,
    /// How long ago it broke down, in seconds, and how long it has stood.
    since_s: f64,
    stood_s: f64,
    /// What is seen of it but the car: the open hood and the driver. None until it stands.
    shown: Vec<Entity>,
    /// The jack and the wheel, while somebody changes that.
    laid_out: Vec<Entity>,
    /// Where somebody works on it: at its engine, or beside its last wheel.
    work_at: Geodetic,
    /// Who works on it, for how much longer, in seconds, and what they use up on it.
    helper: Option<Helper>,
}

impl Breakdown {
    /// One that has only just begun, of a car at a place.
    fn of(car: u64, fault: Fault, place: Geodetic) -> Self {
        Self {
            car,
            fault,
            since_s: 0.0,
            stood_s: 0.0,
            shown: Vec::new(),
            laid_out: Vec::new(),
            work_at: place,
            helper: None,
        }
    }
}

/// A car at the roadside that a tow truck could take: its number in the traffic, its kind,
/// where its middle is and the compass direction it faces, in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct TowedCar {
    pub(in crate::play::server) id: u64,
    pub(in crate::play::server) kind: CarKind,
    pub(in crate::play::server) place: Geodetic,
    pub(in crate::play::server) heading_rad: f64,
}

/// Somebody who works on a car.
struct Helper {
    peer: PeerId,
    left_s: f64,
    uses_up: Vec<String>,
}

/// What somebody lacks to put a car right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lacks {
    /// The driver has a spare wheel and no jack.
    Jack,
    /// Neither has the driver.
    JackAndWheel,
    Wheel,
    Petrol,
    /// A battery cannot be charged at the roadside.
    Tow,
}

/// The first thing of a kind that somebody carries.
fn carries<'a>(
    inventory: &Inventory,
    catalogue: &'a Catalogue,
    is: impl Fn(Effect) -> bool,
) -> Option<&'a Item> {
    let mut items = (inventory.stacks().iter()).filter_map(|stack| catalogue.get(&stack.item));
    items.find(|item| is(item.effect))
}

/// What somebody would use up on a car, as items, or what they lack.
fn brings<'a>(
    fault: Fault,
    electric: bool,
    inventory: &Inventory,
    catalogue: &'a Catalogue,
) -> Result<Vec<&'a Item>, Lacks> {
    let carries = |is: fn(Effect) -> bool| carries(inventory, catalogue, is);
    match fault {
        Fault::Engine => Ok(Vec::new()),
        Fault::Empty if electric => Err(Lacks::Tow),
        Fault::Empty => carries(|effect| matches!(effect, Effect::Petrol { .. }))
            .map(|can| vec![can])
            .ok_or(Lacks::Petrol),
        Fault::Tyre { has_spare } => {
            let jack = carries(|effect| effect == Effect::Jack);
            let wheel = carries(|effect| effect == Effect::Wheel);
            match (jack, wheel) {
                (Some(_), _) if has_spare => Ok(Vec::new()),
                (Some(_), Some(wheel)) => Ok(vec![wheel]),
                (Some(_), None) => Err(Lacks::Wheel),
                (None, _) if has_spare => Err(Lacks::Jack),
                (None, Some(_)) => Err(Lacks::Jack),
                (None, None) => Err(Lacks::JackAndWheel),
            }
        }
    }
}

/// The breakdowns of a session.
pub(in crate::play::server) struct Breakdowns {
    pub(in crate::play::server) rules: BreakdownRules,
    /// One at a time.
    now: Option<Breakdown>,
    /// When the next is due, in seconds after the start.
    next_s: Option<f64>,
    /// When the last one was over, in seconds after the start.
    over_s: Option<f64>,
    /// The one that was lifted off the roadside.
    pub(super) tow: Option<Tow>,
    pub(in crate::play::server) watch: BreakdownWatch,
}

impl Breakdowns {
    pub(in crate::play::server) fn new(rules: BreakdownRules) -> Self {
        Self {
            rules,
            now: None,
            next_s: None,
            over_s: None,
            tow: None,
            watch: BreakdownWatch::default(),
        }
    }

    /// The number in the traffic of the one that stands with nobody at work on it.
    pub(super) fn stands(&self) -> Option<u64> {
        let broken = self.now.as_ref()?;
        (!broken.shown.is_empty() && broken.helper.is_none()).then_some(broken.car)
    }

    /// Clears the place at the roadside whose car is on a hook. Gives what is wrong with it.
    pub(super) fn lifted(&mut self, world: &mut World) -> Option<Fault> {
        let mut broken = self.now.take()?;
        clear(&mut broken, world);
        Some(broken.fault)
    }

    /// Has the next one wait its time once one is over, `seconds` after the start.
    pub(super) fn over(&mut self, seconds: f64, seed: u64) {
        self.next_s = Some(seconds + self.rules.next_in_s(seed));
        self.over_s = Some(seconds);
    }

    /// The one that stands and can be worked on from a place in Earth-centred metres.
    fn in_reach(&self, here: DVec3) -> Option<&Breakdown> {
        self.now.as_ref().filter(|broken| {
            !broken.shown.is_empty()
                && broken.work_at.to_ecef().distance(here) < self.rules.reach_m.max(0.0)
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
    /// Has every car use up some of what is in its tank or battery in `dt` seconds. With
    /// nothing left a car goes on as long as it is let.
    pub(super) fn burn(&mut self, dt: f64, fuel: &FuelRules, electric: &ElectricRules) {
        if self.refuel.enabled < 0.5 || !fuel.is_burnt() {
            return;
        }
        for car in self.cars.iter_mut().filter(|car| car.ride == Ride::Car) {
            let watts = cruising_w(car.driver.speed_m_s, 0.0);
            let share = if car.kind.is_electric() {
                electric.drawn(watts, dt) * fuel.burns
            } else {
                fuel.burnt_l(watts, dt) / fuel.tank()
            };
            car.energy = (car.energy - share.max(0.0)).max(FUMES.min(car.energy));
        }
    }

    /// The car that breaks down next, if there is one that can near the players, best so many
    /// metres from one: one that has run out if it is to be that, and else any that has an
    /// engine.
    pub(in crate::play::server) fn to_break_down(
        &self,
        players: &[DVec3],
        is_dry: bool,
        likes_m: f64,
    ) -> Option<u64> {
        let mut best: Option<(f64, u64)> = None;
        for car in &self.cars {
            // An electric one has no engine to steam, and that of a van is not looked into.
            let is_ordinary = car.ride == Ride::Car
                && (if is_dry {
                    car.energy <= FUMES
                } else {
                    !car.kind.is_electric()
                })
                && !car.kind.is_large()
                && car.fills.is_none()
                && car.parks.is_none()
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
            // It would keep a fire engine from its station.
            if self.is_before_a_bay(here, TO_GO_M) {
                continue;
            }
            let away_m = players
                .iter()
                .map(|player| player.distance(here))
                .fold(f64::INFINITY, f64::min);
            let off_m = (away_m - likes_m).abs();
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
    /// Has the engine of a car in traffic give up, unless another has broken down already.
    pub(super) fn begin_breakdown(&mut self, id: u64) -> bool {
        if self.breakdowns.now.is_some() {
            return false;
        }
        let Some(car) = self.traffic.cars.iter_mut().find(|car| car.id == id) else {
            return false;
        };
        car.is_broken = true;
        self.breakdowns.watch.begun += 1;
        self.breakdowns.now = Some(Breakdown::of(id, Fault::Engine, car.place));
        true
    }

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
                self.breakdowns.over(seconds, tick);
            }
        } else if rules.enabled >= 0.5
            && tick.is_multiple_of(LOOK_EVERY_TICKS)
            && !self.scenario_brings_its_own()
        {
            let players = self.watchers();
            let is_due = seconds >= due_s;
            let last_s = self.breakdowns.over_s.unwrap_or(0.0);
            let dry = (seconds >= last_s + rules.apart_s.max(0.0))
                .then(|| self.traffic.to_break_down(&players, true, LIKES_M))
                .flatten();
            let fault = match dry {
                Some(_) => Fault::Empty,
                None => rules.fault(tick),
            };
            let chosen = dry.or_else(|| {
                let any = || self.traffic.to_break_down(&players, false, LIKES_M);
                is_due.then(any).flatten()
            });
            if let Some(car) = self
                .traffic
                .cars
                .iter_mut()
                .find(|car| Some(car.id) == chosen)
                .filter(|car| !Self::is_ceded(&self.ceded, car.place.to_ecef()))
            {
                car.is_broken = true;
                if fault == Fault::Engine {
                    let mut luck = SeededRng::new(car.id).fork(tick);
                    self.car_fires.breaks_down(car.id, &mut luck);
                }
                if fault == Fault::Empty {
                    car.energy = 0.0;
                }
                if matches!(fault, Fault::Tyre { .. }) {
                    self.noise.make(NoiseKind::Burst, car.place.to_ecef(), 0.0);
                }
                self.breakdowns.watch.begun += 1;
                self.breakdowns.now = Some(Breakdown::of(car.id, fault, car.place));
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a car breaks down with {} at {:.5}, {:.5}",
                        named(fault),
                        car.place.latitude_deg(),
                        car.place.longitude_deg()
                    ),
                );
            }
        }
        let standing = self.breakdowns.now.as_ref();
        self.breakdowns.watch.stands_at = standing
            .filter(|broken| !broken.shown.is_empty())
            .map(|broken| broken.work_at);
        self.breakdowns.watch.fault = standing.map(|broken| broken.fault);
        self.step_tow(dt, context);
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
            let at_engine = broken.fault == Fault::Engine;
            broken.work_at = if at_engine {
                car.beside(half_long_m * ENGINE_AT, 0.0)
            } else {
                car.beside(half_long_m * WHEEL_AT, half_wide_m + WORKS_BESIDE_M)
            };
            if matches!(broken.fault, Fault::Tyre { .. }) {
                car.leans_rad = SAGS_RAD;
            }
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
                && at_engine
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
            // They look at the engine, or back at the wheel or the lid of the tank.
            let quarters = if at_engine { 1.0 } else { 3.0 };
            let faces_rad = car.heading_rad - std::f64::consts::FRAC_PI_4 * quarters;
            let place = Self::person_transform(stands, faces_rad);
            broken
                .shown
                .push(spawn_replicated(context.world, place, driver).0);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "it stands at the kerb with {} at {:.5}, {:.5}",
                    named(broken.fault),
                    broken.work_at.latitude_deg(),
                    broken.work_at.longitude_deg()
                ),
            );
            return Some(broken);
        }
        broken.stood_s += dt;
        // Whoever works on it has to stay with it.
        let mut goes_for = None;
        if let Some(helper) = broken.helper.as_mut() {
            helper.left_s -= dt;
            let is_done = helper.left_s <= 0.0;
            let peer = helper.peer;
            let is_there = self.players.get(&peer).is_some_and(|player| {
                can_help(player)
                    && player.place.to_ecef().distance(broken.work_at.to_ecef()) < rules.reach_m
            });
            if !is_there {
                broken.helper = None;
                broken.puts_wheel_back(car, context.world);
            } else if is_done {
                goes_for = Some(peer);
            }
        }
        if goes_for.is_none() && broken.stood_s < rules.stands_s {
            return Some(broken);
        }
        let mut used = Vec::new();
        let catalogue = &self.town.catalogue;
        let helper = broken.helper.take();
        let mut litres = 0.0;
        if let Some((helper, player)) =
            helper.and_then(|helper| Some((helper, self.players.get_mut(&goes_for?)?)))
        {
            for id in helper.uses_up {
                // Somebody who has sold it since is not paid for it.
                if player.inventory.remove(&id, 1).is_ok()
                    && let Some(item) = catalogue.get(&id)
                {
                    used.push(item.price_cents);
                    if let Effect::Petrol { litres: poured } = item.effect {
                        litres += poured.max(0.0);
                    }
                } else {
                    broken.puts_wheel_back(car, context.world);
                    return Some(broken);
                }
            }
        }
        car.is_broken = false;
        car.leans_rad = (0.0, 0.0);
        if !car.kind.is_electric() {
            self.noise
                .make(NoiseKind::Starter, car.place.to_ecef(), 0.0);
        }
        if broken.fault == Fault::Empty {
            car.energy = if goes_for.is_some() {
                (litres / self.garage.fuel.tank()).clamp(FUMES * 2.0, 1.0)
            } else {
                BROUGHT
            };
        }
        broken.puts_wheel_back(car, context.world);
        car.leans_rad = (0.0, 0.0);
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
        let cents = rules.thanks_for_cents(used.iter().sum());
        player.inventory.money_cents += cents;
        let thanks = if cents > 0 {
            format!(" The driver gave you {}.", money_text(cents))
        } else {
            String::new()
        };
        player.said = Some((
            match broken.fault {
                Fault::Engine => format!("The car runs again.{thanks}"),
                Fault::Empty => format!("That is enough to get to a pump.{thanks}"),
                Fault::Tyre { .. } => format!("The new wheel is on.{thanks}"),
            },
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

    /// What is heard now of somebody who works on a car, and where, in Earth-centred metres.
    /// The jack is turned in the first of the shares of the time a wheel takes, and from the
    /// second on.
    pub(in crate::play::server) fn heard_at_the_roadside(
        &self,
        jacks: (f64, f64),
    ) -> Option<(NoiseKind, DVec3)> {
        let broken = self.breakdowns.now.as_ref()?;
        let helper = broken.helper.as_ref()?;
        let takes_s = self.breakdowns.rules.work_s(broken.fault).max(1e-3);
        let share = 1.0 - helper.left_s / takes_s;
        let kind = match broken.fault {
            Fault::Empty => NoiseKind::Pours,
            Fault::Tyre { .. } if share < jacks.0 || share > jacks.1 => NoiseKind::Jack,
            Fault::Engine | Fault::Tyre { .. } => NoiseKind::Ratchet,
        };
        Some((kind, broken.work_at.to_ecef()))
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
        let words = match &broken.helper {
            Some(helper) if helper.peer == peer => match broken.fault {
                Fault::Engine => "You look at the engine",
                Fault::Empty => "You pour the petrol in",
                Fault::Tyre { .. } => "You change the wheel",
            },
            Some(_) => return None,
            None => match self.brings_for(broken, player) {
                Ok(_) => match broken.fault {
                    Fault::Engine => "Press E to help get the car going",
                    Fault::Empty => "Press E to pour your can of petrol in",
                    Fault::Tyre { .. } => "Press E to change the wheel",
                },
                Err(Lacks::Jack) => "This car has a flat tyre. It takes a car jack",
                Err(Lacks::Wheel) => "This car has a flat tyre. It takes a spare wheel",
                Err(Lacks::JackAndWheel) => {
                    "This car has a flat tyre. It takes a car jack and a spare wheel"
                }
                Err(Lacks::Petrol) => {
                    "This car is out of petrol. It takes a can of petrol, or a tow truck"
                }
                Err(Lacks::Tow) => "This car's battery is flat. It takes a tow truck",
            },
        };
        Some(words.to_owned())
    }

    /// What a player would use up on a car that has broken down, or what they lack.
    fn brings_for(&self, broken: &Breakdown, player: &Player) -> Result<Vec<&Item>, Lacks> {
        let car = self.traffic.cars.iter().find(|car| car.id == broken.car);
        let electric = car.is_some_and(|car| car.kind.is_electric());
        let catalogue = &self.town.catalogue;
        brings(broken.fault, electric, &player.inventory, catalogue)
    }

    /// Has a player work on the car within reach that has broken down. Returns whether there
    /// was one.
    pub(in crate::play::server) fn help_driver(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get(&peer).filter(|p| can_help(p)) else {
            return false;
        };
        let Some(broken) = self.breakdowns.in_reach(player.place.to_ecef()) else {
            return false;
        };
        let fault = broken.fault;
        // Whoever lacks something has been told what, and may mean something else.
        let Ok(items) = self.brings_for(broken, player) else {
            return false;
        };
        let uses_up = items.into_iter().map(|item| item.id.clone()).collect();
        let takes_s = self.breakdowns.rules.work_s(fault);
        let seconds = context.clock.simulated_seconds();
        let Some(broken) = self
            .breakdowns
            .now
            .as_mut()
            .filter(|broken| broken.helper.is_none())
        else {
            return false;
        };
        broken.helper = Some(Helper {
            peer,
            left_s: takes_s,
            uses_up,
        });
        let said = match fault {
            Fault::Engine => "A hose has come off. You put it back on.",
            Fault::Empty => "You pour your can of petrol into the tank.",
            Fault::Tyre { .. } => {
                let cars = &mut self.traffic.cars;
                if let Some(car) = cars.iter_mut().find(|car| car.id == broken.car) {
                    broken.takes_wheel_off(car, context.world);
                }
                "You jack the car up and take the wheel off."
            }
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said.to_owned(), seconds + takes_s));
        }
        true
    }
}

impl Breakdown {
    /// Shows the car raised on the jack, with the wheel that came off beside it.
    fn takes_wheel_off(&mut self, car: &mut TrafficCar, world: &mut World) {
        car.leans_rad = JACKED_RAD;
        let whole = Parts::WHOLE.with(FLAT_WHEEL, Held::Off);
        show_parts(world, car.entity, whole);
        let (half_wide_m, half_long_m) = car.half_m;
        for (prop, (back, beside_m)) in
            [(Prop::CarJack, JACK_AT), (Prop::SpareWheel, WHEEL_LIES_AT)]
        {
            let mut at = car.beside(half_long_m * back, half_wide_m + beside_m);
            let size = prop.size_m();
            at.height_m += f64::from(size.y) * 0.5;
            let turn = std::f64::consts::FRAC_PI_2;
            let look = Appearance::Primitive {
                shape: PrimitiveShape::Prop(prop),
                size,
                color: [0.3, 0.3, 0.32, 1.0],
            };
            let stands = PlayServer::person_transform(at, car.heading_rad - turn);
            self.laid_out.push(spawn_replicated(world, stands, look).0);
        }
    }

    /// Lets the car down again on four wheels.
    fn puts_wheel_back(&mut self, car: &mut TrafficCar, world: &mut World) {
        if self.laid_out.is_empty() {
            return;
        }
        for entity in self.laid_out.drain(..) {
            world.despawn(entity);
        }
        car.leans_rad = SAGS_RAD;
        show_parts(world, car.entity, Parts::WHOLE);
    }
}

/// What is wrong, for the log.
fn named(fault: Fault) -> &'static str {
    match fault {
        Fault::Engine => "its engine steaming",
        Fault::Empty => "nothing left to go on",
        Fault::Tyre { .. } => "a flat tyre",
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

/// Takes away the hood, the driver and what lies about.
fn clear(broken: &mut Breakdown, world: &mut World) {
    for entity in broken.shown.drain(..).chain(broken.laid_out.drain(..)) {
        world.despawn(entity);
    }
}
