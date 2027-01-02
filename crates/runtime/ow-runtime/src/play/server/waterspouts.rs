//! Waterspouts over the sea near players.
//!
//! A storm or showers over the sea make one now and then, and a script or a check may ask for
//! one. The server says when and where each began and how it goes, and the players' clients
//! work out from that what they see. Here it is felt: the sea runs toward it and round it, the
//! air round it throws aircraft about, and what gets into the middle of it is thrown out.
//! Over land it has nothing to feed on and comes apart.

use super::{PlayServer, Player};
use crate::ServerContext;
use ow_agents::compass_words;
use ow_character::Mode;
use ow_geo::{Geodetic, LocalFrame, great_circle_distance_m};
use ow_math::{DVec3, SeededRng};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;
use ow_weather::{MOST_SPOUTS, Spout, SpoutRules, Swirl, Weather, WeatherKind, spouts_air_m_s};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// How often it is looked whether the weather makes one, in ticks.
const LOOKS_EVERY_TICKS: u64 = 60;
/// How often what is loose about one is pulled at, in ticks.
const PULLS_EVERY_TICKS: u64 = 6;
/// How deep the sea has to be where one begins, in metres.
const DEEP_M: f64 = 3.0;
/// How many ways are tried for a place to begin.
const TRIES: u32 = 12;
/// How fast they go, in metres per second, and how far past a player they aim, in radians to
/// either side.
const GOES_M_S: (f64, f64) = (5.0, 8.0);
const PAST_RAD: f64 = 0.3;
/// How wide the foot of one is from its middle, and how high its cloud is, in metres.
const RADIUS_M: (f64, f64) = (14.0, 24.0);
const TALL_M: (f64, f64) = (380.0, 620.0);
/// How hard it rains under showers that make them, in millimetres per hour.
const SHOWERS_MM_H: f64 = 1.0;
/// Players are told of one that begins nearer than this, and that one comes their way when it
/// is nearer than that, in metres. How long they are, in seconds.
const TOLD_WITHIN_M: f64 = 6_000.0;
const NEAR_M: f64 = 320.0;
const TOLD_S: f64 = 7.0;
/// Wind that pushes somebody on foot, and how much of its speed they take on, each time.
const PUSHES_FROM_M_S: f64 = 9.0;
const PUSHED_SHARE: f64 = 0.06;
/// How hard the air takes hold of what lies loose: in newtons for each metre per second
/// squared and each kilogram to the power of two thirds.
const DRAGS: f64 = 0.055;
/// The hardest it is pulled, in metres per second for each second.
const MOST_PULL_M_S2: f64 = 30.0;
/// How long after they were thrown out somebody is thrown again, in seconds.
const THROWN_AGAIN_S: f64 = 4.0;
/// Mixed into the session's number for where and when they begin.
const SALT: u64 = 0x0073_706f_7574;

/// Asks for a waterspout that begins at a place and goes some way, in metres per second east
/// and north, put in the server's world as a resource by a tool or a check.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RaiseSpout {
    /// Where its foot comes down.
    pub at: Geodetic,
    /// How it goes.
    pub goes_m_s: (f64, f64),
}

/// What waterspouts have done in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpoutWatch {
    /// How many there have been.
    pub began: u32,
    /// How many came ashore.
    pub landed: u32,
    /// How many times somebody was thrown out of one.
    pub threw: u32,
    /// How many times something loose was pulled at.
    pub pulled: u32,
    /// Those there are now.
    pub now: Vec<Spout>,
}

/// What a player has been told of a waterspout.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Told {
    begins: bool,
    comes: bool,
}

/// The waterspouts of a session.
pub(super) struct Waterspouts {
    pub(super) rules: SpoutRules,
    pub(super) now: Vec<Spout>,
    /// How far from a player one was asked to begin, in metres.
    asked: Option<f64>,
    told: BTreeMap<(PeerId, u32), Told>,
    /// When each player was last thrown out of one, in seconds of play.
    threw: BTreeMap<PeerId, f64>,
    watch: SpoutWatch,
}

impl Waterspouts {
    /// Lets go of what was kept of a player who has left.
    pub(in crate::play::server) fn forget(&mut self, peer: PeerId) {
        self.threw.remove(&peer);
        self.told.retain(|(of, _), _| *of != peer);
    }

    pub(super) fn new(rules: SpoutRules) -> Self {
        Self {
            rules,
            now: Vec::new(),
            asked: None,
            told: BTreeMap::new(),
            threw: BTreeMap::new(),
            watch: SpoutWatch::default(),
        }
    }

