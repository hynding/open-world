//! The height of the sea at a place and time.

use ow_math::SeededRng;
use std::f64::consts::TAU;

/// The acceleration of gravity at the surface, in metres per second squared.
pub const GRAVITY_M_S2: f64 = 9.806_65;

/// How many wave trains a swell is made of.
const SWELL_TRAINS: usize = 5;
/// The longest wave of a swell, as a multiple of its height. Ocean swell is
/// long and low; a 1 m swell has waves around 60 m apart.
const SWELL_LENGTH_PER_HEIGHT: f64 = 60.0;
/// How far the trains of one swell fan out to either side of its direction,
/// in radians.
const SWELL_SPREAD_RAD: f64 = 0.5;

/// One train of waves crossing the sea.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wave {
    /// The compass direction the waves travel toward, in radians clockwise
    /// from north.
    pub toward_rad: f64,
    /// The distance from crest to crest, in metres.
    pub length_m: f64,
    /// The height of a crest above the mean surface, in metres.
    pub amplitude_m: f64,
    /// Where in its cycle the wave is at the map's zero at time zero, in radians.
    pub phase_rad: f64,
}

impl Wave {
    /// Turns per metre along the direction of travel, in radians.
    fn wave_number(&self) -> f64 {
        TAU / self.length_m.max(0.01)
    }

    /// Turns per second, in radians, for a wave in deep water.
    fn frequency(&self) -> f64 {
        (GRAVITY_M_S2 * self.wave_number()).sqrt()
    }

    /// The time from one crest to the next, in seconds.
    pub fn period_s(&self) -> f64 {
        TAU / self.frequency()
    }

    /// Where in its cycle the wave is at a place and time, in radians.
    fn angle(&self, east_m: f64, north_m: f64, seconds: f64) -> f64 {
        let along = east_m * self.toward_rad.sin() + north_m * self.toward_rad.cos();
        self.wave_number() * along - self.frequency() * seconds + self.phase_rad
    }
}

/// The sea: a mean level, a tide and a set of wave trains.
#[derive(Debug, Clone, PartialEq)]
pub struct Ocean {
    /// The mean height of the surface, in metres.
    pub mean_level_m: f64,
    /// How far the tide has the surface over the mean now, in metres: less
    /// than 0 when it is out.
    pub tide_m: f64,
    /// The wave trains.
    pub waves: Vec<Wave>,
}

impl Ocean {
    /// A flat sea at a fixed level with no tide.
    pub fn calm(mean_level_m: f64) -> Self {
        Self {
            mean_level_m,
            tide_m: 0.0,
            waves: Vec::new(),
        }
    }

    /// A sea with a swell travelling toward a compass direction.
    ///
    /// `height_m` is the significant wave height: about the trough-to-crest
    /// height of the larger waves. The same seed gives the same sea.
    pub fn with_swell(mean_level_m: f64, height_m: f64, toward_rad: f64, seed: u64) -> Self {
        let mut rng = SeededRng::new(seed);
        let height_m = height_m.max(0.0);
        let mut waves = Vec::with_capacity(SWELL_TRAINS);
        // Each train is shorter and lower than the last; together their
        // crests add up to about half the significant height.
        let mut share = 0.5;
        let mut length_m = (height_m * SWELL_LENGTH_PER_HEIGHT).max(4.0);
        for _ in 0..SWELL_TRAINS {
            waves.push(Wave {
                toward_rad: toward_rad + rng.range(-SWELL_SPREAD_RAD, SWELL_SPREAD_RAD),
                length_m,
                amplitude_m: height_m * 0.5 * share,
                phase_rad: rng.range(0.0, TAU),
            });
            share *= 0.5;
            length_m *= 0.62;
        }
        Self {
            mean_level_m,
            tide_m: 0.0,
            waves,
        }
    }

    /// The height of the surface without waves, in metres.
    pub fn level_m(&self) -> f64 {
        self.mean_level_m + self.tide_m
    }

