//! Swimmers who get into trouble, and the lifeguards who fetch them.

use ow_rules::rule_struct;

rule_struct! {
    /// How often a swimmer needs a lifeguard, and how one goes about it.
    pub struct RescueRules under "rescue" {
        /// 1 has swimmers get into trouble now and then; 0 has none.
        enabled: 1.0,
        /// How often that happens near a player who is by the sea in daylight, in
        /// times an hour.
        calls_an_hour: 3.0,
        /// How many of them a rip current has caught, as a share, where there is one.
        in_rip_share: 0.7,
        /// How far from a player that is at most, in metres.
        within_m: 160.0,
        /// How long after that a lifeguard sets out, in seconds.
        sets_out_after_s: 5.0,
        /// How far along the beach they come from, in metres.
        comes_from_m: 70.0,
        /// How far off the post of a lifeguard who comes can be, in metres. Where there is
        /// none so near, one comes from along the beach.
        post_within_m: 260.0,
        /// How fast a lifeguard runs over the sand, in metres per second.
        runs_m_s: 5.0,
        /// How fast they wade, in metres per second.
        wades_m_s: 2.2,
        /// How fast they swim, in metres per second.
        swims_m_s: 1.7,
        /// How fast they swim with someone in tow, in metres per second.
        tows_m_s: 1.1,
        /// How long they look after someone on the beach, in seconds.
        treats_s: 14.0,
    }
}

impl RescueRules {
    /// The chance that a swimmer gets into trouble in `dt` seconds.
    pub fn chance(&self, dt: f64) -> f64 {
        if self.enabled < 0.5 || !dt.is_finite() {
            return 0.0;
        }
        (self.calls_an_hour.max(0.0) * dt.max(0.0) / 3_600.0).min(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swimmers_get_into_trouble_as_often_as_the_rules_say() {
        let rules = RescueRules {
            calls_an_hour: 6.0,
            ..RescueRules::default()
        };
        assert!((rules.chance(60.0) - 0.1).abs() < 1e-12);
        let off = RescueRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(off.chance(60.0), 0.0);
    }
}
