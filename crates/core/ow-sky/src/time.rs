//! A moment on the calendar.

/// The number of seconds in a day.
const SECONDS_PER_DAY: f64 = 86_400.0;
/// The Julian day number of the Unix epoch, 1 January 1970 at 00:00 UTC.
const UNIX_EPOCH_JULIAN_DAY: f64 = 2_440_587.5;

/// A moment in Coordinated Universal Time, as seconds since 1 January 1970.
/// Leap seconds are ignored, as they are by every civil clock.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct WorldTime {
    /// Seconds since 1 January 1970 at 00:00 UTC.
    pub unix_seconds: f64,
}

impl WorldTime {
    /// A moment from seconds since 1 January 1970 at 00:00 UTC.
    pub const fn from_unix_seconds(unix_seconds: f64) -> Self {
        Self { unix_seconds }
    }

    /// A moment from a calendar date and a time of day in UTC. Months run
    /// from 1 to 12 and days from 1; values outside a month roll over, so
    /// day 32 of January is 1 February.
    pub fn from_utc(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: f64) -> Self {
        // Days since the Unix epoch for a date in the Gregorian calendar,
        // counting years from March so that the leap day falls at the end.
        let month = i64::from(month.clamp(1, 12));
        let year = i64::from(year) - i64::from(month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year.rem_euclid(400);
        let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + i64::from(day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        let days = era * 146_097 + day_of_era - 719_468;
        let seconds = days as f64 * SECONDS_PER_DAY
            + f64::from(hour) * 3600.0
            + f64::from(minute) * 60.0
            + second;
        Self {
            unix_seconds: seconds,
        }
    }

    /// The Julian day, the continuous day count astronomers use.
    pub fn julian_day(&self) -> f64 {
        self.unix_seconds / SECONDS_PER_DAY + UNIX_EPOCH_JULIAN_DAY
    }

    /// The moment `seconds` later (or earlier, if negative).
    #[must_use]
    pub fn plus_seconds(&self, seconds: f64) -> Self {
        Self {
            unix_seconds: self.unix_seconds + seconds,
        }
    }

    /// The time of day in UTC, in hours from 0 up to 24.
    pub fn utc_hours(&self) -> f64 {
        self.unix_seconds.rem_euclid(SECONDS_PER_DAY) / 3600.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_dates_convert_to_unix_seconds() {
        assert_eq!(WorldTime::from_utc(1970, 1, 1, 0, 0, 0.0).unix_seconds, 0.0);
        assert_eq!(
            WorldTime::from_utc(2000, 1, 1, 12, 0, 0.0).unix_seconds,
            946_728_000.0
        );
        assert_eq!(
            WorldTime::from_utc(2024, 2, 29, 0, 0, 0.0).unix_seconds,
            1_709_164_800.0
        );
        assert_eq!(
            WorldTime::from_utc(2024, 12, 31, 23, 59, 59.0).unix_seconds,
            1_735_689_599.0
        );
        assert_eq!(
            WorldTime::from_utc(1969, 12, 31, 0, 0, 0.0).unix_seconds,
            -86_400.0
        );
    }

    #[test]
    fn the_julian_day_of_the_millennium_epoch_is_known() {
        assert_eq!(
            WorldTime::from_utc(2000, 1, 1, 12, 0, 0.0).julian_day(),
            2_451_545.0
        );
    }

    #[test]
    fn days_roll_over_into_the_next_month() {
        assert_eq!(
            WorldTime::from_utc(2024, 1, 32, 0, 0, 0.0),
            WorldTime::from_utc(2024, 2, 1, 0, 0, 0.0)
        );
        assert_eq!(WorldTime::from_utc(2024, 6, 1, 6, 30, 0.0).utc_hours(), 6.5);
        assert_eq!(WorldTime::from_unix_seconds(-3600.0).utc_hours(), 23.0);
    }
}
