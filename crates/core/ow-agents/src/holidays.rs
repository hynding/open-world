//! The holidays a town dresses up for, and what is held on them.

use crate::month_and_day;
use crate::street::is_one_of_the_days;
use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How the holidays of the year are kept.
    pub struct HolidayRules under "holiday" {
        /// 1 has houses with flags and a parade round 4 July; 0 has none.
        independence_day: 1.0,
        /// 1 has pumpkins and ghosts before houses in the second half of October, and children
        /// at the doors on its last evening; 0 has none.
        halloween: 1.0,
        /// 1 has lights and wreaths on houses in December; 0 has none.
        december: 1.0,
        /// 0 has each at its time. 1 has it be 4 July every day, 2 has it be 31 October and 3
        /// has it be 25 December.
        every_day: 0.0,
        /// The share of the houses that are decorated, from 0 to 1.
        house_share: 0.45,
        /// The hour of the day from which children go from door to door on 31 October.
        treats_from_hour: 17.0,
        /// The hour of the day at which they are home again.
        treats_until_hour: 21.0,
        /// They go while at least this share of those who would be out are not kept in by the
        /// weather, from 0 to 1.
        treats_weather: 0.5,
        /// The most groups of them near one another.
        treats_groups: 5.0,
        /// The hour of the day from which there is a parade on 4 July.
        parade_from_hour: 10.0,
        /// The hour of the day at which it is over.
        parade_until_hour: 15.0,
        /// It is held while at least this share of those who would be out are not kept in by
        /// the weather, from 0 to 1.
        parade_weather: 0.5,
        /// How fast it goes, in metres per second.
        parade_m_s: 0.9,
    }
}

rule_struct! {
    /// What is held on the beach at the weekend.
    pub struct BeachRules under "beach" {
        /// 1 has people meet to clean the beach; 0 has nobody.
        clean_ups: 1.0,
        /// How many days a week they do: Saturday first, then Sunday, Friday, Thursday,
        /// Wednesday, Tuesday and Monday.
        clean_up_days_a_week: 1.0,
        /// The hour of the day from which they are there.
        clean_up_from_hour: 8.5,
        /// The hour of the day at which they are done.
        clean_up_until_hour: 14.0,
        /// They come while at least this share of those who would be out are not kept in by
        /// the weather, from 0 to 1.
        clean_up_weather: 0.6,
        /// How many come to help.
        clean_up_helpers: 7.0,
        /// How many pieces of litter lie round about.
        clean_up_litter: 16.0,
        /// What a sponsor gives for each piece a player brings, in dollars.
        clean_up_pays_dollars: 1.0,
        /// 1 has people marry on the beach; 0 has nobody.
        weddings: 1.0,
        /// How many days a week they do, in the same order as for cleaning up.
        wedding_days_a_week: 2.0,
        /// The hour of the day from which the guests are there.
        wedding_from_hour: 15.0,
        /// The hour of the day at which they have gone.
        wedding_until_hour: 18.5,
        /// They marry while at least this share of those who would be out are not kept in by
        /// the weather, from 0 to 1.
        wedding_weather: 0.75,
    }
}

rule_struct! {
    /// What people lose in the street that a player can bring back.
    pub struct FindRules under "finds" {
        /// About how many seconds pass for each player on foot among people before somebody
        /// near them drops a wallet; 0 for never.
        wallet_every_s: 600.0,
        /// The least that is in one, in dollars.
        wallet_least_dollars: 12.0,
        /// The most that is in one, in dollars.
        wallet_most_dollars: 90.0,
        /// The share of it whoever lost it gives to the player who brings it back, 0 to 1.
        thanks_share: 0.25,
        /// How long a player has to do that before whoever lost it is gone, in seconds.
        wallet_for_s: 120.0,
        /// About how many seconds pass likewise before a dog that has run off is near; 0 for
        /// never.
        dog_every_s: 900.0,
        /// What its owner gives to whoever brings it, in dollars.
        dog_reward_dollars: 25.0,
        /// How long somebody has to have played before any of it happens, in seconds.
        not_before_s: 180.0,
    }
}

/// How early each day of the week becomes one of these as there are more of them, from
/// Thursday on.
const WEEKEND_FIRST: [f64; 7] = [3.0, 2.0, 0.0, 1.0, 6.0, 5.0, 4.0];
/// Mixed into the number of a house for whether it is decorated.
const DECORATED_SALT: u64 = 0x6465_636b;

