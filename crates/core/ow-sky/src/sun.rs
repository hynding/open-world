//! Where the sun is.
//!
//! The formulas are the low-precision ones from the Astronomical Almanac,
//! good to about a hundredth of a degree between 1950 and 2050, which is far
//! finer than the eye can tell.

use crate::WorldTime;
use crate::frame::{days_since_epoch, toward_star, turned};
use ow_geo::Geodetic;
use ow_math::DVec3;

/// The unit vector from the centre of the Earth towards the sun, in the
/// Earth-centred, Earth-fixed frame, at a moment.
pub fn sun_direction(time: WorldTime) -> DVec3 {
    let days = days_since_epoch(time);
    let mean_longitude = (280.460 + 0.985_647_4 * days).to_radians();
    let mean_anomaly = (357.528 + 0.985_600_3 * days).to_radians();
    let ecliptic_longitude = mean_longitude
        + (1.915 * mean_anomaly.sin() + 0.020 * (2.0 * mean_anomaly).sin()).to_radians();
    let obliquity = (23.439 - 0.000_000_4 * days).to_radians();
    let right_ascension =
        (obliquity.cos() * ecliptic_longitude.sin()).atan2(ecliptic_longitude.cos());
    let declination = (obliquity.sin() * ecliptic_longitude.sin()).asin();
    turned(toward_star(right_ascension, declination), time)
}

/// The radius of the sun, in metres.
pub const SUN_RADIUS_M: f64 = 695_700_000.0;
/// How far off the sun is on average, in metres.
const SUN_AWAY_M: f64 = 149_597_870_700.0;

/// How far the sun is from the middle of the Earth at a moment, in metres.
pub fn sun_distance_m(time: WorldTime) -> f64 {
    let mean_anomaly = (357.528 + 0.985_600_3 * days_since_epoch(time)).to_radians();
    SUN_AWAY_M * (1.000_14 - 0.016_71 * mean_anomaly.cos() - 0.000_14 * (2.0 * mean_anomaly).cos())
}

/// How high the sun is above the horizon at a place and moment, in radians.
/// Negative when the sun is down. Refraction is not included.
pub fn sun_elevation_rad(time: WorldTime, place: Geodetic) -> f64 {
    sun_direction(time).dot(place.up()).clamp(-1.0, 1.0).asin()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn declination_deg(time: WorldTime) -> f64 {
        sun_direction(time).z.asin().to_degrees()
    }

    #[test]
    fn the_sun_is_overhead_at_the_tropics_on_the_solstices() {
        let june = WorldTime::from_utc(2024, 6, 20, 20, 51, 0.0);
        let december = WorldTime::from_utc(2024, 12, 21, 9, 21, 0.0);
        assert!(
            (declination_deg(june) - 23.44).abs() < 0.02,
            "{}",
            declination_deg(june)
        );
        assert!(
            (declination_deg(december) + 23.44).abs() < 0.02,
            "{}",
            declination_deg(december)
        );
    }

    #[test]
    fn the_sun_crosses_the_equator_at_the_equinox() {
        let march = WorldTime::from_utc(2024, 3, 20, 3, 6, 0.0);
        assert!(
            declination_deg(march).abs() < 0.02,
            "{}",
            declination_deg(march)
        );
    }

    #[test]
    fn noon_at_greenwich_is_close_to_twelve() {
        // On 20 March the sun runs about seven and a half minutes late.
        let noon = WorldTime::from_utc(2024, 3, 20, 12, 7, 30.0);
        let direction = sun_direction(noon);
        let longitude = direction.y.atan2(direction.x).to_degrees();
        assert!(longitude.abs() < 0.2, "{longitude}");
        assert!((direction.length() - 1.0).abs() < 1.0e-12);
    }

    #[test]
    fn santa_monica_sees_a_low_winter_sun_and_a_high_summer_one() {
        let pier = Geodetic::from_degrees(34.0086, -118.4986, 0.0);
        // Local solar noon is close to 20:00 UTC in winter.
        let winter =
            sun_elevation_rad(WorldTime::from_utc(2024, 12, 21, 19, 52, 0.0), pier).to_degrees();
        let summer =
            sun_elevation_rad(WorldTime::from_utc(2024, 6, 20, 19, 56, 0.0), pier).to_degrees();
        let night =
            sun_elevation_rad(WorldTime::from_utc(2024, 6, 21, 8, 0, 0.0), pier).to_degrees();
        assert!((winter - 32.55).abs() < 0.3, "{winter}");
        assert!((summer - 79.43).abs() < 0.3, "{summer}");
        assert!(night < -25.0, "{night}");
    }

    #[test]
    fn sunset_at_the_pier_is_in_the_evening() {
        let pier = Geodetic::from_degrees(34.0086, -118.4986, 0.0);
        // Sunset on 1 July 2024 was at 20:08 Pacific Daylight Time, 03:08 UTC.
        let before = sun_elevation_rad(WorldTime::from_utc(2024, 7, 2, 2, 50, 0.0), pier);
        let after = sun_elevation_rad(WorldTime::from_utc(2024, 7, 2, 3, 20, 0.0), pier);
        assert!(before > 0.0 && after < 0.0, "{before} {after}");
    }
}
