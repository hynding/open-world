//! The garbage trucks: on which day they come to a neighbourhood, and at what hours.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How the bins of the houses are emptied.
    pub struct CollectionRules under "collection" {
        /// 1 has garbage trucks make their rounds; 0 has none.
        enabled: 1.0,
        /// How many days a week each neighbourhood has its bins emptied, 0 to 7.
        days_a_week: 1.0,
        /// The hour of the day from which the bins stand at the kerb.
        out_from_hour: 5.5,
        /// The hour of the day by which people have taken them in again.
        out_until_hour: 16.0,
        /// The hour of the day the trucks come.
        from_hour: 6.5,
        /// The hour of the day they go home.
        until_hour: 14.0,
        /// How long a truck stands before the bins of a house, in seconds.
        stands_s: 9.0,
        /// The least room between two trucks, in metres.
        trucks_apart_m: 350.0,
        /// How fast they go from one house to the next, in metres per second.
        round_m_s: 6.0,
    }
}

/// How many rounds the trucks have. Each neighbourhood is on one, and the first round has
/// its first day on Monday, the next on Tuesday.
pub const ROUNDS: u8 = 5;
/// Mixed into the number of a neighbourhood for the round it is on.
const ROUND_SALT: u64 = 0x0074_7261_7368;
/// How many hours after midnight of 1 January 1970, a Thursday, the first Monday began.
const MONDAY_HOURS: f64 = 96.0;

/// Which of the [`ROUNDS`] the neighbourhood with a number is on.
pub fn round_of(neighbourhood: u64) -> u8 {
    let lot = SeededRng::new(neighbourhood)
        .fork(ROUND_SALT)
        .index(usize::from(ROUNDS));
    lot as u8
}

impl CollectionRules {
    /// The rounds of a day, one bit for each. `local_hours` counts the hours of local time
    /// from 1 January 1970.
    fn rounds_on(&self, local_hours: f64) -> u8 {
        if self.enabled < 0.5 {
            return 0;
        }
        let day = ((local_hours - MONDAY_HOURS) / 24.0).floor();
        (0..ROUNDS)
            .filter(|round| (day - f64::from(*round)).rem_euclid(7.0) < self.days_a_week)
            .fold(0, |rounds, round| rounds | (1 << round))
    }

    /// The rounds whose bins stand at the kerb at a moment, one bit for each, the first
    /// round the lowest. `local_hours` counts the hours of local time from 1 January 1970.
    pub fn bins_out(&self, local_hours: f64) -> u8 {
        let hour = local_hours.rem_euclid(24.0);
        if (self.out_from_hour..self.out_until_hour).contains(&hour) {
            self.rounds_on(local_hours)
        } else {
            0
        }
    }

    /// The rounds the trucks are on at a moment, given as in [`Self::bins_out`].
    pub fn trucks_out(&self, local_hours: f64) -> u8 {
        let hour = local_hours.rem_euclid(24.0);
        if (self.from_hour..self.until_hour).contains(&hour) {
            self.rounds_on(local_hours)
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_neighbourhood_has_its_day_and_nobody_comes_at_the_weekend() {
        let rules = CollectionRules::default();
        for round in 0..ROUNDS {
            let ten = MONDAY_HOURS + f64::from(round) * 24.0 + 10.0;
            assert_eq!(rules.trucks_out(ten), 1 << round);
            assert_eq!(rules.trucks_out(ten + 7.0 * 24.0), 1 << round);
            // The bins are out before the truck comes and after it has gone.
            for hour in [6.0, 15.0] {
                assert_eq!(rules.trucks_out(ten - 10.0 + hour), 0);
                assert_eq!(rules.bins_out(ten - 10.0 + hour), 1 << round);
            }
            assert_eq!(rules.bins_out(ten + 10.0), 0);
        }
        let saturday = MONDAY_HOURS + 5.0 * 24.0 + 10.0;
        assert_eq!(
            rules.bins_out(saturday) | rules.bins_out(saturday + 24.0),
            0
        );
        let always = CollectionRules {
            days_a_week: 7.0,
            ..rules
        };
        assert_eq!(always.bins_out(saturday), (1 << ROUNDS) - 1);
        let off = CollectionRules {
            enabled: 0.0,
            ..always
        };
        assert_eq!(off.bins_out(saturday), 0);
        let on = |round| (0..1000).filter(|n| round_of(*n) == round).count();
        assert!((0..ROUNDS).all(|round| on(round) > 120));
    }
}
