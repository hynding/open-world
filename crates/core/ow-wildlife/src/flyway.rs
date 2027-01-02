//! Birds that fly home of an evening and out again in the morning, high over the town in long
//! loose streams: crows inland to the trees they sleep in, gulls out to the water.
//!
//! Who flies where follows from the place and the clock, so that everyone who looks up sees
//! the same birds.

use crate::{Pigeon, PigeonWings};
use ow_math::{SeededRng, hypot, smoothstep};
use std::f64::consts::{PI, TAU};

/// How far apart the lines are that they fly along, in metres, and how long the stretches of
/// a line are that have a few birds or none.
const LINES_M: f64 = 90.0;
const STRETCH_M: f64 = 120.0;
/// How many birds there are in a stretch.
const BIRDS: (f64, f64) = (2.0, 7.99);
/// How high they fly over the ground, in metres.
const HIGH_M: (f64, f64) = (20.0, 60.0);
/// How far they wander to each side and up and down, in metres, and how long that takes, in
/// seconds.
const WANDERS_M: (f64, f64) = (9.0, 2.6);
const WANDERS_S: (f64, f64) = (11.0, 23.0);
/// How high the sun is, in radians, when the first set off of an evening, when most are on
/// their way, and when the last are home.
const EVENING_RAD: (f64, f64, f64, f64) = (0.26, 0.1, 0.0, -0.09);
/// The share of the stretches with birds then, and how many of those there are of a morning,
/// when they leave by and by.
const MOST_SHARE: f64 = 0.3;
const MORNING: f64 = 0.45;
/// Hardly any fly in rain from this on, in millimetres per hour.
const RAIN_MM_H: f64 = 2.0;
/// How far north one flat map of the lines goes, in radians of latitude: some 130 kilometres.
const MAP_RAD: f64 = 0.02;
/// The mean radius of the Earth, in metres.
const EARTH_M: f64 = 6_371_008.8;

/// A kind of bird that goes to sleep in company.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Homing {
    /// A crow: it sleeps inland.
    Crow,
    /// A gull: it sleeps on the water or the sand.
    Gull,
}

impl Homing {
    /// Both of them.
    pub const ALL: [Self; 2] = [Self::Crow, Self::Gull];

    /// How fast it flies, in metres per second, how often it beats its wings in a second, and
    /// the share of the time it glides instead.
    fn flies(self) -> (f64, f64, f64) {
        match self {
            Self::Crow => (11.0, 3.9, 0.1),
            Self::Gull => (10.0, 2.7, 0.4),
        }
    }

    /// Tells its numbers from those of the other.
    fn seed(self) -> u64 {
        match self {
            Self::Crow => 0x6372_6f77,
            Self::Gull => 0x6775_6c6c,
        }
    }
}

/// A bird on its way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flyer {
    /// What it is.
    pub kind: Homing,
    /// How it is, its place so many metres east, up and north of where one asked from, over
    /// the ground.
    pub bird: Pigeon,
    /// Its own number.
    pub seed: u64,
}

/// The share of the stretches with birds, 0 to 1, when the sun is so high, in radians, and it
/// rains so much, in millimetres per hour.
pub fn flying_home_share(sun_rad: f64, is_evening: bool, rain_mm_h: f64) -> f64 {
    let (first, most, still, last) = EVENING_RAD;
    let share = smoothstep(first, most, sun_rad) * smoothstep(last, still, sun_rad);
    let share = MOST_SHARE * share * smoothstep(RAIN_MM_H, 0.0, rain_mm_h);
    if is_evening { share } else { share * MORNING }
}

