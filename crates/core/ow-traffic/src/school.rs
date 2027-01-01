//! The school run: when cars bring children to school and fetch them again.
//!
//! No child is simulated. What there is of it is the traffic: more cars on the streets round
//! a school, slower ones, and a line of them that stops before its gate.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// The traffic round schools when they begin and end.
    pub struct SchoolRules under "school" {
        /// 1 has a school run; 0 has none.
        enabled: 1.0,
        /// 1 has the holidays of the calendar; 2 has holidays all year and 0 none.
        holidays: 1.0,
        /// The hour of the day from which cars come in the morning.
        morning_from_hour: 7.6,
        /// The hour of the day at which the last are gone.
        morning_until_hour: 8.7,
        /// The hour of the day from which they come in the afternoon.
        afternoon_from_hour: 14.3,
        /// The hour of the day at which the last are gone.
        afternoon_until_hour: 15.6,
        /// The hour of the day at which the bell rings lessons in.
        first_bell_hour: 8.3,
        /// The hour of the day at which it rings them out.
        last_bell_hour: 14.9,
        /// The share of the cars on a street with a gate that stop there, from 0 to 1.
        stops_share: 0.6,
        /// How long one stands there in the middle, in seconds.
        stands_s: 14.0,
        /// How long the line before a gate is in which cars let people out, in metres.
        line_m: 32.0,
        /// How far from a gate there are more cars, and slower ones, in metres.
        near_m: 220.0,
        /// The share of the places for more cars there that have one, from 0 to 1.
        more_cars: 0.8,
        /// How fast cars go there, in metres per second.
        goes_m_s: 8.9,
        /// The most grown-up people who wait at a gate and talk.
        waits_most: 6.0,
        /// How long one of them waits in the middle, in seconds.
        waits_s: 240.0,
    }
}

/// Mixed into the number of a driver for whether they bring somebody.
const BRINGS_SALT: u64 = 0x7363_686f_6f6c;
/// A clock that goes on by more than this at once was put on, in hours.
const PUT_ON_HOURS: f64 = 0.1;
/// When there is no school for weeks: from a month and day to another, which is the first with
/// school again.
const HOLIDAYS: [((u32, u32), (u32, u32)); 2] = [((6, 12), (8, 21)), ((12, 20), (1, 5))];

/// Whether a month and a day of it lie in the weeks without school of the calendar.
pub fn is_school_holiday(date: (u32, u32)) -> bool {
    HOLIDAYS.iter().any(|(from, until)| {
        if from <= until {
            (*from..*until).contains(&date)
        } else {
            date >= *from || date < *until
        }
    })
}

impl SchoolRules {
    /// Whether schools are closed for weeks in a month and on a day of it.
    pub fn is_holiday(&self, date: (u32, u32)) -> bool {
        self.holidays >= 1.5 || (self.holidays >= 0.5 && is_school_holiday(date))
    }

    /// Whether schools are open on a day of the week, counted from 0 for Monday, in a month and
    /// on a day of it.
    pub fn is_school_day(&self, weekday: u32, date: (u32, u32)) -> bool {
        self.enabled >= 0.5 && weekday < 5 && !self.is_holiday(date)
    }

    /// Whether it is the hour when cars come to schools, 0 to 24.
    pub fn is_run(&self, hour: f64) -> bool {
        (self.morning_from_hour..self.morning_until_hour).contains(&hour)
            || (self.afternoon_from_hour..self.afternoon_until_hour).contains(&hour)
    }

    /// Whether the bell rings between two hours of a day, 0 to 24, the later one included. It
    /// does not when more than a few minutes lie between them, for then the clock was put on.
    pub fn rings(&self, before: f64, hour: f64) -> bool {
        (0.0..PUT_ON_HOURS).contains(&(hour - before))
            && [self.first_bell_hour, self.last_bell_hour]
                .iter()
                .any(|bell| before < *bell && *bell <= hour)
    }

    /// How long the driver of a number stands before a gate, in seconds, if they stop at one.
    pub fn stops_for_s(&self, driver: u64) -> Option<f64> {
        let mut rng = SeededRng::new(driver ^ BRINGS_SALT);
        let stops = rng.next_f64() < self.stops_share;
        stops.then(|| self.stands_s.max(0.0) * rng.range(0.6, 1.4))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_has_holidays_all_year_or_none() {
        let with = |holidays: f64| SchoolRules {
            holidays,
            ..SchoolRules::default()
        };
        assert!(with(1.0).is_holiday((7, 4)) && !with(1.0).is_holiday((10, 4)));
        assert!(with(2.0).is_holiday((10, 4)) && !with(2.0).is_school_day(1, (10, 4)));
        assert!(!with(0.0).is_holiday((7, 4)) && with(0.0).is_school_day(1, (7, 4)));
    }

    #[test]
    fn schools_are_open_on_weekdays_in_term() {
        let rules = SchoolRules::default();
        assert!(rules.is_school_day(0, (10, 5)) && rules.is_school_day(4, (3, 9)));
        assert!(!rules.is_school_day(5, (10, 5)) && !rules.is_school_day(6, (10, 5)));
        for date in [(7, 4), (12, 24), (1, 2), (6, 12)] {
            assert!(!rules.is_school_day(1, date), "{date:?}");
        }
        assert!(rules.is_school_day(1, (1, 5)) && rules.is_school_day(1, (8, 21)));
        let off = SchoolRules {
            enabled: 0.0,
            ..rules
        };
        assert!(!off.is_school_day(0, (10, 5)));
    }

    #[test]
    fn the_bell_rings_once_in_and_once_out() {
        let rules = SchoolRules::default();
        let hours: Vec<f64> = (0..24_000).map(|step| f64::from(step) / 1_000.0).collect();
        let rung = hours.windows(2).filter(|it| rules.rings(it[0], it[1]));
        assert_eq!(rung.count(), 2);
        assert!(!rules.rings(8.0, 9.0) && !rules.rings(8.4, 8.2));
        assert!(rules.is_run(rules.first_bell_hour) && rules.is_run(rules.last_bell_hour));
    }

    #[test]
    fn cars_come_in_the_morning_and_the_afternoon_and_some_stop() {
        let rules = SchoolRules::default();
        assert!(rules.is_run(8.0) && rules.is_run(15.0));
        assert!(!rules.is_run(11.0) && !rules.is_run(20.0));
        let stop: Vec<f64> = (0..2_000)
            .filter_map(|who| rules.stops_for_s(who))
            .collect();
        let share = stop.len() as f64 / 2_000.0;
        assert!((share - rules.stops_share).abs() < 0.04, "{share}");
        assert!(stop.iter().all(|for_s| (8.0..20.0).contains(for_s)));
    }
}
