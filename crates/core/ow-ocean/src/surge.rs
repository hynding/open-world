//! A storm surge: the sea rising over its level for a while.
//!
//! A surge rises smoothly to its height, stands, and falls away. It is
//! a what-if, asked for by a scenario or a tool, never by the weather.

use ow_rules::rule_struct;

rule_struct! {
    /// How a storm surge goes.
    pub struct SurgeRules under "surge" {
        /// 1 lets a surge be asked for; 0 keeps the sea at its level.
        enabled: 1.0,
        /// The highest a surge may rise over the sea's level, in metres.
        most_m: 6.0,
        /// How long the sea takes to rise, in seconds.
        rise_seconds: 90.0,
        /// How long it stands at its height, in seconds.
        hold_seconds: 120.0,
        /// How long it takes to fall back, in seconds.
        fall_seconds: 180.0,
    }
}

/// A surge under way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surge {
    /// How high it rises over the sea's level, in metres.
    pub peak_m: f64,
    /// The second it began.
    pub began_s: f64,
}

/// A smooth step from 0 at 0 to 1 at 1.
fn ease(share: f64) -> f64 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

impl Surge {
    /// A surge asked to rise `metres`, beginning at `began_s`. `None`
    /// when the rules allow none or the height is not above the sea.
    /// A height over the rules' most is brought down to it.
    pub fn new(metres: f64, began_s: f64, rules: &SurgeRules) -> Option<Self> {
        if rules.enabled < 0.5 || !metres.is_finite() || metres <= 0.0 || rules.most_m <= 0.0 {
            return None;
        }
        Some(Self {
            peak_m: metres.min(rules.most_m),
            began_s,
        })
    }

    /// How long the whole of it lasts, in seconds.
    pub fn seconds(rules: &SurgeRules) -> f64 {
        rules.rise_seconds.max(0.0) + rules.hold_seconds.max(0.0) + rules.fall_seconds.max(0.0)
    }

    /// How far the sea stands over its level at a time, in metres.
    pub fn rise_m(&self, seconds: f64, rules: &SurgeRules) -> f64 {
        let since = seconds - self.began_s;
        let (rise, hold, fall) = (
            rules.rise_seconds.max(0.0),
            rules.hold_seconds.max(0.0),
            rules.fall_seconds.max(0.0),
        );
        if since.is_nan() || since <= 0.0 || since >= rise + hold + fall {
            0.0
        } else if since < rise {
            self.peak_m * ease(since / rise.max(1e-9))
        } else if since <= rise + hold {
            self.peak_m
        } else {
            self.peak_m * ease(1.0 - (since - rise - hold) / fall.max(1e-9))
        }
    }

    /// True once the sea is back at its level.
    pub fn is_over(&self, seconds: f64, rules: &SurgeRules) -> bool {
        seconds - self.began_s >= Self::seconds(rules)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_surge_rises_stands_and_falls_back() {
        let rules = SurgeRules::default();
        let surge = Surge::new(2.5, 100.0, &rules).unwrap();
        assert_eq!(surge.rise_m(100.0, &rules), 0.0);
        assert!((surge.rise_m(145.0, &rules) - 1.25).abs() < 1e-9);
        assert_eq!(surge.rise_m(190.0, &rules), 2.5);
        assert_eq!(surge.rise_m(300.0, &rules), 2.5);
        assert!((surge.rise_m(400.0, &rules) - 1.25).abs() < 1e-9);
        assert_eq!(surge.rise_m(490.0, &rules), 0.0);
        assert!(!surge.is_over(489.0, &rules) && surge.is_over(490.0, &rules));
        // It never jumps: no more than a few centimetres in a tenth of
        // a second.
        let mut before = 0.0;
        for tick in 0..4_000 {
            let now = surge.rise_m(100.0 + f64::from(tick) * 0.1, &rules);
            assert!((now - before).abs() < 0.01, "a jump at tick {tick}");
            assert!((0.0..=2.5).contains(&now));
            before = now;
        }
    }

    #[test]
    fn a_surge_is_held_to_the_rules() {
        let rules = SurgeRules::default();
        assert_eq!(Surge::new(50.0, 0.0, &rules).unwrap().peak_m, rules.most_m);
        assert!(Surge::new(0.0, 0.0, &rules).is_none());
        assert!(Surge::new(-1.0, 0.0, &rules).is_none());
        assert!(Surge::new(f64::NAN, 0.0, &rules).is_none());
        let off = SurgeRules {
            enabled: 0.0,
            ..rules
        };
        assert!(Surge::new(2.0, 0.0, &off).is_none());
    }
}
