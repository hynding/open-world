//! Cars that lose fuel and burn, the players' own and those of the traffic, and what else has
//! an engine: motorcycles, boats and aircraft (see [`crafts`]).
//!
//! A hard blow opens a tank or lights an engine, a breakdown may end in flames, and a fire
//! may reach the next car. First there is smoke and a driver who pulls over and gets out,
//! then flames until the car is a black shell. Fire crews, a broken hydrant and a
//! helicopter's bucket put it out. It never reaches trees or buildings.

mod crafts;

use super::craft::CraftUnit;
use super::town::apart;
use super::trams::moved;
use super::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_destruction::{CarFireRules, Flaming};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, SeededRng, Transform, Vec3};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, NetId, StandIn};
use ow_sound::NoiseKind;

/// How often it is looked what catches fire and who is told, in ticks.
const LOOK_EVERY_TICKS: u64 = 30;
/// How long word of it is shown, in seconds, and how long until it is told again.
const TOLD_FOR_S: f64 = 4.0;
const TOLD_EVERY_S: f64 = 12.0;
/// A burnt car as linear red, green and blue.
const SOOT: [f32; 3] = [0.018, 0.016, 0.015];
/// How far apart the steps are in which a car turns black, as a share.
const SOOT_STEP: f64 = 0.125;
/// The size of what shows a fire: as wide as an engine, in metres. Its height is that of the
/// flames, and this much while there is only smoke.
const ENGINE_M: f32 = 1.3;
const SMOKE_M: f64 = 0.6;
/// How far towards its back a car's tank is, as a share of half its length.
const TANK_AT: f64 = 0.55;
/// How wide what shows a fire is that is not on the road, in metres: no soot lies under it.
const ALOFT_M: f32 = 0.02;
/// How long a car that was put out goes on smoking, in seconds.
const SMOKES_AFTER_S: f64 = 25.0;
/// How thick fuel lies on a road, in metres, how far across it gets, and by what steps the
/// pool is shown to grow.
const POOL_THICK_M: f64 = 0.0035;
const POOL_MOST_M: f64 = 4.0;
const POOL_STEP_M: f64 = 0.4;
/// How far a car goes from the pool under it before it begins another, in metres, and how
/// long one is there before it has dried, in seconds.
const POOL_LEFT_M: f64 = 2.5;
const POOL_DRIES_S: f64 = 120.0;
/// Fuel, as linear red, green, blue and alpha.
const FUEL: [f32; 4] = [0.05, 0.045, 0.055, 1.0];
/// How far from a fire fuel on the road is lit by it, in metres.
const LIGHTS_FUEL_M: f64 = 4.0;
/// How far behind it and to its side the driver waits, in metres.
const WAITS_BEHIND_M: f64 = 9.0;
const WAITS_ASIDE_M: f64 = 2.2;
/// How far off a player a car catches fire that is asked to, at most, in metres.
const ASKED_WITHIN_M: f64 = 150.0;
/// How far off one that drives catches fire best, in metres.
const LIKES_M: f64 = 45.0;
/// Mixed into the session's number for what catches fire.
const SALT: u64 = 0x6361_725f_6669_7265;
/// The most cars that burn at once.
const MOST: usize = 8;

/// A request about a car, put in the server's world as a resource by a tool or a check. It is
/// taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BurnCar {
    /// The nearest car of the traffic is to catch fire.
    InTraffic,
    /// The car nearest to the first player that is theirs to drive is to catch fire.
    Own,
    /// The tank of that car is to open.
    OpenTank,
    /// The motorcycle, boat or aircraft nearest to the first player is to catch fire.
    Craft,
}

/// What has come of burning cars in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CarFireWatch {
    /// How many cars lose fuel now, how many smoke and how many burn with flames.
    pub leaking: usize,
    /// See [`CarFireWatch::leaking`].
    pub smoking: usize,
    /// See [`CarFireWatch::leaking`].
    pub burning: usize,
    /// How many have caught fire in this session, and how many of them from another.
    pub lit: u32,
    /// See [`CarFireWatch::lit`].
    pub spread: u32,
    /// How many were put out, and how many burnt out.
    pub put_out: u32,
    /// See [`CarFireWatch::put_out`].
    pub burnt_out: u32,
    /// How many boats went down when they were burnt out.
    pub sunk: u32,
    /// Where the last one is or was.
    pub place: Option<Geodetic>,
}

/// Which car it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Which {
    /// One that players drive, by its place in the list and its number.
    Ours(usize, NetId),
    /// One of the traffic, by its number.
    Traffic(u64),
    /// A motorcycle, a boat or an aircraft, by its number.
    Craft(NetId),
}

/// A car as a fire sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Hull {
    /// Where its middle is, on the ground.
    pub(super) place: Geodetic,
    /// The compass direction it faces, in radians.
    pub(super) heading_rad: f64,
    /// Half its width and half its length, in metres.
    pub(super) half_m: (f64, f64),
    /// How fast it goes, in metres per second.
    pub(super) speed_m_s: f64,
    pub(super) is_electric: bool,
    /// How full its tank or battery is, 0 to 1.
    pub(super) fuel: f64,
    /// Whether somebody of the town drives it.
    pub(super) has_driver: bool,
    /// Where its flames are and how high they get.
    pub(super) flaming: Flaming,
    /// Whether it is on dry land, where fuel lies under it.
    pub(super) on_land: bool,
}

