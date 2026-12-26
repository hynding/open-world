//! Word of eclipses: the phone tells of those to come within a day, and everyone is
//! told as one begins. That they darken the land and the sky is reckoned where those
//! are drawn.

use super::PlayServer;
use crate::ServerContext;
use ow_geo::Geodetic;
use ow_port_telemetry::Severity;
use ow_sky::{WorldTime, moon, moon_in_shadow, sun_covered, sun_elevation_rad};

/// How often it is looked whether one begins, in ticks.
const LOOK_EVERY_TICKS: u64 = 60;
/// How far ahead and in what steps the phone looks for one, in seconds.
const LOOKS_AHEAD_S: f64 = 26.0 * 3_600.0;
const LOOKS_EVERY_S: f64 = 120.0;
/// How much of the moon is lit, at least or at most, a day before an eclipse.
const NEAR_FULL: f64 = 0.98;
const NEAR_NEW: f64 = 0.02;
/// The least share of the sun or of the moon's width that is worth telling of.
const TOLD_FROM: f64 = 0.01;
/// From what share on all of it is said to be covered.
const ALL_OF_IT: f64 = 0.995;
/// How long word of one is shown, in seconds.
const TOLD_FOR_S: f64 = 8.0;

/// What eclipse there is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Eclipse {
    /// The moon stands before the sun.
    OfTheSun,
    /// The moon is in the shadow of the Earth.
    OfTheMoon,
}

/// How much of the sun is covered, or of the moon in shadow, from 0 to 1, as it is
/// seen from a place: none of what is below the horizon.
fn seen(kind: Eclipse, time: WorldTime, place: Geodetic) -> f64 {
    match kind {
        Eclipse::OfTheSun if sun_elevation_rad(time, place) > 0.0 => {
            sun_covered(time, place.to_ecef())
        }
        Eclipse::OfTheMoon if moon(time).position.dot(place.up()) > place.to_ecef().length() => {
            moon_in_shadow(time)
        }
        _ => 0.0,
    }
}

/// The eclipse to be seen from a place within the day after a moment, if there is
/// one: what of, when most of it is covered, and how much.
pub(super) fn eclipse_ahead(now: WorldTime, place: Geodetic) -> Option<(Eclipse, WorldTime, f64)> {
    let lit = moon(now).lit_share;
    let kind = if lit < NEAR_NEW {
        Eclipse::OfTheSun
    } else if lit > NEAR_FULL {
        Eclipse::OfTheMoon
    } else {
        return None;
    };
    (0..(LOOKS_AHEAD_S / LOOKS_EVERY_S) as u32)
        .map(|step| now.plus_seconds(f64::from(step) * LOOKS_EVERY_S))
        .map(|at| (kind, at, seen(kind, at, place)))
        .filter(|(.., share)| *share > TOLD_FROM)
        .max_by(|a, b| a.2.total_cmp(&b.2))
}

/// What the phone says of one, given the time of day it is at its most.
pub(super) fn eclipse_words(kind: Eclipse, clock: &str, share: f64) -> String {
    let what = match kind {
        Eclipse::OfTheSun => "sun",
        Eclipse::OfTheMoon => "moon",
    };
    if share >= ALL_OF_IT {
        format!("Total eclipse of the {what} at {clock}")
    } else {
        let percent = share * 100.0;
        format!("Eclipse of the {what} at {clock}, {percent:.0} percent of it")
    }
}

impl PlayServer {
    /// One tick of the eclipses.
    pub(super) fn step_eclipses(&mut self, context: &mut ServerContext<'_>) {
        if !context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            return;
        }
        let seconds = context.clock.simulated_seconds();
        let now = self.world_time(seconds);
        let start = self.config.start;
        let there_is = [Eclipse::OfTheSun, Eclipse::OfTheMoon]
            .into_iter()
            .find(|kind| seen(*kind, now, start) > TOLD_FROM);
        if there_is.is_some() && self.eclipse.is_none() {
            let words = match there_is {
                Some(Eclipse::OfTheMoon) => "The moon is going into the shadow of the Earth.",
                _ => "The moon is passing before the sun.",
            };
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("an eclipse over the players: {words}"),
            );
            for player in self.players.values_mut() {
                player.said = Some((words.to_owned(), seconds + TOLD_FOR_S));
            }
        }
        self.eclipse = there_is;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phone_knows_of_the_eclipses_of_a_day_ahead() {
        let pier = Geodetic::from_degrees(34.0086, -118.4986, 2.0);
        let (kind, at, share) =
            eclipse_ahead(WorldTime::from_utc(2024, 4, 8, 2, 0, 0.0), pier).unwrap();
        assert_eq!(kind, Eclipse::OfTheSun);
        let most = WorldTime::from_utc(2024, 4, 8, 18, 12, 0.0);
        assert!((at.unix_seconds - most.unix_seconds).abs() < 300.0);
        assert_eq!(
            eclipse_words(kind, "11:12", share),
            "Eclipse of the sun at 11:12, 49 percent of it"
        );
        let (kind, _, share) =
            eclipse_ahead(WorldTime::from_utc(2025, 3, 13, 20, 0, 0.0), pier).unwrap();
        assert_eq!(kind, Eclipse::OfTheMoon);
        assert_eq!(
            eclipse_words(kind, "23:58", share),
            "Total eclipse of the moon at 23:58"
        );
        // A month on the moon is full again, and passes the shadow by.
        assert_eq!(
            eclipse_ahead(WorldTime::from_utc(2025, 4, 12, 12, 0, 0.0), pier),
            None
        );
    }
}
