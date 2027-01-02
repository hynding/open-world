//! Whether the grunion run: the server reckons it from the date, the moon and the
//! tide, and tells the players, whose own machines draw the fish.

use super::PlayServer;
use crate::ServerContext;
use ow_ocean::TideRules;
use ow_port_telemetry::Severity;
use ow_sky::{WorldTime, moon, sun_elevation_rad};
use ow_wildlife::{GrunionNight, GrunionRules};

/// How often it is looked at, in ticks: a run comes and goes over half an hour.
const LOOK_EVERY_TICKS: u32 = 60;
/// How far back high water is looked for, in steps of so many hours.
const BACK_STEPS: u32 = 24;
const STEP_HOURS: f64 = 0.25;
/// How long a year, a day and an hour are, in days and in seconds.
const YEAR_DAYS: f64 = 365.2425;
const SECONDS_PER_DAY: f64 = 86_400.0;
const SECONDS_PER_HOUR: f64 = 3_600.0;

/// The runs of a session.
pub(super) struct Runs {
    pub(super) rules: GrunionRules,
    /// How strong the run is now, 0 for none.
    strength: f64,
    /// How many ticks are left until it is looked at again.
    look_in: u32,
}

impl Runs {
    pub(super) fn new(rules: GrunionRules) -> Self {
        Self {
            rules,
            strength: 0.0,
            look_in: 0,
        }
    }
}

/// How long ago the sea was at its highest, in hours, if it has been falling since
/// and that was not too long ago.
fn since_high_hours(tide: &TideRules, now: WorldTime) -> Option<f64> {
    let hours_ago = |step: u32| f64::from(step) * STEP_HOURS;
    let level_m = |step: u32| {
        let then = now.plus_seconds(-hours_ago(step) * SECONDS_PER_HOUR);
        tide.level_at_julian_day_m(then.julian_day())
    };
    let turned = (0..BACK_STEPS).find(|step| level_m(step + 1) <= level_m(*step))?;
    (turned > 0).then(|| hours_ago(turned))
}

impl PlayServer {
    /// How many grunion are on the sand at the water's edge, 0 for none to 1 for a
    /// good run.
    pub fn grunion(&self) -> f64 {
        self.runs.strength
    }

    /// One tick of the runs.
    pub(super) fn step_grunion(&mut self, context: &mut ServerContext<'_>) {
        if self.runs.look_in > 0 {
            self.runs.look_in -= 1;
            return;
        }
        self.runs.look_in = LOOK_EVERY_TICKS;
        let now = self.world_time(context.clock.simulated_seconds());
        let night = GrunionNight {
            day_of_year: (now.unix_seconds / SECONDS_PER_DAY).rem_euclid(YEAR_DAYS),
            moon_days: moon(now).days_since_new_or_full(),
            since_high_hours: since_high_hours(&self.swell.tide, now),
            sun_deg: sun_elevation_rad(now, self.config.start).to_degrees(),
        };
        let strength = self.runs.rules.strength(&night);
        if strength > 0.0 && self.runs.strength <= 0.0 {
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "the grunion are running on the beaches",
            );
        }
        self.runs.strength = strength;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_water_is_found_while_the_sea_falls() {
        let tide = TideRules::default();
        // The king tide of 23 December 2022, high at 8:12 in the morning there.
        let at = |hour, minute| WorldTime::from_utc(2022, 12, 23, hour, minute, 0.0);
        let hours = since_high_hours(&tide, at(18, 12)).unwrap();
        assert!((hours - 2.0).abs() < 0.4, "{hours}");
        assert_eq!(since_high_hours(&tide, at(14, 0)), None);
    }
}