impl Hull {
    /// The ground that a thing which is no car takes up, `half_m` from its middle each way, in
    /// metres.
    pub(super) fn of_a_thing(place: Geodetic, half_m: f64) -> Self {
        Self {
            place,
            heading_rad: 0.0,
            half_m: (half_m, half_m),
            speed_m_s: 0.0,
            is_electric: false,
            fuel: 0.0,
            has_driver: false,
            flaming: Flaming::CAR,
            on_land: true,
        }
    }

    /// Whether it is in the air.
    fn is_up(&self) -> bool {
        self.flaming.flies && !self.on_land
    }

    /// How far from its side a place is, in metres: 0 inside it.
    pub(super) fn off_m(&self, place: Geodetic) -> f64 {
        let (right, ahead) = self.seen_from_it(place);
        let wide = (right.abs() - self.half_m.0).max(0.0);
        let long = (ahead.abs() - self.half_m.1).max(0.0);
        wide.hypot(long)
    }

    /// How far to its right and ahead of it a place is, in metres.
    fn seen_from_it(&self, place: Geodetic) -> (f64, f64) {
        let to = LocalFrame::at(self.place).to_local(place.to_ecef());
        let (sin, cos) = self.heading_rad.sin_cos();
        (to.x * cos + to.z * sin, to.x * sin - to.z * cos)
    }

    /// How much room there is between this one and another, in metres, as if the other stood
    /// along or across it.
    fn gap_m(&self, other: &Self) -> f64 {
        let (right, ahead) = self.seen_from_it(other.place);
        let (sin, cos) = (other.heading_rad - self.heading_rad).sin_cos();
        let (wide, long) = other.half_m;
        let (its_wide, its_long) = (
            wide * cos.abs() + long * sin.abs(),
            wide * sin.abs() + long * cos.abs(),
        );
        let aside = (right.abs() - self.half_m.0 - its_wide).max(0.0);
        let along = (ahead.abs() - self.half_m.1 - its_long).max(0.0);
        aside.hypot(along)
    }
}

/// A blow on a car, kept until it is looked at what came of it.
struct Blow {
    on: Which,
    share: f64,
    from_behind: f64,
    health: f64,
}

/// Fuel on the road.
struct Pool {
    entity: Entity,
    at: Geodetic,
    across_m: f64,
    /// How long it has not grown, in seconds.
    still_s: f64,
}

/// How far a fire has come.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// Its fuel runs out on the road.
    Leaks,
    /// It smokes or burns, since so many seconds.
    Burns(f64),
    /// It was put out and smokes for so many seconds more.
    Out(f64),
}

/// A car that loses fuel or burns.
struct Case {
    number: u32,
    of: Which,
    stage: Stage,
    is_open: bool,
    /// Whether there was fuel in its tank when it began to burn.
    had_fuel: bool,
    /// What shows the fire, and the driver who got out of it.
    fire: Option<Entity>,
    driver: Option<Entity>,
    pool: Option<Pool>,
    /// The step of black it was last shown with.
    soot: u8,
    has_burst: bool,
    told_s: f64,
}

impl Case {
    /// How long it has burnt, in seconds, if it does.
    fn burns_s(&self) -> Option<f64> {
        match self.stage {
            Stage::Burns(since_s) => Some(since_s),
            _ => None,
        }
    }
}

/// The burning cars of a session.
#[derive(Default)]
pub(super) struct CarFires {
    pub(super) rules: CarFireRules,
    blows: Vec<Blow>,
    /// Cars that are to begin to smoke.
    asked: Vec<Which>,
    cases: Vec<Case>,
    /// Pools whose car is gone from them.
    left: Vec<Pool>,
    /// Places that water has come down on since the last tick, with how far it reached, in
    /// metres.
    wetted: Vec<(Geodetic, f64)>,
    numbered: u32,
    hour: Option<i64>,
    is_asked: bool,
    watch: CarFireWatch,
}

/// A paint blackened by as much as `spread` says, 0 to 1.
pub(super) fn charred(paint: [f32; 4], spread: f64) -> [f32; 4] {
    let black = spread.clamp(0.0, 1.0) as f32;
    let mix = |paint: f32, soot: f32| paint + (soot - paint) * black;
    let [red, green, blue, alpha] = paint;
    let [soot_red, soot_green, soot_blue] = SOOT;
    [
        mix(red, soot_red),
        mix(green, soot_green),
        mix(blue, soot_blue),
        alpha,
    ]
}

