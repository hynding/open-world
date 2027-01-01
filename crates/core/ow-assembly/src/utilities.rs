//! Power, water and the telephone by quarter: what fails in one leaves the others alone.

use ow_built::Supply;
use ow_geo::{Geodetic, Quarter};
use ow_rules::rule_struct;
use std::collections::BTreeMap;

rule_struct! {
    /// How the power, the water and the telephone of a quarter fail and are mended.
    pub struct UtilityRules under "utilities" {
        /// 1 lets a quarter lose one of them; 0 has only the whole map lose its power.
        enabled: 1.0,
        /// How long it takes until a crew has mended what is broken, in seconds.
        crew_s: 300.0,
        /// How long it takes when nothing is broken and only a switch has gone off, in seconds.
        reset_s: 150.0,
        /// How long a crew works at the place, in seconds.
        works_s: 25.0,
        /// How long a player with a wrench takes, in seconds.
        by_hand_s: 8.0,
        /// What a player is paid for it, in cents.
        pays_cents: 4_500.0,
        /// How long something has to have been broken before putting it together is paid, in
        /// seconds, so that nobody lives off breaking it.
        pays_after_s: 60.0,
        /// How long there is water after the pumps of a quarter have lost their power, in
        /// seconds.
        tank_s: 180.0,
        /// How hard a gust has to be to take the power of a quarter, in metres per second.
        gust_m_s: 24.0,
        /// How often that happens as long as it blows so, in times a minute.
        gusts_trip_per_min: 0.2,
        /// How fast an earthquake has to move the ground to put any of them out, in metres
        /// per second.
        quake_m_s: 0.3,
        /// How much more than that makes it certain, in metres per second.
        quake_certain_m_s: 0.9,
        /// In how many seconds one fails about somebody for no reason anybody hears of; 0 for
        /// never.
        fails_every_s: 12_000.0,
        /// How long a session has gone on before that, in seconds.
        fails_not_before_s: 1_500.0,
    }
}

/// Why something has failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cause {
    /// Something that carries it is broken or has been taken apart.
    Broken,
    /// Lightning struck it.
    Lightning,
    /// A storm blew lines together.
    Storm,
    /// The ground shook.
    Quake,
    /// A pipe burst under a street.
    Burst,
    /// It is old.
    Worn,
}

impl Cause {
    const ALL: [Self; 6] = [
        Self::Broken,
        Self::Lightning,
        Self::Storm,
        Self::Quake,
        Self::Burst,
        Self::Worn,
    ];

    /// The number that stands for it in bytes.
    pub fn number(self) -> u8 {
        let at = Self::ALL.iter().position(|cause| *cause == self);
        at.map_or(0, |at| at as u8)
    }

    /// The one with a number.
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }
}

/// Something that has failed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fault {
    /// Where nobody has it.
    pub quarter: Quarter,
    /// What nobody has there.
    pub supply: Supply,
    /// Why.
    pub cause: Cause,
    /// Where it is to be mended, where there is anything to be seen of it.
    pub at: Option<Geodetic>,
    /// How much longer it takes until it is mended, in seconds.
    pub left_s: f64,
}

/// What has failed where.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Utilities {
    faults: BTreeMap<(Quarter, Supply), Fault>,
    /// How long quarters have been without power, in seconds.
    dark_s: BTreeMap<Quarter, f64>,
    /// The same of the whole map.
    all_dark_s: f64,
}

impl Utilities {
    /// Has something fail. What has failed already stays as it is but for taking as long as
    /// this does, if that is longer, at the place of what is broken. Returns whether it is news.
    pub fn fail(&mut self, fault: Fault, rules: &UtilityRules) -> bool {
        if rules.enabled < 0.5 || !(fault.left_s.is_finite() && fault.left_s > 0.0) {
            return false;
        }
        let key = (fault.quarter, fault.supply);
        let Some(known) = self.faults.get_mut(&key) else {
            self.faults.insert(key, fault);
            return true;
        };
        let left_s = known.left_s.max(fault.left_s);
        if fault.cause == Cause::Broken && known.cause != Cause::Broken {
            *known = fault;
        }
        known.left_s = left_s;
        false
    }

    /// Goes on by `dt` seconds, with or without power on the whole map. Returns what has been
    /// mended.
    pub fn step(&mut self, dt: f64, is_map_on: bool) -> Vec<Fault> {
        self.all_dark_s = if is_map_on { 0.0 } else { self.all_dark_s + dt };
        let mut mended = Vec::new();
        self.faults.retain(|_, fault| {
            fault.left_s -= dt;
            if fault.left_s <= 0.0 {
                mended.push(*fault);
            }
            fault.left_s > 0.0
        });
        let faults = &self.faults;
        (self.dark_s).retain(|quarter, _| faults.contains_key(&(*quarter, Supply::Power)));
        for (quarter, supply) in faults.keys() {
            if *supply == Supply::Power {
                *self.dark_s.entry(*quarter).or_default() += dt;
            }
        }
        mended
    }

    /// Has something be mended now.
    pub fn mend(&mut self, quarter: Quarter, supply: Supply) -> Option<Fault> {
        self.faults.remove(&(quarter, supply))
    }

    /// Has what has failed take `left_s` seconds more until it is mended.
    pub fn takes(&mut self, quarter: Quarter, supply: Supply, left_s: f64) {
        if let Some(fault) = self.faults.get_mut(&(quarter, supply)) {
            fault.left_s = left_s;
        }
    }

