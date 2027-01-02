//! When the police close off a place where something bad has happened.

use ow_rules::rule_struct;

rule_struct! {
    /// How police crews close off a place where a building or a bridge has come down, a road
    /// has fallen in or a car is wrecked.
    pub struct SceneRules under "scene" {
        /// 1 has a police crew come and close the place off; 0 has nobody come.
        enabled: 1.0,
        /// How near to a player it has to be for a crew to come, in metres.
        within_m: 250.0,
        /// How long after it the crew sets out, in seconds.
        sets_out_after_s: 8.0,
        /// How long it is tried to get there before nobody comes, in seconds.
        gives_up_after_s: 240.0,
        /// How far beyond what lies there the tape runs, in metres.
        clear_m: 6.0,
        /// How far from the middle it runs at the most, in metres.
        radius_most_m: 32.0,
        /// How long the crew stays once it is there, in seconds.
        stays_s: 180.0,
        /// How long it is until a crew comes to the same place again, in seconds.
        rests_s: 600.0,
    }
}

impl SceneRules {
    /// How far from the middle the tape runs round something that reaches so far, both in
    /// metres.
    pub fn radius_m(&self, reaches_m: f64) -> f64 {
        let radius_m = reaches_m.max(0.0) + self.clear_m.max(1.0);
        radius_m.min(self.radius_most_m.max(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tape_runs_clear_of_what_lies_there_but_not_round_a_whole_quarter() {
        let rules = SceneRules::default();
        assert!(rules.radius_m(3.0) > 3.0 + 1.0);
        assert!(rules.radius_m(10.0) > rules.radius_m(3.0));
        assert!((rules.radius_m(500.0) - rules.radius_most_m).abs() < 1e-9);
    }
}
