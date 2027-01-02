//! Cars that break down: how often one does near a player, how long it stands and what its
//! driver gives whoever gets it going.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// Cars in traffic that break down.
    pub struct BreakdownRules under "breakdown" {
        /// 1 has cars break down; 0 has none.
        enabled: 1.0,
        /// How long it is from one to the next near the players, on average, in seconds.
        every_s: 900.0,
        /// How long one stands before its driver gets it going without help, in seconds.
        stands_s: 240.0,
        /// How long somebody has to work on it to get it going, in seconds.
        takes_s: 4.0,
        /// How near its engine they have to be, in metres.
        reach_m: 2.6,
        /// What the driver gives for it, in dollars.
        thanks_dollars: 25.0,
        /// The share of the cars that break down because their tank or battery is empty, 0 to 1.
        empty_share: 0.3,
        /// The share of them that have a flat tyre, 0 to 1. The rest have something wrong with
        /// the engine.
        tyre_share: 0.35,
        /// The share of the drivers with a flat tyre who have a spare wheel along, 0 to 1. None
        /// has a jack.
        spare_share: 0.6,
        /// How long somebody takes to pour in a can of petrol, in seconds.
        pours_s: 5.0,
        /// How long somebody takes to change a wheel, in seconds.
        changes_s: 14.0,
        /// How many times over the driver pays what somebody used up on the car.
        pays_back: 1.5,
        /// What the driver gives whoever tows the car to where it is seen to, in dollars.
        tow_dollars: 60.0,
        /// What the driver gives on top of that for each kilometre from where it stood, in
        /// dollars.
        tow_dollars_per_km: 40.0,
        /// A car that is out of petrol or charge does not stand in the road sooner than this
        /// after the last breakdown, in seconds: until then its driver gets by on fumes.
        apart_s: 300.0,
    }
}

/// What is wrong with a car that has broken down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fault {
    /// A hose has come off its engine.
    Engine,
    /// There is nothing left in its tank or its battery.
    Empty,
    /// A tyre is flat, and its driver has a spare wheel along or not.
    Tyre {
        /// Whether there is a spare wheel in the trunk.
        has_spare: bool,
    },
}

/// Mixed into a number for what is wrong with a car.
const FAULT_SALT: u64 = 0x6661_756c_7473;

/// The shortest and the longest time to the next one, as shares of the average.
const SPREAD: (f64, f64) = (0.5, 1.5);

impl BreakdownRules {
    /// How long it is to the next one, in seconds, for a seed.
    pub fn next_in_s(&self, seed: u64) -> f64 {
        self.every_s.max(1.0) * SeededRng::new(seed).range(SPREAD.0, SPREAD.1)
    }

    /// What is wrong with the car that breaks down next, made from a number.
    pub fn fault(&self, seed: u64) -> Fault {
        let mut rng = SeededRng::new(seed).fork(FAULT_SALT);
        let lot = rng.next_f64();
        let empty = self.empty_share.clamp(0.0, 1.0);
        if lot < empty {
            Fault::Empty
        } else if lot < empty + self.tyre_share.clamp(0.0, 1.0) {
            Fault::Tyre {
                has_spare: rng.next_f64() < self.spare_share.clamp(0.0, 1.0),
            }
        } else {
            Fault::Engine
        }
    }

    /// How long somebody has to work on a fault to put it right, in seconds.
    pub fn work_s(&self, fault: Fault) -> f64 {
        match fault {
            Fault::Engine => self.takes_s,
            Fault::Empty => self.pours_s,
            Fault::Tyre { .. } => self.changes_s,
        }
        .max(0.0)
    }

    /// What the driver gives for help that used up things worth `used_cents`, in cents.
    pub fn thanks_for_cents(&self, used_cents: i64) -> i64 {
        self.thanks_cents() + (used_cents.max(0) as f64 * self.pays_back.max(0.0)).round() as i64
    }

    /// What the driver gives for a tow of so many metres, in cents.
    pub fn tow_cents(&self, towed_m: f64) -> i64 {
        let dollars = self.tow_dollars.max(0.0)
            + self.tow_dollars_per_km.max(0.0) * towed_m.max(0.0) / 1_000.0;
        // To the dollar: nobody hands over cents at the roadside.
        dollars.round() as i64 * 100
    }

    /// What the driver gives for help, in cents.
    pub fn thanks_cents(&self) -> i64 {
        (self.thanks_dollars.max(0.0) * 100.0).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_come_as_often_as_the_rule_says_and_never_right_after_one_another() {
        let rules = BreakdownRules::default();
        let times: Vec<f64> = (0..2_000).map(|seed| rules.next_in_s(seed)).collect();
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        assert!((mean / rules.every_s - 1.0).abs() < 0.03, "{mean}");
        assert!(times.iter().all(|time| *time >= rules.every_s * 0.5));
        assert_eq!(rules.next_in_s(7), rules.next_in_s(7));
        assert_eq!(rules.thanks_cents(), 2_500);
    }

    #[test]
    fn each_fault_comes_as_often_as_its_share() {
        let rules = BreakdownRules::default();
        let faults: Vec<Fault> = (0..4_000).map(|seed| rules.fault(seed)).collect();
        let share = |is: &dyn Fn(&Fault) -> bool| {
            faults.iter().filter(|fault| is(fault)).count() as f64 / faults.len() as f64
        };
        assert!((share(&|f| *f == Fault::Empty) - rules.empty_share).abs() < 0.03);
        let tyres = share(&|f| matches!(f, Fault::Tyre { .. }));
        assert!((tyres - rules.tyre_share).abs() < 0.03);
        let spares = share(&|f| *f == Fault::Tyre { has_spare: true });
        assert!((spares / tyres - rules.spare_share).abs() < 0.06);
        let never = BreakdownRules {
            empty_share: 0.0,
            tyre_share: 0.0,
            ..rules
        };
        assert!((0..200).all(|seed| never.fault(seed) == Fault::Engine));
    }

    #[test]
    fn whoever_helps_is_better_off_for_it() {
        let rules = BreakdownRules::default();
        assert_eq!(rules.thanks_for_cents(0), rules.thanks_cents());
        assert_eq!(rules.thanks_for_cents(2_400), 6_100);
        assert_eq!(rules.tow_cents(0.0), 6_000);
        assert_eq!(rules.tow_cents(1_500.0), 12_000);
    }
}
