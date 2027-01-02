//! Buying and selling houses.

use ow_rules::rule_struct;

rule_struct! {
    /// How houses are bought, and what they are good for.
    pub struct PropertyRules under "property" {
        /// 1 has houses for sale; 0 has none.
        enabled: 1.0,
        /// What a house costs for each square metre of its floor, in
        /// dollars: far below life, as what errands pay is.
        dollars_per_m2: 5.0,
        /// The least a house costs, in dollars.
        least_dollars: 400.0,
        /// The share of what was paid that selling gives back, 0 to 1.
        sells_share: 0.8,
        /// How much can be kept in one house, in kilograms.
        stores_kg: 400.0,
        /// How near the door someone must stand, in metres.
        reach_m: 2.0,
        /// How near the door of its owner's house a car is left alone, in
        /// metres.
        keeps_cars_m: 30.0,
        /// The most houses one player may own.
        most: 5.0,
    }
}

/// Prices end in this many cents.
const ROUND_TO_CENTS: f64 = 1_000.0;

impl PropertyRules {
    /// What a house with `floor_m2` square metres of floor costs, in cents.
    pub fn price_cents(&self, floor_m2: f64) -> i64 {
        let dollars = (self.dollars_per_m2 * floor_m2.max(0.0)).max(self.least_dollars.max(0.0));
        ((dollars * 100.0 / ROUND_TO_CENTS).round() * ROUND_TO_CENTS) as i64
    }

    /// What selling a house that cost `paid_cents` gives back, in cents.
    pub fn sells_for_cents(&self, paid_cents: i64) -> i64 {
        (paid_cents.max(0) as f64 * self.sells_share.clamp(0.0, 1.0)).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_larger_house_costs_more_and_none_sells_for_a_gain() {
        let rules = PropertyRules::default();
        assert_eq!(rules.price_cents(20.0), 40_000);
        assert_eq!(rules.price_cents(168.3), 84_000);
        assert_eq!(rules.sells_for_cents(84_000), 67_200);
        let greedy = PropertyRules {
            sells_share: 3.0,
            ..rules
        };
        assert_eq!(greedy.sells_for_cents(84_000), 84_000);
    }
}