    /// The height of the surface at a place and time, in metres.
    pub fn height_m(&self, east_m: f64, north_m: f64, seconds: f64) -> f64 {
        let waves: f64 = self
            .waves
            .iter()
            .map(|wave| wave.amplitude_m * wave.angle(east_m, north_m, seconds).sin())
            .sum();
        self.level_m() + waves
    }

    /// The share of their height the waves keep where the water is
    /// `depth_m` metres deep, 0 to 1.
    fn kept(&self, depth_m: f64) -> f64 {
        let crest_m = self.highest_crest_m();
        if crest_m <= 0.0 {
            return 1.0;
        }
        (crate::room_for_waves_m(depth_m) / crest_m).min(1.0)
    }

    /// The height of the surface at a place and time where the water is
    /// `depth_m` metres deep, in metres. Shallow water holds waves down.
    pub fn height_over_m(&self, east_m: f64, north_m: f64, seconds: f64, depth_m: f64) -> f64 {
        let level_m = self.level_m();
        let waves = self.height_m(east_m, north_m, seconds) - level_m;
        level_m + waves * self.kept(depth_m)
    }

    /// How steeply the surface rises toward the east and toward the north
    /// at a place and time where the water is `depth_m` metres deep, as
    /// metres of height for each metre of distance.
    pub fn slope_over(&self, east_m: f64, north_m: f64, seconds: f64, depth_m: f64) -> (f64, f64) {
        let (east, north) = self.slope(east_m, north_m, seconds);
        let kept = self.kept(depth_m);
        (east * kept, north * kept)
    }

    /// How steeply the surface rises toward the east and toward the north at
    /// a place and time, as metres of height per metre of distance.
    pub fn slope(&self, east_m: f64, north_m: f64, seconds: f64) -> (f64, f64) {
        let mut east = 0.0;
        let mut north = 0.0;
        for wave in &self.waves {
            let rise =
                wave.amplitude_m * wave.wave_number() * wave.angle(east_m, north_m, seconds).cos();
            east += rise * wave.toward_rad.sin();
            north += rise * wave.toward_rad.cos();
        }
        (east, north)
    }

    /// The most the surface can stand above its level at any moment, in metres.
    pub fn highest_crest_m(&self) -> f64 {
        self.waves.iter().map(|wave| wave.amplitude_m.abs()).sum()
    }
}

/// How far from its middle, in radians of a wave, a series stands in for its sine and cosine.
const SERIES_RAD: f64 = 1.6;

/// The sea round one place at one moment, for whoever asks for its height at many points a few
/// metres apart. It costs a fraction of asking [`Ocean::height_m`] for each.
#[derive(Debug, Clone, PartialEq)]
pub struct SeaRound {
    level_m: f64,
    /// For each train its height over the level in the middle, the height a quarter of a wave
    /// on, both in metres, and its turns per metre to the east and to the north, in radians.
    trains: Vec<[f64; 4]>,
}

impl SeaRound {
    /// The height of the surface so many metres east and north of the middle, in metres.
    pub fn height_m(&self, east_m: f64, north_m: f64) -> f64 {
        let waves = self.trains.iter().map(|&[here, on, east, north]| {
            let turn = east * east_m + north * north_m;
            let (sin, cos) = if turn.abs() < SERIES_RAD {
                let t = turn * turn;
                (
                    turn * (1.0 - t / 6.0 * (1.0 - t / 20.0 * (1.0 - t / 42.0))),
                    1.0 - t / 2.0 * (1.0 - t / 12.0 * (1.0 - t / 30.0 * (1.0 - t / 56.0))),
                )
            } else {
                turn.sin_cos()
            };
            here * cos + on * sin
        });
        self.level_m + waves.sum::<f64>()
    }
}

