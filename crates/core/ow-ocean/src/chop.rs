//! The small waves the wind makes, too many and too short to be worth
//! floating anything on, but which give the sea its look.

use crate::surface::GRAVITY_M_S2;
use ow_math::SeededRng;
use std::f64::consts::TAU;

/// The crest to crest distance of the longest of the small waves, in metres.
const LONGEST_M: f64 = 32.0;
/// The crest to crest distance of the shortest, in metres.
const SHORTEST_M: f64 = 0.9;
/// How far the small waves run to either side of the wind, in radians.
const SPREAD_RAD: f64 = 1.1;
/// The mean square slope of a sea with no wind.
const STILL_SLOPE_SQUARED: f64 = 0.003;
/// How much each metre per second of wind adds to the mean square slope of
/// the sea, as Cox and Munk measured it from the sun's glitter in 1954.
const SLOPE_SQUARED_PER_M_S: f64 = 0.005_12;

/// The share of the sea white with breaking crests at a wind of 1 m/s, and the power it
/// grows with, as Monahan and O'Muircheartaigh found from photographs in 1980.
const WHITE_AT_1_M_S: f64 = 3.84e-6;
const WHITE_POWER: f64 = 3.41;
/// The most of the sea that is white, as a share: in a storm streaks of foam are blown over
/// more of it, which are not crests.
const WHITE_MOST: f64 = 0.3;

/// One train of small waves on a patch of sea that repeats: a whole number
/// of waves fits across it each way, so that patches laid side by side
/// join without a seam.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ripple {
    /// Whole waves across the patch from west to east.
    pub across_east: i32,
    /// Whole waves across the patch from south to north.
    pub across_north: i32,
    /// The slope of the steepest part of the wave, in metres up for each
    /// metre along.
    pub steepness: f64,
    /// The time from one crest to the next, in seconds.
    pub period_s: f64,
    /// Where in its cycle the wave is at the patch's south-west corner at
    /// time zero, in radians.
    pub phase_rad: f64,
}

/// The mean square slope of the sea under a wind of `wind_m_s` metres per
/// second.
pub fn mean_square_slope(wind_m_s: f64) -> f64 {
    STILL_SLOPE_SQUARED + SLOPE_SQUARED_PER_M_S * wind_m_s.max(0.0)
}

/// The share of the open sea that is white with breaking crests under a wind of `wind_m_s`
/// metres per second: next to nothing in a breeze, 1% at 10 m/s and 10% in a gale.
pub fn white_share(wind_m_s: f64) -> f64 {
    let wind_m_s = if wind_m_s.is_finite() {
        wind_m_s.max(0.0)
    } else {
        0.0
    };
    (WHITE_AT_1_M_S * wind_m_s.powf(WHITE_POWER)).min(WHITE_MOST)
}

/// `count` trains of small waves for a patch of sea `east_m` by `north_m`
/// metres, as a wind of `wind_m_s` metres per second blowing toward
/// `toward_rad`, clockwise from north, makes them. The trains share the
/// slope of the sea evenly and go from long to short. The same seed gives
/// the same waves.
pub fn ripples(
    count: usize,
    (east_m, north_m): (f64, f64),
    wind_m_s: f64,
    toward_rad: f64,
    seed: u64,
) -> Vec<Ripple> {
    let mut rng = SeededRng::new(seed);
    let slope_squared = mean_square_slope(wind_m_s);
    // The mean square of a sine is half its greatest square.
    let steepness = (2.0 * slope_squared / count.max(1) as f64).sqrt();
    let steps = count.saturating_sub(1).max(1) as f64;
    (0..count)
        .map(|index| {
            let length_m = LONGEST_M * (SHORTEST_M / LONGEST_M).powf(index as f64 / steps);
            let toward = toward_rad + rng.range(-SPREAD_RAD, SPREAD_RAD);
            let whole = |across_m: f64, share: f64| (across_m * share / length_m).round() as i32;
            let mut across_east = whole(east_m, toward.sin());
            let across_north = whole(north_m, toward.cos());
            if across_east == 0 && across_north == 0 {
                across_east = 1;
            }
            // The length the rounding left it, and the time a wave of that
            // length takes in deep water.
            let per_m = (f64::from(across_east) / east_m.max(1.0))
                .hypot(f64::from(across_north) / north_m.max(1.0));
            Ripple {
                across_east,
                across_north,
                steepness,
                period_s: (TAU / (GRAVITY_M_S2 * per_m)).sqrt(),
                phase_rad: rng.range(0.0, TAU),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stronger_wind_makes_a_steeper_sea_and_a_seed_repeats_it() {
        let sea = |wind| ripples(8, (500.0, 600.0), wind, 1.2, 3);
        assert_eq!(sea(5.0), sea(5.0));
        let slope_squared = |wind: f64| -> f64 {
            sea(wind)
                .iter()
                .map(|one| one.steepness.powi(2) / 2.0)
                .sum()
        };
        assert!((slope_squared(5.0) - 0.0286).abs() < 1e-9);
        assert!(slope_squared(12.0) > slope_squared(5.0));
    }

    #[test]
    fn a_breeze_whitens_nothing_and_a_gale_a_tenth_of_the_sea() {
        assert_eq!(white_share(0.0), 0.0);
        assert_eq!(white_share(f64::NAN), 0.0);
        assert!(white_share(4.0) < 0.001);
        assert!((white_share(10.0) - 0.01).abs() < 0.002);
        assert!((white_share(20.0) - 0.105).abs() < 0.01);
        assert_eq!(white_share(90.0), WHITE_MOST);
    }

    #[test]
    fn the_waves_go_from_long_to_short_and_the_long_ones_are_slower_to_pass() {
        let sea = ripples(8, (500.0, 600.0), 5.0, 1.2, 3);
        assert_eq!(sea.len(), 8);
        // A 32 m wave passes in 4.5 s and a 0.9 m one in 0.76 s.
        assert!((sea[0].period_s - 4.53).abs() < 0.2, "{sea:?}");
        assert!((sea[7].period_s - 0.76).abs() < 0.02, "{sea:?}");
        assert!(sea.windows(2).all(|two| two[0].period_s > two[1].period_s));
        assert!(ripples(0, (1.0, 1.0), 5.0, 0.0, 1).is_empty());
        assert!(ripples(1, (1.0, 1.0), 5.0, 0.0, 1)[0].period_s.is_finite());
    }
}
