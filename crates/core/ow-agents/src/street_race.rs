//! A large race through the streets, which are closed to vehicles for a morning.
//!
//! Every few weeks, on a Sunday, runners set out one after another along a street and back on its
//! other side. Who is where follows from the time alone, so nothing of it has to be kept.

use crate::RaceResult;
use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How a race through the streets is held.
    pub struct StreetRaceRules under "street_race" {
        /// 1 has such races held; 0 has none.
        enabled: 1.0,
        /// One Sunday in how many there is one.
        every_weeks: 4.0,
        /// The hour of the day from which the streets are closed.
        closes_hour: 7.0,
        /// The hour of the day at which they open again.
        opens_hour: 11.0,
        /// The hour of the day at which the first set out.
        from_hour: 8.0,
        /// The hour of the day at which the last do.
        last_hour: 10.0,
        /// It is held while at least this share of those who would be out are not kept in by
        /// the weather, from 0 to 1.
        weather: 0.3,
        /// How long after one runner the next sets out, in seconds.
        every_s: 2.4,
        /// How fast the fastest run, in metres per second.
        fastest_m_s: 5.4,
        /// How fast the slowest walk, in metres per second.
        slowest_m_s: 1.7,
        /// How fast those who wait behind the line come forward to it, in metres per second.
        waits_m_s: 0.42,
        /// The most runners that are shown near players.
        shown: 64.0,
        /// How far beyond the kerbs of the street vehicles are kept, in metres.
        beyond_kerb_m: 2.0,
        /// How far from the middle of the street a player in the race may be, in metres.
        off_street_m: 16.0,
        /// For how long they may be farther off than that, in seconds.
        off_for_s: 8.0,
        /// What the first gets, in dollars; the second gets half of it and the third a quarter.
        pays_dollars: 250.0,
    }
}

/// Mixed into a runner's number for how fast they are.
const PACE_SALT: u64 = 0x7374_7265_6574;
/// How many seconds and days there are in an hour and a week, and which day of the week a
/// Sunday is, counted from a Thursday.
const SECONDS_PER_HOUR: f64 = 3_600.0;
const DAYS_A_WEEK: i64 = 7;
const SUNDAY: i64 = 3;
/// The most who can take part.
const ENTRANTS_MOST: f64 = 20_000.0;

/// How far such a morning has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreetRacePhase {
    /// The streets are closed and runners gather.
    Gathers,
    /// Runners set out.
    Runs,
    /// The last have set out, and come home.
    ComesHome,
}

/// The time at which the first of a race set out and the last do, in seconds of play. Times in
/// the future count as well.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreetRaceTimes {
    /// When the first set out.
    pub first_s: f64,
    /// When the last do.
    pub last_s: f64,
}

impl StreetRaceRules {
    /// Whether the day of a number, counted from 1 January 1970, has a race.
    pub fn is_day(&self, day: i64) -> bool {
        let weeks = self.every_weeks.clamp(1.0, 520.0) as i64;
        let is_sunday = day.rem_euclid(DAYS_A_WEEK) == SUNDAY;
        self.enabled >= 0.5 && is_sunday && day.div_euclid(DAYS_A_WEEK).rem_euclid(weeks) == 0
    }

    /// How far the morning of a race has come at a moment of local time, in hours since
    /// 1 January 1970, if streets are closed for one then. `outdoor_share` is how many the
    /// weather lets out, 0 to 1.
    pub fn phase(&self, local_hours: f64, outdoor_share: f64) -> Option<StreetRacePhase> {
        let day = (local_hours / 24.0).floor() as i64;
        let hour = local_hours.rem_euclid(24.0);
        let is_held = self.is_day(day)
            && outdoor_share >= self.weather
            && (self.closes_hour..self.opens_hour).contains(&hour);
        is_held.then_some(if hour < self.from_hour {
            StreetRacePhase::Gathers
        } else if hour < self.last_hour {
            StreetRacePhase::Runs
        } else {
            StreetRacePhase::ComesHome
        })
    }

    /// When the first and the last set out, in seconds of play, at the hour `hour` of the day
    /// and after `seconds` of play, where `hours_a_second` of the day go by in a second. Where
    /// the clock stands still, what is not yet over goes on without end.
    pub fn times(&self, hour: f64, seconds: f64, hours_a_second: f64) -> StreetRaceTimes {
        let at = |from_hour: f64| {
            let in_h = from_hour - hour;
            if hours_a_second > 0.0 {
                seconds + in_h / hours_a_second
            } else if in_h > 0.0 {
                f64::INFINITY
            } else {
                f64::NEG_INFINITY
            }
        };
        StreetRaceTimes {
            first_s: at(self.from_hour),
            last_s: at(self.last_hour),
        }
    }

