//! The calendar date of a day count.

/// A date in the Gregorian calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivilDate {
    /// The year, such as 2024.
    pub year: i32,
    /// The month, 1 to 12.
    pub month: u32,
    /// The day of the month, from 1.
    pub day: u32,
}

/// The date of a count of whole days since 1 January 1970.
pub fn civil_date(days_since_1970: i64) -> CivilDate {
    // Count years from March so that the leap day falls at the end.
    let shifted = days_since_1970 + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    CivilDate {
        year: i32::try_from(year).unwrap_or(i32::MAX),
        month: u32::try_from(month).unwrap_or(1),
        day: u32::try_from(day).unwrap_or(1),
    }
}

/// The number of days in a month of a year. A month outside 1 to 12 is
/// given 30.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_sky::WorldTime;

    #[test]
    fn day_counts_become_dates_and_back() {
        assert_eq!(
            civil_date(0),
            CivilDate {
                year: 1970,
                month: 1,
                day: 1
            }
        );
        for (year, month, day) in [(2024, 2, 29), (2024, 12, 18), (1969, 12, 31), (2000, 3, 1)] {
            let seconds = WorldTime::from_utc(year, month, day, 0, 0, 0.0).unix_seconds;
            let days = (seconds / 86_400.0).floor() as i64;
            assert_eq!(civil_date(days), CivilDate { year, month, day });
        }
    }

    #[test]
    fn february_is_longer_in_a_leap_year() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2023, 2), 28);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
    }
}
