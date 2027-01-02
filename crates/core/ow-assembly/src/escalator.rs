//! Escalators: how fast their steps go.

use ow_rules::rule_struct;

rule_struct! {
    /// The escalators of raised stations.
    pub struct EscalatorRules under "escalator" {
        /// 1 has escalators move while there is power; 0 has them stand still.
        enabled: 1.0,
        /// How fast the steps go along the slope, in metres per second.
        speed_m_s: 0.5,
    }
}

impl EscalatorRules {
    /// How fast the steps go now, along the slope, in metres per second, with the
    /// power on or not.
    pub fn goes_m_s(&self, powered: bool) -> f64 {
        if powered && self.enabled >= 0.5 {
            self.speed_m_s.clamp(0.0, 3.0)
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_stand_still_without_power() {
        let rules = EscalatorRules::default();
        assert_eq!(rules.goes_m_s(true), 0.5);
        assert_eq!(rules.goes_m_s(false), 0.0);
    }
}
