//! Traffic lights that fail at one junction: they flash red, and whoever comes stops and goes
//! in turn until they are mended.

use crate::Lamp;
use ow_rules::rule_struct;

rule_struct! {
    /// Traffic lights that fail.
    pub struct SignalFaultRules under "signal_fault" {
        /// 1 has lights fail; 0 has none.
        enabled: 1.0,
        /// About how many seconds pass between two while somebody is near lights; 0 for never.
        every_s: 1_500.0,
        /// How many seconds of play go by before the first.
        not_before_s: 120.0,
        /// How many times as often they fail while it rains hard.
        rain_times: 3.0,
        /// How much rain counts as hard, in millimetres an hour.
        rain_mm_h: 4.0,
        /// How long it takes until they are mended, in seconds.
        mended_s: 420.0,
        /// How long one flash and the pause after it take, in seconds.
        flash_s: 1.0,
    }
}

impl SignalFaultRules {
    /// About how long it is between two while so much rain falls, in seconds; 0 for never.
    pub fn every_s(&self, rain_mm_h: f64) -> f64 {
        if rain_mm_h >= self.rain_mm_h {
            self.every_s / self.rain_times.max(1.0)
        } else {
            self.every_s
        }
    }

    /// What lights that have failed show at a time in seconds.
    pub fn flashes(&self, seconds: f64) -> Option<Lamp> {
        let round_s = self.flash_s.max(0.5);
        (seconds.rem_euclid(round_s) < round_s * 0.5).then_some(Lamp::Red)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_flash_red_and_fail_more_often_in_the_rain() {
        let rules = SignalFaultRules::default();
        assert_eq!(rules.flashes(10.2), Some(Lamp::Red));
        assert_eq!(rules.flashes(10.7), None);
        assert!(rules.every_s(10.0) < rules.every_s(0.0));
        let never = SignalFaultRules {
            every_s: 0.0,
            ..rules
        };
        assert_eq!(never.every_s(10.0), 0.0);
    }
}
