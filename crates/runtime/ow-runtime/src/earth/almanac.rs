//! The list to choose the season, the hour and the weather from while the world is looked at
//! from outside.

use ow_port_platform::Key;
use ow_weather::{CivilDate, days_in_month};

/// The first line of the list.
pub const ALMANAC_HEADING: &str = "Season and weather";

/// The parts of a day that can be gone to, with the hour by the sun each is at.
const HOURS: [(f64, &str); 6] = [
    (0.0, "midnight"),
    (6.0, "early morning"),
    (9.0, "morning"),
    (12.0, "noon"),
    (15.0, "afternoon"),
    (18.5, "evening"),
];
/// The seasons by a quarter of the year from March on, in the north.
const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "winter"];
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

/// The season of a month, 1 to 12, in the north or the south of the world.
fn season(month: u32, is_south: bool) -> &'static str {
    let quarter = (month + 9) % 12 / 3 + if is_south { 2 } else { 0 };
    SEASONS
        .get(quarter as usize % SEASONS.len())
        .copied()
        .unwrap_or_default()
}

/// How many days on the same day so many months later is, or earlier if less than 0: the last
/// of a month that is too short for it.
pub fn months_on(date: CivilDate, months: i32) -> i64 {
    let CivilDate {
        mut year,
        mut month,
        mut day,
    } = date;
    let mut days = 0;
    for _ in 0..months.unsigned_abs() {
        let leaves = i64::from(day);
        let here = i64::from(days_in_month(year, month));
        if months > 0 {
            (year, month) = if month == 12 {
                (year + 1, 1)
            } else {
                (year, month + 1)
            };
            day = day.min(days_in_month(year, month));
            days += here - leaves + i64::from(day);
        } else {
            (year, month) = if month <= 1 {
                (year - 1, 12)
            } else {
                (year, month - 1)
            };
            let there = days_in_month(year, month);
            day = day.min(there);
            days -= leaves + i64::from(there - day);
        }
    }
    days
}

/// What a choice asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Turned {
    /// So many months later, or earlier if less than 0.
    Months(i32),
    /// So many seconds later, or earlier if less than 0.
    Seconds(f64),
    /// Another weather.
    Weather,
    /// The moment and the weather there were at first.
    First,
    /// Closes the list.
    Close,
}

/// The lines of the list: the moment in words, its date, the hours since midnight by the sun,
/// whether the place is in the south, and the weather in words.
pub fn lines(
    moment: &str,
    (date, hours): (CivilDate, f64),
    is_south: bool,
    weather: &str,
) -> Vec<String> {
    let month = usize::try_from(date.month).unwrap_or(1);
    let month = MONTHS.get(month.wrapping_sub(1)).copied().unwrap_or("");
    vec![
        ALMANAC_HEADING.to_owned(),
        moment.to_owned(),
        format!("1 Season: {}", season(date.month, is_south)),
        format!("2 Month: {month}"),
        "3 A month earlier".to_owned(),
        format!("4 Time of day: {}", part_of(hours)),
        "5 An hour later".to_owned(),
        "6 An hour earlier".to_owned(),
        format!("7 Weather: {weather}"),
        "8 As it was at first".to_owned(),
        "0 Close".to_owned(),
    ]
}

/// What the part of the day is called that an hour by the sun is in.
fn part_of(hours: f64) -> &'static str {
    let parts = HOURS.iter().rev();
    let mut begun = parts.filter(|(from, _)| *from <= hours + 0.01);
    begun.next().map_or("midnight", |(_, name)| name)
}

/// What a key asks for in the open list, at an hour by the sun.
pub fn press(key: Key, hours: f64) -> Option<Turned> {
    Some(match key {
        Key::Digit1 => Turned::Months(3),
        Key::Digit2 | Key::BracketRight => Turned::Months(1),
        Key::Digit3 | Key::BracketLeft => Turned::Months(-1),
        Key::Digit4 => {
            let next = HOURS.iter().find(|(from, _)| *from > hours + 0.01);
            let to = next.map_or(24.0, |(from, _)| *from);
            Turned::Seconds((to - hours) * 3_600.0)
        }
        Key::Digit5 | Key::Period => Turned::Seconds(3_600.0),
        Key::Digit6 | Key::Comma => Turned::Seconds(-3_600.0),
        Key::Digit7 | Key::C => Turned::Weather,
        Key::Digit8 | Key::Slash => Turned::First,
        Key::Digit0 | Key::Y | Key::Escape | Key::Backspace => Turned::Close,
        _ => return None,
    })
}

/// What the list says all round a year and a day, for the phrase books.
#[cfg(test)]
pub(crate) fn almanac_lines() -> Vec<String> {
    let all = (1..=12).flat_map(|month| {
        let date = CivilDate {
            year: 2024,
            month,
            day: 4,
        };
        let hours = f64::from(month - 1) * 2.0;
        lines(
            "12:36 by the sun, 2024-09-04",
            (date, hours),
            month > 6,
            "rain",
        )
    });
    all.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(month: u32) -> CivilDate {
        CivilDate {
            year: 2024,
            month,
            day: 4,
        }
    }

    #[test]
    fn the_season_goes_by_the_month_and_the_half_of_the_world() {
        let named: Vec<&str> = (1..=12).map(|month| season(month, false)).collect();
        assert_eq!(named[..3], ["winter", "winter", "spring"]);
        assert_eq!(named[5..8], ["summer"; 3]);
        assert_eq!(named[8..11], ["autumn"; 3]);
        assert_eq!(season(7, true), "winter");
        assert_eq!(season(12, true), "summer");
    }

    #[test]
    fn a_month_on_is_the_same_day_or_the_last_there_is() {
        let of = |year, month, day| CivilDate { year, month, day };
        assert_eq!(months_on(of(2024, 9, 4), 1), 30);
        assert_eq!(months_on(of(2023, 1, 31), 1), 28);
        assert_eq!(months_on(of(2024, 3, 31), -1), -31);
        assert_eq!(months_on(of(2024, 1, 10), -1), -31);
        assert_eq!(months_on(of(2023, 9, 4), 12), 366);
        assert_eq!(months_on(of(2024, 9, 4), 0), 0);
    }

    #[test]
    fn a_day_is_gone_through_part_by_part() {
        let mut hours = 12.6;
        let mut seen = Vec::new();
        for _ in 0..7 {
            let Some(Turned::Seconds(seconds)) = press(Key::Digit4, hours) else {
                panic!("the fourth line is the time of day");
            };
            assert!(seconds > 0.0);
            hours = (hours + seconds / 3_600.0) % 24.0;
            seen.push(part_of(hours));
        }
        assert_eq!(seen[..3], ["afternoon", "evening", "midnight"]);
        assert_eq!(seen[6], "afternoon");
    }

    #[test]
    fn every_line_with_a_number_does_something() {
        let lines = lines("12:36", (date(9), 12.6), false, "rain");
        assert_eq!(lines[2], "1 Season: autumn");
        assert_eq!(lines[3], "2 Month: September");
        assert_eq!(lines.len(), 11);
        for key in [Key::Digit1, Key::Digit3, Key::Digit6, Key::Digit8] {
            assert!(press(key, 1.0).is_some());
        }
        assert_eq!(press(Key::Digit0, 1.0), Some(Turned::Close));
        assert_eq!(press(Key::W, 1.0), None);
    }
}