impl CarFires {
    pub(super) fn new(rules: CarFireRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// Notes a blow that took `share` of a car's strength and left `health`, when what
    /// struck it lay `towards` in the car's own axes.
    pub(super) fn struck(&mut self, on: Which, towards: Vec3, share: f64, health: f64) {
        let far = f64::from(towards.x.abs().max(towards.z.abs())).max(1e-6);
        if share > 0.0 {
            self.blows.push(Blow {
                on,
                share,
                from_behind: (f64::from(towards.z) / far).clamp(0.0, 1.0),
                health,
            });
        }
    }

    /// Has an engine of the traffic that steams catch fire, if luck has it so.
    pub(super) fn breaks_down(&mut self, id: u64, rng: &mut SeededRng) {
        if rng.chance(self.rules.breakdown_lights.clamp(0.0, 1.0)) {
            self.asked.push(Which::Traffic(id));
        }
    }

    /// Asks for a car near the players to catch fire. Returns false when the rules have none.
    pub(super) fn ask(&mut self) -> bool {
        self.is_asked = self.rules.enabled >= 0.5;
        self.is_asked
    }

    /// Lets water down on a place that reaches so many metres.
    pub(super) fn wet(&mut self, place: Geodetic, within_m: f64) {
        self.wetted.push((place, within_m));
    }

    /// The number of the case of a car in the list, begun if there is none yet.
    fn case_of(&mut self, which: Which) -> Option<usize> {
        let cases = &mut self.cases;
        if let Some(index) = cases.iter().position(|case| case.of == which) {
            return Some(index);
        }
        if cases.len() >= MOST {
            return None;
        }
        self.numbered += 1;
        cases.push(Case {
            number: self.numbered,
            of: which,
            stage: Stage::Leaks,
            is_open: false,
            had_fuel: false,
            fire: None,
            driver: None,
            pool: None,
            soot: 0,
            has_burst: false,
            told_s: f64::NEG_INFINITY,
        });
        Some(cases.len() - 1)
    }

    /// Whether a car that players drive smokes or burns.
    pub(super) fn is_alight(&self, car: NetId) -> bool {
        self.cases.iter().any(|case| {
            matches!(case.of, Which::Ours(_, id) if id == car) && case.burns_s().is_some()
        })
    }

    /// The cases of those of a list of motorcycles, boats and aircraft that smoke or burn.
    fn alight_among(&self, crafts: &[NetId]) -> Vec<u32> {
        let cases = self.cases.iter().filter(|case| case.burns_s().is_some());
        cases
            .filter(|case| matches!(case.of, Which::Craft(id) if crafts.contains(&id)))
            .map(|case| case.number)
            .collect()
    }

    /// Closes the hole in the tank of a car that players drive, as whoever mends it does.
    pub(super) fn closes_tank(&mut self, car: NetId) {
        for case in &mut self.cases {
            if matches!(case.of, Which::Ours(_, id) | Which::Craft(id) if id == car) {
                case.is_open = false;
            }
        }
    }

    /// Puts one out, as a crew does.
    pub(super) fn put_out(&mut self, number: u32) {
        for case in self.cases.iter_mut().filter(|case| case.number == number) {
            if case.burns_s().is_some() {
                case.stage = Stage::Out(SMOKES_AFTER_S);
                case.is_open = false;
                self.watch.put_out += 1;
            }
        }
    }
}

impl PlayServer {
    /// Where a car is, if it is still there.
    fn hull_of(&self, which: Which) -> Option<Hull> {
        match which {
            Which::Traffic(id) => {
                let mut hulls = self.traffic.hulls();
                hulls
                    .find(|(number, _)| *number == id)
                    .map(|(_, hull)| hull)
            }
            Which::Ours(index, net_id) => {
                let unit = self.cars.get(index)?;
                let rest_m = f64::from(unit.car.rest_height_m());
                (!unit.gone && unit.net_id == net_id).then(|| Hull {
                    place: Geodetic {
                        height_m: unit.place.height_m - rest_m,
                        ..unit.place
                    },
                    heading_rad: unit.heading_rad,
                    half_m: (unit.made.width_m * 0.5, unit.made.length_m * 0.5),
                    speed_m_s: f64::from(unit.car.speed_m_s),
                    is_electric: unit.electric,
                    fuel: unit.fuel,
                    has_driver: false,
                    flaming: Flaming::CAR,
                    on_land: true,
                })
            }
            Which::Craft(id) => {
                let unit = self.crafts.iter().find(|unit| unit.net_id == id)?;
                self.craft_hull(unit)
            }
        }
    }

    /// Every car a fire could reach.
    pub(super) fn all_hulls(&self) -> Vec<(Which, Hull)> {
        let ours = self.cars.iter().enumerate().filter_map(|(index, unit)| {
            let which = Which::Ours(index, unit.net_id);
            self.hull_of(which).map(|hull| (which, hull))
        });
        let traffic = self.traffic.hulls();
        let crafts = self.crafts.iter().filter_map(|unit| {
            let hull = self.craft_hull(unit)?;
            Some((Which::Craft(unit.net_id), hull))
        });
        ours.chain(traffic.map(|(id, hull)| (Which::Traffic(id), hull)))
            .chain(crafts)
            .collect()
    }

    /// The cars that burn or smoke, each with its number.
    pub(super) fn cars_alight(&self) -> Vec<(u32, Geodetic)> {
        let cases = self.car_fires.cases.iter();
        cases
            .filter(|case| case.burns_s().is_some())
            .filter_map(|case| Some((case.number, self.hull_of(case.of)?.place)))
            .collect()
    }

