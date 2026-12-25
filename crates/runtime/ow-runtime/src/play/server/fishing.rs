//! Fishing from the shore.
//!
//! A player on foot who carries a rod and faces water deep enough is
//! offered a cast. The line then waits for a fish; when one bites the
//! player is told and has a few seconds to press the use control and
//! land it. Walking off reels the line in. What bites and when is
//! `ow_wildlife::Line`; this module finds the water, keeps one line to
//! a player and tells them how it went.

use super::PlayServer;
use crate::ServerContext;
use ow_character::Mode;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::GearKind;
use ow_math::{DVec3, SeededRng};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_wildlife::{Catch, FishingRules, Line, LineEvent};
use std::collections::BTreeMap;

/// Mixed into the session's seed for what bites.
const FISHING_SALT: u64 = 0xF15_4E5;
/// How long a player is told how a cast went, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// The shares of a full cast that are tried for water deep enough,
/// longest first.
const CAST_SHARES: [f64; 3] = [1.0, 0.7, 0.4];
/// How far above the angler's feet the line flies before it falls, in
/// metres: over a railing.
const CAST_FROM_M: f64 = 1.5;

/// How the fishing has gone, kept as a resource of the server's world
/// for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FishingWatch {
    /// How many lines are in the water now.
    pub lines_out: usize,
    /// How many lines have a fish on now.
    pub biting: usize,
    /// How many casts have been made.
    pub casts: u32,
    /// How many fish have been landed.
    pub landed: u32,
    /// How many fish got off because the angler was slow.
    pub missed: u32,
    /// The fish landed last, if any.
    pub last: Option<Catch>,
    /// How deep the water was under the last cast, in metres.
    pub last_depth_m: f64,
}

struct Cast {
    line: Line,
    /// Where the angler stood to cast.
    from: Geodetic,
}

/// The lines of a session.
pub(super) struct Fishing {
    pub(super) rules: FishingRules,
    lines: BTreeMap<PeerId, Cast>,
    watch: FishingWatch,
}

impl Fishing {
    pub(super) fn new(rules: FishingRules) -> Self {
        Self {
            rules,
            lines: BTreeMap::new(),
            watch: FishingWatch::default(),
        }
    }
}

impl PlayServer {
    /// How deep the water is where a cast from `place` facing
    /// `facing_rad` would come down, in metres, or `None` when there is
    /// no water deep enough in reach, or something solid over it: nobody
    /// fishes through the planks of a pier.
    fn cast_depth_m(
        &self,
        physics: &dyn PhysicsPort,
        place: Geodetic,
        facing_rad: f64,
        seconds: f64,
    ) -> Option<f64> {
        let rules = &self.fishing.rules;
        let sea = self.config.ocean.level_m(seconds);
        let frame = LocalFrame::at(place);
        let ahead = ow_character::heading_vector(facing_rad);
        CAST_SHARES.iter().find_map(|share| {
            let out: DVec3 = ahead * (rules.cast_m.max(0.0) * share);
            let at = Geodetic::from_ecef(frame.to_world(out));
            let floor = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
            let depth = sea - floor;
            if depth < rules.least_depth_m {
                return None;
            }
            let over = Geodetic::new(
                at.latitude_rad,
                at.longitude_rad,
                place.height_m + CAST_FROM_M,
            );
            let drop_m = over.height_m - sea;
            let covered = physics.capabilities().collisions
                && drop_m > 0.0
                && physics
                    .raycast(over.to_ecef(), (frame.up * -1.0).as_vec3(), drop_m, None)
                    .is_some();
            (!covered).then_some(depth)
        })
    }

    /// True when a player is on their feet, out of the water, with a rod.
    fn may_fish(&self, peer: PeerId) -> bool {
        self.fishing.rules.enabled >= 0.5
            && self.carries_gear(peer, GearKind::Rod)
            && self.players.get(&peer).is_some_and(|player| {
                player.driving.is_none()
                    && player.riding.is_none()
                    && player.air.is_none()
                    && player.character.mode == Mode::OnFoot
                    && player.character.is_alive()
            })
    }

