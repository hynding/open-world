//! Felling a tree with an axe.

use ow_rules::rule_struct;

rule_struct! {
    /// How trees come down to an axe, and what is left of them.
    pub struct FellingRules under "felling" {
        /// 1 lets people fell trees by hand; 0 does not.
        enabled: 1.0,
        /// How deep a blow goes into a trunk, in metres.
        blow_m: 0.07,
        /// The fewest blows that bring a tree down, however slim it is.
        least_blows: 3.0,
        /// How far an axe reaches to the bark, in metres.
        reach_m: 1.5,
        /// How many seconds of sprinting a blow takes out of somebody.
        takes_s: 0.4,
        /// How high a tree is for each piece of lumber there is in it, in metres.
        lumber_every_m: 3.0,
        /// The most pieces of lumber there are in a tree.
        lumber_most: 4.0,
    }
}

impl FellingRules {
    /// The share of the strength of a trunk of `radius_m` metres that one blow takes, 0 to 1.
    pub fn blow_takes(&self, radius_m: f64) -> f64 {
        let through = self.blow_m.max(0.0) / (2.0 * radius_m).max(1e-3);
        through.min(1.0 / self.least_blows.max(1.0))
    }

    /// How many pieces of lumber there are in a tree `height_m` metres high.
    pub fn lumber_in(&self, height_m: f64) -> u32 {
        let pieces = height_m.max(0.0) / self.lumber_every_m.max(0.1);
        pieces.min(self.lumber_most.max(0.0)).floor() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thick_tree_takes_more_blows_and_has_more_in_it() {
        let rules = FellingRules::default();
        let blows = |radius_m: f64| (1.0 / rules.blow_takes(radius_m)).ceil() as u32;
        assert_eq!(blows(0.05), 3);
        assert!((5..=7).contains(&blows(0.2)), "{}", blows(0.2));
        assert!(blows(0.5) > 12);
        assert_eq!(rules.lumber_in(2.0), 0);
        assert_eq!(rules.lumber_in(7.0), 2);
        assert_eq!(rules.lumber_in(40.0), 4);
    }
}