    /// One tick of the burning cars.
    pub(super) fn step_car_fires(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let now_s = context.clock.simulated_seconds();
        let tick = context.clock.tick().0;
        let blows = std::mem::take(&mut self.car_fires.blows);
        let asked = std::mem::take(&mut self.car_fires.asked);
        let wetted = std::mem::take(&mut self.car_fires.wetted);
        let request = context.world.remove_resource::<BurnCar>();
        if self.car_fires.rules.enabled < 0.5 {
            context.world.insert_resource(self.car_fires.watch);
            return;
        }
        let seed = self.config.weather_seed ^ SALT;
        let mut rng = SeededRng::new(seed).fork(tick);
        self.car_fires_by_chance(now_s, seed);
        self.take_request(request, context);
        for which in asked {
            self.light_car(which, context);
        }
        self.look_at_blows(blows, &mut rng, context);
        for (place, within_m) in wetted {
            let near = self.cars_alight();
            for (number, _) in near.iter().filter(|(_, at)| apart(place, *at).0 < within_m) {
                self.car_fires.put_out(*number);
            }
        }
        let looks = tick.is_multiple_of(LOOK_EVERY_TICKS);
        self.sink_burnt_boats(dt, context);
        self.warn_of_fire(tick);
        if looks {
            self.sea_puts_crafts_out();
        }
        if looks && !self.car_fires.cases.is_empty() {
            self.spread_car_fires(dt * LOOK_EVERY_TICKS as f64, &mut rng, context);
        }
        let mut cases = std::mem::take(&mut self.car_fires.cases);
        cases.retain_mut(|case| {
            let goes_on = self.step_case(case, dt, now_s, context);
            if !goes_on {
                for entity in [case.fire.take(), case.driver.take()].into_iter().flatten() {
                    context.world.despawn(entity);
                }
                self.car_fires.left.extend(case.pool.take());
            }
            goes_on
        });
        self.car_fires.cases.append(&mut cases);
        for pool in &mut self.car_fires.left {
            pool.still_s += dt;
            if pool.still_s >= POOL_DRIES_S {
                context.world.despawn(pool.entity);
            }
        }
        self.car_fires
            .left
            .retain(|pool| pool.still_s < POOL_DRIES_S);
        let smokes_s = self.car_fires.rules.smokes_s;
        let watch = &mut self.car_fires.watch;
        let burns = || self.car_fires.cases.iter().filter_map(Case::burns_s);
        watch.smoking = burns().filter(|since_s| *since_s <= smokes_s).count();
        watch.burning = burns().filter(|since_s| *since_s > smokes_s).count();
        watch.leaking = self
            .car_fires
            .cases
            .iter()
            .filter(|case| case.is_open)
            .count();
        context.world.insert_resource(*watch);
    }

    /// Asks for a car to catch fire in some hours of the world.
    fn car_fires_by_chance(&mut self, now_s: f64, seed: u64) {
        let hour = (self.world_time(now_s).julian_day() * 24.0).floor() as i64;
        let is_new = self
            .car_fires
            .hour
            .replace(hour)
            .is_some_and(|last| last != hour);
        let chance = (self.car_fires.rules.a_day / 24.0).clamp(0.0, 1.0);
        if is_new
            && !self.scenario_brings_its_own()
            && SeededRng::new(seed)
                .fork(hour.unsigned_abs())
                .chance(chance)
        {
            self.car_fires.ask();
        }
    }

