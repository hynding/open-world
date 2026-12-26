//! The larger waves of the sea: those that have height, lift boats and
//! grow with the wind.

use crate::surface::Wave;
use ow_math::SeededRng;
use ow_rules::rule_struct;
use std::f64::consts::TAU;

/// The crest to crest distance of the longest train, in metres.
const LONGEST_M: f64 = 120.0;
/// The crest to crest distance of the shortest, in metres.
const SHORTEST_M: f64 = 48.0;
/// How far the trains fan out to either side of their direction, in
/// radians.
const FAN_RAD: f64 = 0.45;
/// The height of the shortest train as a share of the longest's.
const SHORTEST_SHARE: f64 = 0.45;
/// How high a wave may stand over its level, as a share of the depth of
/// the water it crosses. A higher one would have broken.
const CREST_PER_DEPTH: f64 = 0.5;

rule_struct! {
    /// How high the waves of the open sea are.
    pub struct SeaRules under "sea" {
        /// 1 gives the sea waves with height; 0 keeps it level.
        waves: 1.0,
        /// The height of the swell that arrives from far away whatever the
        /// wind here, trough to crest, in metres. Santa Monica Bay is
        /// sheltered: 0.6 is an ordinary day.
        swell_m: 0.6,
        /// How much height the wind here adds, in metres for each square
        /// metre per second squared of wind: 0.021 is a sea the wind has
        /// blown over for days, and a bay has less room.
        wind_m_s2_per_m: 0.011,
        /// The most the waves may grow to, trough to crest, in metres.
        most_m: 4.0,
        /// How long the sea takes to answer a change of wind, in seconds
        /// of play.
        answers_s: 60.0,
    }
}

impl SeaRules {
    /// The height of the waves, trough to crest, in metres, once the sea
    /// has answered a wind of `wind_m_s` metres per second.
    pub fn height_m(&self, wind_m_s: f64) -> f64 {
        if self.waves < 0.5 {
            return 0.0;
        }
        let wind = if wind_m_s.is_finite() {
            wind_m_s.max(0.0)
        } else {
            0.0
        };
        let raised = self.wind_m_s2_per_m.max(0.0) * wind * wind;
        // Two seas on top of each other add by their energies.
        self.swell_m
            .max(0.0)
            .hypot(raised)
            .min(self.most_m.max(0.0))
    }

    /// The height a moment later of waves that are `now_m` high under a
    /// wind of `wind_m_s` metres per second, after `dt` seconds of play.
    pub fn follow_m(&self, now_m: f64, wind_m_s: f64, dt: f64) -> f64 {
        let to = self.height_m(wind_m_s);
        if self.waves < 0.5 || self.answers_s <= 0.0 {
            return to;
        }
        now_m + (to - now_m) * (1.0 - (-dt.max(0.0) / self.answers_s).exp())
    }
}

/// One train of a swell on a patch of sea that repeats: a whole number of
/// waves fits across it each way, so that patches laid side by side join
/// without a seam.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwellTrain {
    /// Whole waves across the patch from west to east.
    pub across_east: i32,
    /// Whole waves across the patch from south to north.
    pub across_north: i32,
    /// The height of its crests above the level, in metres for each metre
    /// of the sea's wave height.
    pub share: f64,
    /// The same train on a map in metres, with crests as high as `share`.
    pub wave: Wave,
}

