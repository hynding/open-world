//! Sleeping until the morning or the evening, at home or in a hotel.
//!
//! Hours pass when everybody who plays sleeps: the world's clock is put forward to the hour
//! at which the first of them wakes, and with it the sky, the weather, the tide and all that
//! grows and is mended. Whoever lies down first waits for the rest behind shut eyes, or gets
//! up again. On a server whose clock stands still, or which keeps one time with its
//! neighbours, people may be up who know nothing of it: there nobody lies down, and a room in
//! a hotel only rests a player.

use super::Panel;
use crate::ServerContext;
use crate::dates::clock_text;
use crate::play::server::{PlayServer, Player, PlayerInputs};
use ow_geo::Geodetic;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::Police;

/// The number of seconds in an hour.
const SECONDS_PER_HOUR: f64 = 3_600.0;
/// Somebody who lies down less than this before the hour people wake at sleeps until the day
/// after, in hours.
const NO_NIGHT_H: f64 = 1.0;
/// How long a player is told that they have woken, in seconds.
const TOLD_FOR_S: f64 = 8.0;
/// The hour of the day at which a morning is over.
const NOON_H: f64 = 12.0;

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
pub(in crate::play::server) struct Asleep {
    until: Until,
    /// How long they have lain there, in seconds.
    since_s: f64,
    /// How long ago the hours went by, in seconds, once they have.
    passed_s: Option<f64>,
    bed: Bed,
}

/// Where somebody is seen while they sleep. They get up where they lay down in any case.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) enum Bed {
    /// In a bed, on their back: where their feet are, on top of it, and the compass direction
    /// from their head to them, in radians.
    Seen(Geodetic, f64),
    /// In a room that is not there to look into.
    OutOfSight,
    /// There is no bed: where they stand.
    None,
}

impl Asleep {
    /// Where they are seen.
    pub(in crate::play::server) fn bed(&self) -> Bed {
        self.bed
    }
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

/// How long it is from an hour of the day to the next time it is `wakes_hour`, in hours, for
/// somebody who lies down now.
fn night_h(hour: f64, wakes_hour: f64) -> f64 {
    let left_h = (wakes_hour - hour).rem_euclid(24.0);
    if left_h < NO_NIGHT_H {
        left_h + 24.0
    } else {
        left_h
    }
}

/// What somebody who is asleep is told.
pub(in crate::play::server) fn sleep_prompt(
    player: &Player,
    falls_asleep_s: f64,
) -> Option<String> {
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
    /// Whether sleep makes the night pass here.
    pub(super) fn has_nights(&self) -> bool {
        let rules = &self.time_rules;
        rules.wakes_hour >= 0.0
            && rules.fixed_hour < 0.0
            && rules.speed > 0.0
            && self.config.neighbours.is_empty()
    }

    /// The hour somebody who sleeps wakes at, 0 to 24.
    pub(super) fn wakes_at(&self, until: Until) -> f64 {
        match until {
            Until::Morning => self.time_rules.wakes_hour,
            Until::Evening => self.rest_rules.evening_hour,
        }
        .rem_euclid(24.0)
    }

    /// Which part of the day somebody who goes to bed at an hour sleeps through: whichever
    /// of the two they wake from comes first.
    pub(super) fn sleeps_until(&self, hour: f64) -> Until {
        let to = |until| night_h(hour, self.wakes_at(until));
        if to(Until::Morning) <= to(Until::Evening) {
            Until::Morning
        } else {
            Until::Evening
        }
    }

    /// The lines that offer to sleep, if sleep passes the time.
    pub(super) fn sleep_lines(&self) -> Vec<String> {
        if !self.has_nights() {
            return Vec::new();
        }
        let line = |number: usize, until| {
            let clock = clock_text(self.wakes_at(until));
            format!("{number} Sleep until {clock}")
        };
        vec![line(5, Until::Morning), line(6, Until::Evening)]
    }

    /// Has a player lie down to sleep in a bed. Returns why they cannot, if they cannot.
    pub(super) fn falls_asleep(&mut self, peer: PeerId, until: Until, bed: Bed) -> Option<String> {
        let police = self.police_status(peer, self.players.get(&peer)?);
        if matches!(police, Police::Sought { .. }) {
            return Some("You cannot sleep with the police after you.".to_owned());
        }
        let player = self.players.get_mut(&peer)?;
        player.panel = Panel::Closed;
        player.said = None;
        player.asleep = Some(Asleep {
            until,
            since_s: 0.0,
            passed_s: None,
            bed,
        });
        None
    }

    /// Has a player who is asleep get up. Returns whether they were asleep.
    pub(in crate::play::server) fn wakes(&mut self, peer: PeerId) -> bool {
        let player = self.players.get_mut(&peer);
        player.is_some_and(|player| player.asleep.take().is_some())
    }

    /// Has whoever is asleep move nothing, whatever they press.
    pub(in crate::play::server) fn still_the_sleepers(&self, inputs: &mut PlayerInputs) {
        for (peer, _) in self.players.iter().filter(|(_, it)| it.asleep.is_some()) {
            if let Some(mut input) = inputs.of(*peer).copied() {
                (input.forward, input.right) = (0.0, 0.0);
                (input.sprint, input.jump, input.crouch) = (false, false, false);
                input.guard = false;
                inputs.set(*peer, input);
            }
        }
    }

    /// One tick of the players who sleep. The hours pass once everybody does.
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
        let now_s = context.clock.simulated_seconds();
        let sleeps = |player: &Player| {
            let asleep = player.asleep.as_ref();
            asleep.is_some_and(|it| it.passed_s.is_none() && it.since_s >= rules.falls_asleep_s)
        };
        if !self.players.is_empty() && self.players.values().all(sleeps) {
            let hour = self.hour(now_s);
            let slept_h = self
                .players
                .values()
                .filter_map(|player| player.asleep)
                .map(|asleep| night_h(hour, self.wakes_at(asleep.until)))
                .fold(f64::INFINITY, f64::min);
            self.clock_lead_s += slept_h * SECONDS_PER_HOUR;
            self.sleep_watch.nights += 1;
            self.sleep_watch.hours += slept_h;
            for asleep in self
                .players
                .values_mut()
                .filter_map(|it| it.asleep.as_mut())
            {
                asleep.passed_s = Some(0.0);
            }
            let clock = clock_text(self.hour(now_s));
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("everybody slept for {slept_h:.1} hours, until {clock}"),
            );
        }
        // Up again, and as good as new.
        let hour = self.hour(now_s);
        let clock = clock_text(hour);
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
                let said = if hour < NOON_H {
                    format!("Good morning! It is {clock}.")
                } else {
                    format!("You wake as good as new. It is {clock}.")
                };
                player.said = Some((said, now_s + TOLD_FOR_S));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_night_lasts_until_the_next_time_it_is_the_hour() {
        assert!((night_h(23.0, 8.0) - 9.0).abs() < 1e-9);
        assert!((night_h(2.0, 8.0) - 6.0).abs() < 1e-9);
        assert!((night_h(12.0, 8.0) - 20.0).abs() < 1e-9);
        assert!((night_h(7.5, 8.0) - 24.5).abs() < 1e-9);
        assert!((night_h(8.0, 8.0) - 24.0).abs() < 1e-9);
    }
}