impl Ocean {
    /// The sea round a place at a time.
    pub fn round(&self, east_m: f64, north_m: f64, seconds: f64) -> SeaRound {
        let trains = self.waves.iter().map(|wave| {
            let (sin, cos) = wave.angle(east_m, north_m, seconds).sin_cos();
            let (east, north) = wave.toward_rad.sin_cos();
            let number = wave.wave_number();
            [
                wave.amplitude_m * sin,
                wave.amplitude_m * cos,
                number * east,
                number * north,
            ]
        });
        SeaRound {
            level_m: self.level_m(),
            trains: trains.collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_calm_sea_is_flat() {
        let sea = Ocean::calm(0.4);
        assert_eq!(sea.height_m(10.0, -30.0, 99.0), 0.4);
        assert_eq!(sea.slope(10.0, -30.0, 99.0), (0.0, 0.0));
    }

    #[test]
    fn a_swell_stays_within_its_height_and_repeats_from_its_seed() {
        let sea = Ocean::with_swell(0.0, 1.2, 1.0, 7);
        let again = Ocean::with_swell(0.0, 1.2, 1.0, 7);
        assert_eq!(sea, again);
        assert!(sea.highest_crest_m() < 0.6 + 1e-9);
        let mut highest = f64::MIN;
        for step in 0..2_000 {
            let h = sea.height_m(step as f64 * 3.1, step as f64 * -1.7, step as f64 * 0.37);
            assert!(h.abs() <= sea.highest_crest_m() + 1e-9);
            highest = highest.max(h);
        }
        assert!(highest > 0.2, "the swell never rose: {highest}");
    }

    #[test]
    fn waves_travel_the_way_they_point() {
        // One wave heading east: a crest seen at x now is seen further east later.
        let sea = Ocean {
            mean_level_m: 0.0,
            tide_m: 0.0,
            waves: vec![Wave {
                toward_rad: std::f64::consts::FRAC_PI_2,
                length_m: 50.0,
                amplitude_m: 1.0,
                phase_rad: 0.0,
            }],
        };
        let crest_x = 12.5; // a quarter of a wavelength: sin = 1
        assert!((sea.height_m(crest_x, 0.0, 0.0) - 1.0).abs() < 1e-9);
        let speed = (GRAVITY_M_S2 * 50.0 / TAU).sqrt();
        assert!((sea.height_m(crest_x + speed, 0.0, 1.0) - 1.0).abs() < 1e-6);
        // The surface does not vary along the crest.
        assert!((sea.height_m(crest_x, 400.0, 0.0) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn slope_matches_the_change_in_height() {
        let sea = Ocean::with_swell(0.0, 2.0, 0.3, 11);
        let (e, n) = sea.slope(40.0, 15.0, 5.0);
        let step = 1e-4;
        let de = (sea.height_m(40.0 + step, 15.0, 5.0) - sea.height_m(40.0 - step, 15.0, 5.0))
            / (2.0 * step);
        let dn = (sea.height_m(40.0, 15.0 + step, 5.0) - sea.height_m(40.0, 15.0 - step, 5.0))
            / (2.0 * step);
        assert!((e - de).abs() < 1e-6 && (n - dn).abs() < 1e-6);
    }

    #[test]
    fn the_sea_round_a_place_is_as_high_as_the_sea() {
        let sea = Ocean::with_swell(0.3, 1.4, 0.8, 5);
        let round = sea.round(120.0, -45.0, 33.0);
        for step in 0..200 {
            let (east, north) = (f64::from(step) * 0.17 - 15.0, f64::from(step % 13) - 6.0);
            let (is, so) = (
                round.height_m(east, north),
                sea.height_m(120.0 + east, -45.0 + north, 33.0),
            );
            assert!((is - so).abs() < 3.0e-4, "{is} is not {so}");
        }
    }

    #[test]
    fn the_tide_rises_and_falls_about_the_mean() {
        let mut sea = Ocean::calm(0.5);
        assert_eq!(sea.level_m(), 0.5);
        sea.tide_m = -0.8;
        assert!((sea.level_m() + 0.3).abs() < 1e-9);
        assert!((sea.height_m(3.0, 4.0, 5.0) + 0.3).abs() < 1e-9);
    }
}