/// The birds of a kind on their way within so many metres of a place, a latitude and a
/// longitude in radians, `seconds` into the clock that everyone goes by. They fly toward the
/// compass direction `toward_rad`, and so much of the sky has some as `share` says.
pub fn flyers_near(
    kind: Homing,
    (latitude, longitude): (f64, f64),
    within_m: f64,
    seconds: f64,
    (toward_rad, share): (f64, f64),
) -> Vec<Flyer> {
    if share <= 0.0 {
        return Vec::new();
    }
    let (speed_m_s, beats, glides) = kind.flies();
    let (sin, cos) = toward_rad.sin_cos();
    // Metres east and north on a flat map, and along and across the way they fly.
    // The map narrows to the north by steps, or it would slide under whoever goes north.
    let narrows = ((latitude / MAP_RAD).round() * MAP_RAD).cos();
    let (east_m, north_m) = (longitude * EARTH_M * narrows, latitude * EARTH_M);
    let along_m = east_m * sin + north_m * cos - speed_m_s * seconds;
    let across_m = east_m * cos - north_m * sin;
    let line = (across_m / LINES_M).floor() as i64;
    let stretch = (along_m / STRETCH_M).floor() as i64;
    let lines = (within_m / LINES_M).ceil() as i64 + 1;
    let stretches = (within_m / STRETCH_M).ceil() as i64 + 1;
    let mut all = Vec::new();
    for line in line - lines..=line + lines {
        for stretch in stretch - stretches..=stretch + stretches {
            let mut rng = SeededRng::new(kind.seed())
                .fork(line as u64)
                .fork(stretch as u64);
            if rng.next_f64() >= share {
                continue;
            }
            let high_m = rng.range(HIGH_M.0, HIGH_M.1);
            let (ahead, beside) = (rng.next_f64(), rng.next_f64());
            for number in 0..rng.range(BIRDS.0, BIRDS.1) as u64 {
                let mut own = rng.fork(number);
                let wanders_s = own.range(WANDERS_S.0, WANDERS_S.1);
                let phase = own.range(0.0, TAU);
                let turn = seconds * TAU / wanders_s + phase;
                // They trail one behind another, each a little to a side.
                let along = (stretch as f64 + ahead) * STRETCH_M
                    - along_m
                    - number as f64 * own.range(7.0, 19.0);
                let across = (line as f64 + beside) * LINES_M - across_m
                    + own.range(-14.0, 14.0)
                    + WANDERS_M.0 * turn.sin();
                if hypot(along, across) > within_m {
                    continue;
                }
                let up_m = high_m + own.range(-6.0, 6.0) + WANDERS_M.1 * (turn * 1.7).sin();
                let aside = WANDERS_M.0 * turn.cos() * TAU / wanders_s / speed_m_s;
                let rhythm = (seconds / own.range(3.0, 5.0) + own.next_f64()).fract();
                let wings = if rhythm < glides {
                    0.1
                } else {
                    0.12 + 0.62 * (seconds * beats * TAU + phase).sin()
                };
                all.push(Flyer {
                    kind,
                    bird: Pigeon {
                        at_m: (along * sin + across * cos, up_m, along * cos - across * sin),
                        heading_rad: (toward_rad + aside.atan()).rem_euclid(2.0 * PI),
                        pecks: 0.0,
                        nods: 0.0,
                        wings: PigeonWings::Spread(wings),
                    },
                    seed: own.next_u64(),
                });
            }
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: (f64, f64) = (0.5935, -2.068);

    #[test]
    fn most_go_as_the_sun_sets_and_none_at_noon_or_at_night() {
        let share = |sun_rad| flying_home_share(sun_rad, true, 0.0);
        assert_eq!(share(1.0), 0.0);
        assert_eq!(share(-0.2), 0.0);
        assert!(share(0.05) > 0.25);
        assert!(flying_home_share(0.05, false, 0.0) < share(0.05));
        assert_eq!(flying_home_share(0.05, true, 5.0), 0.0);
    }

    #[test]
    fn a_stream_passes_the_way_it_goes() {
        let at = |seconds| flyers_near(Homing::Crow, HERE, 400.0, seconds, (0.8, 0.3));
        let (now, soon) = (at(1_000.0), at(1_001.0));
        assert!((20..220).contains(&now.len()), "{}", now.len());
        let mut followed = 0;
        for flyer in &now {
            let Some(later) = soon.iter().find(|later| later.seed == flyer.seed) else {
                continue;
            };
            let east = later.bird.at_m.0 - flyer.bird.at_m.0;
            let north = later.bird.at_m.2 - flyer.bird.at_m.2;
            let ahead = east * 0.8_f64.sin() + north * 0.8_f64.cos();
            assert!((ahead - 11.0).abs() < 0.1, "{ahead}");
            followed += 1;
        }
        assert!(followed * 10 > now.len() * 8);
    }

    #[test]
    fn those_side_by_side_see_the_same_birds_in_the_same_places() {
        let other = (HERE.0 + 20.0 / EARTH_M, HERE.1);
        let one = flyers_near(Homing::Gull, HERE, 300.0, 77.0, (4.0, 0.3));
        let two = flyers_near(Homing::Gull, other, 300.0, 77.0, (4.0, 0.3));
        let mut both = 0;
        for flyer in &one {
            if let Some(same) = two.iter().find(|two| two.seed == flyer.seed) {
                both += 1;
                assert!((flyer.bird.at_m.2 - same.bird.at_m.2 - 20.0).abs() < 0.01);
            }
        }
        assert!(both > 0);
    }
}
