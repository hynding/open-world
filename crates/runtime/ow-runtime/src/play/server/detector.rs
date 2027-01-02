//! Metal detectors: players who carry one over sand or grass hear of what somebody lost
//! in the ground there, and dig it up with a spade.
//!
//! What lies where is [`ow_destruction::buried_near`]. There are new things every day of
//! the world, and what has been dug up that day is gone for everybody.

use super::PlayServer;
use super::dig::Lost;
use crate::ServerContext;
use ow_character::Mode;
use ow_destruction::{Buried, BuriedRules, buried_near, hole_holds_l};
use ow_geo::{Geodetic, LocalFrame, WGS84_A_M};
use ow_inventory::{Effect, GearKind};
use ow_math::{DVec3, wrap_angle};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

/// Mixed into the session's number for what lies in the ground.
const BURIED_SALT: u64 = 0x6275_7269_6564;
/// How often a detector listens, in ticks.
const LISTENS_EVERY_TICKS: u64 = 6;
/// How long there is between two beeps where a detector only just hears something and
/// right over it, in seconds.
const BEEPS_EVERY_S: (f64, f64) = (1.3, 0.25);
/// How far whoever carries it has to have gone since it last beeped for it to beep again,
/// in metres.
const SWEEPS_M: f64 = 0.08;
/// How far from the feet a spade goes in, in metres: right ahead and nearer than this is
/// where to dig.
const DIGS_WITHIN_M: f64 = 1.5;
/// How many seconds there are in an hour and hours in a day.
const SECONDS_PER_HOUR: f64 = 3_600.0;
const HOURS_PER_DAY: f64 = 24.0;

/// What of metal people lose: what it is, how likely each is against the others, and the
/// least and most it is worth in cents.
const OF_METAL: [Lost; 9] = [
    ("a few coins", 34.0, (25, 300)),
    ("a bottle top", 26.0, (0, 0)),
    ("a rusty nail", 14.0, (0, 0)),
    ("a house key", 9.0, (0, 0)),
    ("a toy car", 6.0, (300, 300)),
    ("a pair of sunglasses", 5.0, (800, 1_500)),
    ("a silver ring", 3.5, (4_000, 4_000)),
    ("a wristwatch", 1.8, (6_000, 12_000)),
    ("a gold ring", 0.7, (18_000, 30_000)),
];

/// What a detector tells whoever carries it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hears {
    /// Where the thing lies.
    at: Geodetic,
    /// When it beeps again, in seconds, and where whoever carries it was when it last did,
    /// in Earth-centred metres.
    beeps_at_s: f64,
    beeped: DVec3,
}

/// The metal detectors of a session and what lies in the ground.
pub(super) struct Detectors {
    pub(super) rules: BuriedRules,
    seed: u64,
    /// The day it is, and the squares that are empty since something was dug up there.
    day: i64,
    empty: BTreeSet<(i64, i64)>,
    hear: BTreeMap<PeerId, Hears>,
    watch: DetectorWatch,
}

/// What metal detectors have done in a session, kept as a resource of the server's world
/// for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DetectorWatch {
    /// Where the thing lies that a player's detector tells of now, if one does.
    pub tells_of: Option<Geodetic>,
    /// How many things have been dug up.
    pub dug_up: u32,
}

impl Detectors {
    /// Lets go of what was kept of a player who has left.
    pub(in crate::play::server) fn forget(&mut self, peer: PeerId) {
        self.hear.remove(&peer);
    }

    pub(super) fn new(rules: BuriedRules, seed: u64) -> Self {
        Self {
            rules,
            seed: seed ^ BURIED_SALT,
            day: 0,
            empty: BTreeSet::new(),
            hear: BTreeMap::new(),
            watch: DetectorWatch::default(),
        }
    }
}

/// Which of [`OF_METAL`] a thing is and what it is worth, in cents.
fn lost_thing(what: f64) -> (&'static str, i64) {
    let all: f64 = OF_METAL.iter().map(|(_, share, _)| share).sum();
    let mut left = what.clamp(0.0, 1.0) * all;
    for (name, share, (least, most)) in OF_METAL {
        if left < share {
            let worth = least as f64 + left / share * (most - least) as f64;
            return (name, worth as i64);
        }
        left -= share;
    }
    ("a bottle top", 0)
}

/// Where a place is from another, in metres: how far, and which way as a heading.
fn way_to(from: Geodetic, to: Geodetic) -> (f64, f64) {
    let out = LocalFrame::at(from).to_local(to.to_ecef());
    (out.x.hypot(out.z), out.x.atan2(-out.z))
}

