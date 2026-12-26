//! Where the moon is and how much of it is lit.
//!
//! The formulas are the low-precision ones from the Astronomical Almanac, good
//! to about a third of a degree.

use crate::frame::{days_since_epoch, from_ecliptic, turned};
use crate::{WorldTime, sun_direction};
use ow_math::DVec3;

/// The radius of the moon, in metres.
pub const MOON_RADIUS_M: f64 = 1_737_400.0;
/// The radius of the Earth's equator, in metres, that the moon's parallax is
/// given for.
const EARTH_RADIUS_M: f64 = 6_378_137.0;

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

/// Where the moon is and how much of it is lit at a moment.
pub fn moon(time: WorldTime) -> Moon {
    let days = days_since_epoch(time);
    let t = days / 36_525.0;
    let sin = |at: f64, per: f64| (at + per * t).to_radians().sin();
    let cos = |at: f64, per: f64| (at + per * t).to_radians().cos();
    let longitude = (218.32 + 481_267.881 * t + 6.29 * sin(135.0, 477_198.87)
        - 1.27 * sin(259.3, -413_335.36)
        + 0.66 * sin(235.7, 890_534.22)
        + 0.21 * sin(269.9, 954_397.74)
        - 0.19 * sin(357.5, 35_999.05)
        - 0.11 * sin(186.5, 966_404.03))
    .to_radians();
    let latitude = (5.13 * sin(93.3, 483_202.02) + 0.28 * sin(228.2, 960_400.89)
        - 0.28 * sin(318.3, 6_003.15)
        - 0.17 * sin(217.6, -407_332.21))
    .to_radians();
    let parallax = (0.9508
        + 0.0518 * cos(135.0, 477_198.87)
        + 0.0095 * cos(259.3, -413_335.36)
        + 0.0078 * cos(235.7, 890_534.22)
        + 0.0028 * cos(269.9, 954_397.74))
    .to_radians();
    let along = DVec3::new(
        latitude.cos() * longitude.cos(),
        latitude.cos() * longitude.sin(),
        latitude.sin(),
    );
    let toward = turned(from_ecliptic(along, days), time);
    let sun = sun_direction(time);
    Moon {
        position: toward * (EARTH_RADIUS_M / parallax.sin()),
        lit_share: (1.0 - toward.dot(sun)) * 0.5,
        // It goes round the sky eastward and overtakes the sun when it is new.
        is_waxing: sun.cross(toward).z > 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(apart.to_degrees() < 0.35, "{}", apart.to_degrees());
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
