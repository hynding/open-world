//! Where the moon is and how much of it is lit.
//!
//! The formulas are the larger terms of those in Meeus, "Astronomical Algorithms",
//! chapter 47, good to about a hundredth of a degree: a fiftieth of the moon's width,
//! which is what it takes to have eclipses where they are.

use crate::frame::{days_since_epoch, from_ecliptic, turned};
use crate::{WorldTime, sun_direction};
use ow_math::DVec3;

/// The radius of the moon, in metres.
pub const MOON_RADIUS_M: f64 = 1_737_400.0;
/// The radius of the Earth's equator, in metres.
pub(crate) const EARTH_RADIUS_M: f64 = 6_378_137.0;

/// The moon at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moon {
    /// Where its middle is, in Earth-centred, Earth-fixed metres.
    pub position: DVec3,
    /// The share of its face towards the Earth that is lit, 0 when it is new to
    /// 1 when it is full.
    pub lit_share: f64,
    /// Whether more of it is lit every day.
    pub is_waxing: bool,
}

/// How long the moon takes from new to full, on average, in days.
const HALF_MONTH_DAYS: f64 = 14.765;

impl Moon {
    /// How long ago the moon was last new or full, in days, to within about a
    /// day.
    pub fn days_since_new_or_full(&self) -> f64 {
        // How far round from the sun it is, 0 when new and half a turn when full,
        // or from full on.
        let from_new = (1.0 - 2.0 * self.lit_share).clamp(-1.0, 1.0).acos();
        let round = if self.is_waxing {
            from_new
        } else {
            std::f64::consts::PI - from_new
        };
        round / std::f64::consts::PI * HALF_MONTH_DAYS
    }
}

/// How far the moon is on average, in metres.
const MEAN_DISTANCE_M: f64 = 385_000_560.0;
/// How far the clock of the planets is ahead of that of the turning Earth, in
/// seconds: 69 from 2017 on, and never more than a few seconds off this century.
const CLOCK_AHEAD_S: f64 = 69.0;

/// What pulls the moon along and off its even course: how many times each of the
/// four angles of [`Course`] goes into the angle of a swing, how far that takes the
/// moon along the ecliptic, in millionths of a degree, and how far off, in metres.
const SWINGS_ALONG: [([i32; 4], i32, i32); 35] = [
    ([0, 0, 1, 0], 6_288_774, -20_905_355),
    ([2, 0, -1, 0], 1_274_027, -3_699_111),
    ([2, 0, 0, 0], 658_314, -2_955_968),
    ([0, 0, 2, 0], 213_618, -569_925),
    ([0, 1, 0, 0], -185_116, 48_888),
    ([0, 0, 0, 2], -114_332, -3_149),
    ([2, 0, -2, 0], 58_793, 246_158),
    ([2, -1, -1, 0], 57_066, -152_138),
    ([2, 0, 1, 0], 53_322, -170_733),
    ([2, -1, 0, 0], 45_758, -204_586),
    ([0, 1, -1, 0], -40_923, -129_620),
    ([1, 0, 0, 0], -34_720, 108_743),
    ([0, 1, 1, 0], -30_383, 104_755),
    ([2, 0, 0, -2], 15_327, 10_321),
    ([0, 0, 1, 2], -12_528, 0),
    ([0, 0, 1, -2], 10_980, 79_661),
    ([4, 0, -1, 0], 10_675, -34_782),
    ([0, 0, 3, 0], 10_034, -23_210),
    ([4, 0, -2, 0], 8_548, -21_636),
    ([2, 1, -1, 0], -7_888, 24_208),
    ([2, 1, 0, 0], -6_766, 30_824),
    ([1, 0, -1, 0], -5_163, -8_379),
    ([1, 1, 0, 0], 4_987, -16_675),
    ([2, -1, 1, 0], 4_036, -12_831),
    ([2, 0, 2, 0], 3_994, -10_445),
    ([4, 0, 0, 0], 3_861, -11_650),
    ([2, 0, -3, 0], 3_665, 14_403),
    ([0, 1, -2, 0], -2_689, -7_003),
    ([2, 0, -1, 2], -2_602, 0),
    ([2, -1, -2, 0], 2_390, 10_056),
    ([1, 0, 1, 0], -2_348, 6_322),
    ([2, -2, 0, 0], 2_236, -9_884),
    ([0, 1, 2, 0], -2_120, 5_751),
    ([0, 2, 0, 0], -2_069, 0),
    ([2, -2, -1, 0], 2_048, -4_950),
];

