//! What is on in the town today and in the days to come, as a phone lists it: what people can
//! only happen upon otherwise, such as markets, festivals and fireworks.

use super::PlayServer;
use crate::dates::{clock_text, month_name};
use ow_agents::{Festival, month_and_day};

/// How many days ahead what comes every week is looked for, and how many the festivals and
/// fireworks of the year.
const DAYS_AHEAD: u32 = 8;
const DAYS_OF_THE_YEAR: u32 = 366;
/// What begins is found to this part of an hour.
const STEPS_AN_HOUR: u32 = 4;
/// Within so many days a day of the week says which is meant.
const DAYS_A_WEEK: i64 = 7;
const A_WEEK_H: f64 = DAYS_A_WEEK as f64 * 24.0;
/// How busy the bars have to be to be told of, 0 to 1: as they are at a weekend.
const CROWDED: f64 = 0.7;
/// The days of the week, from the one that days are counted from.
const WEEKDAYS: [&str; 7] = [
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
];
/// How many lines there are at the most.
const MOST_LINES: usize = 7;

/// Something that is on or begins.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Coming {
    what: &'static str,
    /// When it begins, in hours of local time since 1 January 1970. `None` while it is on.
    from_h: Option<f64>,
}

/// Something that comes again, for as long as `is_on` says so, as it stands after `now_h`.
fn coming(what: &'static str, now_h: f64, is_on: impl Fn(f64) -> bool) -> Option<Coming> {
    if is_on(now_h) {
        return Some(Coming { what, from_h: None });
    }
    let first = (now_h * f64::from(STEPS_AN_HOUR)).floor();
    (1..=DAYS_AHEAD * 24 * STEPS_AN_HOUR)
        .map(|step| (first + f64::from(step)) / f64::from(STEPS_AN_HOUR))
        .find(|hours| is_on(*hours))
        .map(|from_h| Coming {
            what,
            from_h: Some(from_h),
        })
}

/// The same for what is on certain days of the year, from an hour of them on.
fn of_the_year(
    now_h: f64,
    (from_hour, until_hour): (f64, f64),
    what: impl Fn(i64) -> Option<&'static str>,
) -> Option<Coming> {
    let today = (now_h / 24.0).floor() as i64;
    (0..i64::from(DAYS_OF_THE_YEAR)).find_map(|ahead| {
        let day = today + ahead;
        let (from_h, until_h) = (
            day as f64 * 24.0 + from_hour,
            day as f64 * 24.0 + until_hour,
        );
        let what = what(day).filter(|_| until_h > now_h)?;
        Some(Coming {
            what,
            from_h: Some(from_h).filter(|from_h| *from_h > now_h),
        })
    })
}

/// When something begins, for somebody who asks at `now_h`.
fn when_words(now_h: f64, from_h: Option<f64>) -> String {
    let Some(from_h) = from_h else {
        return "now".to_owned();
    };
    let day = (from_h / 24.0).floor() as i64;
    let clock = clock_text(from_h.rem_euclid(24.0));
    match day - (now_h / 24.0).floor() as i64 {
        0 => format!("today at {clock}"),
        1 => format!("tomorrow at {clock}"),
        2..DAYS_A_WEEK => {
            let weekday = WEEKDAYS[day.rem_euclid(DAYS_A_WEEK) as usize % WEEKDAYS.len()];
            format!("{weekday} at {clock}")
        }
        _ => {
            let (month, date) = month_and_day(day);
            format!("{date} {}", month_name(month))
        }
    }
}

