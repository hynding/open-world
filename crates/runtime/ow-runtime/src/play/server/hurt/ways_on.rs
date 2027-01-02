//! What a player who is badly hurt may choose, in a world where nobody dies: to wake in a
//! hospital, to come round near by, or to go on as somebody else.
//!
//! They are asked by a list that opens by itself. Whoever goes on as somebody else leaves all
//! that was theirs behind, and is asked twice. Who chooses nothing is helped as anybody is.

use super::super::open_ground::Room;
use super::super::town::Panel;
use super::{Death, PlayServer, TOLD_FOR_S};
use crate::ServerContext;
use ow_agents::Composure;
use ow_bodies::Injuries;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;

/// What of the list somebody who lies there sees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::play::server) enum Asks {
    /// Which way they go on.
    Which,
    /// The same, with no safe place near by.
    NowhereNear,
    /// Whether they leave everything behind.
    LeavesAll,
}

/// The lines of the list.
pub(in crate::play::server) fn lines(asks: Asks) -> Vec<String> {
    let lines: &[&str] = match asks {
        Asks::Which | Asks::NowhereNear => &[
            "How do you go on?",
            if asks == Asks::NowhereNear {
                "There is no safe place near here."
            } else {
                ""
            },
            "1 Wake in a hospital, well again, for a bill",
            "2 Come round near here, still sore, for nothing",
            "3 Go on as somebody else near here",
            "0 Wait for help",
        ],
        Asks::LeavesAll => &[
            "Go on as somebody else?",
            "You leave behind all that is yours: money, things, homes and friends.",
            "1 Yes, go on as somebody else",
            "2 No, go back",
            "0 Wait for help",
        ],
    };
    lines.iter().map(|line| (*line).to_owned()).collect()
}

impl PlayServer {
    /// Whether whoever is badly hurt may choose how they go on.
    fn is_asked(&self) -> bool {
        let rules = &self.medics.rules;
        rules.choice >= 0.5 && Death::of(rules.death) == Death::Nobody
    }

    /// Opens the list for a player who has lain there for a moment.
    pub(super) fn asks_way_on(&mut self, peer: PeerId, (before_s, now_s): (f64, f64)) {
        let after_s = self.medics.rules.asks_after_s.max(0.0);
        if !self.is_asked() || before_s > after_s || now_s <= after_s {
            return;
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::WayOn(Asks::Which);
        }
    }

    /// Acts on a line that somebody who lies there chose.
    pub(in crate::play::server) fn choose_way_on(
        &mut self,
        peer: PeerId,
        asks: Asks,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        if !self.is_hurt(peer) {
            return;
        }
        let next = match (asks, line) {
            (Asks::LeavesAll, 0) => {
                self.goes_on_as_somebody(peer, context);
                return;
            }
            (Asks::LeavesAll, 1) => Asks::Which,
            (Asks::LeavesAll, _) => asks,
            (_, 0) => {
                self.gives_up(peer, context);
                return;
            }
            (_, 1) => {
                if self.comes_round_near(peer, context) {
                    return;
                }
                Asks::NowhereNear
            }
            (_, 2) => Asks::LeavesAll,
            _ => asks,
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::WayOn(next);
        }
    }

    /// Has a player who is badly hurt come round on open ground beside where they lie. Returns
    /// whether there is any.
    fn comes_round_near(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let (from, heading_rad) = (player.place, player.character.facing_rad);
        let Room::At(place) = self.open_ground_by(from) else {
            return false;
        };
        self.let_go_of(peer, context);
        let share = self.medics.rules.revived_health.clamp(0.01, 1.0);
        let health = self.character_rules.health * share;
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.character.health = health;
            player.hurt = None;
            player.composure = Composure::Calm;
            player.fall = None;
            player.fighter.injuries = Injuries::default();
            player.panel = Panel::Closed;
            player.deck_m = None;
            player.aloft_m = None;
            player.said = Some(("You come round near by.".to_owned(), until_s));
        }
        self.put_at(peer, place, heading_rad);
        self.hurt_watch.came_round += 1;
        let line = format!(
            "a player who was badly hurt came round {:.0} m away",
            super::apart(from, place).0
        );
        context.ports.telemetry.log(Severity::Info, "play", &line);
        true
    }
}
