//! Sitting down to rest.

use ow_rules::rule_struct;

rule_struct! {
    /// How sitting down does someone good.
    pub struct RestRules under "rest" {
        /// 1 lets people sit down on benches; 0 does not.
        enabled: 1.0,
        /// How near a bench someone must be to sit down on it, in metres.
        reach_m: 1.8,
        /// How much faster stamina comes back than it does standing, as a
        /// multiple.
        stamina_times: 3.0,
        /// How much of their health someone wins back in a minute, as a
        /// share of the whole.
        health_per_minute: 0.25,
        /// The time in which everything that aches is gone, in seconds.
        eases_in_s: 40.0,
    }
}
