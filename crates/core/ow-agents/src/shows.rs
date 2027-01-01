//! The nights of the year that have fireworks.

use ow_rules::rule_struct;

rule_struct! {
    /// When fireworks are let off.
    pub struct ShowRules under "show" {
        /// 1 has fireworks on the evening of 4 July; 0 has none.
        independence_day: 1.0,
        /// 1 has fireworks as the new year begins; 0 has none.
        new_year: 1.0,
        /// 1 has fireworks every evening; 0 has them on the days above alone.
        every_evening: 0.0,
        /// The hour of the day at which those of an evening begin.
        evening_hour: 21.0,
        /// How long they go on, in minutes of the world.
        minutes: 18.0,
        /// None are let off in more rain than this, in millimetres an hour.
        rain_most_mm_h: 1.5,
        /// None are let off in more wind than this, in metres per second.
        wind_most_m_s: 14.0,
    }
}

/// Days from 1 January of the year 0 in the calendar that begins its years in March to 1
/// January 1970, and days in 400 years.
const DAYS_TO_1970: i64 = 719_468;
const DAYS_IN_400_YEARS: i64 = 146_097;

/// The month, 1 to 12, and the day of the month, 1 to 31, of a day counted from 1 January
/// 1970.
pub fn month_and_day(day: i64) -> (u32, u32) {
    // Years are taken to begin in March, so that the day that is there in some years
    // alone comes last.
    let day = (day + DAYS_TO_1970).rem_euclid(DAYS_IN_400_YEARS);
    let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
    let day_of_year = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day_of_year + 2) / 153;
    let day_of_month = day_of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    (month as u32, day_of_month as u32)
}

impl ShowRules {
    /// Whether any are let off in so much rain, in millimetres an hour, and wind, in metres per
    /// second.
    pub fn weather_allows(&self, rain_mm_h: f64, wind_m_s: f64) -> bool {
        rain_mm_h <= self.rain_most_mm_h && wind_m_s <= self.wind_most_m_s
    }

    /// Whether fireworks are let off at a moment of local time, counted in hours since 1
    /// January 1970, in so much rain, in millimetres an hour, and wind, in metres per
    /// second.
    pub fn is_on(&self, local_hours: f64, rain_mm_h: f64, wind_m_s: f64) -> bool {
        let hour = local_hours.rem_euclid(24.0);
        let since =
            |from_hour: f64| (0.0..self.minutes.max(0.0) / 60.0).contains(&(hour - from_hour));
        let date = month_and_day((local_hours / 24.0).floor() as i64);
        let is_evening =
            self.every_evening >= 0.5 || (self.independence_day >= 0.5 && date == (7, 4));
        let is_new_year = self.new_year >= 0.5 && date == (1, 1);
        self.weather_allows(rain_mm_h, wind_m_s)
            && ((is_evening && since(self.evening_hour)) || (is_new_year && since(0.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_have_their_dates() {
        for (day, date) in [
            (0, (1, 1)),
            (58, (2, 28)),
            (59, (3, 1)),
            // 29 February 2024, 4 July and 31 December of that year.
            (19_782, (2, 29)),
            (19_908, (7, 4)),
            (20_088, (12, 31)),
            (20_089, (1, 1)),
            (-1, (12, 31)),
        ] {
            assert_eq!(month_and_day(day), date, "day {day}");
        }
    }

    #[test]
    fn fireworks_are_let_off_on_two_nights_of_the_year_in_fair_weather() {
        let rules = ShowRules::default();
        let at = |day: f64, hour: f64| day * 24.0 + hour;
        assert!(rules.is_on(at(19_908.0, 21.1), 0.0, 3.0));
        assert!(rules.is_on(at(20_089.0, 0.1), 0.0, 3.0), "at midnight");
        assert!(!rules.is_on(at(19_908.0, 21.4), 0.0, 3.0), "over");
        assert!(!rules.is_on(at(19_909.0, 21.1), 0.0, 3.0), "a day late");
        assert!(!rules.is_on(at(19_908.0, 21.1), 4.0, 3.0), "in the rain");
        assert!(!rules.is_on(at(19_908.0, 21.1), 0.0, 20.0), "in a gale");
        let often = ShowRules {
            every_evening: 1.0,
            ..rules
        };
        assert!(often.is_on(at(20_000.0, 21.0), 0.0, 0.0));
    }
}
