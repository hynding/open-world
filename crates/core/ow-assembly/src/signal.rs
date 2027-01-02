//! The masts that phones talk to, which run on batteries for a while when the power is
//! cut, are overrun with calls after a strong earthquake, go down in a storm, and once in a
//! long while fail for no reason anybody hears of.

use ow_math::SeededRng;
use ow_rules::rule_struct;

/// Tells the moments the network fails from what else is drawn for a session.
const FAILS_SALT: u64 = 0x006d_6173_7473;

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
        /// How hard the wind has to blow for the masts to fail, in metres per second.
        storm_m_s: 24.0,
        /// How long they stay down after the last such gust, in seconds.
        mended_s: 75.0,
        /// In how many seconds the network fails once for no reason; 0 for never.
        fails_every_s: 14_400.0,
        /// How long it stays away then, in seconds.
        fails_for_s: 150.0,
    }
}

/// The masts of a town.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Masts {
    /// How long they have been without power, in seconds.
    dark_s: f64,
    /// How much longer nobody gets through, in seconds.
    jammed_s: f64,
    /// How much longer they are down, in seconds.
    down_s: f64,
}

impl Masts {
    /// Goes on by `dt` seconds, with or without power.
    pub fn step(&mut self, dt: f64, is_powered: bool) {
        self.dark_s = if is_powered { 0.0 } else { self.dark_s + dt };
        self.jammed_s = (self.jammed_s - dt).max(0.0);
        self.down_s = (self.down_s - dt).max(0.0);
    }

    /// The wind blows at so many metres per second.
    pub fn blown(&mut self, wind_m_s: f64, rules: &SignalRules) {
        if wind_m_s >= rules.storm_m_s {
            self.down_s = self.down_s.max(rules.mended_s);
        }
    }

    /// Whether the network fails at a moment, so many seconds into play, in a session with a
    /// number of its own: once in each stretch of the time the rules give, at no set moment.
    pub fn fails_at(seconds: f64, seed: u64, rules: &SignalRules) -> bool {
        let every_s = rules.fails_every_s;
        if every_s <= 0.0 || seconds < 0.0 {
            return false;
        }
        let stretch = (seconds / every_s).floor();
        let mut rng = SeededRng::new(seed ^ FAILS_SALT).fork(stretch as u64);
        let for_s = rules.fails_for_s.clamp(0.0, every_s);
        // Not in the first minutes of a session.
        let from_s = rng.range(0.25 * (every_s - for_s), every_s - for_s);
        (from_s..from_s + for_s).contains(&(seconds - stretch * every_s))
    }

    /// The network has failed for now.
    pub fn failed(&mut self) {
        self.down_s = self.down_s.max(1.0);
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
            || (self.jammed_s <= 0.0
                && self.down_s <= 0.0
                && (self.dark_s <= 0.0 || self.dark_s < rules.battery_s))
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
    fn a_storm_takes_the_masts_down_for_a_while() {
        let rules = SignalRules::default();
        let mut masts = Masts::default();
        masts.blown(15.0, &rules);
        assert!(masts.has_signal(&rules));
        masts.blown(30.0, &rules);
        assert!(!masts.has_signal(&rules));
        masts.step(rules.mended_s + 1.0, true);
        assert!(masts.has_signal(&rules));
    }

    #[test]
    fn the_network_fails_once_in_a_long_while() {
        let rules = SignalRules::default();
        let fails = |second: u32| Masts::fails_at(f64::from(second), 7, &rules);
        let failed = (0..28_800).filter(|second| fails(*second)).count();
        assert!((295..=305).contains(&failed), "{failed}");
        assert!(!(0..3_000).any(fails));
        let never = SignalRules {
            fails_every_s: 0.0,
            ..rules
        };
        assert!(!Masts::fails_at(5_000.0, 7, &never));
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