/// A holiday a town dresses up for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holiday {
    /// 4 July.
    IndependenceDay,
    /// 31 October.
    Halloween,
    /// The end of December.
    December,
}

impl Holiday {
    /// Its number in messages and rules: 1 and up, as 0 stands for none.
    pub fn number(self) -> u8 {
        match self {
            Self::IndependenceDay => 1,
            Self::Halloween => 2,
            Self::December => 3,
        }
    }

    /// The holiday of a number, if it is one.
    pub fn of_number(number: u8) -> Option<Self> {
        match number {
            1 => Some(Self::IndependenceDay),
            2 => Some(Self::Halloween),
            3 => Some(Self::December),
            _ => None,
        }
    }

    /// The one that decorations are up for on a date, a month from 1 to 12 and a day of it.
    fn at((month, day): (u32, u32)) -> Option<Self> {
        match (month, day) {
            (7, 1..=5) => Some(Self::IndependenceDay),
            (10, 15..) | (11, 1) => Some(Self::Halloween),
            (12, _) | (1, 1..=6) => Some(Self::December),
            _ => None,
        }
    }

    /// Its own day, as the month and the day of it.
    fn date(self) -> (u32, u32) {
        match self {
            Self::IndependenceDay => (7, 4),
            Self::Halloween => (10, 31),
            Self::December => (12, 25),
        }
    }
}

impl HolidayRules {
    fn is_kept(&self, holiday: Holiday) -> bool {
        let rule = match holiday {
            Holiday::IndependenceDay => self.independence_day,
            Holiday::Halloween => self.halloween,
            Holiday::December => self.december,
        };
        rule >= 0.5
    }

    /// The holiday the town is decorated for at a moment of local time, counted in hours since
    /// 1 January 1970, and whether it is the day itself.
    pub fn now(&self, local_hours: f64) -> Option<(Holiday, bool)> {
        let always = Holiday::of_number(self.every_day.clamp(0.0, 255.0).round() as u8);
        if let Some(holiday) = always {
            return Some((holiday, true));
        }
        let date = month_and_day((local_hours / 24.0).floor() as i64);
        let holiday = Holiday::at(date).filter(|holiday| self.is_kept(*holiday))?;
        Some((holiday, date == holiday.date()))
    }

    /// Whether the house of a number is decorated. Everybody finds the same ones.
    pub fn is_decorated(share: f64, house: u64) -> bool {
        SeededRng::new(house ^ DECORATED_SALT).next_f64() < share
    }

    /// Whether children go from door to door at a moment of local time, given as in
    /// [`Self::now`], when `outdoor_share` is how many the weather lets out, 0 to 1.
    pub fn has_treats(&self, local_hours: f64, outdoor_share: f64) -> bool {
        self.now(local_hours) == Some((Holiday::Halloween, true))
            && (self.treats_from_hour..self.treats_until_hour)
                .contains(&local_hours.rem_euclid(24.0))
            && outdoor_share >= self.treats_weather
    }

    /// Whether there is a parade at a moment, given as in [`Self::has_treats`].
    pub fn has_parade(&self, local_hours: f64, outdoor_share: f64) -> bool {
        self.now(local_hours) == Some((Holiday::IndependenceDay, true))
            && (self.parade_from_hour..self.parade_until_hour)
                .contains(&local_hours.rem_euclid(24.0))
            && outdoor_share >= self.parade_weather
    }
}

impl BeachRules {
    /// On which day it is that people clean the beach at a moment of local time, counted in
    /// hours since 1 January 1970, when `outdoor_share` is how many the weather lets out, 0 to
    /// 1. `None` when nobody does.
    pub fn clean_up_on(&self, local_hours: f64, outdoor_share: f64) -> Option<u64> {
        let hours = self.clean_up_from_hour..self.clean_up_until_hour;
        let is_on = self.clean_ups >= 0.5
            && is_one_of_the_days(local_hours, &WEEKEND_FIRST, self.clean_up_days_a_week)
            && hours.contains(&local_hours.rem_euclid(24.0))
            && outdoor_share >= self.clean_up_weather;
        is_on.then_some((local_hours / 24.0).floor().max(0.0) as u64)
    }

    /// The same for weddings.
    pub fn wedding_on(&self, local_hours: f64, outdoor_share: f64) -> Option<u64> {
        let hours = self.wedding_from_hour..self.wedding_until_hour;
        let is_on = self.weddings >= 0.5
            && is_one_of_the_days(local_hours, &WEEKEND_FIRST, self.wedding_days_a_week)
            && hours.contains(&local_hours.rem_euclid(24.0))
            && outdoor_share >= self.wedding_weather;
        is_on.then_some((local_hours / 24.0).floor().max(0.0) as u64)
    }