impl PlayServer {
    /// What lies in the ground within `within_m` metres of a place, nearest first.
    fn lies_near(&self, place: Geodetic, within_m: f64) -> Option<(Buried, Geodetic)> {
        let detectors = &self.detectors;
        let rules = &detectors.rules;
        if rules.enabled < 0.5 {
            return None;
        }
        let here = (place.latitude_rad, place.longitude_rad);
        let day = detectors.day.unsigned_abs();
        let seed = detectors.seed ^ day.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let most = rules.sand_share.max(rules.earth_share);
        buried_near(here, seed, rules)
            .into_iter()
            .filter(|thing| thing.there_above < most)
            .filter(|thing| !detectors.empty.contains(&thing.square))
            .filter_map(|thing| {
                let north_m = (thing.at_rad.0 - here.0) * WGS84_A_M;
                let east_m = (thing.at_rad.1 - here.1) * WGS84_A_M * here.0.cos();
                let far_m = ow_math::hypot(north_m, east_m);
                (far_m < within_m).then_some((far_m, thing))
            })
            .filter_map(|(far_m, thing)| {
                let at = Geodetic::new(thing.at_rad.0, thing.at_rad.1, place.height_m);
                let at = self.soft_ground_at(&LocalFrame::at(at), DVec3::ZERO, place.height_m)?;
                let share = if self.is_sand(at) {
                    rules.sand_share
                } else {
                    rules.earth_share
                };
                (thing.there_above < share).then_some((far_m, thing, at))
            })
            // What lies under the rock nobody comes at.
            .filter(|(_, thing, at)| hole_holds_l(self.ground_below(*at).soil_m()) > thing.deep_l)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, thing, at)| (thing, at))
    }

    /// What comes out of a hole at a place that is `across_m` metres across and that
    /// `litres` have been dug out of: what it is and what it is worth in cents.
    pub(super) fn unearth(
        &mut self,
        (at, across_m): (Geodetic, f64),
        litres: f64,
    ) -> Option<(&'static str, i64)> {
        let reach_m = self.detectors.rules.spot_on_m.max(across_m * 0.5);
        let (thing, _) = self.lies_near(at, reach_m)?;
        if litres < thing.deep_l {
            return None;
        }
        self.detectors.empty.insert(thing.square);
        self.detectors.watch.dug_up += 1;
        Some(lost_thing(thing.what))
    }

    /// Whether a player walks about with a metal detector.
    fn sweeps(&self, peer: PeerId) -> bool {
        self.carries_gear(peer, GearKind::Detector)
            && self.players.get(&peer).is_some_and(|player| {
                player.world_known
                    && !player.is_carried()
                    && player.driving.is_none()
                    && player.riding.is_none()
                    && player.character.mode == Mode::OnFoot
                    && player.character.is_alive()
            })
    }

    /// What a player's detector tells them.
    pub(super) fn detector_prompt(&self, peer: PeerId) -> Option<String> {
        let player = self.players.get(&peer)?;
        let Some(hears) = self.detectors.hear.get(&peer) else {
            // Whoever has it in the hand wants to know that it is on.
            let held = player.inventory.held(&self.town.catalogue)?;
            let is_on = held.effect == Effect::Gear(GearKind::Detector)
                && self.detectors.rules.enabled >= 0.5
                && self.sweeps(peer);
            return is_on.then(|| "The detector is silent. Walk on over the sand".to_owned());
        };
        let (far_m, heading_rad) = way_to(player.place, hears.at);
        let off_rad = wrap_angle(heading_rad - player.character.facing_rad);
        let metres = far_m.round().max(1.0);
        Some(if off_rad.abs() < FRAC_PI_4 && far_m < DIGS_WITHIN_M {
            "The detector hums: dig here".to_owned()
        } else if off_rad.abs() < FRAC_PI_4 {
            format!("The detector beeps: {metres:.0} m ahead")
        } else if off_rad.abs() > FRAC_PI_2 + FRAC_PI_4 {
            format!("The detector beeps: {metres:.0} m behind you")
        } else if off_rad > 0.0 {
            format!("The detector beeps: {metres:.0} m to the right")
        } else {
            format!("The detector beeps: {metres:.0} m to the left")
        })
    }

    /// One tick of the detectors.
    pub(super) fn step_detectors(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        if context.clock.tick().0.is_multiple_of(LISTENS_EVERY_TICKS) {
            let hours = self.world_time(seconds).unix_seconds / SECONDS_PER_HOUR;
            let day = ((hours - self.hour(seconds)) / HOURS_PER_DAY).round() as i64;
            if day != self.detectors.day {
                self.detectors.day = day;
                self.detectors.empty.clear();
            }
            let hears_m = self.detectors.rules.hears_m.max(0.0);
            let peers: Vec<PeerId> = self.players.keys().copied().collect();
            for peer in peers {
                let heard = self.sweeps(peer).then(|| self.players.get(&peer)).flatten();
                let heard = heard.and_then(|player| self.lies_near(player.place, hears_m));
                match (heard, self.detectors.hear.get_mut(&peer)) {
                    (Some((_, at)), Some(hears)) => hears.at = at,
                    (Some((_, at)), None) => {
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            "a metal detector tells a player of something in the ground",
                        );
                        let hears = Hears {
                            at,
                            beeps_at_s: seconds,
                            beeped: DVec3::ZERO,
                        };
                        self.detectors.hear.insert(peer, hears);
                    }
                    (None, _) => {
                        self.detectors.hear.remove(&peer);
                    }
                }
            }
        }
        let hears_m = self.detectors.rules.hears_m.max(0.1);
        for (peer, hears) in &mut self.detectors.hear {
            let Some(player) = self.players.get(peer) else {
                continue;
            };
            let here = player.place.to_ecef();
            if seconds < hears.beeps_at_s || hears.beeped.distance(here) < SWEEPS_M {
                continue;
            }
            let share = (way_to(player.place, hears.at).0 / hears_m).min(1.0);
            let (far_s, over_s) = BEEPS_EVERY_S;
            hears.beeps_at_s = seconds + over_s + (far_s - over_s) * share;
            hears.beeped = here;
            self.noise.make(NoiseKind::Beep, here, 0.0);
        }
        self.detectors.watch.tells_of = self.detectors.hear.values().next().map(|it| it.at);
        context.world.insert_resource(self.detectors.watch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_lost_is_worth_what_the_list_says() {
        assert_eq!(lost_thing(0.0), ("a few coins", 25));
        assert_eq!(lost_thing(0.5).0, "a bottle top");
        let (what, cents) = lost_thing(0.999);
        assert!(what == "a gold ring" && (18_000..=30_000).contains(&cents));
        assert_eq!(lost_thing(f64::NAN), ("a bottle top", 0));
    }
}
