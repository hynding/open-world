//! The height of the sea at a place and time.

use ow_math::SeededRng;
use std::f64::consts::TAU;

/// The acceleration of gravity at the surface, in metres per second squared.
pub const GRAVITY_M_S2: f64 = 9.806_65;

/// The time between two high tides, in seconds (12 hours 25 minutes).
const TIDE_PERIOD_SECONDS: f64 = 44_700.0;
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
    /// How far the tide rises above and falls below the mean, in metres.
    pub tide_amplitude_m: f64,
    /// The wave trains.
    pub waves: Vec<Wave>,
}

impl Ocean {
    /// A flat sea at a fixed level with no tide.
    pub fn calm(mean_level_m: f64) -> Self {
        Self {
            mean_level_m,
            tide_amplitude_m: 0.0,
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
            tide_amplitude_m: 0.0,
            waves,
        }
    }

    /// The same sea with a tide of the given size, in metres either side of
    /// the mean.
    pub fn with_tide(mut self, amplitude_m: f64) -> Self {
        self.tide_amplitude_m = amplitude_m.max(0.0);
        self
    }

    /// The height of the surface without waves at a time, in metres.
    pub fn level_m(&self, seconds: f64) -> f64 {
        self.mean_level_m + self.tide_amplitude_m * (TAU * seconds / TIDE_PERIOD_SECONDS).sin()
    }

    /// The height of the surface at a place and time, in metres.
    pub fn height_m(&self, east_m: f64, north_m: f64, seconds: f64) -> f64 {
        let waves: f64 = self
            .waves
            .iter()
            .map(|wave| wave.amplitude_m * wave.angle(east_m, north_m, seconds).sin())
            .sum();
        self.level_m(seconds) + waves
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
        let level_m = self.level_m(seconds);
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
            tide_amplitude_m: 0.0,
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
    fn the_tide_rises_and_falls_about_the_mean() {
        let sea = Ocean::calm(0.0).with_tide(0.8);
        assert!((sea.level_m(TIDE_PERIOD_SECONDS / 4.0) - 0.8).abs() < 1e-9);
        assert!((sea.level_m(TIDE_PERIOD_SECONDS * 0.75) + 0.8).abs() < 1e-9);
        assert!(sea.level_m(TIDE_PERIOD_SECONDS).abs() < 1e-9);
    }
}