    /// Asks for one that begins so many metres from a player. Returns false when there are as
    /// many as there may be, or the rules allow none.
    pub(super) fn ask(&mut self, metres: f64) -> bool {
        if self.rules.enabled < 0.5 || self.now.len() >= MOST_SPOUTS || self.asked.is_some() {
            return false;
        }
        self.asked = metres.is_finite().then(|| metres.clamp(60.0, 8_000.0));
        self.asked.is_some()
    }
}

fn place_of(at: Geodetic) -> (f64, f64) {
    (at.latitude_rad, at.longitude_rad)
}

impl PlayServer {
    /// What the waterspouts do to the air at a place, in metres per second east, up and north.
    pub(super) fn spout_air_m_s(&self, at: Geodetic) -> Swirl {
        let over_m = at.height_m - self.config.ocean.level_m();
        let seconds = self.surges.inflow.seconds;
        let spouts = &self.waterspouts;
        spouts_air_m_s(&spouts.now, place_of(at), over_m, seconds, &spouts.rules)
    }

    /// How deep the sea at a place is, in metres, where that is known: less than 0 on land.
    fn deep_m(&self, at: Geodetic) -> Option<f64> {
        let bed_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
        Some(self.config.ocean.level_m() - bed_m)
    }

    /// Somewhere over the sea some metres from a place for one to begin, and how it goes from
    /// there: past the place.
    fn spout_begins(&self, near: Geodetic, far_m: f64, rng: &mut SeededRng) -> Option<RaiseSpout> {
        let frame = LocalFrame::at(near);
        let at = |way_rad: f64, far_m: f64| {
            let (east, north) = (way_rad.sin() * far_m, way_rad.cos() * far_m);
            Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)))
        };
        let turn = rng.next_f64();
        let mut ways: Vec<(f64, f64)> = (0..TRIES)
            .map(|number| (turn + f64::from(number) / f64::from(TRIES)) * TAU)
            .filter_map(|way_rad| {
                // Far out the sea floor may not have been fetched.
                let far = self.deep_m(at(way_rad, far_m)).unwrap_or(f64::MAX);
                let half = self.deep_m(at(way_rad, far_m * 0.5))?;
                (far > DEEP_M && half > DEEP_M).then_some((half, way_rad))
            })
            .collect();
        // Out at sea rather than along the shore: one of the deeper half of them.
        ways.sort_by(|a, b| b.0.total_cmp(&a.0));
        let (_, way_rad) = *ways.get(rng.index(ways.len().div_ceil(2)))?;
        let back_rad = way_rad + TAU * 0.5 + rng.range(-PAST_RAD, PAST_RAD);
        let speed_m_s = rng.range(GOES_M_S.0, GOES_M_S.1);
        Some(RaiseSpout {
            at: at(way_rad, far_m),
            goes_m_s: (back_rad.sin() * speed_m_s, back_rad.cos() * speed_m_s),
        })
    }

    /// Whether the weather where somebody is makes one in this second of play.
    fn weather_makes_one(&self, weather: &Weather, rng: &mut SeededRng) -> bool {
        let rules = &self.waterspouts.rules;
        let share = match weather.kind {
            WeatherKind::Storm => 1.0,
            _ if weather.rain_mm_h >= SHOWERS_MM_H => rules.showers_share.max(0.0),
            _ => return false,
        };
        rng.next_f64() < rules.an_hour.max(0.0) * share / 3_600.0
    }

    /// One tick of the waterspouts.
    pub(super) fn step_waterspouts(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let tick = context.clock.tick().0;
        let raised: Option<RaiseSpout> = context.world.remove_resource();
        if self.waterspouts.rules.enabled < 0.5 {
            return;
        }
        let mut rng = SeededRng::new(self.config.weather_seed ^ SALT).fork(tick);
        let has_room = self.waterspouts.now.len() < MOST_SPOUTS;
        let asked = self.waterspouts.asked.take();
        let begins = raised.or_else(|| {
            if asked.is_none() && !tick.is_multiple_of(LOOKS_EVERY_TICKS) {
                return None;
            }
            // Players may be in different weather: one of them is looked at in each second.
            let chosen = rng.index(self.players.len());
            let (near, weather) =
                (self.players.values().nth(chosen)).map(|player| (player.place, player.weather))?;
            let by_weather = asked.is_none() && self.weather_makes_one(&weather, &mut rng);
            let far_m = asked.or(by_weather.then_some(self.waterspouts.rules.begins_m))?;
            self.spout_begins(near, far_m, &mut rng)
        });
        if let Some(begins) = begins.filter(|_| has_room) {
            self.begin_spout(begins, seconds, &mut rng, context);
        }
        self.age_spouts(seconds, context);
        // The sea runs by them from here on.
        self.surges.inflow.spout_rules = self.waterspouts.rules;
        self.surges.inflow.spouts = std::array::from_fn(|at| self.waterspouts.now.get(at).copied());
        if !self.waterspouts.now.is_empty() {
            self.tell_of_spouts(seconds);
            self.throw_swimmers(seconds, context);
            if tick.is_multiple_of(PULLS_EVERY_TICKS) {
                self.pull_loose(context);
            }
        }
        self.waterspouts.watch.now.clone_from(&self.waterspouts.now);
        context
            .world
            .insert_resource(self.waterspouts.watch.clone());
    }

    fn begin_spout(
        &mut self,
        begins: RaiseSpout,
        seconds: f64,
        rng: &mut SeededRng,
        context: &mut ServerContext<'_>,
    ) {
        self.waterspouts.watch.began += 1;
        let spout = Spout {
            number: self.waterspouts.watch.began,
            begins: place_of(begins.at),
            began_s: seconds,
            lasts_s: self.waterspouts.rules.lasts_s.max(60.0),
            goes_m_s: begins.goes_m_s,
            radius_m: rng.range(RADIUS_M.0, RADIUS_M.1),
            tall_m: rng.range(TALL_M.0, TALL_M.1),
            landed_s: None,
        };
        self.waterspouts.now.push(spout);
        let line = format!(
            "a waterspout comes down at {:.5}, {:.5}",
            begins.at.latitude_rad.to_degrees(),
            begins.at.longitude_rad.to_degrees()
        );
        let log = &mut context.ports.telemetry;
        log.log(Severity::Info, "play", &line);
    }

    /// Has those that came ashore come apart, and forgets those that are over.
    fn age_spouts(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        let level_m = self.config.ocean.level_m();
        let Self {
            waterspouts,
            ground,
            ..
        } = self;
        for spout in &mut waterspouts.now {
            let (latitude_rad, longitude_rad) = spout.place_at(seconds);
            let is_ashore = ground
                .height_m(latitude_rad, longitude_rad)
                .is_some_and(|height_m| height_m > level_m);
            if is_ashore && spout.landed_s.is_none() {
                spout.landed_s = Some(seconds);
                waterspouts.watch.landed += 1;
                let log = &mut context.ports.telemetry;
                log.log(Severity::Info, "play", "a waterspout came ashore");
            }
        }
        waterspouts.now.retain(|spout| !spout.is_over(seconds));
        let now = &waterspouts.now;
        let is_there = |number: u32| now.iter().any(|spout| spout.number == number);
        waterspouts.told.retain(|(_, number), _| is_there(*number));
    }

    /// Tells players of each that begins within their sight, and of one that comes near.
    fn tell_of_spouts(&mut self, seconds: f64) {
        let Self {
            waterspouts,
            players,
            noise,
            ..
        } = self;
        for spout in &waterspouts.now {
            let (latitude_rad, longitude_rad) = spout.place_at(seconds);
            let foot = Geodetic::new(latitude_rad, longitude_rad, 0.0);
            for (peer, player) in players.iter_mut() {
                let far_m = great_circle_distance_m(player.place, foot);
                let told = waterspouts.told.entry((*peer, spout.number)).or_default();
                if !player.world_known || player.is_below() {
                    continue;
                }
                // What is said already is read before news of one far off, and not before that it
                // is upon them.
                let is_told = (player.said.as_ref()).is_some_and(|(_, until_s)| seconds < *until_s);
                let words = if far_m < NEAR_M && !told.comes && spout.landed_s.is_none() {
                    told.comes = true;
                    told.begins = true;
                    "The waterspout is close. Get away from it, and off the water".to_owned()
                } else if far_m < TOLD_WITHIN_M && !told.begins && !is_told {
                    told.begins = true;
                    let to = LocalFrame::at(player.place).to_local(foot.to_ecef());
                    let way = compass_words(to.x.atan2(-to.z));
                    format!(
                        "Weather warning: a waterspout over the sea, {:.1} km to the {way}",
                        far_m / 1_000.0
                    )
                } else {
                    continue;
                };
                player.said = Some((words, seconds + TOLD_S));
                noise.make(NoiseKind::Buzz, player.place.to_ecef(), 0.0);
            }
        }
    }

    /// Throws whoever swims in the middle of one up and out of it, and pushes those on foot
    /// about in its wind.
    fn throw_swimmers(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        let rules = self.waterspouts.rules;
        let level_m = self.config.ocean.level_m();
        let is_due = context.clock.tick().0.is_multiple_of(PULLS_EVERY_TICKS);
        let Self {
            waterspouts,
            players,
            ..
        } = self;
        for (peer, player) in players.iter_mut() {
            if !Self::is_by_themselves(player) {
                continue;
            }
            let here = place_of(player.place);
            let held = waterspouts
                .now
                .iter()
                .find(|spout| spout.holds(here, seconds));
            let threw_s = waterspouts.threw.get(peer).copied();
            let is_again = threw_s.is_none_or(|at_s| seconds - at_s > THROWN_AGAIN_S);
            if let Some(spout) = held
                && player.character.mode == Mode::Swimming
                && is_again
            {
                let (east, north) = spout.from_foot_m(here, seconds);
                let out = DVec3::new(east, 0.0, -north).normalize_or(DVec3::X);
                let round = DVec3::new(out.z, 0.0, -out.x);
                let throws_m_s = rules.throws_m_s.max(0.0);
                player.character.mode = Mode::Falling;
                player.character.velocity =
                    DVec3::Y * throws_m_s + out * (throws_m_s * 0.7) + round * (throws_m_s * 0.5);
                waterspouts.threw.insert(*peer, seconds);
                waterspouts.watch.threw += 1;
                let words = "The waterspout throws you out of the sea!".to_owned();
                player.said = Some((words, seconds + TOLD_S * 0.5));
                let log = &mut context.ports.telemetry;
                log.log(Severity::Info, "play", "a waterspout threw a swimmer");
                continue;
            }
            if is_due && player.character.mode == Mode::OnFoot {
                let over_m = player.place.height_m - level_m;
                let (east, _, north) =
                    spouts_air_m_s(&waterspouts.now, here, over_m, seconds, &rules);
                if east.hypot(north) > PUSHES_FROM_M_S {
                    player.character.velocity += DVec3::new(east, 0.0, -north) * PUSHED_SHARE;
                }
            }
        }
    }

    /// Whether a player goes on their own legs or swims, and nothing carries them.
    fn is_by_themselves(player: &Player) -> bool {
        player.riding.is_none()
            && player.driving.is_none()
            && player.air.is_none()
            && !player.is_carried()
            && player.character.is_alive()
    }

    /// Pulls at what lies loose and at the cars about each of them.
    fn pull_loose(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let reach_m = self.waterspouts.rules.reach_m;
        let level_m = self.config.ocean.level_m();
        let feet: Vec<DVec3> = (self.waterspouts.now.iter())
            .map(|spout| {
                let (latitude_rad, longitude_rad) = spout.place_at(seconds);
                Geodetic::new(latitude_rad, longitude_rad, level_m).to_ecef()
            })
            .collect();
        let loose = (self.props.iter()).map(|prop| (prop.body, f64::from(prop.mass_kg)));
        let cars = (self.cars.iter())
            .filter(|unit| !unit.gone)
            .map(|unit| (unit.body, unit.made.mass_kg));
        let dt = context.clock.step_seconds() * PULLS_EVERY_TICKS as f64;
        let mut pulled = 0;
        for (body, mass_kg) in loose.chain(cars) {
            let physics = context.ports.physics.as_mut();
            let Ok(state) = physics.body_state(body) else {
                continue;
            };
            let at = state.transform.translation;
            if !feet.iter().any(|foot| foot.distance(at) < reach_m * 2.0) {
                continue;
            }
            let place = Geodetic::from_ecef(at);
            let (east, up, north) = self.spout_air_m_s(place);
            let air = DVec3::new(east, up, -north);
            if air.length() < 1.0 {
                continue;
            }
            let air = LocalFrame::at(place).direction_to_world(air);
            let past = air - state.linear_velocity.as_dvec3();
            let force_n = DRAGS * mass_kg.max(0.0).powf(2.0 / 3.0) * past.length() * past.length();
            let force_n = force_n.min(MOST_PULL_M_S2 * mass_kg);
            let push = past.normalize_or(DVec3::ZERO) * (force_n * dt);
            if physics.apply_impulse(body, push.as_vec3()).is_ok() {
                pulled += 1;
            }
        }
        self.waterspouts.watch.pulled += pulled;
    }
}
