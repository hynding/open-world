//! The storm drains under the streets: who can climb down into them, and what washes up there.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How the storm drains under the streets behave.
    pub struct DrainRules under "drains" {
        /// 1 lets people climb down the covers in the streets; 0 does not.
        enabled: 1.0,
        /// How far from the cover somebody climbed down the drains can be walked, in metres.
        reach_m: 260.0,
        /// How fast somebody climbs the rungs, in metres per second.
        climb_m_s: 1.5,
        /// Rain above this runs through them so fast that nobody climbs down, in millimetres an
        /// hour.
        flood_mm_h: 9.0,
        /// How much slower somebody walks there when they are about to flood, as a share of
        /// their usual pace.
        wading_pace: 0.55,
        /// The share of the chambers that something worth a few dollars has washed up in each
        /// day, 0 to 1.
        finds_share: 0.22,
        /// The most it is worth, in dollars.
        most_dollars: 40.0,
    }
}

/// Keeps what washes up from following other choices made with the same number.
const SALT: u64 = 0x00d7_a115_f1ed;

impl DrainRules {
    /// What has washed up in the chamber with this number on a day, in cents, if anything.
    pub fn washed_up_cents(&self, number: u64, day: u64) -> Option<i64> {
        let mut rng = SeededRng::new(number ^ SALT).fork(day);
        let is_there = self.enabled >= 0.5 && rng.next_f64() < self.finds_share;
        // Mostly little, and now and then a lot.
        let share = rng.next_f64().powi(2);
        is_there.then(|| ((1.0 + share * (self.most_dollars - 1.0).max(0.0)) * 100.0) as i64)
    }

    /// The pace of somebody who walks there in so much rain, as a share of their usual one.
    pub fn pace_in(&self, rain_mm_h: f64) -> f64 {
        let share = (rain_mm_h / self.flood_mm_h.max(0.1)).clamp(0.0, 1.0);
        1.0 - (1.0 - self.wading_pace.clamp(0.0, 1.0)) * share
    }

    /// Whether they are too full of water to climb down into in so much rain.
    pub fn are_flooded(&self, rain_mm_h: f64) -> bool {
        rain_mm_h > self.flood_mm_h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn something_washes_up_in_some_chambers_and_elsewhere_the_next_day() {
        let rules = DrainRules::default();
        let on = |day: u64| -> Vec<Option<i64>> {
            let chambers = 0..400;
            chambers.map(|it| rules.washed_up_cents(it, day)).collect()
        };
        let today = on(1);
        let found: Vec<i64> = today.iter().flatten().copied().collect();
        assert!((50..130).contains(&found.len()), "{}", found.len());
        assert!(found.iter().all(|cents| (100..=4000).contains(cents)));
        assert_ne!(today, on(2));
        assert_eq!(today, on(1));
    }

    #[test]
    fn rain_slows_whoever_walks_there_and_a_downpour_keeps_them_out() {
        let rules = DrainRules::default();
        assert_eq!(rules.pace_in(0.0), 1.0);
        assert!(rules.pace_in(5.0) < 1.0 && rules.pace_in(90.0) > 0.5);
        assert!(!rules.are_flooded(5.0) && rules.are_flooded(12.0));
    }
}
