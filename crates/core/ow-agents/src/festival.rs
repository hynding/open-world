//! Street festivals: a long weekend in each season when the streets without cars are hung with
//! garlands, stalls stay out until night and a band plays.

use crate::month_and_day;
use ow_rules::rule_struct;

rule_struct! {
    /// How the festivals of the year are kept.
    pub struct FestivalRules under "festival" {
        /// 1 has festivals held; 0 has none.
        enabled: 1.0,
        /// 0 has each in its season, from Friday to Sunday. For trying them out, 1 has every
        /// day be the lantern festival, 2 the blossom festival, 3 the seaside festival and 4
        /// the harvest festival.
        every_day: 0.0,
        /// The hour of the day from which the stalls are out and the garlands up.
        from_hour: 11.0,
        /// The hour of the day at which it is over.
        until_hour: 22.0,
        /// The hour of the day from which a band plays.
        music_from_hour: 13.0,
        /// It is held while at least this share of those who would be out are not kept in by
        /// the weather, from 0 to 1.
        weather: 0.4,
        /// How many times as many people are out in the streets round about.
        crowds: 1.6,
        /// How many days before it begins people speak of it.
        spoken_of_days: 6.0,
        /// 1 has stalls with games among the others; 0 has none.
        games: 1.0,
        /// What a try at the guessing game costs, in dollars.
        guess_price: 2.0,
        /// 1 ends each with fireworks on its last evening; 0 has none. Where every day is a
        /// festival every evening has them.
        fireworks: 1.0,
        /// The hour of the day at which the fireworks begin.
        fireworks_hour: 21.0,
        /// How long they go on, in minutes of the world.
        fireworks_minutes: 10.0,
    }
}

/// A festival of the year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Festival {
    /// In February, with red lanterns.
    Lanterns,
    /// In April, with flowers.
    Blossom,
    /// In August, with blue and white pennants.
    Seaside,
    /// At the end of September, with straw and warm colours.
    Harvest,
}

/// The days of the week a festival has, with the days counted from a Thursday, the first of
/// them last: Friday, Saturday and Sunday.
const DAYS: std::ops::RangeInclusive<i64> = 1..=3;
const DAYS_A_WEEK: i64 = 7;

impl Festival {
    /// Every one, in the order of the year.
    pub const ALL: [Self; 4] = [Self::Lanterns, Self::Blossom, Self::Seaside, Self::Harvest];

    /// Its number in rules: 1 and up, as 0 stands for none.
    pub fn number(self) -> u8 {
        self as u8 + 1
    }

    /// The festival of a number, if it is one.
    pub fn of_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number).checked_sub(1)?).copied()
    }

    /// What it is called.
    pub fn name(self) -> &'static str {
        match self {
            Self::Lanterns => "Lantern Festival",
            Self::Blossom => "Blossom Festival",
            Self::Seaside => "Seaside Festival",
            Self::Harvest => "Harvest Festival",
        }
    }

    /// The word in the catalogue for what its stalls sell.
    pub fn word(self) -> &'static str {
        match self {
            Self::Lanterns => "lanterns",
            Self::Blossom => "blossom",
            Self::Seaside => "seaside",
            Self::Harvest => "harvest",
        }
    }

    /// What people say while it is held.
    pub fn is_on_words(self) -> &'static str {
        match self {
            Self::Lanterns => "The Lantern Festival is on! Wait until it gets dark.",
            Self::Blossom => "The Blossom Festival is on! There are flowers everywhere.",
            Self::Seaside => "The Seaside Festival is on! Everybody is out in the streets.",
            Self::Harvest => "The Harvest Festival is on! Come hungry.",
        }
    }

    /// What the phones tell on its first day.
    pub fn begins_words(self) -> &'static str {
        match self {
            Self::Lanterns => {
                "News: The Lantern Festival begins today. There are stalls and music."
            }
            Self::Blossom => "News: The Blossom Festival begins today. There are stalls and music.",
            Self::Seaside => "News: The Seaside Festival begins today. There are stalls and music.",
            Self::Harvest => "News: The Harvest Festival begins today. There are stalls and music.",
        }
    }

    /// What the phones tell on its last day.
    pub fn ends_words(self) -> &'static str {
        match self {
            Self::Lanterns => "News: The Lantern Festival ends tonight with fireworks.",
            Self::Blossom => "News: The Blossom Festival ends tonight with fireworks.",
            Self::Seaside => "News: The Seaside Festival ends tonight with fireworks.",
            Self::Harvest => "News: The Harvest Festival ends tonight with fireworks.",
        }
    }

    /// What they say in the days before it.
    pub fn is_coming_words(self) -> &'static str {
        match self {
            Self::Lanterns => "The Lantern Festival begins on Friday. I cannot wait!",
            Self::Blossom => "The Blossom Festival begins on Friday. I cannot wait!",
            Self::Seaside => "The Seaside Festival begins on Friday. I cannot wait!",
            Self::Harvest => "The Harvest Festival begins on Friday. I cannot wait!",
        }
    }

    /// The month and the first day of the week its Friday is in.
    fn from(self) -> (u32, u32) {
        match self {
            Self::Lanterns => (2, 15),
            Self::Blossom => (4, 15),
            Self::Seaside => (8, 8),
            Self::Harvest => (9, 21),
        }
    }

    /// The one whose Friday a day is, counted from 1 January 1970.
    fn of_friday(day: i64) -> Option<Self> {
        let (month, date) = month_and_day(day);
        let is_friday = day.rem_euclid(DAYS_A_WEEK) == *DAYS.start();
        let mut all = Self::ALL.into_iter().filter(|_| is_friday);
        all.find(|festival| {
            let (its_month, from) = festival.from();
            month == its_month && (from..from + DAYS_A_WEEK as u32).contains(&date)
        })
    }
}

