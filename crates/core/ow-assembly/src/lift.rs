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
    fn a_ride_takes_longer_in_a_taller_building_up_to_a_limit() {
        let rules = LiftRules::default();
        assert_eq!(rules.takes_s(20.0), 6.0);
        assert_eq!(rules.takes_s(-20.0), 6.0);
        assert_eq!(rules.takes_s(300.0), 18.0);
        assert_eq!([0.0, 0.5, 1.0].map(lift_share), [0.0, 0.5, 1.0]);
    }
}
