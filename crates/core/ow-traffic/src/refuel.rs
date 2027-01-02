//! What drivers in traffic have in their tanks and batteries, and when they stop to fill up.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How drivers in traffic fill up.
    pub struct RefuelRules under "refuel" {
        /// 1 has drivers use fuel and charge and stop for more; 0 has them drive on for ever.
        enabled: 1.0,
        /// The least a car that comes along has left, as a share of a full tank or battery.
        /// The most is a full one.
        begins_least: 0.06,
        /// A driver with less than this share left looks for a pump or a charging post.
        low_below: 0.2,
        /// How full a driver fills the tank, as a share.
        fills_to: 0.98,
        /// How fast a pump fills a tank, in litres a second: 0.6 is as in life.
        pump_l_s: 1.4,
        /// How long a driver takes to get out, pay and get in again, in seconds.
        pays_s: 9.0,
        /// How fast drivers go on a forecourt, in metres per second.
        goes_m_s: 3.2,
    }
}

/// Mixed into a car's number for what is in its tank.
const TANK_SALT: u64 = 0x6675_656c_6564;

impl RefuelRules {
    /// What a car made from a number has left when it first comes along, as a share of a full
    /// tank or battery.
    pub fn begins_with(&self, id: u64) -> f64 {
        let least = self.begins_least.clamp(0.0, 1.0);
        SeededRng::new(id).fork(TANK_SALT).range(least, 1.0)
    }

    /// Whether a driver with a share left looks for more.
    pub fn is_low(&self, share: f64) -> bool {
        self.enabled >= 0.5 && share < self.low_below
    }

    /// How long a car stands at a pump that has a share left in a tank of `tank_l` litres, in
    /// seconds.
    pub fn stands_s(&self, share: f64, tank_l: f64) -> f64 {
        let litres = (self.fills_to.clamp(0.0, 1.0) - share).max(0.0) * tank_l.max(0.0);
        self.pays_s.max(0.0) + litres / self.pump_l_s.max(0.05)
    }
}

/// What a car weighs, in kilograms.
const MASS_KG: f64 = 1_500.0;
/// What rolling takes, in newtons, and the air, in newtons for each square metre per second
/// squared.
const ROLLS_N: f64 = 190.0;
const AIR_N: f64 = 0.42;

/// What a car's engine gives at a speed in metres per second while it gains `gains_m_s2`, in
/// watts. It is below nothing while the car brakes.
pub fn cruising_w(speed_m_s: f64, gains_m_s2: f64) -> f64 {
    let speed_m_s = speed_m_s.abs();
    speed_m_s * (ROLLS_N + AIR_N * speed_m_s * speed_m_s + MASS_KG * gains_m_s2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_few_of_the_cars_that_come_along_are_low() {
        let rules = RefuelRules::default();
        let shares: Vec<f64> = (0..4_000).map(|id| rules.begins_with(id)).collect();
        assert!(shares.iter().all(|share| (0.06..=1.0).contains(share)));
        let low = shares.iter().filter(|share| rules.is_low(**share)).count();
        let low = low as f64 / shares.len() as f64;
        assert!((0.1..0.2).contains(&low), "{low}");
        assert_eq!(rules.begins_with(9), rules.begins_with(9));
        let off = RefuelRules {
            enabled: 0.0,
            ..rules
        };
        assert!(!off.is_low(0.0));
    }

    #[test]
    fn the_emptier_the_tank_the_longer_a_car_stands() {
        let rules = RefuelRules::default();
        let (empty, half) = (rules.stands_s(0.05, 50.0), rules.stands_s(0.5, 50.0));
        assert!(empty > half && half > rules.pays_s, "{empty} {half}");
        assert!((30.0..60.0).contains(&empty), "{empty}");
    }

    #[test]
    fn it_takes_about_what_it_does_in_life_to_cruise() {
        // Some 15 to 20 kW at 100 km/h.
        let watts = cruising_w(27.8, 0.0);
        assert!((12e3..20e3).contains(&watts), "{watts}");
        assert!(cruising_w(10.0, -2.0) < 0.0);
        assert!(cruising_w(0.0, 0.0) == 0.0);
    }
}