/// The same for how far it takes the moon north, in millionths of a degree.
const SWINGS_NORTH: [([i32; 4], i32); 27] = [
    ([0, 0, 0, 1], 5_128_122),
    ([0, 0, 1, 1], 280_602),
    ([0, 0, 1, -1], 277_693),
    ([2, 0, 0, -1], 173_237),
    ([2, 0, -1, 1], 55_413),
    ([2, 0, -1, -1], 46_271),
    ([2, 0, 0, 1], 32_573),
    ([0, 0, 2, 1], 17_198),
    ([2, 0, 1, -1], 9_266),
    ([0, 0, 2, -1], 8_822),
    ([2, -1, 0, -1], 8_216),
    ([2, 0, -2, -1], 4_324),
    ([2, 0, 1, 1], 4_200),
    ([2, 1, 0, -1], -3_359),
    ([2, -1, -1, 1], 2_463),
    ([2, -1, 0, 1], 2_211),
    ([2, -1, -1, -1], 2_065),
    ([0, 1, -1, -1], -1_870),
    ([4, 0, -1, -1], 1_828),
    ([0, 1, 0, 1], -1_794),
    ([0, 0, 0, 3], -1_749),
    ([0, 1, -1, 1], -1_565),
    ([1, 0, 0, 1], -1_491),
    ([0, 1, 1, 1], -1_475),
    ([0, 1, 1, -1], -1_410),
    ([0, 1, 0, -1], -1_344),
    ([1, 0, 0, -1], -1_335),
];

/// The angles the moon's course is made of, in radians.
struct Course {
    /// How far from the sun the moon is, how far round its own path the Earth is,
    /// how far round its the moon is, and how far from where its path rises through
    /// the ecliptic.
    angles: [f64; 4],
    /// How much a swing with the Earth's path in it has shrunk since 2000.
    shrinks: f64,
}

impl Course {
    /// At a number of centuries after the epoch.
    fn at(t: f64) -> Self {
        Self {
            angles: [
                297.850_192_1 + 445_267.111_403_4 * t,
                357.529_109_2 + 35_999.050_290_9 * t,
                134.963_396_4 + 477_198.867_505_5 * t,
                93.272_095_0 + 483_202.017_523_3 * t,
            ]
            .map(f64::to_radians),
            shrinks: 1.0 - 0.002_516 * t,
        }
    }

    /// The angle of a swing, in radians, and what it is made smaller by.
    fn swing(&self, times: [i32; 4]) -> (f64, f64) {
        let angle = times
            .iter()
            .zip(self.angles)
            .map(|(times, angle)| f64::from(*times) * angle)
            .sum();
        (angle, self.shrinks.powi(times[1].abs()))
    }
}

