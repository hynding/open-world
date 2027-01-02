//! The mains: electricity from the grid, and cuts in it.

use ow_rules::rule_struct;

rule_struct! {
    /// How the mains can fail.
    pub struct PowerRules under "power" {
        /// 1 lets the power be cut; 0 keeps it on whatever happens.
        cuts_enabled: 1.0,
        /// The longest a cut lasts, in seconds, whatever is asked for.
        longest_cut_s: 3_600.0,
        /// How long the power is off when a pole that carries it comes down,
        /// in seconds. 0 leaves it on.
        pole_cut_s: 90.0,
    }
}

/// The mains of a town: on, or off until a moment.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mains {
    /// The second of play at which the power comes back, while it is off.
    off_until_s: Option<f64>,
}

impl Mains {
    /// Whether the power is on.
    pub fn is_on(&self) -> bool {
        self.off_until_s.is_none()
    }

    /// Cuts the power at `now_s` for some seconds. Returns false, and
    /// changes nothing, if it is off already, the time is not a length of
    /// time, or the rules allow no cuts.
    pub fn cut(&mut self, now_s: f64, seconds: f64, rules: &PowerRules) -> bool {
        if rules.cuts_enabled < 0.5 || !self.is_on() || !(seconds.is_finite() && seconds > 0.0) {
            return false;
        }
        self.off_until_s = Some(now_s + seconds.min(rules.longest_cut_s.max(0.0)));
        true
    }

    /// Moves on to `now_s`. Returns true on the step the power comes back.
    pub fn step(&mut self, now_s: f64) -> bool {
        let back = self.off_until_s.is_some_and(|until| now_s >= until);
        if back {
            self.off_until_s = None;
        }
        back
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_lasts_as_long_as_asked_and_no_longer_than_allowed() {
        let rules = PowerRules::default();
        let mut mains = Mains::default();
        assert!(mains.is_on() && !mains.step(5.0));
        assert!(mains.cut(10.0, 60.0, &rules));
        assert!(!mains.cut(20.0, 60.0, &rules), "it is off already");
        assert!(!mains.step(69.0) && !mains.is_on());
        assert!(mains.step(70.0) && mains.is_on());
        assert!(mains.cut(100.0, 1e9, &rules));
        assert!(mains.step(100.0 + rules.longest_cut_s));
        for seconds in [0.0, -5.0, f64::NAN, f64::INFINITY] {
            assert!(!mains.cut(0.0, seconds, &rules));
        }
        let kept = PowerRules {
            cuts_enabled: 0.0,
            ..rules
        };
        assert!(!mains.cut(0.0, 60.0, &kept));
    }
}
