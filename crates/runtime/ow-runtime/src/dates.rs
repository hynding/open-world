//! Moments of the world's clock, in words.

use ow_weather::civil_date;

const SECONDS_PER_DAY: f64 = 86_400.0;
/// How many radians the Earth turns in an hour.
const RAD_PER_HOUR: f64 = std::f64::consts::TAU / 24.0;

/// The names of the months, January first.
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The hours by the sun at a place since the beginning of 1970, from the world's own seconds
/// since then and the place's longitude in degrees.
pub(crate) fn local_hours(unix_seconds: f64, longitude_deg: f64) -> f64 {
    unix_seconds / 3_600.0 + longitude_deg / 15.0
}

/// The name of a month, from 1 to 12.
pub(crate) fn month_name(month: u32) -> &'static str {
    MONTHS
        .get(month.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("")
}

/// An hour of the day as a clock reads it, such as "14:05".
pub(crate) fn clock_text(hour: f64) -> String {
    let minutes = (hour.rem_euclid(24.0) * 60.0).floor() as u32;
    format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
}

/// The day and the time by the sun at a longitude in radians, such as "14 May, 15:20", of a
/// moment given in seconds since 1970 UTC.
pub(crate) fn moment_text(unix_seconds: f64, longitude_rad: f64) -> String {
    let hours = longitude_rad / RAD_PER_HOUR;
    let days = unix_seconds / SECONDS_PER_DAY + hours / 24.0;
    let date = civil_date(days.floor() as i64);
    let clock = clock_text(days.rem_euclid(1.0) * 24.0);
    format!("{} {}, {clock}", date.day, month_name(date.month))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_is_told_by_the_sun_of_the_place() {
        // Half past two in the morning in London is still the evening before in California.
        let seconds = 1_715_653_800.0;
        assert_eq!(moment_text(seconds, 0.0), "14 May, 02:30");
        let west = -118.5_f64;
        assert_eq!(moment_text(seconds, west.to_radians()), "13 May, 18:36");
    }
}