    /// What the use control would do with the rod.
    pub(super) fn fishing_prompt(
        &self,
        physics: &dyn PhysicsPort,
        peer: PeerId,
        seconds: f64,
    ) -> Option<String> {
        if let Some(cast) = self.fishing.lines.get(&peer) {
            return Some(if cast.line.is_biting() {
                "A bite! Press E to strike".to_owned()
            } else {
                "Press E to reel in".to_owned()
            });
        }
        if !self.may_fish(peer) {
            return None;
        }
        let player = self.players.get(&peer)?;
        self.cast_depth_m(physics, player.place, player.character.facing_rad, seconds)
            .map(|_| "Press E to cast".to_owned())
    }

    /// Acts on the use control for the rod. Returns true when it did
    /// something.
    pub(super) fn use_fishing(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let seconds = context.clock.simulated_seconds();
        let said = if let Some(mut cast) = self.fishing.lines.remove(&peer) {
            match cast.line.strike() {
                Some(landed) => {
                    self.fishing.watch.landed += 1;
                    self.fishing.watch.last = Some(landed);
                    let kept = if self.fishing.rules.keep >= 0.5 {
                        "kept it"
                    } else {
                        "let it go"
                    };
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "a player landed a {} of {:.0} cm and {kept}",
                            landed.fish.name(),
                            landed.length_cm
                        ),
                    );
                    format!(
                        "You landed a {} of {:.0} cm and {kept}.",
                        landed.fish.name(),
                        landed.length_cm
                    )
                }
                None => "You reeled in with nothing on the line.".to_owned(),
            }
        } else {
            if !self.may_fish(peer) {
                return false;
            }
            let Some(player) = self.players.get(&peer) else {
                return false;
            };
            let Some(depth) = self.cast_depth_m(
                context.ports.physics.as_ref(),
                player.place,
                player.character.facing_rad,
                seconds,
            ) else {
                return false;
            };
            let number = self.fishing.watch.casts;
            let mut rng = SeededRng::new(self.config.weather_seed ^ FISHING_SALT)
                .fork(u64::from(number) + 1)
                .fork(peer.0);
            let Some(line) = Line::cast(&mut rng, self.hour(seconds), depth, &self.fishing.rules)
            else {
                return false;
            };
            self.fishing.lines.insert(
                peer,
                Cast {
                    line,
                    from: player.place,
                },
            );
            self.fishing.watch.casts += 1;
            self.fishing.watch.last_depth_m = depth;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("a player cast a line into {depth:.1} m of water"),
            );
            "You cast. Wait for a bite.".to_owned()
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, seconds + TOLD_FOR_S));
        }
        true
    }

    /// One tick of the lines in the water.
    pub(super) fn step_fishing(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let stay_within_m = self.fishing.rules.stay_within_m.max(0.0);
        let peers: Vec<PeerId> = self.fishing.lines.keys().copied().collect();
        for peer in peers {
            let still = self.may_fish(peer)
                && self.players.get(&peer).is_some_and(|player| {
                    self.fishing.lines.get(&peer).is_some_and(|cast| {
                        cast.from.to_ecef().distance(player.place.to_ecef()) <= stay_within_m
                    })
                });
            let mut told = None;
            if !still {
                self.fishing.lines.remove(&peer);
                told = Some("You reeled in.");
            } else if let Some(cast) = self.fishing.lines.get_mut(&peer) {
                match cast.line.step(dt) {
                    Some(LineEvent::Bite) => {
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            "a fish took a player's bait",
                        );
                        // The prompt says so: nothing said earlier hides it.
                        if let Some(player) = self.players.get_mut(&peer) {
                            player.said = None;
                        }
                    }
                    Some(LineEvent::Missed) => {
                        self.fishing.lines.remove(&peer);
                        self.fishing.watch.missed += 1;
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            "a fish got off a player's line",
                        );
                        told = Some("It got away.");
                    }
                    None => {}
                }
            }
            if let (Some(told), Some(player)) = (told, self.players.get_mut(&peer)) {
                player.said = Some((told.to_owned(), seconds + TOLD_FOR_S));
            }
        }
        self.fishing.watch.lines_out = self.fishing.lines.len();
        self.fishing.watch.biting = self
            .fishing
            .lines
            .values()
            .filter(|cast| cast.line.is_biting())
            .count();
        context.world.insert_resource(self.fishing.watch);
    }
}
