//! What people do together or run into that nobody plans for a visitor: a walker who has lost
//! their way in the hills, and people who march through the streets for something.

use crate::street::is_one_of_the_days;
use ow_rules::rule_struct;

rule_struct! {
    /// Drivers who have turned into a street the wrong way.
    pub struct WrongWayRules under "wrong_way" {
        /// About how many seconds pass while somebody is near a street before a driver comes
        /// along it the wrong way; 0 for never.
        every_s: 1_500.0,
        /// How long somebody has to have played before the first does, in seconds.
        not_before_s: 300.0,
        /// How fast they go until they notice, in metres per second.
        speed_m_s: 8.5,
        /// How hard they brake then, in metres per second for each second.
        brakes_m_s2: 5.0,
        /// How near somebody comes toward them before they notice, in metres.
        notices_within_m: 27.0,
        /// How long they need to gather their wits, in seconds.
        gathers_s: 2.5,
        /// How long they take to turn round, in seconds.
        turns_s: 6.0,
    }
}

rule_struct! {
    /// Walkers who have lost their way in the hills, whom a player can look for.
    pub struct LostHikerRules under "lost_hiker" {
        /// About how many seconds pass while somebody is on foot in the hills before a walker
        /// is missing near them; 0 for never.
        every_s: 1_800.0,
        /// How long somebody has to have played before the first is, in seconds.
        not_before_s: 240.0,
        /// How far from whoever waits for them they are at least, in metres.
        least_away_m: 130.0,
        /// The same at most, in metres.
        most_away_m: 240.0,
        /// How often they call for help, in seconds.
        calls_every_s: 11.0,
        /// From how near a player hears them and is told where the call came from, in metres.
        heard_within_m: 110.0,
        /// How fast they can walk, in metres per second: they have turned an ankle.
        walks_m_s: 2.1,
        /// How long nobody finds them until a rescue helicopter does, in seconds.
        crew_after_s: 900.0,
        /// What whoever waited gives the player who brings them back, in dollars.
        reward_dollars: 40.0,
    }
}

rule_struct! {
    /// People who march through a street without cars for something they want.
    pub struct MarchRules under "march" {
        /// 1 has them; 0 has nobody march.
        enabled: 1.0,
        /// How many days a week they do: Sunday first, then Saturday, Friday, Wednesday,
        /// Monday, Thursday and Tuesday.
        days_a_week: 1.0,
        /// The hour of the day from which they march.
        from_hour: 11.0,
        /// The hour of the day at which they have gone home.
        until_hour: 14.0,
        /// They march while at least this share of those who would be out are not kept in by
        /// the weather, from 0 to 1.
        weather: 0.5,
        /// How fast they go, in metres per second.
        march_m_s: 0.75,
        /// How often they call out what they want, in seconds.
        calls_every_s: 6.5,
        /// How long a player has to walk with them to have marched along, in seconds.
        joins_after_s: 25.0,
    }
}

/// How early each day of the week becomes one of these as there are more of them, from
/// Thursday on.
const SUNDAY_FIRST: [f64; 7] = [5.0, 2.0, 1.0, 0.0, 4.0, 6.0, 3.0];

/// What people march for. All of it is about the town they live in, and none of it is about
/// anybody in particular.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cause {
    /// Clean water in the bay.
    CleanBay,
    /// More trees along the streets.
    MoreTrees,
    /// Slower cars and safer crossings.
    SlowStreets,
    /// A library that is open for longer.
    OpenLibrary,
}

impl Cause {
    /// Every one of them.
    pub const ALL: [Self; 4] = [
        Self::CleanBay,
        Self::MoreTrees,
        Self::SlowStreets,
        Self::OpenLibrary,
    ];

    /// The one of a day, counted from 1 January 1970: another each week.
    pub fn of_day(day: u64) -> Self {
        let week = (day / 7) as usize;
        Self::ALL
            .get(week % Self::ALL.len())
            .copied()
            .unwrap_or(Self::CleanBay)
    }

    /// What somebody who marches says it is about.
    pub fn words(self) -> &'static str {
        match self {
            Self::CleanBay => "We want clean water in the bay. Walk with us!",
            Self::MoreTrees => "We want more trees in our streets. Walk with us!",
            Self::SlowStreets => "We want slower cars and safer crossings. Walk with us!",
            Self::OpenLibrary => "We want the library open in the evening. Walk with us!",
        }
    }

    /// The colour of the picture on their signs, linear: a wave, a tree, a crossing and a
    /// book are told apart by it.
    pub fn color(self) -> [f32; 4] {
        match self {
            Self::CleanBay => [0.02, 0.2, 0.55, 1.0],
            Self::MoreTrees => [0.03, 0.3, 0.06, 1.0],
            Self::SlowStreets => [0.75, 0.3, 0.01, 1.0],
            Self::OpenLibrary => [0.4, 0.05, 0.3, 1.0],
        }
    }

    /// The one whose signs have a colour nearest to this.
    pub fn of_color(color: [f32; 4]) -> Self {
        let off = |cause: &Self| -> f32 {
            let own = cause.color();
            (0..3)
                .map(|part| {
                    let part = own.get(part).zip(color.get(part));
                    part.map_or(0.0, |(a, b)| (a - b) * (a - b))
                })
                .sum()
        };
        Self::ALL
            .into_iter()
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .unwrap_or(Self::CleanBay)
    }
}

impl MarchRules {
    /// On which day it is that people march at a moment of local time, counted in hours since
    /// 1 January 1970, when `outdoor_share` is how many the weather lets out, 0 to 1. `None`
    /// when nobody does.
    pub fn on(&self, local_hours: f64, outdoor_share: f64) -> Option<u64> {
        let is_on = self.enabled >= 0.5
            && is_one_of_the_days(local_hours, &SUNDAY_FIRST, self.days_a_week)
            && (self.from_hour..self.until_hour).contains(&local_hours.rem_euclid(24.0))
            && outdoor_share >= self.weather;
        is_on.then_some((local_hours / 24.0).floor().max(0.0) as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_march_on_sundays_around_noon_and_not_in_a_storm() {
        let rules = MarchRules::default();
        // 7 July 2024, a Sunday.
        let sunday = 19_911.0 * 24.0;
        assert_eq!(rules.on(sunday + 12.0, 1.0), Some(19_911));
        assert_eq!(rules.on(sunday + 15.0, 1.0), None);
        assert_eq!(rules.on(sunday + 12.0, 0.2), None);
        for days in [-2.0, -1.0, 1.0, 2.0, 3.0, 4.0] {
            assert_eq!(rules.on(sunday + days * 24.0 + 12.0, 1.0), None, "{days}");
        }
        let daily = MarchRules {
            days_a_week: 7.0,
            ..rules
        };
        assert!((0..7).all(|day| {
            daily
                .on(sunday + f64::from(day) * 24.0 + 12.0, 1.0)
                .is_some()
        }));
    }

    #[test]
    fn each_week_has_its_cause_and_its_signs_tell_which() {
        let day = 19_911;
        assert_ne!(Cause::of_day(day), Cause::of_day(day + 7));
        for cause in Cause::ALL {
            assert_eq!(Cause::of_color(cause.color()), cause);
        }
    }
}
