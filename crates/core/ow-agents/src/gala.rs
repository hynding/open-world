//! The season in which films are given their prizes: evenings on which guests are driven to a
//! hall in dark cars, others stand and look on, and the roads are fuller all over town.

use crate::month_and_day;
use crate::street::is_one_of_the_days;
use ow_rules::rule_struct;

rule_struct! {
    /// How the evenings of the awards season are kept.
    pub struct GalaRules under "awards" {
        /// 1 has such evenings from early January to the middle of March; 0 has none.
        enabled: 1.0,
        /// 1 has them all year round.
        all_year: 0.0,
        /// How many days a week there is one: Sunday first, then Saturday, and the working days
        /// from Friday back.
        nights_a_week: 2.0,
        /// The hour of the day from which guests arrive, and people stand there to see them.
        arrives_from_hour: 16.5,
        /// The hour of the day at which the doors are closed.
        begins_hour: 18.5,
        /// The hour of the day at which the guests come out again.
        ends_hour: 21.5,
        /// The hour of the day at which the last have been driven away.
        left_by_hour: 22.75,
        /// It is held while at least this share of those who would be out are not kept in by the
        /// weather, from 0 to 1.
        weather: 0.2,
        /// How many times as many cars are on all roads while guests arrive and leave.
        more_traffic: 1.35,
        /// How far from a hall the cars of the guests are about, in metres.
        near_m: 420.0,
        /// The share of the places for them there that have one, from 0 to 1.
        cars: 0.9,
        /// How long one of them stands before the hall in the middle, in seconds.
        stands_s: 9.0,
        /// How many people look on.
        onlookers: 26.0,
    }
}

/// How early each day of the week becomes a day of it as there are more of them, from Thursday
/// on.
const DAYS: [f64; 7] = [3.0, 2.0, 1.0, 0.0, 6.0, 5.0, 4.0];
/// The season: from a month and day to another, the first that is no longer in it.
const SEASON: ((u32, u32), (u32, u32)) = ((1, 2), (3, 17));

/// What goes on before the hall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GalaPhase {
    /// Guests are driven up and go in.
    Arrivals,
    /// They are inside.
    Show,
    /// They come out and are fetched.
    Leaving,
}

impl GalaRules {
    /// What goes on at a moment of local time, if it is such an evening. `local_hours` counts
    /// the hours of local time since 1 January 1970, and `outdoor_share` is how many the weather
    /// lets out, 0 to 1.
    pub fn phase(&self, local_hours: f64, outdoor_share: f64) -> Option<GalaPhase> {
        let date = month_and_day((local_hours / 24.0).floor() as i64);
        let is_season = self.all_year >= 0.5 || (SEASON.0..SEASON.1).contains(&date);
        let is_night = self.enabled >= 0.5
            && is_season
            && is_one_of_the_days(local_hours, &DAYS, self.nights_a_week)
            && outdoor_share >= self.weather;
        let hour = local_hours.rem_euclid(24.0);
        if !is_night || hour < self.arrives_from_hour || hour >= self.left_by_hour {
            None
        } else if hour < self.begins_hour {
            Some(GalaPhase::Arrivals)
        } else if hour < self.ends_hour {
            Some(GalaPhase::Show)
        } else {
            Some(GalaPhase::Leaving)
        }
    }

    /// How many times as many cars are on the roads as on other days.
    pub fn traffic(&self, phase: Option<GalaPhase>) -> f64 {
        match phase {
            Some(GalaPhase::Arrivals | GalaPhase::Leaving) => self.more_traffic.max(0.0),
            _ => 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_held_on_weekend_evenings_of_the_season() {
        let rules = GalaRules::default();
        // 5 January 2025 was a Sunday, 20,093 days after the first.
        let at = |day: f64, hour: f64| rules.phase(day * 24.0 + hour, 1.0);
        assert_eq!(at(20_093.0, 16.0), None);
        assert_eq!(at(20_093.0, 17.0), Some(GalaPhase::Arrivals));
        assert_eq!(at(20_093.0, 20.0), Some(GalaPhase::Show));
        assert_eq!(at(20_093.0, 22.0), Some(GalaPhase::Leaving));
        assert_eq!(at(20_093.0, 23.0), None);
        assert_eq!(at(20_092.0, 17.0), Some(GalaPhase::Arrivals), "Saturday");
        assert_eq!(at(20_094.0, 17.0), None, "Monday");
        // A Sunday in May is none, but for whoever has it all year.
        let may = 20_093.0 + 126.0;
        assert_eq!(at(may, 17.0), None);
        let all_year = GalaRules {
            all_year: 1.0,
            ..rules
        };
        assert!(all_year.phase(may * 24.0 + 17.0, 1.0).is_some());
        assert_eq!(rules.phase(20_093.0 * 24.0 + 17.0, 0.1), None, "in a storm");
        assert!(rules.traffic(at(20_093.0, 17.0)) > 1.2);
        assert!((rules.traffic(at(20_093.0, 20.0)) - 1.0).abs() < 1e-9);
    }
}
