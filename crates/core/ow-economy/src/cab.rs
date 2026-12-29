//! What a ride in a cab costs, and having a car brought.

use ow_rules::rule_struct;

rule_struct! {
    /// Cabs and drivers that are called by phone.
    pub struct CabRules under "cab" {
        /// 1 has cabs come when they are called; 0 has none.
        enabled: 1.0,
        /// What getting in costs, in dollars.
        flag_dollars: 3.1,
        /// What each kilometre costs, in dollars.
        dollars_per_km: 1.85,
        /// How far off a place is at least for a cab to go there, in metres.
        least_m: 250.0,
        /// 1 has a cab come along the roads and drive whoever called it; 0 has it take no
        /// time to be seen: they are set down at the other end.
        drives: 1.0,
        /// How long one that drives waits for whoever called it, in seconds.
        waits_s: 75.0,
        /// How long one takes to come that is not driven, in seconds.
        comes_after_s: 6.0,
        /// 1 has somebody bring the car a player drove last when they phone for it; 0
        /// has nobody.
        brings_cars: 1.0,
        /// What that costs, in dollars.
        brings_dollars: 12.0,
        /// How long it takes, in seconds.
        brings_after_s: 8.0,
    }
}

/// Fares are rounded to this many cents.
const ROUND_TO_CENTS: f64 = 10.0;

impl CabRules {
    /// What a ride over `distance_m` metres costs, in cents.
    pub fn fare_cents(&self, distance_m: f64) -> i64 {
        let km = distance_m.max(0.0) / 1_000.0;
        let dollars = self.flag_dollars.max(0.0) + self.dollars_per_km.max(0.0) * km;
        ((dollars * 100.0 / ROUND_TO_CENTS).round() * ROUND_TO_CENTS) as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_longer_ride_costs_more_and_none_is_free() {
        let rules = CabRules::default();
        assert_eq!(rules.fare_cents(0.0), 310);
        assert_eq!(rules.fare_cents(4_000.0), 1_050);
        assert_eq!(rules.fare_cents(-5.0), 310);
    }
}
