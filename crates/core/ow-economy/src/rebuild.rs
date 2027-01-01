//! How houses come down and others are built in their place: how long one stands, how long the
//! work takes, and when those who do it are there.

use ow_rules::rule_struct;

rule_struct! {
    /// How houses are rebuilt over the years.
    pub struct RebuildRules under "rebuild" {
        /// 1 has old houses be taken down and new ones be built; 0 keeps them all as the map
        /// has them.
        enabled: 1.0,
        /// How long a house stands in the middle, in years.
        stands_years: 75.0,
        /// How long it takes from the fence round the old house to the last day of work on the
        /// new one, in the middle, in weeks.
        takes_weeks: 62.0,
        /// 0 has each house be at its own stage. For trying it out, 1 has every house that
        /// could be rebuilt wait to be taken down, 2 be cleared away, 3 have its floor, 4 its
        /// frame and 5 be finished.
        everywhere: 0.0,
        /// How many are at work at one house.
        crew: 3.0,
        /// The hour of the day they come, and the hour they go home.
        from_hour: 7.5,
        /// The hour they go home.
        until_hour: 16.5,
        /// How many days a week they work, from Monday.
        days_a_week: 6.0,
        /// They stay at home in more rain than this, in millimetres an hour.
        rain_most_mm_h: 1.0,
    }
}

const DAYS_A_YEAR: f64 = 365.2425;
const DAYS_A_WEEK: f64 = 7.0;
/// How many days after 1 January 1970, a Thursday, the first Monday was.
const MONDAY: f64 = 4.0;

impl RebuildRules {
    /// How long a house stands in the middle, and how long the next one takes, in days.
    pub fn days(&self) -> (f64, f64) {
        let stands = self.stands_years.max(0.0) * DAYS_A_YEAR;
        (stands, self.takes_weeks.max(0.0) * DAYS_A_WEEK)
    }

    /// Whether they are at work at a moment of local time, counted in hours since 1 January
    /// 1970, in so much rain, in millimetres an hour.
    pub fn at_work(&self, local_hours: f64, rain_mm_h: f64) -> bool {
        let day = ((local_hours / 24.0).floor() - MONDAY).rem_euclid(DAYS_A_WEEK);
        day < self.days_a_week
            && rain_mm_h <= self.rain_most_mm_h
            && (self.from_hour..self.until_hour).contains(&local_hours.rem_euclid(24.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_work_by_day_but_not_on_sundays_or_in_the_rain() {
        let rules = RebuildRules::default();
        // Monday, 1 January 2024.
        let at = |day: i64, hour: f64| (19_723 + day) as f64 * 24.0 + hour;
        for day in 0..6 {
            assert!(rules.at_work(at(day, 9.0), 0.0), "day {day}");
            assert!(!rules.at_work(at(day, 19.0), 0.0));
        }
        assert!(!rules.at_work(at(6, 9.0), 0.0));
        assert!(!rules.at_work(at(1, 9.0), 4.0));
        assert!(rules.days().0 > rules.days().1 * 20.0);
    }
}
