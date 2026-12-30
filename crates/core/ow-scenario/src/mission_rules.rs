//! How missions are offered.

use ow_rules::rule_struct;

rule_struct! {
    /// How the people of a town offer missions.
    pub struct MissionRules under "missions" {
        /// 1 has people on the street offer missions; 0 has nobody.
        enabled: 1.0,
        /// How near a player somebody who offers one calls out to them, in
        /// metres.
        hails_within_m: 18.0,
        /// How far somebody of a mission who goes along may be left behind
        /// before it goes wrong, in metres.
        loses_beyond_m: 150.0,
        /// How far from where a mission goes on from after it went wrong a
        /// player may be and stay where they are, in metres.
        stays_within_m: 25.0,
    }
}
