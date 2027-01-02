//! Work for pay: what an errand is worth and how long it may take.

use ow_rules::rule_struct;

rule_struct! {
    /// How errands are paid.
    pub struct WorkRules under "work" {
        /// 1 has people on the street give errands; 0 has none going.
        enabled: 1.0,
        /// What any errand pays, in dollars.
        base_dollars: 4.0,
        /// What each kilometre adds, in dollars.
        dollars_per_km: 12.0,
        /// The nearest place an errand goes to, in metres.
        least_m: 25.0,
        /// The farthest place an errand goes to, in metres.
        most_m: 1500.0,
        /// The speed an errand is timed at, in metres per second: a walk.
        timed_at_m_s: 1.2,
        /// The time to spare on top of that, in seconds.
        spare_s: 90.0,
        /// The share of the pay that is given for coming late.
        late_share: 0.5,
    }
}

impl WorkRules {
    /// Whether an errand may go to a place `distance_m` metres away.
    pub fn goes_to(&self, distance_m: f64) -> bool {
        (self.least_m..=self.most_m).contains(&distance_m)
    }

    /// What an errand over `distance_m` metres pays when it is done in time,
    /// in cents.
    pub fn pays_cents(&self, distance_m: f64) -> i64 {
        let dollars = self.base_dollars + self.dollars_per_km * distance_m.max(0.0) / 1_000.0;
        // In quarters, as people pay.
        ((dollars.max(0.0) * 4.0).round() * 25.0) as i64
    }

    /// How long an errand over `distance_m` metres may take, in seconds.
    pub fn allows_s(&self, distance_m: f64) -> f64 {
        distance_m.max(0.0) / self.timed_at_m_s.max(0.1) + self.spare_s.max(0.0)
    }

    /// What is given for an errand worth `pays_cents` that came `late` or in
    /// time, in cents.
    pub fn gives_cents(&self, pays_cents: i64, late: bool) -> i64 {
        if late {
            (pays_cents as f64 * self.late_share.clamp(0.0, 1.0)).round() as i64
        } else {
            pays_cents
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn farther_errands_pay_more_and_late_ones_less() {
        let rules = WorkRules::default();
        assert_eq!(rules.pays_cents(0.0), 400);
        assert_eq!(rules.pays_cents(500.0), 1_000);
        assert_eq!(rules.gives_cents(1_000, true), 500);
        assert!(rules.allows_s(120.0) > 180.0);
        assert!(rules.goes_to(100.0) && !rules.goes_to(5.0) && !rules.goes_to(9_000.0));
    }
}
