//! Sleeping, and the hours that go by meanwhile.
//!
//! Whoever owns a house sleeps there until the morning or the evening, and a room in a hotel
//! does as well. They lie there and press nothing. Once everybody who plays on the server is
//! asleep the world's clock goes on to the hour the first of them wakes at, and with it the
//! sun, the weather, the tide and the hours of the shops. While somebody else is up nobody
//! loses an hour of theirs: the sleeper is rested, waits for the others or gets up. A clock
//! that is held at one hour stays there, and so does one that is kept with other servers,
//! where people may be up.

use super::{PlayServer, Player, PlayerInputs};
use crate::ServerContext;
use crate::dates::clock_text;
use ow_character::hours_until;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::Police;

/// How long what is said about it is shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// The number of seconds in an hour.
const SECONDS_PER_HOUR: f64 = 3_600.0;

/// Which part of the day somebody sleeps through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Until {
    /// Until the morning.
    Morning,
    /// Until the evening.
    Evening,
}

/// Somebody who lies asleep.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Asleep {
    until: Until,
    /// How long they have lain there, in seconds.
    since_s: f64,
    /// How long ago the hours went by, in seconds, once they have.
    passed_s: Option<f64>,
}

/// Who sleeps and what has come of it, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SleepWatch {
    /// How many players are asleep.
    pub asleep: usize,
    /// How many times the hours went by.
    pub nights: u32,
    /// How many hours went by in all of them.
    pub hours: f64,
}

/// What somebody who is asleep is told.
pub(super) fn prompt(player: &Player, falls_asleep_s: f64) -> Option<String> {
    let asleep = player.asleep?;
    // Said only once it has lasted longer than it does when nobody else is up.
    let waits = asleep.passed_s.is_none() && asleep.since_s > falls_asleep_s + 1.0;
    Some(if waits {
        "The hours go by once everyone is asleep. Press E to get up".to_owned()
    } else {
        "You are asleep. Press E to get up".to_owned()
    })
}

impl PlayServer {
    /// The hour somebody who sleeps wakes at, 0 to 24.
    pub(super) fn wakes_at(&self, until: Until) -> f64 {
        match until {
            Until::Morning => self.rest_rules.morning_hour,
            Until::Evening => self.rest_rules.evening_hour,
        }
        .rem_euclid(24.0)
    }

    /// Which part of the day somebody who takes a room at an hour sleeps through: whichever
    /// of the two they wake from comes first.
    pub(super) fn sleeps_until(&self, hour: f64) -> Until {
        let to = |until| hours_until(hour, self.wakes_at(until));
        if to(Until::Morning) <= to(Until::Evening) {
            Until::Morning
        } else {
            Until::Evening
        }
    }

    /// Whether hours can go by while people sleep.
    fn hours_can_pass(&self) -> bool {
        self.time_rules.fixed_hour < 0.0 && self.config.neighbours.is_empty()
    }

    /// Has a player lie down to sleep. Returns why they cannot, if they cannot.
    pub(super) fn falls_asleep(&mut self, peer: PeerId, until: Until) -> Option<String> {
        let police = self.police_status(peer, self.players.get(&peer)?);
        if matches!(police, Police::Sought { .. }) {
            return Some("You cannot sleep with the police after you.".to_owned());
        }
        let player = self.players.get_mut(&peer)?;
        player.panel = super::town::Panel::Closed;
        player.said = None;
        player.asleep = Some(Asleep {
            until,
            since_s: 0.0,
            passed_s: None,
        });
        None
    }

    /// Has a player who is asleep get up. Returns whether they were asleep.
    pub(super) fn wakes(&mut self, peer: PeerId) -> bool {
        let player = self.players.get_mut(&peer);
        player.is_some_and(|player| player.asleep.take().is_some())
    }

    /// Has whoever is asleep move nothing, whatever they press.
    pub(super) fn still_the_sleepers(&self, inputs: &mut PlayerInputs) {
        for (peer, _) in self.players.iter().filter(|(_, it)| it.asleep.is_some()) {
            if let Some(mut input) = inputs.of(*peer).copied() {
                (input.forward, input.right) = (0.0, 0.0);
                (input.sprint, input.jump, input.crouch) = (false, false, false);
                input.guard = false;
                inputs.set(*peer, input);
            }
        }
    }

    /// One tick of the players who sleep.
    pub(super) fn step_sleep(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.rest_rules;
        for player in self.players.values_mut() {
            // Whoever is knocked about is awake.
            if player.composure.is_down() || !player.character.is_alive() {
                player.asleep = None;
            }
            if let Some(asleep) = &mut player.asleep {
                asleep.since_s += dt;
                if let Some(passed_s) = &mut asleep.passed_s {
                    *passed_s += dt;
                }
            }
        }
        let sleeps = |player: &&Player| {
            let asleep = player.asleep.as_ref();
            asleep.is_some_and(|it| it.passed_s.is_none() && it.since_s >= rules.falls_asleep_s)
        };
        let (here, sound) = (
            self.players.len(),
            self.players.values().filter(sleeps).count(),
        );
        let can_pass = self.hours_can_pass();
        if sound > 0 && (sound == here || !can_pass) {
            let hour = self.hour(context.clock.simulated_seconds());
            let passes_h = if can_pass {
                self.players
                    .values()
                    .filter_map(|player| player.asleep)
                    .map(|asleep| hours_until(hour, self.wakes_at(asleep.until)))
                    .fold(24.0, f64::min)
            } else {
                0.0
            };
            self.clock_lead_s += passes_h * SECONDS_PER_HOUR;
            self.sleep_watch.nights += 1;
            self.sleep_watch.hours += passes_h;
            for player in self.players.values_mut() {
                if let Some(asleep) = player.asleep.as_mut().filter(|it| it.passed_s.is_none()) {
                    asleep.passed_s = Some(0.0);
                }
            }
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "{here} asleep: {passes_h:.1} h go by, and it is {}",
                    clock_text(self.hour(context.clock.simulated_seconds()))
                ),
            );
        }
        // Up again, and as good as new.
        let now = clock_text(self.hour(context.clock.simulated_seconds()));
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let rested: Vec<PeerId> = self
            .players
            .iter()
            .filter(|(_, player)| {
                let passed_s = player.asleep.and_then(|asleep| asleep.passed_s);
                passed_s.is_some_and(|passed_s| passed_s >= rules.wakes_in_s)
            })
            .map(|(peer, _)| *peer)
            .collect();
        for peer in rested {
            self.rest_up(peer);
            if let Some(player) = self.players.get_mut(&peer) {
                player.asleep = None;
                player.said = Some((
                    format!("You wake as good as new. It is {now}."),
                    until_s,
                ));
            }
        }
        self.sleep_watch.asleep = self
            .players
            .values()
            .filter(|player| player.asleep.is_some())
            .count();
        context.world.insert_resource(self.sleep_watch);
    }

    /// Puts right whatever hurts a player.
    pub(super) fn rest_up(&mut self, peer: PeerId) {
        let rules = self.character_rules;
        if let Some(player) = self.players.get_mut(&peer) {
            player.character.health = rules.health;
            player.character.stamina_s = rules.stamina_s;
            player.warmth = ow_character::Warmth::default();
            player.fighter.injuries = ow_bodies::Injuries::default();
        }
    }
}
