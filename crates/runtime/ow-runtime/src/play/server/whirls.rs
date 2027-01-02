//! What dust devils do to whoever and whatever they go over: they throw light things about
//! that lie loose, and whoever stands in one is told so and pushed about.

use super::PlayServer;
use crate::ServerContext;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_rules::rule_struct;
use ow_sky::sun_elevation_rad;
use ow_terrain::Ground;
use ow_weather::whirls_near;
use std::collections::BTreeMap;

/// How far from a player a dust devil does anything, in metres.
const NEAR_M: f64 = 60.0;
/// How far beyond the rim of its dust it still pulls, in metres.
const PULLS_BEYOND_M: f64 = 0.8;
/// How little of one there may be for it to throw anything, 0 to 1.
const LEAST_SHARE: f64 = 0.35;
/// How often they are looked at, in ticks.
const LOOKS_EVERY_TICKS: u64 = 12;
/// How long somebody is told of one, and how long after that they are again, in seconds.
const TOLD_S: f64 = 4.0;
const TOLD_AGAIN_S: f64 = 60.0;
/// How long one that was asked for lasts, in seconds, and how far out its rim is, in metres.
const ASKED_LASTS_S: f64 = 8.0;
const ASKED_RADIUS_M: f64 = 1.5;
/// Mixed into the session's number for which way things fly.
const SALT: u64 = 0x0064_7573_7479;

rule_struct! {
    /// What dust devils do.
    pub struct WhirlRules under "dust_devils" {
        /// 1 has them throw things about; 0 has them only be seen.
        throw: 1.0,
        /// The heaviest thing one throws, in kilograms.
        most_kg: 30.0,
        /// How fast it throws it, in metres per second.
        throws_m_s: 3.5,
        /// How hard it pushes whoever stands in it, in metres per second.
        pushes_m_s: 1.6,
    }
}

/// Asks for a dust devil at a place, put in the server's world as a resource by a tool or a
/// check. It is not drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RaiseWhirl(pub Geodetic);

/// What dust devils have done in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WhirlWatch {
    /// How many times one threw something.
    pub thrown: u32,
    /// How many times a player was caught in one.
    pub caught: u32,
}

/// What the server knows of dust devils.
#[derive(Default)]
pub(super) struct Whirls {
    pub(super) rules: WhirlRules,
    asked: Option<(Geodetic, f64)>,
    /// From when on each player is told of one again, in seconds of play.
    told: BTreeMap<PeerId, f64>,
    watch: WhirlWatch,
}

impl Whirls {
    /// Lets go of what was kept of a player who has left.
    pub(in crate::play::server) fn forget(&mut self, peer: PeerId) {
        self.told.remove(&peer);
    }

    pub(super) fn new(rules: WhirlRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }
}

impl PlayServer {
    /// The feet of the dust devils near a place and how far out their rims are, in metres.
    fn whirls_by(&self, near: Geodetic, seconds: f64) -> Vec<(Geodetic, f64)> {
        let time = self.world_time(seconds);
        let weather = self.weather_near(near.to_ecef());
        let wavers = weather.wavers(sun_elevation_rad(time, near));
        let wind_m_s = (weather.wind_east_m_s, weather.wind_north_m_s);
        let middle = (near.latitude_rad, near.longitude_rad);
        let all = whirls_near(middle, NEAR_M, (seconds, wavers), wind_m_s).into_iter();
        all.filter(|(whirl, _)| whirl.share > LEAST_SHARE)
            .map(|(whirl, at)| (Geodetic::new(at.0, at.1, near.height_m), whirl.radius_m))
            .filter(|(at, _)| matches!(self.ground_under(*at), Ground::Sand | Ground::Earth))
            .collect()
    }

