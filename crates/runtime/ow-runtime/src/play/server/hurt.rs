//! Players who have no health left, and who comes for them.
//!
//! Somebody who fell too far, was in a bad crash or was under water for too long lies
//! where they are and can do nothing. An ambulance is called and comes by road, as it does
//! for anybody: see [`super::medics`]. Its crew brings them to the nearest hospital, where
//! they are on their feet again, for a bill that never takes more than they have. Where no
//! road leads they are found and brought there all the same after a while. Whoever does not
//! want to wait goes there at once with the use key, and another player beside them can
//! have them on their feet where they are, for nothing. Nobody dies.

use super::PlayServer;
use super::medics::Patient;
use super::town::apart;
use crate::ServerContext;
use ow_agents::Composure;
use ow_bodies::Injuries;
use ow_character::Mode;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;

/// How long what is said about it is shown, in seconds.
const TOLD_FOR_S: f64 = 8.0;
/// For how long at a time they are kept down, in seconds.
const KEPT_DOWN_S: f64 = 0.5;
/// Nobody is brought to a hospital farther off than this, in metres.
const FARTHEST_M: f64 = 60_000.0;

/// Somewhere a player is brought to and leaves on their feet: a hospital, a police station.
#[derive(Debug, Clone, PartialEq)]
pub struct Refuge {
    /// What it is called, as a sentence names it.
    pub name: String,
    /// Where they stand outside it; the height does not matter.
    pub place: Geodetic,
    /// The way they face, in radians clockwise from north.
    pub heading_rad: f64,
}

/// What has come of players who were badly hurt, kept as a resource of the server's world
/// for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HurtWatch {
    /// How many times a player had no health left.
    pub hurt: u32,
    /// How many times one was brought to a hospital.
    pub to_hospital: u32,
    /// How many times another player had one on their feet.
    pub by_player: u32,
    /// How many times one came round where they were, with no hospital to go to.
    pub came_round: u32,
    /// What hospitals have charged, in cents.
    pub bills_cents: i64,
}

/// A player who lies there with no health left.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Hurt {
    /// How long they have, in seconds.
    since_s: f64,
}

/// What a player who lies there is told they can do.
pub(super) fn prompt(player: &super::Player) -> Option<String> {
    player
        .hurt
        .map(|_| "You are badly hurt. Wait for help, or press E to wake in a hospital".to_owned())
}

/// The nearest of some places to go to that is in reach.
pub(super) fn nearest<'a>(
    places: impl Iterator<Item = &'a Refuge>,
    from: Geodetic,
) -> Option<&'a Refuge> {
    places
        .map(|refuge| (apart(from, refuge.place).0, refuge))
        .filter(|(away_m, _)| *away_m <= FARTHEST_M)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, refuge)| refuge)
}

impl PlayServer {
    /// Whether a player lies there badly hurt.
    pub(super) fn is_hurt(&self, peer: PeerId) -> bool {
        let player = self.players.get(&peer);
        player.is_some_and(|player| player.hurt.is_some())
    }

    /// Has whoever lies there badly hurt, or is in the hands of the police, move nothing, whatever they press.
    pub(super) fn still_the_hurt(&mut self, inputs: &mut super::PlayerInputs) {
        let still = self.players.iter();
        let still = still.filter(|(peer, it)| it.hurt.is_some() || self.is_held_by_police(**peer));
        let still: Vec<PeerId> = still.map(|(peer, _)| *peer).collect();
        for peer in still {
            if let Some(mut input) = inputs.of(peer).copied() {
                self.struggles(peer, input.jump);
                (input.forward, input.right) = (0.0, 0.0);
                (input.sprint, input.jump, input.crouch) = (false, false, false);
                input.guard = false;
                inputs.set(peer, input);
            }
        }
    }