/// Where the moon is and how much of it is lit at a moment.
pub fn moon(time: WorldTime) -> Moon {
    let days = days_since_epoch(time.plus_seconds(CLOCK_AHEAD_S));
    let t = days / 36_525.0;
    let course = Course::at(t);
    let mean = 218.316_447_7 + 481_267.881_234_21 * t;
    let rises = mean.to_radians() - course.angles[3];
    let (mut along, mut distance_m) = (0.0, MEAN_DISTANCE_M);
    for (times, longitude, away_m) in SWINGS_ALONG {
        let (angle, shrinks) = course.swing(times);
        along += f64::from(longitude) * shrinks * angle.sin();
        distance_m += f64::from(away_m) * shrinks * angle.cos();
    }
    // What Venus and the flattening of the Earth add.
    along += 3_958.0 * (119.75 + 131.849 * t).to_radians().sin() + 1_962.0 * rises.sin();
    let mut north = -2_235.0 * mean.to_radians().sin();
    for (times, latitude) in SWINGS_NORTH {
        let (angle, shrinks) = course.swing(times);
        north += f64::from(latitude) * shrinks * angle.sin();
    }
    let longitude = (mean + along * 1.0e-6).to_radians();
    let latitude = (north * 1.0e-6).to_radians();
    let along = DVec3::new(
        latitude.cos() * longitude.cos(),
        latitude.cos() * longitude.sin(),
        latitude.sin(),
    );
    let toward = turned(from_ecliptic(along, days), time);
    let sun = sun_direction(time);
    Moon {
        position: toward * distance_m,
        lit_share: (1.0 - toward.dot(sun)) * 0.5,
        // It goes round the sky eastward and overtakes the sun when it is new.
        is_waxing: sun.cross(toward).z > 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_where_the_worked_example_has_it() {
        // Midnight on 12 April 1992, by the clock of the planets.
        let time = WorldTime::from_utc(1992, 4, 12, 0, 0, 0.0).plus_seconds(-CLOCK_AHEAD_S);
        let away_km = moon(time).position.length() / 1_000.0;
        assert!((away_km - 368_409.7).abs() < 40.0, "{away_km}");
        let north_deg = (moon(time).position.z / 1_000.0 / away_km)
            .asin()
            .to_degrees();
        assert!((north_deg - 13.768).abs() < 0.01, "{north_deg}");
    }

    #[test]
    fn it_is_new_and_full_when_it_was() {
        let new = moon(WorldTime::from_utc(2024, 9, 3, 1, 55, 0.0));
        assert!(new.lit_share < 0.01, "{new:?}");
        let full = moon(WorldTime::from_utc(2024, 9, 18, 2, 34, 0.0));
        assert!(full.lit_share > 0.99, "{full:?}");
        let first_quarter = moon(WorldTime::from_utc(2024, 9, 11, 6, 6, 0.0));
        assert!((first_quarter.lit_share - 0.5).abs() < 0.02);
        assert!(first_quarter.is_waxing);
        let last_quarter = moon(WorldTime::from_utc(2024, 9, 24, 18, 50, 0.0));
        assert!((last_quarter.lit_share - 0.5).abs() < 0.02);
        assert!(!last_quarter.is_waxing);
    }

    #[test]
    fn it_says_how_long_ago_it_was_new_or_full() {
        for (day, hour, since) in [(5, 14, 2.5), (11, 6, 8.2), (20, 14, 2.5), (24, 19, 6.7)] {
            let days =
                moon(WorldTime::from_utc(2024, 9, day, hour, 0, 0.0)).days_since_new_or_full();
            assert!(
                (days - since).abs() < 1.0,
                "{days} not {since} on the {day}th"
            );
        }
    }

    #[test]
    fn it_covered_the_sun_over_mexico_in_april_2024() {
        let time = WorldTime::from_utc(2024, 4, 8, 18, 17, 0.0);
        // Where the eclipse was longest.
        let eye = ow_geo::Geodetic::from_degrees(25.3, -104.1, 0.0).to_ecef();
        let toward = (moon(time).position - eye).normalize_or(DVec3::Z);
        let apart = toward.dot(sun_direction(time)).clamp(-1.0, 1.0).acos();
        assert!(apart.to_degrees() < 0.02, "{}", apart.to_degrees());
    }

    #[test]
    fn its_distance_is_between_its_nearest_and_its_farthest() {
        for day in 0..60 {
            let time =
                WorldTime::from_utc(2024, 1, 1, 0, 0, 0.0).plus_seconds(43_200.0 * f64::from(day));
            let away_km = moon(time).position.length() / 1_000.0;
            assert!((355_000.0..408_000.0).contains(&away_km), "{away_km}");
        }
    }
}