    /// Does what a tool, a check or a script asked for.
    fn take_request(&mut self, request: Option<BurnCar>, context: &mut ServerContext<'_>) {
        let is_asked = std::mem::take(&mut self.car_fires.is_asked);
        let from_traffic = is_asked || request == Some(BurnCar::InTraffic);
        let players = self.watchers();
        if players.is_empty() {
            return;
        }
        // From whoever is nearest, so that on a server it is not always by the same player.
        let off_m = |at: Geodetic| {
            let at = at.to_ecef();
            let all = players.iter().map(|eye| eye.distance(at));
            all.fold(f64::INFINITY, f64::min)
        };
        let nearest = |is_one: fn(&Which) -> bool| {
            let hulls = self.all_hulls().into_iter();
            hulls
                .filter(|(which, _)| is_one(which))
                .map(|(which, hull)| (off_m(hull.place), which))
                .filter(|(away_m, _)| *away_m < ASKED_WITHIN_M)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, which)| which)
        };
        let own = nearest(|which| matches!(which, Which::Ours(..)));
        let others = nearest(|which| matches!(which, Which::Traffic(_)));
        if request == Some(BurnCar::Craft) {
            if let Some(which) = nearest(|which| matches!(which, Which::Craft(_))) {
                self.light_car(which, context);
            }
            return;
        }
        if from_traffic {
            // One that drives by and has room to pull over is more to see than one at the
            // kerb, and one that drives anywhere near more than one far off.
            let hull = |id: u64| self.hull_of(Which::Traffic(id));
            let away_m = |hull: &Hull| off_m(hull.place);
            let pulls_over = self
                .traffic
                .to_break_down(&players, false, LIKES_M)
                .filter(|id| hull(*id).is_some_and(|hull| away_m(&hull) < LIKES_M * 2.0))
                .map(Which::Traffic);
            let drives = || {
                let hulls = self.traffic.hulls();
                hulls
                    .filter(|(_, hull)| hull.has_driver && hull.speed_m_s > 1.0)
                    .map(|(id, hull)| ((away_m(&hull) - LIKES_M).abs(), id))
                    .filter(|(off_m, _)| *off_m < LIKES_M * 0.7)
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, id)| Which::Traffic(id))
            };
            if let Some(which) = pulls_over.or_else(drives).or(others) {
                self.light_car(which, context);
            }
        }
        if let (Some(BurnCar::Own | BurnCar::OpenTank), Some(which)) = (request, own) {
            if request == Some(BurnCar::Own) {
                self.light_car(which, context);
            } else {
                self.open_tank(which, context);
            }
        }
    }

    /// Looks what comes of blows on cars.
    fn look_at_blows(
        &mut self,
        blows: Vec<Blow>,
        rng: &mut SeededRng,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.car_fires.rules;
        for blow in blows {
            let Some(hull) = self.hull_of(blow.on) else {
                continue;
            };
            if rules.opens_tank(blow.share, blow.from_behind) {
                self.open_tank(blow.on, context);
            }
            // A scrape along a wreck lights nothing.
            let is_hard = blow.share >= rules.opens_from * 0.5;
            if is_hard
                && blow.health < rules.lights_below
                && rng.chance(crafts::lights_a_blow(&rules, &hull).clamp(0.0, 1.0))
            {
                self.light_car(blow.on, context);
            }
        }
    }

    /// Opens a car's tank, if it has one with something in it.
    fn open_tank(&mut self, which: Which, context: &mut ServerContext<'_>) {
        let has_tank = self
            .hull_of(which)
            .is_some_and(|hull| !hull.is_electric && hull.fuel > 0.0);
        if !has_tank {
            return;
        }
        let index = self.car_fires.case_of(which);
        let case = index.and_then(|index| self.car_fires.cases.get_mut(index));
        if let Some(case) = case.filter(|case| !case.is_open) {
            case.is_open = true;
            // Word of the blow itself is read first.
            case.told_s = context.clock.simulated_seconds() - TOLD_EVERY_S + TOLD_FOR_S;
            context
                .ports
                .telemetry
                .log(Severity::Info, "play", "fuel runs out of a car");
        }
    }

    /// Has a car begin to smoke. Returns whether it did.
    fn light_car(&mut self, which: Which, context: &mut ServerContext<'_>) -> bool {
        let Some(hull) = self.hull_of(which) else {
            return false;
        };
        let index = self.car_fires.case_of(which);
        let Some(case) = index
            .and_then(|index| self.car_fires.cases.get_mut(index))
            // What has burnt does not burn again.
            .filter(|case| case.stage == Stage::Leaks)
        else {
            return false;
        };
        case.stage = Stage::Burns(0.0);
        case.told_s = f64::NEG_INFINITY;
        case.had_fuel = !hull.is_electric && hull.fuel > 0.05;
        self.car_fires.watch.lit += 1;
        self.car_fires.watch.place = Some(hull.place);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "{} begins to smoke at {:.6}, {:.6}",
                if matches!(which, Which::Craft(_)) {
                    hull.flaming.called
                } else {
                    "a car"
                },
                hull.place.latitude_deg(),
                hull.place.longitude_deg()
            ),
        );
        true
    }

    /// Has fires reach fuel on the road and the cars beside them.
    fn spread_car_fires(
        &mut self,
        seconds: f64,
        rng: &mut SeededRng,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.car_fires.rules;
        let flames: Vec<(Which, Hull)> = self
            .car_fires
            .cases
            .iter()
            .filter(|case| case.burns_s().is_some_and(|since| since > rules.smokes_s))
            .filter_map(|case| Some((case.of, self.hull_of(case.of)?)))
            .collect();
        let gas: Vec<Geodetic> = self.gas.flames().collect();
        let mut lights: Vec<(Which, bool)> = Vec::new();
        let may = CarFireRules::chance_in(rules.lights_a_minute, seconds);
        for case in &self.car_fires.cases {
            if !case.is_open || case.burns_s().is_some() {
                continue;
            }
            let pool = case.pool.as_ref().map(|pool| pool.at);
            let by_fire = pool.is_some_and(|pool| {
                let burning = flames
                    .iter()
                    .any(|(_, hull)| hull.off_m(pool) < LIGHTS_FUEL_M);
                burning || gas.iter().any(|at| apart(*at, pool).0 < LIGHTS_FUEL_M)
            });
            if by_fire || rng.chance(may) {
                lights.push((case.of, by_fire));
            }
        }
        if !flames.is_empty() {
            let chance = CarFireRules::chance_in(rules.spreads_a_minute, seconds);
            for (which, hull) in self.all_hulls() {
                let is_beside = flames.iter().any(|(of, fire)| {
                    *of != which
                        && fire.place.to_ecef().distance(hull.place.to_ecef()) < 20.0
                        && fire.gap_m(&hull) < rules.spreads_within_m
                });
                if is_beside && hull.speed_m_s.abs() < 1.0 && rng.chance(chance) {
                    lights.push((which, true));
                }
            }
        }
        for (which, by_another) in lights {
            if self.light_car(which, context) && by_another {
                self.car_fires.watch.spread += 1;
            }
        }
    }

    /// One tick of a car that loses fuel or burns. Returns whether it goes on.
    fn step_case(
        &mut self,
        case: &mut Case,
        dt: f64,
        now_s: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(hull) = self.hull_of(case.of) else {
            return false;
        };
        let rules = self.car_fires.rules;
        if case.is_open {
            let lost = (dt / rules.runs_out_s.max(1.0)).min(hull.fuel);
            self.take_fuel(case.of, lost);
            self.pool_grows(case, &hull, lost * self.garage.fuel.tank(), context);
            case.is_open = hull.fuel > lost;
        } else if let Some(pool) = case.pool.take() {
            self.car_fires.left.push(pool);
        }
        let flame_m = match &mut case.stage {
            Stage::Leaks => {
                let words = format!("Your {} is losing fuel.", hull.flaming.name());
                if now_s - case.told_s >= TOLD_EVERY_S && self.tell_aboard(case.of, &words, now_s) {
                    case.told_s = now_s;
                }
                return case.is_open;
            }
            Stage::Out(left_s) => {
                *left_s -= dt;
                if *left_s <= 0.0 {
                    return false;
                }
                0.0
            }
            Stage::Burns(since_s) => {
                *since_s += dt;
                let since_s = *since_s;
                if since_s >= rules.lasts_s(hull.is_electric) {
                    case.stage = Stage::Out(SMOKES_AFTER_S);
                    self.car_fires.watch.burnt_out += 1;
                    if let Which::Craft(id) = case.of {
                        self.burnt_craft_sinks(id);
                    }
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "a burning car has burnt out",
                    );
                    0.0
                } else {
                    self.burn_car(case, &hull, since_s, dt, context)
                }
            }
        };
        self.show_fire(case, &hull, flame_m, context);
        if case.burns_s().is_some() && now_s - case.told_s >= TOLD_EVERY_S {
            let name = hull.flaming.name();
            let words = if matches!(case.of, Which::Craft(_)) && hull.is_up() {
                format!("Your {name} is on fire. Land it, or press E to jump!")
            } else {
                format!("Your {name} is on fire. Get {}!", hull.flaming.off)
            };
            if self.tell_aboard(case.of, &words, now_s) {
                case.told_s = now_s;
            }
        }
        true
    }

    /// One tick of a car that smokes or burns. Returns how high its flames stand, in metres.
    fn burn_car(
        &mut self,
        case: &mut Case,
        hull: &Hull,
        since_s: f64,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> f64 {
        let rules = self.car_fires.rules;
        let blaze = rules.blaze_at(since_s, hull.is_electric, case.had_fuel);
        if since_s <= rules.smokes_s {
            if let Which::Traffic(id) = case.of {
                self.traffic.smokes(id, 0.0);
            }
            return 0.0;
        }
        self.car_fires.watch.place = Some(hull.place);
        if case.driver.is_none() && hull.has_driver {
            case.driver = Some(self.driver_waits(hull, context));
        }
        if !case.has_burst && since_s - rules.smokes_s >= rules.tank_goes_after_s && case.had_fuel {
            case.has_burst = true;
            self.noise.make(NoiseKind::Burst, hull.place.to_ecef(), 0.0);
            let _ = self.town.frighten(hull.place, rules.frightens_m.max(0.0));
        }
        // What feeds the fire is gone when it is over.
        let lost = dt / rules.grows_s.max(1.0);
        self.take_fuel(case.of, lost);
        let soot = (blaze.spread / SOOT_STEP).floor() as u8;
        let is_blacker = soot > case.soot;
        case.soot = case.soot.max(soot);
        let black = f64::from(case.soot) * SOOT_STEP;
        match case.of {
            Which::Traffic(id) => {
                self.traffic.burns(id, black, context.world);
            }
            Which::Ours(index, _) => {
                let mut paint = None;
                if let Some(unit) = self.cars.get_mut(index) {
                    unit.mending = false;
                    unit.health = unit.health.min(1.0 - blaze.spread).max(0.0);
                    if is_blacker {
                        let [red, green, blue] = unit.look.now_rgb;
                        // By so much of what is left of its paint each time.
                        let left = 1.0 - (black - SOOT_STEP).max(0.0);
                        let share = (SOOT_STEP / left.max(SOOT_STEP)).min(1.0);
                        paint = Some(charred([red, green, blue, 1.0], share));
                    }
                }
                if let Some([red, green, blue, _]) = paint {
                    self.paint_car(index, [red, green, blue], context);
                }
            }
            Which::Craft(id) => self.burn_craft(id, (blaze.spread, black), context.world),
        }
        self.harm_by_car_fire(case.of, hull, dt);
        blaze.flame_m * hull.flaming.high
    }

    /// Takes so much out of a car's tank, as a share of a full one.
    fn take_fuel(&mut self, of: Which, lost: f64) {
        match of {
            Which::Traffic(id) => self.traffic.loses_fuel(id, lost),
            Which::Ours(index, _) => {
                if let Some(unit) = self.cars.get_mut(index) {
                    unit.fuel = (unit.fuel - lost).max(0.0);
                }
            }
            Which::Craft(id) => {
                for unit in self.crafts.iter_mut().filter(|unit| unit.net_id == id) {
                    unit.fuel = (unit.fuel - lost).max(0.0);
                }
            }
        }
    }

    /// Hurts whoever is in a burning car or stands too near.
    fn harm_by_car_fire(&mut self, of: Which, hull: &Hull, dt: f64) {
        let rules = self.car_fires.rules;
        let least = self.town.strike.health_least.clamp(0.0, 1.0) * self.character_rules.health;
        let crafts = &self.crafts;
        for player in self.players.values_mut() {
            let is_inside = match of {
                Which::Ours(index, net_id) => {
                    player.driving == Some(index)
                        || player.along.is_some_and(|along| along.vehicle == net_id)
                }
                Which::Traffic(_) => false,
                Which::Craft(id) => is_on(player, id, crafts),
            };
            let (_, up_m) = apart(hull.place, player.place);
            let is_near = player.is_in_the_open()
                && up_m.abs() < rules.flame_m
                && hull.off_m(player.place) < rules.harm_within_m;
            if is_inside || is_near {
                // It hurts, and takes nobody's last.
                let health = player.character.health;
                player.character.health =
                    (health - rules.harm_per_second * dt).max(least.min(health));
            }
        }
    }

    /// Tells the players in a car or a craft something, whether or not one of them steers it.
    /// Returns whether there is anybody.
    fn tell_aboard(&mut self, of: Which, words: &str, now_s: f64) -> bool {
        let crafts = &self.crafts;
        let mut is_told = false;
        for player in self.players.values_mut() {
            let is_inside = match of {
                Which::Ours(index, net_id) => {
                    player.driving == Some(index)
                        || player.along.is_some_and(|along| along.vehicle == net_id)
                }
                Which::Craft(id) => is_on(player, id, crafts),
                Which::Traffic(_) => false,
            };
            if is_inside {
                player.said = Some((words.to_owned(), now_s + TOLD_FOR_S));
                is_told = true;
            }
        }
        is_told
    }

    /// Stands the driver of a burning car some way off, looking at it.
    fn driver_waits(&self, hull: &Hull, context: &mut ServerContext<'_>) -> Entity {
        let mut at = moved(
            hull.place,
            hull.heading_rad,
            -hull.half_m.1 - WAITS_BEHIND_M,
            hull.half_m.0 + WAITS_ASIDE_M,
        );
        at.height_m = self
            .ground
            .height_m(at.latitude_rad, at.longitude_rad)
            .unwrap_or(at.height_m);
        let mut rng = SeededRng::new(at.latitude_rad.to_bits() ^ SALT);
        let mut shade = || rng.range(0.05, 0.5) as f32;
        let driver = Appearance::Figure {
            kind: StandIn::Person,
            size: self.person_size(),
            color: [shade(), shade(), shade(), 1.0],
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        };
        let faces = LocalFrame::at(at).to_local(hull.place.to_ecef());
        let stands = Self::person_transform(at, faces.x.atan2(-faces.z));
        spawn_replicated(context.world, stands, driver).0
    }

    /// Shows a fire with flames so high over the engine of its car, in metres.
    fn show_fire(
        &self,
        case: &mut Case,
        hull: &Hull,
        flame_m: f64,
        context: &mut ServerContext<'_>,
    ) {
        let (ahead, up_m) = hull.flaming.engine;
        let mut engine = moved(hull.place, hull.heading_rad, hull.half_m.1 * ahead, 0.0);
        engine.height_m += up_m;
        let at = lies_at(engine, hull.heading_rad);
        // By steps, so that it is not sent anew each tick.
        let high_m = ((flame_m.max(SMOKE_M * hull.flaming.high)) * 5.0).round() / 5.0;
        let across_m = if matches!(case.of, Which::Craft(_)) {
            ALOFT_M
        } else {
            ENGINE_M
        };
        let size = Vec3::new(across_m, high_m as f32, across_m);
        let Some(entity) = case.fire else {
            let looks = plain(StandIn::CarFire, size, FUEL);
            case.fire = Some(spawn_replicated(context.world, at, looks).0);
            return;
        };
        if let Some(Appearance::Figure { size: shown, .. }) =
            context.world.get::<Appearance>(entity)
            && *shown != size
            && let Some(Appearance::Figure { size: shown, .. }) =
                context.world.get_mut::<Appearance>(entity)
        {
            *shown = size;
        }
        let has_moved = context
            .world
            .get::<Transform>(entity)
            .is_some_and(|shown| shown.translation.distance(at.translation) > 0.02);
        if has_moved && let Some(shown) = context.world.get_mut::<Transform>(entity) {
            *shown = at;
        }
    }

    /// Has `litres` more lie under a car that loses fuel.
    fn pool_grows(
        &mut self,
        case: &mut Case,
        hull: &Hull,
        litres: f64,
        context: &mut ServerContext<'_>,
    ) {
        let under = moved(hull.place, hull.heading_rad, -hull.half_m.1 * TANK_AT, 0.0);
        if let Some(pool) = case
            .pool
            .take_if(|pool| apart(pool.at, under).0 > POOL_LEFT_M)
        {
            self.car_fires.left.push(pool);
        }
        // Nothing gathers under a car that drives.
        if hull.speed_m_s.abs() > 1.0 || !hull.on_land {
            return;
        }
        let Some(pool) = &mut case.pool else {
            let at = lies_at(under, hull.heading_rad);
            let (entity, _) = spawn_replicated(context.world, at, pool_of(POOL_STEP_M));
            case.pool = Some(Pool {
                entity,
                at: under,
                across_m: POOL_STEP_M,
                still_s: 0.0,
            });
            return;
        };
        let step = |across_m: f64| (across_m / POOL_STEP_M).floor();
        let before = step(pool.across_m);
        let area_m2 = pool.across_m * pool.across_m * std::f64::consts::FRAC_PI_4
            + litres * 1e-3 / POOL_THICK_M;
        pool.across_m = (area_m2 / std::f64::consts::FRAC_PI_4)
            .sqrt()
            .min(POOL_MOST_M);
        if step(pool.across_m) > before
            && let Some(looks) = context.world.get_mut::<Appearance>(pool.entity)
        {
            *looks = pool_of(step(pool.across_m) * POOL_STEP_M);
        }
    }
}

