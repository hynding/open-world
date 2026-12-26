//! The masts that phones talk to, which run on batteries for a while when the power is
//! cut, and are overrun with calls after a strong earthquake.

use ow_rules::rule_struct;

rule_struct! {
    /// When phones have no signal.
    pub struct SignalRules under "signal" {
        /// 1 lets phones lose their signal; 0 has them always work.
        can_fail: 1.0,
        /// How long the masts go on without power, in seconds.
        battery_s: 120.0,
        /// How fast an earthquake has to move the ground for everyone to call at once,
        /// in metres per second.
        quake_m_s: 0.35,
        /// How long nobody gets through then, in seconds.
        jammed_s: 90.0,
    }
}

/// The masts of a town.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Masts {
    /// How long they have been without power, in seconds.
    dark_s: f64,
    /// How much longer nobody gets through, in seconds.
    jammed_s: f64,
}

impl Masts {
    /// Goes on by `dt` seconds, with or without power.
    pub fn step(&mut self, dt: f64, is_powered: bool) {
        self.dark_s = if is_powered { 0.0 } else { self.dark_s + dt };
        self.jammed_s = (self.jammed_s - dt).max(0.0);
    }

    /// The ground has moved at up to so many metres per second.
    pub fn shaken(&mut self, peak_m_s: f64, rules: &SignalRules) {
        if peak_m_s >= rules.quake_m_s {
            self.jammed_s = self.jammed_s.max(rules.jammed_s);
        }
    }

    /// Whether phones have a signal.
    pub fn has_signal(&self, rules: &SignalRules) -> bool {
        rules.can_fail < 0.5
            || (self.jammed_s <= 0.0 && (self.dark_s <= 0.0 || self.dark_s < rules.battery_s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masts_run_on_batteries_and_come_back_with_the_power() {
        let rules = SignalRules::default();
        let mut masts = Masts::default();
        masts.step(100.0, false);
        assert!(masts.has_signal(&rules));
        masts.step(30.0, false);
        assert!(!masts.has_signal(&rules));
        let always = SignalRules {
            can_fail: 0.0,
            ..rules
        };
        assert!(masts.has_signal(&always));
        masts.step(0.1, true);
        assert!(masts.has_signal(&rules));
    }

    #[test]
    fn nobody_gets_through_for_a_while_after_a_strong_earthquake() {
        let rules = SignalRules::default();
        let mut masts = Masts::default();
        masts.shaken(0.1, &rules);
        assert!(masts.has_signal(&rules));
        masts.shaken(0.5, &rules);
        assert!(!masts.has_signal(&rules));
        masts.step(91.0, true);
        assert!(masts.has_signal(&rules));
    }
}
