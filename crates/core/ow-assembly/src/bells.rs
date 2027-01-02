//! The alarms of buildings: which have one, what sets it off and how long it rings.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How burglar and fire alarms behave.
    pub struct BellRules under "bells" {
        /// 1 has alarms in buildings; 0 has none.
        enabled: 1.0,
        /// The share of houses that have a burglar alarm, 0 to 1.
        house_share: 0.35,
        /// The same of shops and halls.
        shop_share: 0.9,
        /// How long a burglar alarm rings once it goes off, in seconds.
        rings_s: 45.0,
        /// The most that ring at one time.
        most: 8.0,
        /// How near a fire has to come to the door of a hall for its fire alarm to go off, in
        /// metres. 0 has it never go off.
        fire_within_m: 35.0,
        /// How near gas has to go off for the same, in metres.
        blast_within_m: 90.0,
        /// How long a fire alarm rings after the last smoke, in seconds.
        clears_in_s: 25.0,
    }
}

/// Keeps who has an alarm from following other choices made with the same number.
const SALT: u64 = 0x5bb1_e7a1;

impl BellRules {
    /// Whether the building with this number, a house or not, has a burglar alarm.
    pub fn has_alarm(&self, number: u64, is_house: bool) -> bool {
        let share = if is_house {
            self.house_share
        } else {
            self.shop_share
        };
        self.enabled >= 0.5 && SeededRng::new(number ^ SALT).next_f64() < share
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_shops_have_an_alarm_and_some_houses() {
        let rules = BellRules::default();
        let count = |is_house: bool| {
            let all = 0..1_000;
            all.filter(|number| rules.has_alarm(*number, is_house))
                .count()
        };
        assert!((300..400).contains(&count(true)), "{}", count(true));
        assert!((860..940).contains(&count(false)), "{}", count(false));
        let none = BellRules {
            enabled: 0.0,
            ..rules
        };
        assert!(!(0..100).any(|number| none.has_alarm(number, false)));
    }
}
