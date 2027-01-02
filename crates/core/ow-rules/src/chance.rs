//! Which draw of chance a world is.

use crate::rule_struct;

rule_struct! {
    /// Who happens to be about.
    pub struct ChanceRules under "chance" {
        /// Which draw of chance puts people and cars on the streets, as a whole number: 0 for
        /// the one everybody plays in. Another has other people and other drivers in other
        /// places, as many of them and by the same rules.
        draw: 0.0 => (0.0, 4_294_967_295.0),
    }
}

impl ChanceRules {
    /// What the seeds of a tile of the map are mixed with. It is 0 for draw 0, which leaves
    /// them as they are.
    pub fn salt(&self) -> u64 {
        // An odd factor, so that no two draws have the same.
        (self.draw.max(0.0) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RuleSet;

    #[test]
    fn the_usual_draw_changes_no_seed_and_every_other_does() {
        let of = |draw: f64| ChanceRules { draw }.salt();
        assert_eq!(ChanceRules::default().salt(), 0);
        let salts: std::collections::BTreeSet<u64> = (0..1_000).map(|n| of(f64::from(n))).collect();
        assert_eq!(salts.len(), 1_000);
        let mut rules = ChanceRules::default();
        assert!(
            rules
                .apply(&RuleSet::parse("chance.draw -1").unwrap())
                .is_err()
        );
        rules
            .apply(&RuleSet::parse("chance.draw 7").unwrap())
            .unwrap();
        assert_ne!(rules.salt(), 0);
    }
}
