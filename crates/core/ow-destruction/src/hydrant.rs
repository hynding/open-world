//! Fire hydrants that have been knocked off their pipe.

use ow_rules::rule_struct;

rule_struct! {
    /// What the water of a broken fire hydrant does.
    pub struct HydrantRules under "hydrant" {
        /// 1 has water come out of a hydrant that is knocked off; 0 has none.
        enabled: 1.0,
        /// How high the water goes, in metres.
        jet_m: 9.0,
        /// How long it runs until somebody has turned it off, in seconds.
        runs_s: 300.0,
        /// How near its middle it takes people off their feet, in metres.
        throws_within_m: 0.6,
        /// How hard it pushes up what lies over it, in newtons.
        lifts_n: 900.0,
        /// How near a burning tree must be for the water to put it out, in metres.
        douses_within_m: 5.0,
        /// How long it takes to put a tree out, in seconds.
        douses_s: 12.0,
    }
}

rule_struct! {
    /// Water mains that burst under the road.
    pub struct MainRules under "water_main" {
        /// 1 has water mains burst; 0 has none do.
        enabled: 1.0,
        /// How many burst near the players a day by themselves.
        a_day: 0.3,
        /// How fast an earthquake has to move the ground for one to burst, in metres
        /// per second.
        quake_m_s: 0.35,
        /// How high the water goes, in metres.
        jet_m: 4.5,
        /// How long it runs until somebody has turned it off, in seconds.
        runs_s: 600.0,
    }
}

/// How fast water leaves a pipe, in metres per second, to go `high_m` metres up under
/// a gravity in metres per second squared.
pub fn leaves_m_s(high_m: f64, gravity_m_s2: f64) -> f64 {
    (2.0 * high_m.max(0.0) * gravity_m_s2.max(0.0)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_that_goes_nine_metres_up_leaves_at_thirteen_metres_a_second() {
        let speed = leaves_m_s(HydrantRules::default().jet_m, 9.81);
        assert!((speed - 13.29).abs() < 0.01, "{speed}");
        assert_eq!(leaves_m_s(-1.0, 9.81), 0.0);
    }

    #[test]
    fn it_lifts_a_litter_bin_and_no_car() {
        let rules = HydrantRules::default();
        assert!(rules.lifts_n > 45.0 * 9.81 && rules.lifts_n < 1_000.0 * 9.81);
    }
}