/// `count` trains of swell for a patch of sea `east_m` by `north_m`
/// metres, travelling about `toward_rad`, clockwise from north, from long
/// to short. The height of waves is that of their highest third, as
/// sailors judge it. The same seed gives the same swell.
pub fn swell(
    count: usize,
    (east_m, north_m): (f64, f64),
    toward_rad: f64,
    seed: u64,
) -> Vec<SwellTrain> {
    let mut rng = SeededRng::new(seed);
    let (east_m, north_m) = (east_m.max(1.0), north_m.max(1.0));
    let steps = count.saturating_sub(1).max(1) as f64;
    let weight = |index: usize| SHORTEST_SHARE.powf(index as f64 / steps);
    // The height of the highest third is four times the spread of the
    // surface, and the mean square of a sine is half its greatest square.
    let squares: f64 = (0..count).map(|index| weight(index).powi(2)).sum();
    let scale = (2.0 / 16.0 / squares.max(1e-9)).sqrt();
    (0..count)
        .map(|index| {
            let length_m = LONGEST_M * (SHORTEST_M / LONGEST_M).powf(index as f64 / steps);
            let toward = toward_rad + rng.range(-FAN_RAD, FAN_RAD);
            let whole = |across_m: f64, share: f64| (across_m * share / length_m).round() as i32;
            let mut across_east = whole(east_m, toward.sin());
            let across_north = whole(north_m, toward.cos());
            if across_east == 0 && across_north == 0 {
                across_east = 1;
            }
            let (per_east, per_north) = (
                f64::from(across_east) / east_m,
                f64::from(across_north) / north_m,
            );
            let share = weight(index) * scale;
            SwellTrain {
                across_east,
                across_north,
                share,
                wave: Wave {
                    toward_rad: per_east.atan2(per_north),
                    length_m: 1.0 / per_east.hypot(per_north),
                    amplitude_m: share,
                    phase_rad: rng.range(0.0, TAU),
                },
            }
        })
        .collect()
}

/// How high waves may stand over their level where the water is `depth_m`
/// deep, in metres.
pub fn room_for_waves_m(depth_m: f64) -> f64 {
    (depth_m * CREST_PER_DEPTH).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ocean;

    const PATCH: (f64, f64) = (506.0, 611.0);

    fn sea(height_m: f64) -> Ocean {
        let mut sea = Ocean::calm(0.0);
        sea.waves = swell(4, PATCH, 1.2, 9)
            .into_iter()
            .map(|train| Wave {
                amplitude_m: train.share * height_m,
                ..train.wave
            })
            .collect();
        sea
    }

    #[test]
    fn waves_grow_with_the_wind_up_to_a_limit_and_take_their_time() {
        let rules = SeaRules::default();
        assert_eq!(rules.height_m(0.0), rules.swell_m);
        assert!(rules.height_m(5.0) < 0.7);
        assert!((1.2..1.5).contains(&rules.height_m(10.5)));
        assert_eq!(rules.height_m(60.0), rules.most_m);
        assert_eq!(rules.height_m(f64::NAN), rules.swell_m);
        let mut now = rules.height_m(0.0);
        for _ in 0..60 {
            now = rules.follow_m(now, 15.0, 1.0);
        }
        let share = (now - rules.swell_m) / (rules.height_m(15.0) - rules.swell_m);
        assert!((share - 0.632).abs() < 0.01, "{share}");
        let level = SeaRules {
            waves: 0.0,
            ..rules
        };
        assert_eq!(level.follow_m(2.0, 20.0, 0.1), 0.0);
    }

    #[test]
    fn a_swell_has_the_height_asked_for_and_repeats_with_its_patch() {
        let sea = sea(2.0);
        let mut squares = 0.0;
        let mut count = 0.0;
        for step in 0..40_000 {
            let s = f64::from(step);
            let h = sea.height_m(s * 7.3, s * -3.1, s * 0.61);
            squares += h * h;
            count += 1.0;
        }
        let height_m = 4.0 * (squares / count).sqrt();
        assert!((height_m - 2.0).abs() < 0.1, "{height_m}");
        let here = sea.height_m(100.0, 50.0, 3.0);
        let over = sea.height_m(100.0 + PATCH.0 * 3.0, 50.0 - PATCH.1, 3.0);
        assert!((here - over).abs() < 1e-6);
    }

    #[test]
    fn shallow_water_holds_the_waves_down() {
        let sea = sea(3.0);
        assert_eq!(room_for_waves_m(-2.0), 0.0);
        for step in 0..2_000 {
            let s = f64::from(step);
            let (east, north, seconds) = (s * 5.3, s * 2.9, s * 0.37);
            let deep = sea.height_m(east, north, seconds);
            assert_eq!(sea.height_over_m(east, north, seconds, 40.0), deep);
            let shallow = sea.height_over_m(east, north, seconds, 0.8);
            assert!(shallow.abs() <= 0.4 + 1e-9);
            assert!(shallow * deep >= 0.0);
        }
    }

    #[test]
    fn no_trains_make_no_waves() {
        assert!(swell(0, PATCH, 0.0, 1).is_empty());
        assert!(swell(1, (0.0, 0.0), 0.0, 1)[0].wave.length_m.is_finite());
    }
}
