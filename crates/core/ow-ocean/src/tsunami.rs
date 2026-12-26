//! Tsunamis: a warning, and then the sea drawing back and coming up over its level
//! several times, a few minutes apart.

use ow_rules::rule_struct;
use std::f64::consts::PI;

rule_struct! {
    /// How a tsunami goes.
    pub struct TsunamiRules under "tsunami" {
        /// 1 lets one be asked for, or follow an earthquake; 0 has none.
        enabled: 1.0,
        /// The highest a wave may come over the sea's level, in metres.
        most_m: 5.0,
        /// How strong an earthquake has to be for one to follow it, as its magnitude.
        after_magnitude: 7.5,
        /// How high the first wave after such an earthquake comes, in metres.
        after_quake_m: 1.2,
        /// How long before the first wave people are warned, in seconds.
        warns_s: 60.0,
        /// How many waves there are.
        waves: 3.0,
        /// How long it is from one to the next, in seconds.
        wave_s: 120.0,
        /// How far the sea draws back before each, as a share of how high it comes.
        draws_back_share: 0.6,
        /// How high each is as a share of the one before.
        next_share: 0.7,
    }
}

/// The share of a wave's time for which the sea is drawn back.
const DRAWN_BACK: f64 = 0.35;
/// The most waves one has.
const MOST_WAVES: f64 = 12.0;

/// A tsunami on its way or under way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tsunami {
    /// How high the first wave comes over the sea's level, in metres.
    pub peak_m: f64,
    /// The second of play its first wave begins.
    pub begins_s: f64,
}

impl Tsunami {
    /// One whose first wave comes `metres` high, with people warned of it at `now_s`.
    /// `None` when the rules allow none or the height is not above the sea. A height
    /// over the rules' most is brought down to it.
    pub fn new(metres: f64, now_s: f64, rules: &TsunamiRules) -> Option<Self> {
        if rules.enabled < 0.5 || !metres.is_finite() || metres <= 0.0 || rules.most_m <= 0.0 {
            return None;
        }
        Some(Self {
            peak_m: metres.min(rules.most_m),
            begins_s: now_s + rules.warns_s.max(0.0),
        })
    }

    /// How far the sea stands over its level at a time, in metres: less than 0 while it
    /// is drawn back.
    pub fn rise_m(&self, seconds: f64, rules: &TsunamiRules) -> f64 {
        let since = (seconds - self.begins_s) / rules.wave_s.max(1.0);
        if since.is_nan() || since <= 0.0 || self.is_over(seconds, rules) {
            return 0.0;
        }
        let high_m = self.peak_m * rules.next_share.clamp(0.0, 1.0).powf(since.floor());
        let share = since.fract();
        if share < DRAWN_BACK {
            -high_m * rules.draws_back_share.clamp(0.0, 1.0) * (PI * share / DRAWN_BACK).sin()
        } else {
            high_m * (PI * (share - DRAWN_BACK) / (1.0 - DRAWN_BACK)).sin()
        }
    }

    /// True once the last wave has gone back.
    pub fn is_over(&self, seconds: f64, rules: &TsunamiRules) -> bool {
        let waves = rules.waves.clamp(1.0, MOST_WAVES).floor();
        seconds - self.begins_s >= waves * rules.wave_s.max(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sea_draws_back_and_comes_up_lower_each_time() {
        let rules = TsunamiRules::default();
        let tsunami = Tsunami::new(2.0, 100.0, &rules).unwrap();
        assert_eq!(tsunami.rise_m(150.0, &rules), 0.0);
        let (mut before, mut peaks, mut least) = (0.0, [0.0_f64; 3], 0.0_f64);
        for tick in 0..3_600 {
            let at_s = 160.0 + f64::from(tick) * 0.1;
            let rise_m = tsunami.rise_m(at_s, &rules);
            assert!((rise_m - before).abs() < 0.02, "a jump at {at_s} s");
            before = rise_m;
            let wave = ((at_s - 160.0) / rules.wave_s) as usize;
            peaks[wave] = peaks[wave].max(rise_m);
            least = least.min(rise_m);
        }
        for (peak, wanted) in peaks.into_iter().zip([2.0, 1.4, 0.98]) {
            assert!((peak - wanted).abs() < 0.01, "{peaks:?}");
        }
        assert!((least + 1.2).abs() < 0.01, "{least}");
        assert!(!tsunami.is_over(519.0, &rules) && tsunami.is_over(520.5, &rules));
        assert_eq!(tsunami.rise_m(521.0, &rules), 0.0);
    }

    #[test]
    fn one_is_held_to_the_rules() {
        let rules = TsunamiRules::default();
        assert_eq!(
            Tsunami::new(90.0, 0.0, &rules).unwrap().peak_m,
            rules.most_m
        );
        assert!(Tsunami::new(f64::NAN, 0.0, &rules).is_none());
        let off = TsunamiRules {
            enabled: 0.0,
            ..rules
        };
        assert!(Tsunami::new(2.0, 0.0, &off).is_none());
    }
}
