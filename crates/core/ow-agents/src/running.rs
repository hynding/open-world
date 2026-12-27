//! People who run for their health, and races on the paths that bicycles and runners have
//! to themselves.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How people run in town.
    pub struct RunRules under "run" {
        /// The share of those beside a road who run and do not walk, from 0 to 1.
        jogger_share: 0.05,
        /// The same on wide paths without cars.
        path_jogger_share: 0.35,
        /// How fast the slowest of them runs, in metres per second.
        slowest_m_s: 2.2,
        /// How fast the fastest of them runs, in metres per second.
        fastest_m_s: 3.4,
        /// Nobody older than this runs, in years.
        oldest_years: 70.0,
        /// 1 has races held on wide paths without cars; 0 has none.
        races: 1.0,
        /// How many days a week they are held: Sunday first, then Saturday, and the
        /// working days from Friday back.
        race_days_a_week: 1.0,
        /// The hour of the day from which there is a race.
        race_from_hour: 8.0,
        /// The hour of the day at which it is over.
        race_until_hour: 11.0,
        /// They are held while at least this share of those who would be out are not
        /// kept in by the weather, from 0 to 1.
        race_weather: 0.5,
        /// One tile of the map in how many has a start, where its paths allow.
        race_one_tile_in: 3.0,
        /// How much of the path each runner has, in metres.
        race_every_m: 9.0,
        /// How fast the slowest runs in a race, in metres per second.
        race_slowest_m_s: 2.4,
        /// How fast the fastest runs in a race, in metres per second.
        race_fastest_m_s: 4.9,
        /// How far from the start a player turns round, in metres.
        race_turn_m: 250.0,
        /// How many others a player's time is held against.
        race_entrants: 60.0,
        /// What the first gets, in dollars. The second gets half of it, the third a
        /// quarter, and everybody else nothing.
        race_pays_dollars: 80.0,
    }
}

/// How early each day of the week becomes a day of races as there are more of them, from
/// Thursday on.
const RACE_DAYS: [f64; 7] = [3.0, 2.0, 1.0, 0.0, 6.0, 5.0, 4.0];
/// Mixed into somebody's number to settle whether they run, and how fast in a race.
const RUN_SALT: u64 = 0x0072_756e;
const RACE_SALT: u64 = 0x7261_6365;

/// How a race ended for somebody.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RaceResult {
    /// Their place, 1 for the first.
    pub place: u32,
    /// How many ran, with them.
    pub of: u32,
    /// What they get, in cents.
    pub cents: i64,
}

impl RunRules {
    /// How fast somebody of a number and an age in years runs, in metres per second, if
    /// they are one of those who run. `on_path` says whether they are out on a wide path
    /// without cars.
    pub fn runs(&self, who: u64, age: u8, on_path: bool) -> Option<f64> {
        let share = if on_path {
            self.path_jogger_share
        } else {
            self.jogger_share
        };
        let mut rng = SeededRng::new(who).fork(RUN_SALT);
        (rng.next_f64() < share && f64::from(age) <= self.oldest_years)
            .then(|| rng.range(self.slowest_m_s, self.fastest_m_s.max(self.slowest_m_s)))
    }

    /// How fast somebody of a number runs in a race, in metres per second.
    pub fn race_pace_m_s(&self, who: u64) -> f64 {
        // Most are near the middle, and few are as fast as the first.
        let mut rng = SeededRng::new(who).fork(RACE_SALT);
        let share = (rng.next_f64() + rng.next_f64()) * 0.5;
        let slowest_m_s = self.race_slowest_m_s.max(0.1);
        slowest_m_s + (self.race_fastest_m_s - slowest_m_s).max(0.0) * share
    }

    /// Whether races are held at a moment of local time. `local_hours` counts the hours of
    /// local time since 1 January 1970, and `outdoor_share` is how many the weather lets
    /// out, 0 to 1.
    pub fn race_is_held(&self, local_hours: f64, outdoor_share: f64) -> bool {
        self.races >= 0.5
            && crate::street::is_one_of_the_days(local_hours, &RACE_DAYS, self.race_days_a_week)
            && (self.race_from_hour..self.race_until_hour).contains(&local_hours.rem_euclid(24.0))
            && outdoor_share >= self.race_weather
    }

    /// How the race of a number ended for somebody who ran to the turn and back in
    /// `took_s` seconds.
    pub fn result(&self, race: u64, took_s: f64) -> RaceResult {
        let way_m = self.race_turn_m.max(1.0) * 2.0;
        let others = self.race_entrants.clamp(0.0, 10_000.0) as u32;
        let faster = (0..others)
            .filter(|number| {
                let who = SeededRng::new(race).fork(u64::from(*number)).next_u64();
                way_m / self.race_pace_m_s(who) < took_s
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
            cents: (self.race_pays_dollars.max(0.0) * 100.0 * share).round() as i64,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_of_people_run_and_more_of_them_on_paths() {
        let rules = RunRules::default();
        let share = |on_path: bool| {
            let paces: Vec<f64> = (0..4_000)
                .filter_map(|who| rules.runs(who, 30, on_path))
                .collect();
            assert!(paces.iter().all(|pace| (2.2..3.4).contains(pace)));
            paces.len() as f64 / 4_000.0
        };
        assert!((share(false) - rules.jogger_share).abs() < 0.02);
        assert!((share(true) - rules.path_jogger_share).abs() < 0.04);
        assert!((0..4_000).all(|who| rules.runs(who, 80, true).is_none()));
    }

    #[test]
    fn races_are_held_on_sunday_mornings() {
        let rules = RunRules::default();
        // 22 December 2024 was a Sunday, 20,079 days after the first.
        let days: Vec<bool> = (20_078..20_085)
            .map(|day| rules.race_is_held(f64::from(day) * 24.0 + 9.0, 1.0))
            .collect();
        assert_eq!(days, [false, true, false, false, false, false, false]);
        assert!(!rules.race_is_held(20_079.0 * 24.0 + 12.0, 1.0));
        assert!(
            !rules.race_is_held(20_079.0 * 24.0 + 9.0, 0.2),
            "in the rain"
        );
    }

    #[test]
    fn the_faster_a_player_is_the_better_their_place() {
        let rules = RunRules::default();
        let first = rules.result(5, 60.0);
        assert_eq!((first.place, first.of, first.cents), (1, 61, 8_000));
        let middling = rules.result(5, 500.0 / 3.6);
        assert!((10..50).contains(&middling.place), "{middling:?}");
        assert_eq!(rules.result(5, 1_000.0).place, 61);
        assert_eq!(middling.cents, 0);
    }
}
