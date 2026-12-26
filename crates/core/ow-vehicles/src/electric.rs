//! What an electric car draws from its battery, and what charging it costs.

use ow_rules::rule_struct;

/// The energy in a kilowatt hour, in joules.
const J_PER_KWH: f64 = 3.6e6;

rule_struct! {
    /// How electric cars use their batteries and are charged.
    pub struct ElectricRules under "electric" {
        /// How much a car's battery holds, in kilowatt hours.
        battery_kwh: 60.0,
        /// The share of what the battery gives that the motor turns into
        /// work, 0 to 1.
        motor_share: 0.88,
        /// The share of what the brakes take from the car that goes back
        /// into the battery, 0 to 1.
        brakes_give_back: 0.6,
        /// What a car draws standing still, in watts.
        stands_w: 300.0,
        /// How fast a charging post charges a car, in kilowatts.
        post_kw: 7.0,
        /// How many times faster than in life a car charges: 1 is as in
        /// life, when an empty battery takes a night.
        quickens: 240.0,
        /// What a kilowatt hour costs at a charging post, in dollars.
        dollars_per_kwh: 0.4,
        /// How near a charging post the middle of a car must stand for the
        /// cable to reach it, in metres.
        cable_reach_m: 7.0,
        /// A driver whose battery holds less than this share of its charge
        /// is told the way to a charging post, 0 to 1.
        low_below: 0.25,
    }
}

impl ElectricRules {
    /// How much a battery holds, in joules: never nothing.
    fn holds_j(&self) -> f64 {
        self.battery_kwh.max(0.1) * J_PER_KWH
    }

    /// The share of a full battery that a motor giving `power_w` watts draws
    /// in `dt` seconds. It is below nothing for brakes that take `-power_w`.
    pub fn drawn(&self, power_w: f64, dt: f64) -> f64 {
        let works_w = if power_w < 0.0 {
            power_w * self.brakes_give_back.clamp(0.0, 1.0)
        } else {
            power_w / self.motor_share.clamp(0.01, 1.0)
        };
        (works_w + self.stands_w.max(0.0)) * dt.max(0.0) / self.holds_j()
    }

    /// The share of a full battery that a post gives in `dt` seconds.
    pub fn charged(&self, dt: f64) -> f64 {
        self.post_kw.max(0.0) * 1_000.0 * self.quickens.max(0.0) * dt.max(0.0) / self.holds_j()
    }

    /// What charging a car by `share` of a full battery costs, in cents.
    pub fn price_cents(&self, share: f64) -> f64 {
        share.max(0.0) * self.battery_kwh.max(0.1) * self.dollars_per_kwh.max(0.0) * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_battery_takes_a_car_about_as_far_as_a_real_one() {
        let rules = ElectricRules::default();
        // About what a small car needs to go 100 km/h, for an hour.
        let share = rules.drawn(16_000.0, 3_600.0);
        assert!((0.2..0.4).contains(&share), "{share}");
        // Braking gives some of it back, and standing still takes a little.
        assert!(rules.drawn(-20_000.0, 1.0) < 0.0);
        assert!((0.0..0.01).contains(&rules.drawn(0.0, 3_600.0)));
    }

    #[test]
    fn charging_takes_a_night_in_life_and_costs_by_the_kilowatt_hour() {
        let rules = ElectricRules {
            quickens: 1.0,
            ..ElectricRules::default()
        };
        let hours = 1.0 / rules.charged(3_600.0);
        assert!((7.0..10.0).contains(&hours), "{hours}");
        assert!((rules.price_cents(0.5) - 1_200.0).abs() < 1e-6);
    }
}
