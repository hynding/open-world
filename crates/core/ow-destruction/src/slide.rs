//! Landslides: how likely a steep bank is to come down after rain, and the
//! stones that come with it.
//!
//! The numbers are of the right size for the cut banks of a wet winter on a
//! crumbling coast, not a hazard model. What the bank is made of is for the caller to weigh.

use ow_math::{SeededRng, Vec3};
use ow_rules::rule_struct;

rule_struct! {
    /// Landslides onto the roads under steep banks.
    pub struct SlideRules under "slide" {
        /// 1 lets banks come down; 0 has them stand whatever the rain.
        enabled: 1.0,
        /// The least steep a bank is that comes down, as metres it rises for
        /// each metre away from the road.
        steep_least: 0.45,
        /// The rain of three days from which banks begin to come down, in
        /// millimetres.
        rain_least_mm: 40.0,
        /// How many slides an hour come down near a player when it has rained
        /// twice that. It grows and falls with the rain over the least.
        an_hour: 1.0,
        /// How many stones one brings.
        stones: 9.0,
        /// The largest a stone is across, in metres.
        stone_most_m: 1.5,
        /// How long one lies in the road before it is cleared, in seconds. It
        /// lies on for as long as someone is near.
        lies_for_s: 1800.0,
        /// The rain of three days from which mud runs out over the road with a bank, in
        /// millimetres.
        mud_from_mm: 60.0,
        /// How far mud runs out from the foot of the bank at most, in metres; 0 has none run.
        mud_reach_m: 13.0,
        /// How long it takes to come to rest, in seconds.
        mud_runs_s: 45.0,
    }
}

/// The smallest a stone is, as a share of the largest.
const SMALLEST_SHARE: f64 = 0.35;
/// Banks do not come down more often than this many times what the rules say
/// for twice the least rain, however much it rains.
const MOST_TIMES: f64 = 4.0;

impl SlideRules {
    /// How many slides an hour come down near a player after `rain_mm`
    /// millimetres of rain in three days.
    pub fn slides_an_hour(&self, rain_mm: f64) -> f64 {
        let over = rain_mm / self.rain_least_mm.max(1.0) - 1.0;
        if self.enabled < 0.5 || !over.is_finite() {
            return 0.0;
        }
        self.an_hour.max(0.0) * over.clamp(0.0, MOST_TIMES)
    }

    /// How far mud has run out from the foot of a bank that came down after `rain_mm`
    /// millimetres of rain in three days, `for_s` seconds ago, in metres: quickly at first and
    /// slower and slower. The more it rained, the farther.
    pub fn mud_out_m(&self, rain_mm: f64, for_s: f64) -> f64 {
        let over = rain_mm / self.mud_from_mm.max(1.0) - 1.0;
        if self.enabled < 0.5 || !over.is_finite() || over < 0.0 {
            return 0.0;
        }
        let far = 0.5 + 0.5 * over.min(1.0);
        let left = 1.0 - (for_s / self.mud_runs_s.max(1.0)).clamp(0.0, 1.0);
        self.mud_reach_m.max(0.0) * far * (1.0 - left * left)
    }

    /// The sizes of the stones of one slide, in metres, the same for the same
    /// `seed`. Of the stones that the rules say there are `many` times as many, and they are
    /// `large` times as large: a bank of earth brings few small ones and one of hard rock
    /// large ones.
    pub fn stones_of(&self, seed: u64, (many, large): (f64, f64)) -> Vec<Vec3> {
        let mut rng = SeededRng::new(seed);
        let most_m = (self.stone_most_m * large).max(0.2);
        (0..(self.stones * many).clamp(0.0, 40.0) as usize)
            .map(|_| {
                // Small ones are the commoner.
                let share = rng.next_f64();
                let across_m = most_m * (SMALLEST_SHARE + (1.0 - SMALLEST_SHARE) * share * share);
                let mut side = || (across_m * rng.range(0.7, 1.0)) as f32;
                Vec3::new(side(), side(), side())
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banks_come_down_after_much_rain_only() {
        let rules = SlideRules::default();
        assert_eq!(rules.slides_an_hour(0.0), 0.0);
        assert_eq!(rules.slides_an_hour(39.0), 0.0);
        assert!((rules.slides_an_hour(80.0) - 1.0).abs() < 1e-9);
        assert!(rules.slides_an_hour(1e9) <= 4.0);
        let off = SlideRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(off.slides_an_hour(500.0), 0.0);
    }

    #[test]
    fn mud_runs_out_slower_and_slower_after_much_rain() {
        let rules = SlideRules::default();
        assert_eq!(rules.mud_out_m(59.0, 100.0), 0.0);
        assert_eq!(rules.mud_out_m(90.0, 0.0), 0.0);
        let out = |for_s: f64| rules.mud_out_m(90.0, for_s);
        assert!(out(10.0) > out(20.0) - out(10.0) && out(20.0) > out(10.0));
        assert_eq!(out(45.0), out(1e6));
        assert!(rules.mud_out_m(500.0, 1e6) > out(1e6));
        assert!(rules.mud_out_m(1e9, 1e6) <= rules.mud_reach_m);
    }

    #[test]
    fn stones_are_of_many_sizes_and_the_same_for_the_same_seed() {
        let rules = SlideRules::default();
        let stones = rules.stones_of(5, (1.0, 1.0));
        assert_eq!(stones.len(), 9);
        assert_eq!(stones, rules.stones_of(5, (1.0, 1.0)));
        assert_ne!(stones, rules.stones_of(6, (1.0, 1.0)));
        let few = rules.stones_of(5, (0.5, 0.5));
        assert_eq!(few.len(), 4);
        assert!(
            few.iter()
                .all(|size| size.x.max(size.y).max(size.z) <= 0.75)
        );
        assert!(
            stones
                .iter()
                .all(|size| size.x.max(size.y).max(size.z) <= 1.5)
        );
        assert!(
            stones
                .iter()
                .all(|size| size.x.min(size.y).min(size.z) > 0.3)
        );
    }
}
