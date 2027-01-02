//! Who may look at what.

use ow_rules::rule_struct;

rule_struct! {
    /// Who may use the console and the inspector. Changing the world is always left to whoever
    /// has it to themselves and to the moderators of a shared one.
    pub struct InspectRules under "inspect" {
        /// 1 lets every player of a shared world look at what is in plain sight, 0 only the
        /// moderators.
        looks: 1.0 => (0.0, 1.0),
        /// How far away something can be looked at, in metres.
        reach_m: 150.0 => (2.0, 1_000.0),
        /// 1 lets moderators change a shared world by the console, 0 nobody.
        changes: 1.0 => (0.0, 1.0),
    }
}