impl PlayServer {
    /// What is on and what comes, the soonest first. The weather may still keep it from
    /// being held.
    pub(super) fn whats_on_lines(&self, seconds: f64) -> Vec<String> {
        const ALL_OUT: f64 = 1.0;
        let now_h = self.local_hours(seconds);
        let (street, running) = (&self.town.street, self.town.run_rules());
        let (festival, shows) = (self.town.festival, self.shows);
        let (beach, gala) = (self.occasions.beach, self.gala.rules);
        let festival_hours = (festival.from_hour, festival.until_hour);
        let show_ends = |hour: f64, minutes: f64| (hour, hour + minutes.max(0.0) / 60.0);
        let shown = show_ends(festival.fireworks_hour, festival.fireworks_minutes);
        let (race_rules, has_courses) = (self.street_race.rules, self.street_race.has_courses());
        let has_halls = !self.config.halls.is_empty();
        let all = [
            of_the_year(now_h, festival_hours, |day| {
                festival.on(day).map(Festival::name)
            }),
            of_the_year(now_h, shown, |day| {
                festival.closes_on(day).map(|_| "Festival fireworks")
            })
            // While the festival itself is far off its name is enough.
            .filter(|it| (it.from_h).is_none_or(|from_h| from_h < now_h + A_WEEK_H)),
            of_the_year(now_h, show_ends(shows.evening_hour, shows.minutes), |day| {
                let hours = day as f64 * 24.0 + shows.evening_hour;
                shows.is_on(hours, 0.0, 0.0).then_some("Fireworks")
            }),
            coming("Street market", now_h, |hours| {
                street.market_is_held(hours, ALL_OUT)
            }),
            coming("Yard sales", now_h, |hours| {
                street.yard_sales_on(hours, ALL_OUT).is_some()
            }),
            coming("Race along the beach", now_h, |hours| {
                running.race_morning(hours, ALL_OUT).is_some()
            }),
            of_the_year(
                now_h,
                (race_rules.from_hour, race_rules.opens_hour),
                |day| (has_courses && race_rules.is_day(day)).then_some("Race through the streets"),
            )
            .filter(|it| (it.from_h).is_none_or(|from_h| from_h < now_h + A_WEEK_H)),
            coming("Beach clean-up", now_h, |hours| {
                beach.clean_up_on(hours, ALL_OUT).is_some()
            }),
            coming("Crowds at the bars", now_h, |hours| {
                self.town.nights_rules().busy(hours, ALL_OUT) >= CROWDED
            }),
            coming("Boxes to take into shops, for pay", now_h, |hours| {
                self.town.goods_come(hours)
            }),
            coming("Awards evening", now_h, |hours| {
                has_halls && gala.phase(hours, ALL_OUT).is_some()
            }),
        ];
        let mut all: Vec<Coming> = all.into_iter().flatten().collect();
        all.sort_by(|a, b| {
            let from = |it: &Coming| it.from_h.unwrap_or(f64::MIN);
            from(a).total_cmp(&from(b))
        });
        all.truncate(MOST_LINES);
        all.into_iter()
            .map(|it| format!("{}: {}", it.what, when_words(now_h, it.from_h)))
            .collect()
    }
}

/// Every way such a line can read, for the books of phrases.
#[cfg(test)]
pub(crate) fn everything_on() -> Vec<String> {
    let whats = [
        "Festival fireworks",
        "Fireworks",
        "Street market",
        "Yard sales",
        "Race along the beach",
        "Race through the streets",
        "Beach clean-up",
        "Awards evening",
        "Crowds at the bars",
        "Boxes to take into shops, for pay",
    ];
    let whats = Festival::ALL.into_iter().map(Festival::name).chain(whats);
    let now_h = 20_454.0 * 24.0 + 9.0;
    let whens: Vec<String> = [None, Some(1.0), Some(24.0)]
        .into_iter()
        .chain((2..=8).map(|days| Some(f64::from(days) * 24.0)))
        .map(|ahead: Option<f64>| when_words(now_h, ahead.map(|ahead| now_h + ahead)))
        .collect();
    whats
        .flat_map(|what| whens.iter().map(move |when| format!("{what}: {when}")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_agents::{FestivalRules, StreetRules};

    /// Thursday, 1 January 2026.
    const NEW_YEAR_H: f64 = 20_454.0 * 24.0;

    #[test]
    fn what_begins_is_told_by_the_day_it_does() {
        let street = StreetRules::default();
        let market = |hour: f64| {
            let now_h = NEW_YEAR_H + hour;
            let it = coming("Street market", now_h, |at| street.market_is_held(at, 1.0)).unwrap();
            when_words(now_h, it.from_h)
        };
        assert_eq!(market(9.0), "Saturday at 08:00");
        assert_eq!(market(24.0 + 23.0), "tomorrow at 08:00");
        assert_eq!(market(48.0 + 7.2), "today at 08:00");
        assert_eq!(market(48.0 + 9.0), "now");
    }

    #[test]
    fn the_next_festival_is_told_however_far_it_is() {
        let rules = FestivalRules::default();
        let next = |now_h: f64| {
            of_the_year(now_h, (rules.from_hour, rules.until_hour), |day| {
                rules.on(day).map(Festival::name)
            })
            .map(|it| (it.what, when_words(now_h, it.from_h)))
            .unwrap()
        };
        assert_eq!(
            next(NEW_YEAR_H),
            ("Lantern Festival", "20 February".to_owned())
        );
        // On the evening of its last day it is over, and the next one is told.
        let over_h = NEW_YEAR_H + 52.0 * 24.0 + 23.0;
        assert_eq!(next(over_h), ("Blossom Festival", "17 April".to_owned()));
    }

    #[test]
    fn what_is_never_held_is_not_told() {
        assert_eq!(coming("Yard sales", NEW_YEAR_H, |_| false), None);
        assert_eq!(of_the_year(NEW_YEAR_H, (1.0, 2.0), |_| None), None);
    }
}
