//! When the grunion run.
//!
//! The California grunion is a silver fish as long as a hand that comes out of the
//! sea to spawn. From March to August, on the few nights after each new and each
//! full moon, thousands of them ride a wave up the sand once the tide has turned,
//! dig in, and go back with another wave.

use ow_rules::rule_struct;

rule_struct! {
    /// When the grunion run, and how many come.
    pub struct GrunionRules under "grunion" {
        /// 1 has them come; 0 keeps them away.
        enabled: 1.0,
        /// The first and the last day of the year they come, counted from 0 on
        /// 1 January.
        first_day: 59.0,
        /// The last day of the year they come.
        last_day: 243.0,
        /// How long after the moon is new or full the first night is, in days.
        from_moon_days: 0.6,
        /// How long after the moon is new or full the last night is, in days.
        to_moon_days: 4.6,
        /// How long after high water the first of them come, in hours.
        after_high_hours: 0.2,
        /// How long a run lasts, in hours.
        lasts_hours: 2.4,
        /// How low the sun must be, in degrees under the horizon.
        sun_below_deg: 8.0,
        /// How many come, as a multiple of the usual.
        density: 1.0,
    }
}

/// How long it takes a run to come to its height and to end, in hours, and how
/// long the first night and the last are weaker, in days.
const RAMP_HOURS: f64 = 0.5;
const RAMP_DAYS: f64 = 0.8;

/// What the grunion go by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrunionNight {
    /// The day of the year, counted from 0 on 1 January.
    pub day_of_year: f64,
    /// How long ago the moon was last new or full, in days.
    pub moon_days: f64,
    /// How long ago the sea was at its highest, in hours. `None` when it has been
    /// falling for longer than anyone looked, or is rising.
    pub since_high_hours: Option<f64>,
    /// How high the sun is, in degrees.
    pub sun_deg: f64,
}

/// How far `at` is into a stretch, 0 outside it and 1 once `ramp` past either end.
fn within(at: f64, (from, to): (f64, f64), ramp: f64) -> f64 {
    ((at - from).min(to - at) / ramp).clamp(0.0, 1.0)
}

impl GrunionRules {
    /// How strong the run is, 0 for none to `density` at its height.
    pub fn strength(&self, night: &GrunionNight) -> f64 {
        let Some(hours) = night.since_high_hours else {
            return 0.0;
        };
        let in_season = (self.first_day..=self.last_day).contains(&night.day_of_year);
        if self.enabled < 0.5 || !in_season || night.sun_deg > -self.sun_below_deg {
            return 0.0;
        }
        let nights = (self.from_moon_days, self.to_moon_days);
        let run = (
            self.after_high_hours,
            self.after_high_hours + self.lasts_hours,
        );
        within(night.moon_days, nights, RAMP_DAYS)
            * within(hours, run, RAMP_HOURS)
            * self.density.max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEIGHT: GrunionNight = GrunionNight {
        day_of_year: 130.0,
        moon_days: 2.5,
        since_high_hours: Some(1.2),
        sun_deg: -40.0,
    };

    #[test]
    fn they_come_on_the_nights_after_the_moon_and_the_high_tide() {
        let rules = GrunionRules::default();
        assert_eq!(rules.strength(&HEIGHT), 1.0);
        for other in [
            GrunionNight {
                day_of_year: 340.0,
                ..HEIGHT
            },
            GrunionNight {
                moon_days: 7.0,
                ..HEIGHT
            },
            GrunionNight {
                since_high_hours: None,
                ..HEIGHT
            },
            GrunionNight {
                since_high_hours: Some(4.0),
                ..HEIGHT
            },
            GrunionNight {
                sun_deg: 20.0,
                ..HEIGHT
            },
        ] {
            assert_eq!(rules.strength(&other), 0.0, "{other:?}");
        }
    }

    #[test]
    fn a_run_builds_up_and_dies_away() {
        let rules = GrunionRules::default();
        let at = |hours| {
            rules.strength(&GrunionNight {
                since_high_hours: Some(hours),
                ..HEIGHT
            })
        };
        assert!(at(0.3) < at(0.5) && at(0.5) < at(1.2));
        assert!(at(2.5) < at(2.3) && at(2.3) < at(1.2));
        assert!(at(0.1) == 0.0 && at(2.7) == 0.0);
    }
}