    /// How far through a wedding it is at a moment given in the same way, from 0 to 1.
    pub fn wedding_share(&self, local_hours: f64) -> f64 {
        let long = (self.wedding_until_hour - self.wedding_from_hour).max(1e-6);
        ((local_hours.rem_euclid(24.0) - self.wedding_from_hour) / long).clamp(0.0, 1.0)
    }

    /// What a player gets for so many pieces of litter, in cents.
    pub fn clean_up_pay_cents(&self, pieces: u32) -> i64 {
        (self.clean_up_pays_dollars.max(0.0) * 100.0 * f64::from(pieces)).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4 July 2024, a Thursday, 31 October and 25 December of that year, in hours.
    const JULY: f64 = 19_908.0 * 24.0;
    const OCTOBER: f64 = 20_027.0 * 24.0;
    const DECEMBER: f64 = 20_082.0 * 24.0;

    #[test]
    fn a_town_is_decorated_for_some_weeks_and_has_each_holiday_on_its_day() {
        let rules = HolidayRules::default();
        let day = 24.0;
        for (hours, now) in [
            (JULY, Some((Holiday::IndependenceDay, true))),
            (JULY - 3.0 * day, Some((Holiday::IndependenceDay, false))),
            (JULY - 4.0 * day, None),
            (JULY + 2.0 * day, None),
            (OCTOBER, Some((Holiday::Halloween, true))),
            (OCTOBER - 16.0 * day, Some((Holiday::Halloween, false))),
            (OCTOBER - 17.0 * day, None),
            (OCTOBER + 2.0 * day, None),
            (DECEMBER, Some((Holiday::December, true))),
            (DECEMBER + 12.0 * day, Some((Holiday::December, false))),
            (DECEMBER + 13.0 * day, None),
        ] {
            assert_eq!(rules.now(hours + 12.0), now, "at {hours}");
        }
        let none = HolidayRules {
            halloween: 0.0,
            ..rules
        };
        assert_eq!(none.now(OCTOBER), None);
        let always = HolidayRules {
            every_day: 3.0,
            ..none
        };
        assert_eq!(always.now(OCTOBER), Some((Holiday::December, true)));
        for number in 0..=4 {
            let holiday = Holiday::of_number(number);
            assert_eq!(holiday.map_or(0, Holiday::number) % 4, number % 4);
        }
    }

    #[test]
    fn children_go_out_on_one_evening_and_a_parade_on_one_day() {
        let rules = HolidayRules::default();
        assert!(rules.has_treats(OCTOBER + 18.5, 1.0));
        assert!(!rules.has_treats(OCTOBER + 18.5, 0.2), "in the rain");
        assert!(!rules.has_treats(OCTOBER + 12.0, 1.0), "at noon");
        assert!(!rules.has_treats(OCTOBER - 24.0 + 18.5, 1.0), "a day early");
        assert!(rules.has_parade(JULY + 11.0, 1.0));
        assert!(!rules.has_parade(JULY + 16.0, 1.0));
        assert!(!rules.has_parade(DECEMBER + 11.0, 1.0));
    }

    #[test]
    fn the_beach_is_cleaned_on_saturdays_and_weddings_are_at_the_weekend() {
        let rules = BeachRules::default();
        let saturday = JULY + 2.0 * 24.0;
        assert_eq!(rules.clean_up_on(saturday + 9.0, 1.0), Some(19_910));
        assert_eq!(rules.clean_up_on(saturday + 15.0, 1.0), None);
        assert_eq!(rules.clean_up_on(saturday + 33.0, 1.0), None);
        assert_eq!(rules.wedding_on(saturday + 16.0, 1.0), Some(19_910));
        assert_eq!(rules.wedding_on(saturday + 40.0, 1.0), Some(19_911));
        assert_eq!(rules.wedding_on(saturday + 64.0, 1.0), None);
        assert_eq!(rules.wedding_on(saturday + 16.0, 0.4), None);
        assert_eq!(rules.clean_up_pay_cents(7), 700);
        assert!((rules.wedding_share(saturday + 16.75) - 0.5).abs() < 1e-9);
        assert_eq!(rules.wedding_share(saturday + 3.0), 0.0);
    }

    #[test]
    fn some_houses_are_decorated() {
        let many = (0..2_000).filter(|house| HolidayRules::is_decorated(0.45, *house));
        assert!((820..980).contains(&many.count()));
    }
}
