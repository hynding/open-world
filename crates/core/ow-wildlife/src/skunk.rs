//! A skunk that sprays whoever comes too near, and how long they smell of it.

use ow_rules::rule_struct;

rule_struct! {
    /// What skunks do to whoever comes too near.
    pub struct SkunkRules under "skunk" {
        /// How near a skunk sprays whoever comes up to it, in metres; 0 keeps every
        /// skunk from spraying.
        sprays_within_m: 2.4,
        /// How long someone who was sprayed smells of it, in seconds.
        smells_s: 240.0,
        /// How many times as fast the smell goes in the water.
        washes_off_times: 40.0,
        /// How near someone who smells of it people turn round and walk away, in metres.
        shunned_within_m: 5.0,
    }
}

impl SkunkRules {
    /// Whether a skunk sprays someone `away_m` metres off who smells of nothing yet.
    pub fn sprays(&self, away_m: f64) -> bool {
        away_m < self.sprays_within_m
    }

    /// How long someone who has smelt of a skunk for `left_s` seconds more goes on to
    /// after another `dt` seconds, in seconds: 0 once it is gone.
    pub fn smells_after(&self, left_s: f64, in_water: bool, dt: f64) -> f64 {
        let times = if in_water {
            self.washes_off_times.max(1.0)
        } else {
            1.0
        };
        (left_s - dt * times).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smell_goes_by_itself_and_much_sooner_in_the_water() {
        let rules = SkunkRules::default();
        assert!(rules.sprays(1.0) && !rules.sprays(4.0));
        let dry = rules.smells_after(rules.smells_s, false, 10.0);
        let washed = rules.smells_after(rules.smells_s, true, 10.0);
        assert_eq!((dry, washed), (rules.smells_s - 10.0, 0.0));
        let none = SkunkRules {
            sprays_within_m: 0.0,
            ..rules
        };
        assert!(!none.sprays(0.0));
    }
}
