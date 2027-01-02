//! The ice cream trucks: when they are out, and how they go round.

use ow_rules::rule_struct;

rule_struct! {
    /// How ice cream trucks go round the streets where people live.
    pub struct IceCreamRules under "ice_cream" {
        /// 1 has ice cream trucks; 0 has none.
        enabled: 1.0,
        /// The hour of the day they come out.
        from_hour: 13.0,
        /// The hour of the day they go home.
        until_hour: 19.5,
        /// The coldest air they come out in, in degrees Celsius.
        warm_from_c: 15.0,
        /// The heaviest rain they stay out in, in millimetres per hour.
        rain_most_mm_h: 0.2,
        /// The least room between two trucks, in metres.
        trucks_apart_m: 700.0,
        /// How fast one goes along a street with houses, in metres per second.
        goes_m_s: 4.5,
        /// How far ahead the driver sees somebody who waits at the kerb, in metres.
        sees_m: 35.0,
        /// How far from the edge of its lane somebody may wait to be seen, in metres.
        waits_beside_m: 5.0,
        /// How long it stands when nobody buys, in seconds.
        stands_s: 20.0,
        /// How long it stands while there is somebody before its window, in seconds.
        stands_most_s: 90.0,
        /// How near its window somebody has to be to buy, in metres.
        reach_m: 2.2,
        /// How near its window somebody is told that it is here, and it stays for them, in
        /// metres.
        calls_within_m: 8.0,
        /// What an ice cream costs, in dollars.
        price: 4.0,
    }
}

impl IceCreamRules {
    /// Whether the trucks are out at an hour of the day, in air of a temperature in degrees
    /// Celsius and rain in millimetres per hour.
    pub fn are_out(&self, hour: f64, air_c: f64, rain_mm_h: f64) -> bool {
        self.enabled >= 0.5
            && (self.from_hour..self.until_hour).contains(&hour)
            && air_c >= self.warm_from_c
            && rain_mm_h <= self.rain_most_mm_h
    }

    /// How long a truck stands, in seconds, with somebody before its window or not.
    pub fn stand_s(&self, has_customer: bool) -> f64 {
        if has_customer {
            self.stands_most_s.max(self.stands_s)
        } else {
            self.stands_s.max(0.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_are_out_on_a_dry_warm_afternoon_only() {
        let rules = IceCreamRules::default();
        assert!(rules.are_out(15.0, 22.0, 0.0));
        assert!(!rules.are_out(10.0, 22.0, 0.0));
        assert!(!rules.are_out(21.0, 22.0, 0.0));
        assert!(!rules.are_out(15.0, 9.0, 0.0));
        assert!(!rules.are_out(15.0, 22.0, 2.0));
        let off = IceCreamRules {
            enabled: 0.0,
            ..rules
        };
        assert!(!off.are_out(15.0, 22.0, 0.0));
        assert!(rules.stand_s(true) > rules.stand_s(false));
    }
}
