//! Cars that break down: how often one does near a player, how long it stands and what its
//! driver gives whoever gets it going.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// Cars in traffic that break down.
    pub struct BreakdownRules under "breakdown" {
        /// 1 has cars break down; 0 has none.
        enabled: 1.0,
        /// How long it is from one to the next near the players, on average, in seconds.
        every_s: 900.0,
        /// How long one stands before its driver gets it going without help, in seconds.
        stands_s: 240.0,
        /// How long somebody has to work on it to get it going, in seconds.
        takes_s: 4.0,
        /// How near its engine they have to be, in metres.
        reach_m: 2.6,
        /// What the driver gives for it, in dollars.
        thanks_dollars: 25.0,
    }
}

/// The shortest and the longest time to the next one, as shares of the average.
const SPREAD: (f64, f64) = (0.5, 1.5);

impl BreakdownRules {
    /// How long it is to the next one, in seconds, for a seed.
    pub fn next_in_s(&self, seed: u64) -> f64 {
        self.every_s.max(1.0) * SeededRng::new(seed).range(SPREAD.0, SPREAD.1)
    }

    /// What the driver gives for help, in cents.
    pub fn thanks_cents(&self) -> i64 {
        (self.thanks_dollars.max(0.0) * 100.0).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_come_as_often_as_the_rule_says_and_never_right_after_one_another() {
        let rules = BreakdownRules::default();
        let times: Vec<f64> = (0..2_000).map(|seed| rules.next_in_s(seed)).collect();
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        assert!((mean / rules.every_s - 1.0).abs() < 0.03, "{mean}");
        assert!(times.iter().all(|time| *time >= rules.every_s * 0.5));
        assert_eq!(rules.next_in_s(7), rules.next_in_s(7));
        assert_eq!(rules.thanks_cents(), 2_500);
    }
}
