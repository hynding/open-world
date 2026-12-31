//! Lifts: how long a ride takes and how far it has come.

use ow_rules::rule_struct;

rule_struct! {
    /// The lifts of tall buildings.
    pub struct LiftRules under "lift" {
        /// 1 has lifts take people up and down; 0 has them stand still.
        enabled: 1.0,
        /// How fast one goes at its fastest, in metres per second.
        speed_m_s: 5.0,
        /// The longest a ride takes, in seconds: in a very tall building it goes
        /// faster.
        longest_s: 18.0,
        /// How near its door someone has to stand to get in, in metres.
        reach_m: 2.2,
        /// How long one stands still between floors after the power has gone, in
        /// seconds.
        standby_after_s: 6.0,
        /// How fast it goes on then without the mains, as a share of the usual.
        standby_share: 0.3,
        /// How many of all rides get stuck between floors, as a share.
        sticks_share: 0.04,
        /// How long one stays stuck when nobody rings for help, in seconds.
        stuck_s: 120.0,
        /// How long it takes to get it going once somebody has rung, in seconds.
        helped_in_s: 20.0,
    }
}

/// How much longer a ride is than at full speed all the way, for setting off, stopping
/// and the doors, in seconds.
const STARTS_AND_STOPS_S: f64 = 2.0;

impl LiftRules {
    /// How long a ride over `rise_m` metres takes, in seconds.
    pub fn takes_s(&self, rise_m: f64) -> f64 {
        let at_speed = rise_m.abs() / self.speed_m_s.max(0.1);
        (at_speed + STARTS_AND_STOPS_S).min(self.longest_s.max(STARTS_AND_STOPS_S))
    }

    /// How fast a ride goes on, as a share of the usual, `dark_s` seconds after the
    /// power has gone; `None` while there is power.
    pub fn goes_on(&self, dark_s: Option<f64>) -> f64 {
        match dark_s {
            None => 1.0,
            Some(dark_s) if dark_s < self.standby_after_s => 0.0,
            // Nobody stays in one for good.
            Some(_) => self.standby_share.clamp(0.05, 1.0),
        }
    }
}

/// The share of the way a lift has come, 0 to 1, after a share of its time: slowly at
/// first and at the end.
pub fn lift_share(time_share: f64) -> f64 {
    let share = time_share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lift_stands_still_and_then_creeps_on_without_power() {
        let rules = LiftRules::default();
        assert_eq!(rules.goes_on(None), 1.0);
        assert_eq!(rules.goes_on(Some(1.0)), 0.0);
        assert_eq!(rules.goes_on(Some(7.0)), 0.3);
    }

    #[test]
    fn a_ride_takes_longer_in_a_taller_building_up_to_a_limit() {
        let rules = LiftRules::default();
        assert_eq!(rules.takes_s(20.0), 6.0);
        assert_eq!(rules.takes_s(-20.0), 6.0);
        assert_eq!(rules.takes_s(300.0), 18.0);
        assert_eq!([0.0, 0.5, 1.0].map(lift_share), [0.0, 0.5, 1.0]);
    }
}
