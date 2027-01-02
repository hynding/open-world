//! Thieves who snatch a bag in the street and run.

use ow_rules::rule_struct;

rule_struct! {
    /// Bags that are snatched in the street near a player.
    pub struct TheftRules under "theft" {
        /// 1 has a bag snatched now and then; 0 has nobody steal.
        enabled: 1.0,
        /// How long there is between one and the next, on average, in minutes of play on
        /// foot.
        every_minutes: 25.0,
        /// How near a player it happens, in metres.
        within_m: 45.0,
        /// How near the thief is to whoever carries the bag, in metres.
        snatches_within_m: 2.5,
        /// How far from every player a thief has got away, in metres.
        escapes_beyond_m: 110.0,
        /// How long a thief runs at most until they have got away, in seconds.
        runs_s: 120.0,
        /// How long whoever was robbed waits for the bag, in seconds.
        waits_s: 240.0,
        /// What they give whoever brings it back, in dollars.
        reward_dollars: 25.0,
    }
}

impl TheftRules {
    /// How long until the next bag is snatched, in seconds of play on foot, for a number
    /// drawn from 0 to 1: between half and one and a half times the average.
    pub fn next_in_s(&self, drawn: f64) -> f64 {
        self.every_minutes.max(0.0) * 60.0 * (0.5 + drawn.clamp(0.0, 1.0))
    }

    /// What whoever brings the bag back is given, in cents.
    pub fn reward_cents(&self) -> i64 {
        (self.reward_dollars.max(0.0) * 100.0).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bags_are_snatched_as_often_as_the_rules_say() {
        let rules = TheftRules::default();
        let mean = (rules.next_in_s(0.0) + rules.next_in_s(1.0)) * 0.5;
        assert!((mean - rules.every_minutes * 60.0).abs() < 1e-9);
        assert_eq!(rules.reward_cents(), 2_500);
        let odd = TheftRules {
            reward_dollars: -3.0,
            ..rules
        };
        assert_eq!(odd.reward_cents(), 0);
    }
}
