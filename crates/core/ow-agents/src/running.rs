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
        /// How long before that people gather at the arch, in hours.
        race_gathers_h: 0.75,
        /// How many groups set out one after another, the fastest first and those who walk
        /// last, and how many minutes apart.
        race_waves: 6.0,
        /// How many minutes lie between two groups.
        race_waves_apart_min: 15.0,
        /// How many wait at the arch for the next group to set out, once it is nearly time.
        race_waiting: 18.0,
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
/// The same for which group they are in, and whether they are among those who are out.
const WAVE_SALT: u64 = 0x7761_7665;
const OUT_SALT: u64 = 0x006F_7574;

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

/// How many groups are on their way at once, and how fast the first and the last of them go
/// against what somebody runs in a race, as shares.
const WAVES_OUT: u32 = 3;
const FIRST_PACE: f64 = 1.1;
const LAST_PACE: f64 = 0.45;
/// How much of a full course is taken by the first group, and once the last is on its way until
/// the end, as shares.
const FIRST_SHARE: f64 = 0.45;
const END_SHARE: f64 = 0.12;
const MINUTES_PER_HOUR: f64 = 60.0;

/// How far the morning of a race has come.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RaceMorning {
    /// How many groups have set out.
    pub waves_gone: u32,
    /// In how many hours the next one does, if one does.
    pub next_in_h: Option<f64>,
    /// How long ago the last that has set out did, in hours.
    pub since_h: f64,
    /// How many of the runners there is room for are out, 0 to 1.
    pub share: f64,
}

impl RunRules {
    /// How far the morning of a race has come at a moment of local time, from when people
    /// gather until it is over. Local time and the weather are as for
    /// [`RunRules::race_is_held`].
    pub fn race_morning(&self, local_hours: f64, outdoor_share: f64) -> Option<RaceMorning> {
        let hour = local_hours.rem_euclid(24.0);
        let gathers = self.race_from_hour - self.race_gathers_h.max(0.0);
        // Whoever gathers does so for what is held a little later.
        let held_hours = local_hours + (self.race_from_hour - hour).max(0.0);
        if hour < gathers || !self.race_is_held(held_hours, outdoor_share) {
            return None;
        }
        let since_h = hour - self.race_from_hour;
        let waves = self.race_waves.clamp(1.0, 60.0).floor() as u32;
        let apart_h = (self.race_waves_apart_min / MINUTES_PER_HOUR).max(1e-3);
        if since_h < 0.0 {
            return Some(RaceMorning {
                waves_gone: 0,
                next_in_h: Some(-since_h),
                since_h: 0.0,
                share: 0.0,
            });
        }
        let gone = ((since_h / apart_h) as u32).saturating_add(1).min(waves);
        let last_h = since_h - f64::from(gone - 1) * apart_h;
        let share = if gone < waves {
            let more = f64::from(gone - 1) / f64::from(WAVES_OUT - 1);
            (FIRST_SHARE + (1.0 - FIRST_SHARE) * more).min(1.0)
        } else {
            let left_h =
                self.race_until_hour - self.race_from_hour - f64::from(waves - 1) * apart_h;
            1.0 - (1.0 - END_SHARE) * (last_h / left_h.max(1e-3)).clamp(0.0, 1.0)
        };
        Some(RaceMorning {
            waves_gone: gone,
            next_in_h: (gone < waves).then_some(apart_h - last_h),
            since_h: last_h,
            share,
        })
    }

    /// How fast somebody of a number goes who sets out with a group, 0 for the first, in
    /// metres per second.
    pub fn wave_pace_m_s(&self, who: u64, wave: u32) -> f64 {
        let last = (self.race_waves.clamp(1.0, 60.0) - 1.0).max(1.0);
        let share = (f64::from(wave) / last).min(1.0);
        self.race_pace_m_s(who) * (FIRST_PACE + (LAST_PACE - FIRST_PACE) * share)
    }

    /// Which group somebody of a number is in who is out on the course by now, 0 for the first.
    pub fn wave_of(&self, who: u64, morning: &RaceMorning) -> u32 {
        let latest = morning.waves_gone.saturating_sub(1);
        let out = WAVES_OUT.min(morning.waves_gone).max(1);
        let back = SeededRng::new(who).fork(WAVE_SALT).index(out as usize) as u32;
        latest.saturating_sub(back)
    }

    /// Whether somebody of a number is out on the course by now.
    pub fn is_out_in(&self, who: u64, morning: &RaceMorning) -> bool {
        SeededRng::new(who).fork(OUT_SALT).next_f64() < morning.share
    }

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
    fn a_race_takes_the_whole_morning_from_the_gathering_to_the_last_who_walk() {
        let rules = RunRules::default();
        let at = |hour: f64| rules.race_morning(20_079.0 * 24.0 + hour, 1.0);
        assert!(at(7.0).is_none() && at(11.1).is_none());
        let gathers = at(7.5).unwrap();
        assert_eq!((gathers.waves_gone, gathers.share), (0, 0.0));
        assert!((gathers.next_in_h.unwrap() - 0.5).abs() < 1e-9);
        assert_eq!(at(8.1).unwrap().waves_gone, 1);
        assert_eq!(at(8.3).unwrap().waves_gone, 2);
        let full = at(9.0).unwrap();
        assert_eq!((full.waves_gone, full.share), (5, 1.0));
        let late = at(10.9).unwrap();
        assert!(late.next_in_h.is_none() && late.share < 0.2, "{late:?}");
        // The first run fast, and the last walk.
        let pace = |wave| {
            (0..200)
                .map(|who| rules.wave_pace_m_s(who, wave))
                .sum::<f64>()
                / 200.0
        };
        assert!(
            pace(0) > 3.5 && (1.2..2.0).contains(&pace(5)),
            "{}",
            pace(5)
        );
        assert!((0..200).all(|who| (2..5).contains(&rules.wave_of(who, &full))));
        assert!((0..200).all(|who| rules.wave_of(who, &at(8.1).unwrap()) == 0));
        // Nobody gathers on the day before.
        assert!(rules.race_morning(20_078.0 * 24.0 + 7.5, 1.0).is_none());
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