    /// A quarter had been without power for `dark_s` seconds when its game was kept.
    pub fn was_dark(&mut self, quarter: Quarter, dark_s: f64) {
        if !self.has_power(quarter) && dark_s > 0.0 {
            self.dark_s.insert(quarter, dark_s);
        }
    }

    /// What has failed in a quarter, if it has.
    pub fn fault(&self, quarter: Quarter, supply: Supply) -> Option<&Fault> {
        self.faults.get(&(quarter, supply))
    }

    /// All that has failed.
    pub fn faults(&self) -> impl Iterator<Item = &Fault> {
        self.faults.values()
    }

    /// Whether a quarter has power, where the whole map has it.
    pub fn has_power(&self, quarter: Quarter) -> bool {
        !self.faults.contains_key(&(quarter, Supply::Power))
    }

    /// How long a quarter has been without power, in seconds: 0 with it.
    pub fn dark_s(&self, quarter: Quarter) -> f64 {
        let own_s = self.dark_s.get(&quarter).copied().unwrap_or_default();
        own_s.max(self.all_dark_s)
    }

    /// Whether water comes out of the taps of a quarter: the tank lasts for a while without
    /// the pumps.
    pub fn has_water(&self, quarter: Quarter, rules: &UtilityRules) -> bool {
        !self.faults.contains_key(&(quarter, Supply::Water))
            && (rules.enabled < 0.5
                || self.dark_s(quarter) <= 0.0
                || self.dark_s(quarter) < rules.tank_s)
    }

    /// How likely an earthquake that moves the ground at up to `peak_m_s` metres per second is
    /// to put one of them out in a quarter, 0 to 1.
    pub fn quake_share(peak_m_s: f64, rules: &UtilityRules) -> f64 {
        let over_m_s = peak_m_s - rules.quake_m_s;
        if over_m_s < 0.0 {
            return 0.0;
        }
        (over_m_s / rules.quake_certain_m_s.max(0.01)).clamp(0.1, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quarters() -> (Quarter, Quarter) {
        let here = Quarter::at(Geodetic::from_degrees(34.01, -118.49, 0.0));
        let there = Quarter::at(Geodetic::from_degrees(34.05, -118.45, 0.0));
        assert_ne!(here, there);
        (here, there)
    }

    fn fault(quarter: Quarter, supply: Supply, cause: Cause, left_s: f64) -> Fault {
        Fault {
            quarter,
            supply,
            cause,
            at: None,
            left_s,
        }
    }

    #[test]
    fn one_quarter_goes_dark_and_the_next_does_not() {
        let rules = UtilityRules::default();
        let (here, there) = quarters();
        let mut all = Utilities::default();
        assert!(all.fail(fault(here, Supply::Power, Cause::Lightning, 60.0), &rules));
        assert!(!all.fail(fault(here, Supply::Power, Cause::Storm, 20.0), &rules));
        assert!(!all.has_power(here) && all.has_power(there));
        assert!(all.step(59.0, true).is_empty());
        assert_eq!(all.step(2.0, true).len(), 1);
        assert!(all.has_power(here));
        assert_eq!(all.dark_s(here), 0.0);
        for left_s in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(!all.fail(fault(here, Supply::Power, Cause::Storm, left_s), &rules));
        }
        let off = UtilityRules {
            enabled: 0.0,
            ..rules
        };
        assert!(!all.fail(fault(here, Supply::Power, Cause::Storm, 5.0), &off));
    }

    #[test]
    fn what_is_broken_comes_before_a_switch_and_takes_the_longer_time() {
        let rules = UtilityRules::default();
        let (here, _) = quarters();
        let mut all = Utilities::default();
        assert!(all.fail(fault(here, Supply::Phone, Cause::Storm, 400.0), &rules));
        assert!(!all.fail(fault(here, Supply::Phone, Cause::Broken, 300.0), &rules));
        let known = all.fault(here, Supply::Phone).unwrap();
        assert_eq!((known.cause, known.left_s), (Cause::Broken, 400.0));
        assert!(all.mend(here, Supply::Phone).is_some());
        assert!(all.mend(here, Supply::Phone).is_none());
    }

    #[test]
    fn a_tank_lasts_for_a_while_without_power() {
        let rules = UtilityRules::default();
        let (here, there) = quarters();
        let mut all = Utilities::default();
        all.fail(fault(here, Supply::Power, Cause::Broken, 1_000.0), &rules);
        all.step(rules.tank_s - 1.0, true);
        assert!(all.has_water(here, &rules));
        all.step(2.0, true);
        assert!(!all.has_water(here, &rules) && all.has_water(there, &rules));
        all.step(rules.tank_s + 1.0, false);
        assert!(!all.has_water(there, &rules));
        all.step(0.1, true);
        assert!(all.has_water(there, &rules));
        all.fail(fault(there, Supply::Water, Cause::Burst, 9.0), &rules);
        assert!(!all.has_water(there, &rules) && all.has_power(there));
    }

    #[test]
    fn only_a_strong_earthquake_puts_anything_out() {
        let rules = UtilityRules::default();
        assert_eq!(Utilities::quake_share(0.1, &rules), 0.0);
        assert!(Utilities::quake_share(0.5, &rules) < 0.5);
        assert_eq!(Utilities::quake_share(2.0, &rules), 1.0);
    }

    #[test]
    fn a_cause_is_known_by_its_number() {
        for cause in Cause::ALL {
            assert_eq!(Cause::from_number(cause.number()), Some(cause));
        }
        assert_eq!(Cause::from_number(99), None);
    }
}