    /// One tick of the players who have no health left.
    pub(super) fn step_hurt(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let waits_s = self.medics.rules.player_waits_s.max(0.0);
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if player.character.is_alive() {
                player.hurt = None;
                continue;
            }
            if !player.world_known {
                continue;
            }
            let Some(hurt) = &mut player.hurt else {
                self.lies_down(peer, context);
                continue;
            };
            hurt.since_s += dt;
            // A crew that is on its way is given as long again.
            let comes = self.far.comes_for(peer);
            let is_over = hurt.since_s >= if comes { waits_s * 2.0 } else { waits_s };
            let is_inside =
                player.driving.is_some() || player.along.is_some() || player.fetched.is_some();
            if player.character.mode == Mode::OnFoot && !is_inside {
                player.composure = Composure::Down {
                    left_s: KEPT_DOWN_S,
                };
            }
            if is_over {
                self.wakes_in_hospital(peer, context);
            }
        }
        context.world.insert_resource(self.hurt_watch);
    }

    /// Has a player who has just lost the last of their health lie there, and somebody call
    /// for help.
    fn lies_down(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.hurt = Some(Hurt::default());
        player.panel = super::town::Panel::Closed;
        if player.character.mode == Mode::OnFoot
            && player.driving.is_none()
            && player.along.is_none()
            && !player.composure.is_down()
        {
            let frame = LocalFrame::at(player.place);
            let facing_rad = player.character.facing_rad;
            player.fall = Some(super::town::stumble(&frame, facing_rad, peer.0));
        }
        let place = player.place;
        let can_come = self.medics.rules.enabled >= 0.5 && self.traffic.can_reach(place);
        let is_fetched = !can_come && self.fetch_the_hurt(peer, context);
        if can_come && !self.medics.is_called_for(Patient::Player(peer)) {
            self.call_for(Patient::Player(peer), place);
        }
        self.hurt_watch.hurt += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player has no health left at {:.6}, {:.6}; {}",
                place.latitude_deg(),
                place.longitude_deg(),
                if can_come {
                    "an ambulance has been called"
                } else if is_fetched {
                    "a rescue crew has been called"
                } else {
                    "no ambulance can come there"
                }
            ),
        );
        self.tell_friends(
            peer,
            "is badly hurt. Stand beside them to help.",
            context.clock.simulated_seconds(),
        );
    }

    /// Has another player, who gave first aid, have a player on their feet where they are.
    pub(super) fn helped_by_player(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        self.hurt_watch.by_player += 1;
        let share = self.medics.rules.revived_health.clamp(0.01, 1.0);
        let health = self.character_rules.health * share;
        if let Some(player) = self.players.get_mut(&peer) {
            player.character.health = health;
            player.hurt = None;
            player.composure = Composure::Down { left_s: 0.0 };
            player.said = Some((
                "Somebody helped you, and you come round.".to_owned(),
                context.clock.simulated_seconds() + TOLD_FOR_S,
            ));
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "a player had another one who was badly hurt on their feet again",
        );
    }

    /// Brings a player who is badly hurt to the nearest hospital, where they are well again.
    /// Where there is none they come round where they are.
    pub(super) fn wakes_in_hospital(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let rules = self.medics.rules;
        let Some(from) = self.players.get(&peer).map(|player| player.place) else {
            return;
        };
        let area = self.config.area;
        let is_here = |refuge: &&Refuge| {
            let at = refuge.place;
            area.is_none_or(|area| area.contains(at.latitude_rad, at.longitude_rad))
        };
        let hospital = nearest(self.config.hospitals.iter().filter(is_here), from).cloned();
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let full = self.character_rules.health;
        let (start, start_rad) = (self.config.start, self.config.heading_rad);
        let is_ashore = self.players.get(&peer).is_some_and(|player| {
            player.driving.is_some()
                || player.character.mode == Mode::OnFoot && player.along.is_none()
        });
        // Whoever comes round at the wheel stays there.
        if hospital.is_some() || !is_ashore {
            self.let_go_of(peer, context);
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.hurt = None;
        player.composure = Composure::Calm;
        player.fall = None;
        player.fighter.injuries = Injuries::default();
        let line = if let Some(hospital) = hospital {
            player.character.health = full;
            let price_cents = (rules.hospital_dollars.max(0.0) * 100.0).round() as i64;
            let has_cents = player.inventory.money_cents.max(0) as f64;
            let most_cents = (has_cents * rules.hospital_share.clamp(0.0, 1.0)).floor() as i64;
            let bill_cents = price_cents.min(most_cents);
            player.inventory.money_cents -= bill_cents;
            player.said = Some((
                if bill_cents > 0 {
                    format!(
                        "You were brought to {}. The bill is {}.",
                        hospital.name,
                        money_text(bill_cents)
                    )
                } else {
                    format!("You were brought to {}.", hospital.name)
                },
                until_s,
            ));
            player.deck_m = None;
            player.aloft_m = None;
            self.hurt_watch.to_hospital += 1;
            self.hurt_watch.bills_cents += bill_cents;
            self.put_at(peer, hospital.place, hospital.heading_rad);
            format!(
                "a player who was badly hurt was brought to {}, {:.0} m away, for {}",
                hospital.name,
                apart(from, hospital.place).0,
                money_text(bill_cents)
            )
        } else {
            player.character.health = full * rules.revived_health.clamp(0.01, 1.0);
            player.said = Some(("You come round.".to_owned(), until_s));
            self.hurt_watch.came_round += 1;
            if !is_ashore {
                self.put_at(peer, start, start_rad);
            }
            "a player who was badly hurt came round, with no hospital to go to".to_owned()
        };
        context.ports.telemetry.log(Severity::Info, "play", &line);
    }
}
