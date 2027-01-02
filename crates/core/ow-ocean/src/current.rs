//! How fast the water runs in over a shore while the sea rises, and out again
//! while it falls.
//!
//! What a long wave brings has to come in through the water nearer the sea. On a
//! beach that climbs evenly the shoreline moves as fast as the sea rises,
//! divided by how steep the beach is, and all the water behind it runs as
//! fast. Farther out, over deep water, it hardly moves.

use ow_rules::rule_struct;

rule_struct! {
    /// The current that a surge or a tsunami makes.
    pub struct CurrentRules under "current" {
        /// How fast the water runs as a share of how fast the shoreline
        /// moves: the ground holds it back. 0 has none.
        strength: 0.6,
        /// A shore that climbs less than this is taken to climb this much, in
        /// metres up for each metre along.
        least_climb: 0.02,
        /// The fastest the water runs, in metres per second.
        most_m_s: 2.5,
        /// Where the sea is deeper than this it runs slower, in metres.
        slower_below_m: 6.0,
        /// Where the sea is shallower than this the ground holds the water back,
        /// the more the thinner it is, in metres.
        slower_above_m: 2.0,
    }
}

impl CurrentRules {
    /// How fast the water runs toward the land, in metres per second, while the
    /// sea rises `rises_m_s` metres per second, where it is `depth_m` metres
    /// deep over a bottom that climbs `climb` metres for each metre along. It is
    /// less than 0 while the sea falls: the water runs out then.
    pub fn inflow_m_s(&self, rises_m_s: f64, climb: f64, depth_m: f64) -> f64 {
        if !rises_m_s.is_finite() || depth_m <= 0.0 {
            return 0.0;
        }
        let most_m_s = self.most_m_s.max(0.0);
        let climb = climb.max(self.least_climb).max(1e-3);
        let deep = (self.slower_below_m.max(0.1) / depth_m).min(1.0);
        // The drag of the ground is shared by all the water over it.
        let thin = (depth_m / self.slower_above_m.max(0.1)).min(1.0).powi(2);
        let share = deep * thin;
        (self.strength.max(0.0) * rises_m_s / climb).clamp(-most_m_s, most_m_s) * share
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_runs_in_as_the_sea_rises_and_out_as_it_falls() {
        let rules = CurrentRules::default();
        let near = |rises_m_s: f64| rules.inflow_m_s(rises_m_s, 0.03, 2.0);
        assert!((near(0.03) - rules.strength).abs() < 1e-9);
        assert_eq!(near(-0.03), -near(0.03));
        assert_eq!(near(10.0), rules.most_m_s);
        assert_eq!(near(f64::NAN), 0.0);
        // The tide of a day is not felt, a steep shore has less of it, and the
        // sea far out hardly any.
        assert!(near(1.5 / 21_600.0) < 0.01);
        assert!(rules.inflow_m_s(0.03, 0.3, 2.0) < 0.1);
        // Someone in the shallows can keep their feet.
        assert!(rules.inflow_m_s(0.03, 0.03, 0.8) < 0.2 * near(0.03));
        assert!(rules.inflow_m_s(0.03, 0.03, 60.0) < 0.1);
    }
}
