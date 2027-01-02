//! Fire engines and what their crews can do.

use ow_rules::rule_struct;

rule_struct! {
    /// How a fire brigade answers a fire.
    pub struct BrigadeRules under "brigade" {
        /// 1 sends a fire engine to burning trees; 0 leaves them to burn.
        enabled: 1.0,
        /// How near a player a fire must be for anyone to report it, in metres.
        reported_within_m: 250.0,
        /// How long after that an engine sets out, in seconds.
        sets_out_after_s: 8.0,
        /// How far from a road the hoses reach, in metres.
        hoses_reach_m: 45.0,
        /// How long one hose takes to put out one tree, in seconds.
        douses_s: 9.0,
        /// How long after the report they give up when they cannot get there, in
        /// seconds.
        gives_up_after_s: 180.0,
        /// How long they rest before they answer another call, in seconds.
        rests_s: 30.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hose_reaches_beyond_the_pavement_and_is_quicker_than_the_fire() {
        let rules = BrigadeRules::default();
        assert!(rules.hoses_reach_m > 16.0);
        assert!(rules.douses_s < crate::FireRules::default().burn_seconds * 0.3);
    }
}
