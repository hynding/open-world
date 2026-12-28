//! Laps of a running track: how fast those run who train there, and a clock for whoever runs
//! round it.

use ow_math::SeededRng;
use ow_rules::rule_struct;

/// How much of a lap has to be run for it to count, for corners can be cut a little.
const WHOLE_LAP: f64 = 0.93;
/// The least of a lap that is run against the way before the clock stops.
const TURNED_BACK: f64 = 0.04;

rule_struct! {
    /// The people who run laps on the tracks of the map.
    pub struct LapRules under "laps" {
        /// 1 has people running and times laps; 0 leaves the tracks empty.
        enabled: 1.0,
        /// The share of the tracks where people run at any time of the day.
        in_use_share: 0.75,
        /// The most people who run on one track.
        most: 6.0,
        /// How fast the slowest of them runs, in metres per second.
        slow_m_s: 2.5,
        /// How fast the fastest of them runs, in metres per second.
        fast_m_s: 4.2,
        /// How wide a lane is, in metres.
        lane_m: 1.22,
        /// How far beside the track somebody may be and still be timed, in metres.
        beside_m: 3.0,
    }
}

/// Someone who runs laps for a while.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Runner {
    /// How far round they are at time 0, as a share of a lap.
    pub starts_at: f64,
    /// How fast they run, in metres per second.
    pub speed_m_s: f64,
    /// Which lane they keep to, 0 for the innermost.
    pub lane: u32,
}

impl LapRules {
    /// Who runs on a track with so many lanes, by a number that belongs to the track and the
    /// time of day. The slower ones keep to the outer lanes.
    pub fn runners(&self, seed: u64, lanes: u32) -> Vec<Runner> {
        let mut rng = SeededRng::new(seed);
        if self.enabled < 0.5 || rng.next_f64() >= self.in_use_share {
            return Vec::new();
        }
        let most = self.most.max(1.0) as usize;
        let many = 1 + rng.index(most);
        (0..many)
            .map(|_| {
                let pace = rng.next_f64();
                let lane = ((1.0 - pace) * f64::from(lanes.max(1))) as u32;
                Runner {
                    starts_at: rng.next_f64(),
                    speed_m_s: self.slow_m_s + (self.fast_m_s - self.slow_m_s) * pace,
                    lane: lane.min(lanes.saturating_sub(1)),
                }
            })
            .collect()
    }
}

impl Runner {
    /// How far round they are at a time in seconds on a lap of so many metres, from 0 to 1.
    pub fn round_at(&self, seconds: f64, lap_m: f64) -> f64 {
        (self.starts_at + seconds * self.speed_m_s / lap_m.max(1.0)).rem_euclid(1.0)
    }
}

/// What the clock of somebody on a track says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LapNews {
    /// They have crossed the line and the clock runs.
    Started,
    /// They have been round, in so many seconds, and the clock runs again from 0.
    Lap {
        /// How long it took, in seconds.
        seconds: f64,
        /// Whether it is their best on this track so far.
        is_best: bool,
    },
}

/// The clock of somebody on a track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LapClock {
    round: f64,
    /// How long they have run since the line and how far, as a share of a lap.
    running: Option<(f64, f64)>,
    best_s: Option<f64>,
}

impl LapClock {
    /// A clock for somebody who comes onto the track so far round it, from 0 to 1.
    pub fn new(round: f64) -> Self {
        Self {
            round,
            running: None,
            best_s: None,
        }
    }

    /// How long they have run since they crossed the line, in seconds, if the clock runs.
    pub fn seconds(&self) -> Option<f64> {
        self.running.map(|(seconds, _)| seconds)
    }

    /// Their best lap, in seconds.
    pub fn best_s(&self) -> Option<f64> {
        self.best_s
    }

    /// Tells the clock how far round they are after another `dt` seconds.
    pub fn step(&mut self, round: f64, dt: f64) -> Option<LapNews> {
        // The end of a lap is the beginning of the next.
        let round = round.rem_euclid(1.0);
        let went = (round - self.round + 0.5).rem_euclid(1.0) - 0.5;
        // Over the line the right way, where the share begins again.
        let is_over = went > 0.0 && round < self.round;
        self.round = round;
        if let Some((seconds, far)) = &mut self.running {
            *seconds += dt;
            *far += went;
            if *far < -TURNED_BACK {
                self.running = None;
            }
        }
        if !is_over {
            return None;
        }
        let lap = self.running.filter(|(_, far)| *far >= WHOLE_LAP);
        self.running = Some((0.0, 0.0));
        let Some((seconds, _)) = lap else {
            return Some(LapNews::Started);
        };
        let is_best = self.best_s.is_none_or(|best_s| seconds < best_s);
        if is_best {
            self.best_s = Some(seconds);
        }
        Some(LapNews::Lap { seconds, is_best })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lap_is_timed_from_line_to_line_and_only_when_whole() {
        let mut clock = LapClock::new(0.9);
        let mut news = Vec::new();
        for step in 1..=230 {
            let round = (0.9 + f64::from(step) * 0.01) % 1.0;
            news.extend(clock.step(round, 1.0));
        }
        assert_eq!(news[0], LapNews::Started);
        assert!(
            matches!(news[1], LapNews::Lap { seconds, is_best: true } if (seconds - 100.0).abs() < 2.0),
            "{news:?}"
        );
        // Back over the line and forward again is no lap.
        let mut clock = LapClock::new(0.98);
        assert_eq!(clock.step(0.01, 1.0), Some(LapNews::Started));
        assert_eq!(clock.step(0.95, 1.0), None);
        assert_eq!(clock.seconds(), None);
        assert_eq!(clock.step(0.01, 1.0), Some(LapNews::Started));
        assert_eq!(clock.best_s(), None);
        // To stop on the line itself is to be over it.
        let mut clock = LapClock::new(0.98);
        assert_eq!(clock.step(1.0, 1.0), Some(LapNews::Started));
        assert_eq!(clock.step(0.0, 1.0), None);
    }

    #[test]
    fn runners_keep_to_the_lanes_there_are_and_go_round() {
        let rules = LapRules {
            in_use_share: 1.0,
            ..LapRules::default()
        };
        for seed in 0..40 {
            let runners = rules.runners(seed, 6);
            assert!((1..=6).contains(&runners.len()));
            for runner in runners {
                assert!(runner.lane < 6);
                assert!(runner.speed_m_s >= rules.slow_m_s && runner.speed_m_s <= rules.fast_m_s);
                let went = runner.round_at(10.0, 400.0) - runner.round_at(0.0, 400.0);
                let went = went.rem_euclid(1.0) * 400.0;
                assert!((went - runner.speed_m_s * 10.0).abs() < 1e-6);
            }
        }
        let none = LapRules {
            enabled: 0.0,
            ..rules
        };
        assert!(none.runners(1, 6).is_empty());
    }
}
