//! Ground that falls in: water has washed out what lay under a road, and one day the asphalt
//! goes down into the hollow.

use ow_math::SeededRng;
use ow_rules::rule_struct;
use std::f64::consts::TAU;

rule_struct! {
    /// Roads that fall in.
    pub struct SinkholeRules under "sinkhole" {
        /// 1 has roads fall in; 0 has none do.
        enabled: 1.0,
        /// How likely one is to fall in some minutes after a water main has burst, 0 to 1.
        after_main_share: 0.35,
        /// How long after that, in seconds.
        after_main_s: 150.0,
        /// How likely one is to fall in in an hour of the world with the ground as wet as it
        /// gets, 0 to 1. Nothing falls in while it is dry.
        wet_an_hour: 0.02,
        /// About how many seconds pass between roads that fall in for no other reason, while
        /// somebody is near one; 0 for never.
        every_s: 0.0,
        /// How far across the least and the widest are, in metres.
        least_m: 4.6,
        /// The same for the widest.
        most_m: 6.4,
        /// How deep they are, in metres.
        deep_m: 2.9,
        /// How long the road sags and cracks before it goes, in seconds.
        sags_s: 6.0,
        /// How long it is open before it is filled in once nobody is near, in seconds.
        open_s: 2_400.0,
    }
}

/// How many corners the edge of one has.
pub const SINKHOLE_CORNERS: usize = 18;
/// How far in and out its corners are from a circle, as a share.
const RAGGED: f64 = 0.16;

/// The edge of a hole `across_m` metres across, in metres east and north of its middle,
/// counter-clockwise from above: ragged, and always the same for a seed.
pub fn sinkhole_edge(across_m: f64, seed: u64) -> Vec<(f64, f64)> {
    let mut rng = SeededRng::new(seed);
    // A slow swell round it and a rough edge on top.
    let (swell, from) = (rng.range(0.03, 0.09), rng.range(0.0, TAU));
    (0..SINKHOLE_CORNERS)
        .map(|corner| {
            let turn = corner as f64 / SINKHOLE_CORNERS as f64 * TAU;
            let out = 1.0 + swell * (2.0 * turn + from).cos() + rng.range(-RAGGED, RAGGED) * 0.5;
            let out_m = across_m * 0.5 * out;
            (turn.cos() * out_m, turn.sin() * out_m)
        })
        .collect()
}

impl SinkholeRules {
    /// How likely a road near the players is to fall in in so many hours of the world, with
    /// the ground `wet` from 0 to 1.
    pub fn chance(&self, hours: f64, wet: f64) -> f64 {
        if self.enabled < 0.5 {
            return 0.0;
        }
        // Only ground that is soaked gives way.
        let soaked = ((wet - 0.6) / 0.4).clamp(0.0, 1.0);
        (self.wet_an_hour.max(0.0) * hours.max(0.0) * soaked).min(1.0)
    }

    /// How far across one is whose lot is `lot`, from 0 to 1, in metres.
    pub fn across_m(&self, lot: f64) -> f64 {
        let least_m = self.least_m.clamp(2.0, 12.0);
        least_m + (self.most_m.clamp(least_m, 12.0) - least_m) * lot.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::polygon::signed_area_m2;

    #[test]
    fn its_edge_is_ragged_goes_round_once_and_is_as_wide_as_it_should_be() {
        for seed in 0..60 {
            let edge = sinkhole_edge(7.0, seed);
            assert_eq!(edge, sinkhole_edge(7.0, seed));
            let area_m2 = signed_area_m2(&edge);
            assert!((28.0..50.0).contains(&area_m2), "{area_m2}");
            for (east, north) in edge {
                let out_m = east.hypot(north);
                assert!((2.8..4.2).contains(&out_m), "{out_m}");
            }
        }
    }

    #[test]
    fn roads_fall_in_when_the_ground_is_soaked() {
        let rules = SinkholeRules::default();
        assert_eq!(rules.chance(1.0, 0.3), 0.0);
        assert!(rules.chance(1.0, 1.0) > 0.0);
        let none = SinkholeRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(none.chance(1.0, 1.0), 0.0);
        assert_eq!(rules.across_m(0.0), 4.6);
        assert_eq!(rules.across_m(1.0), 6.4);
    }
}