/// Whether a player rides, flies or is a passenger of one of these.
fn is_on(player: &Player, id: NetId, crafts: &[CraftUnit]) -> bool {
    let rides = player.riding.and_then(|index| crafts.get(index));
    rides.is_some_and(|unit| unit.net_id == id)
        || player.along.is_some_and(|along| along.vehicle == id)
}

/// Something that lies on the ground at a place, turned as a compass direction.
fn lies_at(place: Geodetic, heading_rad: f64) -> Transform {
    let frame = LocalFrame::at(place);
    let turned = frame.orientation() * DQuat::from_rotation_y(-heading_rad);
    Transform::from_translation(frame.origin).with_rotation(turned.as_quat())
}

/// A pool of fuel so far across, in metres.
fn pool_of(across_m: f64) -> Appearance {
    let across_m = across_m as f32;
    plain(StandIn::FuelPool, Vec3::new(across_m, 0.02, across_m), FUEL)
}

fn plain(kind: StandIn, size: Vec3, color: [f32; 4]) -> Appearance {
    Appearance::Figure {
        kind,
        size,
        color,
        ground_drop: 0.0,
        dents: ow_session::Dents::NONE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::DVec3;

    fn hull(south_m: f64, heading_rad: f64) -> Hull {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 30.0));
        Hull {
            place: Geodetic::from_ecef(frame.to_world(DVec3::new(0.0, 0.0, south_m))),
            heading_rad,
            half_m: (0.9, 2.2),
            speed_m_s: 0.0,
            is_electric: false,
            fuel: 1.0,
            has_driver: false,
            flaming: Flaming::CAR,
            on_land: true,
        }
    }

    #[test]
    fn the_room_between_two_cars_is_from_side_to_side() {
        let one = hull(0.0, 0.0);
        // One behind it, nose to tail.
        assert!((one.gap_m(&hull(5.0, 0.0)) - 0.6).abs() < 0.01);
        // One that stands across behind it takes less of that room.
        let across = one.gap_m(&hull(5.0, std::f64::consts::FRAC_PI_2));
        assert!((across - 1.9).abs() < 0.01, "{across}");
        assert!(one.off_m(one.place) == 0.0);
        assert!((one.off_m(hull(3.2, 0.0).place) - 1.0).abs() < 0.01);
    }

    #[test]
    fn paint_turns_to_soot() {
        let red = [0.6, 0.05, 0.05, 1.0];
        assert_eq!(charred(red, 0.0), red);
        let [r, g, b, a] = charred(red, 1.0);
        assert!(r < 0.03 && g < 0.03 && b < 0.03 && a == 1.0);
    }

    #[test]
    fn whoever_mends_a_car_closes_its_tank_and_no_other() {
        let mut fires = CarFires::new(CarFireRules::default());
        let (mine, other) = (NetId(1), NetId(2));
        for (index, car) in [mine, other].into_iter().enumerate() {
            let at = fires.case_of(Which::Ours(index, car)).unwrap();
            fires.cases[at].is_open = true;
        }
        fires.closes_tank(mine);
        let open: Vec<bool> = fires.cases.iter().map(|case| case.is_open).collect();
        assert_eq!(open, [false, true]);
        assert!(!fires.is_alight(mine));
        fires.cases[1].stage = Stage::Burns(1.0);
        assert!(fires.is_alight(other) && !fires.is_alight(mine));
    }
}