/// What there is of a festival at a moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Held {
    /// Which it is.
    pub festival: Festival,
    /// Whether the band plays.
    pub has_music: bool,
}

impl FestivalRules {
    /// The festival that a day belongs to, counted from 1 January 1970.
    pub fn on(&self, day: i64) -> Option<Festival> {
        if self.enabled < 0.5 {
            return None;
        }
        let always = Festival::of_number(self.every_day.clamp(0.0, 255.0).round() as u8);
        always.or_else(|| {
            let friday = day - day.rem_euclid(DAYS_A_WEEK) + DAYS.start();
            let is_one = DAYS.contains(&day.rem_euclid(DAYS_A_WEEK));
            Festival::of_friday(friday).filter(|_| is_one)
        })
    }

    /// The festival that ends with fireworks on the evening of a day, counted from 1 January
    /// 1970.
    pub fn closes_on(&self, day: i64) -> Option<Festival> {
        let is_last = self.every_day >= 0.5 || day.rem_euclid(DAYS_A_WEEK) == *DAYS.end();
        self.on(day).filter(|_| is_last && self.fireworks >= 0.5)
    }

    /// The festival whose fireworks are let off at a moment of local time, counted in hours
    /// since 1 January 1970, where the weather allows them.
    pub fn fireworks_at(&self, local_hours: f64) -> Option<Festival> {
        let since = local_hours.rem_euclid(24.0) - self.fireworks_hour;
        let is_time = (0.0..self.fireworks_minutes.max(0.0) / 60.0).contains(&since);
        self.closes_on((local_hours / 24.0).floor() as i64)
            .filter(|_| is_time)
    }

    /// The festival that begins within the days that people speak of it.
    pub fn is_coming(&self, day: i64) -> Option<Festival> {
        let days = self.spoken_of_days.clamp(0.0, 30.0) as i64;
        if self.enabled < 0.5 || self.on(day).is_some() {
            return None;
        }
        (1..=days).find_map(|ahead| Festival::of_friday(day + ahead))
    }

    /// The festival that is held at a moment of local time, counted in hours since 1 January
    /// 1970, when `outdoor_share` is how many the weather lets out, 0 to 1.
    pub fn held(&self, local_hours: f64, outdoor_share: f64) -> Option<Held> {
        let hour = local_hours.rem_euclid(24.0);
        let is_time = (self.from_hour..self.until_hour).contains(&hour);
        let festival = self.on((local_hours / 24.0).floor() as i64)?;
        (is_time && outdoor_share >= self.weather).then_some(Held {
            festival,
            has_music: hour >= self.music_from_hour,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Thursday, 1 January 2026.
    const NEW_YEAR: i64 = 20_454;

    #[test]
    fn each_is_held_once_a_year_from_friday_to_sunday() {
        let rules = FestivalRules::default();
        for year in 0..20 {
            let days = (0..365).map(|day| NEW_YEAR + year * 365 + year / 4 + day);
            let on: Vec<(i64, Festival)> = days
                .filter_map(|day| rules.on(day).map(|festival| (day, festival)))
                .collect();
            assert_eq!(on.len(), 12, "{on:?}");
            for (three, festival) in on.chunks(3).zip(Festival::ALL) {
                assert!(three.iter().all(|(_, which)| *which == festival));
                assert_eq!(three[0].0.rem_euclid(7), 1);
                assert_eq!(three[2].0 - three[0].0, 2);
                // The fireworks are on the last evening.
                let evening = |day: i64| rules.fireworks_at(day as f64 * 24.0 + 21.1);
                assert_eq!(evening(three[2].0), Some(festival));
                assert_eq!((evening(three[1].0), evening(three[2].0 + 1)), (None, None));
                let late = rules.fireworks_at(three[2].0 as f64 * 24.0 + 21.3);
                assert_eq!(late, None);
                for ahead in 1..=6 {
                    assert_eq!(rules.is_coming(three[0].0 - ahead), Some(festival));
                }
                assert_eq!(rules.is_coming(three[0].0), None);
                assert_eq!(rules.is_coming(three[0].0 - 7), None);
            }
        }
    }

    #[test]
    fn it_goes_by_the_hour_and_the_weather_and_can_be_had_every_day() {
        let mut rules = FestivalRules {
            every_day: 3.0,
            ..FestivalRules::default()
        };
        let at = |rules: &FestivalRules, hour: f64, out| {
            let held = rules.held(NEW_YEAR as f64 * 24.0 + hour, out);
            held.map(|held| (held.festival, held.has_music))
        };
        assert_eq!(at(&rules, 10.0, 1.0), None);
        assert_eq!(at(&rules, 12.0, 1.0), Some((Festival::Seaside, false)));
        assert_eq!(at(&rules, 20.0, 1.0), Some((Festival::Seaside, true)));
        assert_eq!(at(&rules, 20.0, 0.1), None);
        assert_eq!(at(&rules, 22.5, 1.0), None);
        rules.enabled = 0.0;
        assert_eq!(at(&rules, 20.0, 1.0), None);
        for festival in Festival::ALL {
            assert_eq!(Festival::of_number(festival.number()), Some(festival));
            assert!(festival.is_on_words().contains(festival.name()));
            assert!(festival.begins_words().contains(festival.name()));
            assert!(festival.ends_words().contains(festival.name()));
            assert!(festival.is_coming_words().contains(festival.name()));
        }
        assert_eq!(Festival::of_number(0), None);
    }
}
