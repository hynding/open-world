//! Sleeping until the next morning, at home or in a hotel.
//!
//! Night passes when everybody who plays sleeps: the world's clock is put forward to the hour
//! at which people wake, and with it the sky, the weather, the tide and all that grows and is
//! mended. Whoever lies down first waits for the rest, and gets up again by leaving. On a
//! server whose clock stands still, or which keeps one time with its neighbours, sleep rests
//! a player and the clock goes on as it did.

use super::Panel;
use crate::ServerContext;
use crate::dates::clock_text;
use crate::play::server::PlayServer;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;

/// The number of seconds in an hour.
const SECONDS_PER_HOUR: f64 = 3_600.0;
/// Somebody who lies down less than this before the hour people wake at sleeps until the day
/// after, in hours.
const NO_NIGHT_H: f64 = 1.0;
/// How long a player is told that they have woken, in seconds.
const TOLD_FOR_S: f64 = 8.0;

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

impl PlayServer {
    /// Whether sleep makes the night pass here.
    pub(super) fn has_nights(&self) -> bool {
        let rules = &self.time_rules;
        rules.wakes_hour >= 0.0
            && rules.fixed_hour < 0.0
            && rules.speed > 0.0
            && self.config.neighbours.is_empty()
    }

    /// The line that offers to sleep, without its number, if sleep passes the time.
    pub(super) fn sleep_line(&self) -> Option<String> {
        let until = clock_text(self.time_rules.wakes_hour);
        self.has_nights().then(|| format!("Sleep until {until}"))
    }

    /// Has a player lie down. Returns what they are told, unless sleep passes no time here.
    pub(super) fn go_to_sleep(&mut self, peer: PeerId) -> Option<String> {
        if !self.has_nights() {
            return None;
        }
        self.town.asleep.insert(peer);
        let is_alone = self.players.keys().all(|it| self.town.asleep.contains(it));
        Some(
            if is_alone {
                "You lie down and close your eyes."
            } else {
                "You lie down. The night passes once everybody here sleeps."
            }
            .to_owned(),
        )
    }

    /// Lets the night pass once everybody sleeps.
    pub(super) fn step_sleep(&mut self, context: &mut ServerContext<'_>) {
        if self.town.asleep.is_empty() {
            return;
        }
        // Whoever turns to something else has got up.
        let players = &self.players;
        self.town.asleep.retain(|peer| {
            players.get(peer).is_some_and(|player| {
                matches!(player.panel, Panel::House { .. } | Panel::Hall { .. })
            })
        });
        if self.town.asleep.is_empty() || self.town.asleep.len() < self.players.len() {
            return;
        }
        self.town.asleep.clear();
        let now_s = context.clock.simulated_seconds();
        let slept_h = night_h(self.hour(now_s), self.time_rules.wakes_hour);
        self.clock_lead_s += slept_h * SECONDS_PER_HOUR;
        let clock = clock_text(self.time_rules.wakes_hour);
        for player in self.players.values_mut() {
            player.panel = Panel::Closed;
            player.said = Some((format!("Good morning! It is {clock}."), now_s + TOLD_FOR_S));
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("everybody slept for {slept_h:.1} hours, until {clock}"),
        );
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