    /// Has the dust devils near players throw about what is loose and light, and push whoever
    /// stands in them.
    pub(super) fn step_whirls(&mut self, context: &mut ServerContext<'_>) {
        let rules = self.whirls.rules;
        let seconds = context.clock.simulated_seconds();
        if let Some(RaiseWhirl(at)) = context.world.remove_resource() {
            self.whirls.asked = Some((at, seconds + ASKED_LASTS_S));
        }
        if rules.throw < 0.5 || !context.clock.tick().0.is_multiple_of(LOOKS_EVERY_TICKS) {
            return;
        }
        self.whirls.asked = self.whirls.asked.filter(|(_, until_s)| seconds < *until_s);
        let mut rng = SeededRng::new(self.config.weather_seed ^ SALT).fork(context.clock.tick().0);
        let peers: Vec<(PeerId, Geodetic)> = (self.players.iter())
            .filter(|(_, player)| player.world_known && !player.is_below())
            .map(|(peer, player)| (*peer, player.place))
            .collect();
        let mut done: Vec<DVec3> = Vec::new();
        for (_, near) in &peers {
            let asked = self.whirls.asked.map(|(at, _)| (at, ASKED_RADIUS_M));
            for (at, radius_m) in self.whirls_by(*near, seconds).into_iter().chain(asked) {
                // Two players near the same one see it once.
                let foot = at.to_ecef();
                if done.iter().any(|other| other.distance(foot) < 1.0) {
                    continue;
                }
                done.push(foot);
                self.throws_about(at, radius_m + PULLS_BEYOND_M, &mut rng, context);
                self.catches(&peers, (at, radius_m + PULLS_BEYOND_M), seconds, context);
            }
        }
        context.world.insert_resource(self.whirls.watch);
    }

    /// Throws what is loose and light within some metres of the foot of one up and round it.
    fn throws_about(
        &mut self,
        at: Geodetic,
        within_m: f64,
        rng: &mut SeededRng,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.whirls.rules;
        let frame = LocalFrame::at(at);
        let physics = context.ports.physics.as_mut();
        for prop in &self.props {
            let kg = f64::from(prop.mass_kg);
            let Ok(state) = physics.body_state(prop.body) else {
                continue;
            };
            let from = frame.to_local(state.transform.translation);
            let is_low = from.y.abs() < 4.0;
            if kg > rules.most_kg || !is_low || from.x.hypot(from.z) > within_m {
                continue;
            }
            // Up, round and a little inward; the lighter the faster.
            let lighter = 1.0 - 0.6 * (kg / rules.most_kg.max(1e-3));
            let out = DVec3::new(from.x, 0.0, from.z).normalize_or(DVec3::X);
            let round = DVec3::new(out.z, 0.0, -out.x);
            let way = DVec3::Y * rng.range(0.7, 1.0) + round * 0.8 - out * 0.25;
            let push = way * (rules.throws_m_s.max(0.0) * lighter * kg);
            let push = frame.direction_to_world(push).as_vec3();
            if state.linear_velocity.length() < rules.throws_m_s as f32
                && physics.apply_impulse(prop.body, push).is_ok()
            {
                self.whirls.watch.thrown += 1;
            }
        }
    }

    /// Tells whoever stands in one, and pushes them about.
    fn catches(
        &mut self,
        peers: &[(PeerId, Geodetic)],
        (at, within_m): (Geodetic, f64),
        seconds: f64,
        context: &mut ServerContext<'_>,
    ) {
        let frame = LocalFrame::at(at);
        let pushes_m_s = self.whirls.rules.pushes_m_s.max(0.0);
        for (peer, _) in peers {
            let Some(player) = self.players.get_mut(peer) else {
                continue;
            };
            let from = frame.to_local(player.place.to_ecef());
            let is_in = from.x.hypot(from.z) < within_m && from.y.abs() < 3.0;
            if !is_in || !Self::has_hands_free(player) {
                continue;
            }
            let out = DVec3::new(from.x, 0.0, from.z).normalize_or(DVec3::X);
            let round = DVec3::new(out.z, 0.0, -out.x);
            player.character.velocity += round * pushes_m_s;
            let told = self.whirls.told.entry(*peer).or_insert(f64::MIN);
            if seconds < *told {
                continue;
            }
            *told = seconds + TOLD_AGAIN_S;
            self.whirls.watch.caught += 1;
            let words = "You are in the middle of a dust devil!".to_owned();
            player.said = Some((words, seconds + TOLD_S));
            let log = &mut context.ports.telemetry;
            log.log(Severity::Info, "play", "a dust devil caught a player");
        }
    }
}
