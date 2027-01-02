//! Driving people for money: who may be picked up, how far they go and what they add for a
//! good ride.

use ow_rules::rule_struct;

rule_struct! {
    /// How a player who drives people for money finds and pleases them.
    pub struct FareRules under "fares" {
        /// 1 has people take rides with players who drive; 0 has nobody do so.
        enabled: 1.0,
        /// How far away somebody who wants a ride is at least, in metres.
        least_away_m: 25.0,
        /// How far away they are at most, in metres.
        most_away_m: 400.0,
        /// How long they wait for the car, in seconds.
        waits_s: 240.0,
        /// The shortest ride somebody takes, in metres as the crow flies.
        least_ride_m: 300.0,
        /// The longest ride, in metres as the crow flies.
        most_ride_m: 3000.0,
        /// The share of those picked up who want to go farther than that, to another part of the
        /// world, 0 to 1.
        far_share: 0.12,
        /// The longest of those rides, in metres as the crow flies.
        most_far_ride_m: 16000.0,
        /// The speed a quick ride is timed at, as the crow flies, in metres per second.
        timed_at_m_s: 6.0,
        /// The time to spare on top of that, in seconds.
        spare_s: 60.0,
        /// The share of the fare that is given on top for a quick ride without a scratch.
        tip_share: 0.25,
    }
}

impl FareRules {
    /// The longest ride anybody takes, in metres as the crow flies.
    pub fn longest_ride_m(&self) -> f64 {
        if self.far_share > 0.0 {
            self.most_ride_m.max(self.most_far_ride_m)
        } else {
            self.most_ride_m
        }
    }

    /// How long a ride over `distance_m` metres may take to be a quick one, in seconds.
    pub fn allows_s(&self, distance_m: f64) -> f64 {
        distance_m.max(0.0) / self.timed_at_m_s.max(0.1) + self.spare_s.max(0.0)
    }

    /// What is given on top of a fare of `pays_cents` cents for a good ride, in cents.
    pub fn tip_cents(&self, pays_cents: i64) -> i64 {
        (pays_cents.max(0) as f64 * self.tip_share.max(0.0)).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_longer_ride_may_take_longer_and_a_good_one_pays_more() {
        let rules = FareRules::default();
        assert!(rules.allows_s(1_200.0) > rules.allows_s(600.0));
        assert_eq!(rules.tip_cents(800), 200);
        assert_eq!(rules.tip_cents(-800), 0);
    }
}
