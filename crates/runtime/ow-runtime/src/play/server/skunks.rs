//! What a skunk does to a player who comes too near: it sprays, and they smell of it
//! until it wears off or they wash it off in the water. People turn round rather than pass
//! someone who smells so, and no shop serves them.

use super::PlayServer;
use crate::ServerContext;
use ow_character::Mode;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;
use ow_wildlife::{SkunkRules, Species};
use std::collections::BTreeMap;

/// How often it is looked whether someone comes too near a skunk, in ticks.
const LOOKS_EVERY_TICKS: u64 = 6;
/// How often people near someone who smells turn round, in ticks.
const SHUNNED_EVERY_TICKS: u64 = 60;
/// How long the players are told of it, in seconds.
const TOLD_FOR_S: f64 = 5.0;

/// What skunks have done in a session, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SkunkWatch {
    /// How many times one has sprayed somebody.
    pub sprayed: u32,
    /// How many players smell of it now.
    pub smell: u32,
    /// How many times people have turned round rather than pass one of them.
    pub shunned: u32,
}

/// Who smells of skunk.
pub(super) struct Skunks {
    pub(super) rules: SkunkRules,
    /// How long each goes on smelling of it, in seconds.
    smell_s: BTreeMap<PeerId, f64>,
    watch: SkunkWatch,
}

impl Skunks {
    pub(super) fn new(rules: SkunkRules) -> Self {
        Self {
            rules,
            smell_s: BTreeMap::new(),
            watch: SkunkWatch::default(),
        }
    }
}

impl PlayServer {
    /// Whether a player smells of skunk.
    pub(super) fn smells(&self, peer: PeerId) -> bool {
        self.skunks.smell_s.contains_key(&peer)
    }

    /// A player washed: they smell of skunk no more. Returns whether they did.
    pub(super) fn washes_off_skunk(&mut self, peer: PeerId) -> bool {
        self.skunks.smell_s.remove(&peer).is_some()
    }

    /// What a player who smells of skunk is told.
    pub(super) fn smell_prompt(&self, peer: PeerId) -> Option<String> {
        self.smells(peer)
            .then(|| "You smell of skunk. A swim would wash it off.".to_owned())
    }

    /// One tick of the skunks and those who smell of them.
    pub(super) fn step_skunks(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.skunks.rules;
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let tick = context.clock.tick().0;
        let players = &mut self.players;
        self.skunks.smell_s.retain(|peer, left_s| {
            let Some(player) = players.get_mut(peer) else {
                return false;
            };
            let in_water = player.character.mode == Mode::Swimming;
            *left_s = rules.smells_after(*left_s, in_water, dt);
            if *left_s <= 0.0 {
                let words = "The smell of skunk is gone.".to_owned();
                player.said = Some((words, until_s));
            }
            *left_s > 0.0
        });
        if tick.is_multiple_of(LOOKS_EVERY_TICKS) {
            for (peer, player) in &mut self.players {
                let is_on_foot = player.driving.is_none()
                    && player.riding.is_none()
                    && player.air.is_none()
                    && player.character.mode == Mode::OnFoot;
                if !is_on_foot || self.skunks.smell_s.contains_key(peer) {
                    continue;
                }
                let away_m = self
                    .wildlife
                    .nearest_m(Species::Skunk, player.place.to_ecef());
                if rules.sprays(away_m) {
                    self.skunks.smell_s.insert(*peer, rules.smells_s);
                    self.skunks.watch.sprayed += 1;
                    let at = player.place.to_ecef();
                    self.noise.make(NoiseKind::SprayCan, at, 0.0);
                    let words = "A skunk sprayed you! You smell of it now.".to_owned();
                    player.said = Some((words, until_s));
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!("a skunk sprayed a player {away_m:.1} m off"),
                    );
                }
            }
        }
        if tick.is_multiple_of(SHUNNED_EVERY_TICKS) {
            for peer in self.skunks.smell_s.keys() {
                if let Some(player) = self.players.get(peer) {
                    let turned = self.town.shun(player.place, rules.shunned_within_m);
                    self.skunks.watch.shunned += turned;
                }
            }
        }
        self.skunks.watch.smell = self.skunks.smell_s.len() as u32;
        context.world.insert_resource(self.skunks.watch);
    }
}