    /// How long after one runner the next sets out, in seconds.
    pub fn gap_s(&self) -> f64 {
        self.every_s.max(0.2)
    }

    /// When the runner of a number sets out, in seconds of play.
    pub fn sets_out_s(&self, who: i64) -> f64 {
        who as f64 * self.gap_s()
    }

    /// How fast the runner of a number goes who sets out when this share of them has, from 0 to
    /// 1, in metres per second. The fast set out first, and those who walk last.
    pub fn pace_m_s(&self, who: i64, share: f64) -> f64 {
        let mut rng = SeededRng::new(who.unsigned_abs()).fork(PACE_SALT);
        let own = (rng.next_f64() + rng.next_f64()) * 0.5;
        let share = (share.clamp(0.0, 1.0) * 0.7 + own * 0.3).clamp(0.0, 1.0);
        let slowest_m_s = self.slowest_m_s.max(0.3);
        slowest_m_s + (self.fastest_m_s - slowest_m_s).max(0.0) * (1.0 - share)
    }

    /// How many take part.
    pub fn entrants(&self) -> u32 {
        let long_s = (self.last_hour - self.from_hour).max(0.0) * SECONDS_PER_HOUR;
        (long_s / self.gap_s()).clamp(0.0, ENTRANTS_MOST) as u32
    }

    /// How a race of so many metres ended for somebody who took so many seconds, on the day of
    /// a number.
    pub fn result(&self, day: i64, long_m: f64, took_s: f64) -> RaceResult {
        let others = self.entrants();
        let faster = (0..others)
            .filter(|number| {
                let who = i64::from(*number) + day.wrapping_mul(i64::from(others));
                let share = f64::from(*number) / f64::from(others);
                long_m / self.pace_m_s(who, share) < took_s
            })
            .count() as u32;
        let share = match faster {
            0 => 1.0,
            1 => 0.5,
            2 => 0.25,
            _ => 0.0,
        };
        RaceResult {
            place: faster + 1,
            of: others + 1,
            cents: (self.pays_dollars.max(0.0) * 100.0 * share).round() as i64,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sunday, 22 December 2024.
    const SUNDAY_DAY: i64 = 20_079;

    #[test]
    fn one_sunday_in_four_has_its_streets_closed_for_a_morning() {
        let rules = StreetRaceRules::default();
        let days: Vec<i64> = (SUNDAY_DAY..SUNDAY_DAY + 56)
            .filter(|day| rules.is_day(*day))
            .collect();
        assert_eq!(days.len(), 2, "{days:?}");
        assert!(days.iter().all(|day| day.rem_euclid(7) == 3));
        assert_eq!(days[1] - days[0], 28);
        let at = |hour: f64| rules.phase(days[0] as f64 * 24.0 + hour, 1.0);
        assert_eq!(at(6.9), None);
        assert_eq!(at(7.5), Some(StreetRacePhase::Gathers));
        assert_eq!(at(8.5), Some(StreetRacePhase::Runs));
        assert_eq!(at(10.5), Some(StreetRacePhase::ComesHome));
        assert_eq!(at(11.0), None);
        assert_eq!(rules.phase(days[0] as f64 * 24.0 + 9.0, 0.1), None, "rain");
    }

    #[test]
    fn they_set_out_by_the_clock_and_for_ever_where_it_stands() {
        let rules = StreetRaceRules::default();
        let times = rules.times(9.0, 100.0, 1.0 / 3_600.0);
        assert!((times.first_s - (100.0 - 3_600.0)).abs() < 1e-6);
        assert!((times.last_s - (100.0 + 3_600.0)).abs() < 1e-6);
        let still = rules.times(9.0, 100.0, 0.0);
        assert!(still.first_s < -1e9 && still.last_s > 1e9);
    }

    #[test]
    fn the_fast_go_first_and_whoever_is_fastest_wins() {
        let rules = StreetRaceRules::default();
        let mean = |share: f64| (0..200).map(|who| rules.pace_m_s(who, share)).sum::<f64>() / 200.0;
        assert!(mean(0.0) > 4.5 && mean(1.0) < 2.5, "{}", mean(1.0));
        let first = rules.result(3, 3_000.0, 300.0);
        assert_eq!((first.place, first.cents), (1, 25_000));
        let middling = rules.result(3, 3_000.0, 900.0);
        assert!((500..2_600).contains(&middling.place), "{middling:?}");
        assert_eq!(middling.cents, 0);
        assert_eq!(
            rules.result(3, 3_000.0, 9_000.0).place,
            rules.entrants() + 1
        );
    }
}
