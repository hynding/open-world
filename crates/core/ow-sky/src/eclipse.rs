//! When the moon stands before the sun, and the Earth's shadow falls on the moon.

use crate::moon::{EARTH_RADIUS_M, MOON_RADIUS_M, moon};
use crate::sun::{SUN_RADIUS_M, sun_distance_m};
use crate::{WorldTime, sun_direction};
use ow_math::{DVec3, smoothstep};
use std::f64::consts::PI;

/// How much wider the air makes the shadow of the Earth.
const AIR_WIDENS: f64 = 1.02;

/// The share of a round disc that another one covers, from 0 to 1, for their radii
/// and how far apart their middles are, all in radians.
fn covered(disc: f64, other: f64, apart: f64) -> f64 {
    if apart >= disc + other {
        return 0.0;
    }
    if apart <= (disc - other).abs() {
        return (other / disc).powi(2).min(1.0);
    }
    // The two lie over each other as a lens: a piece of each, cut off by the line
    // through where their edges cross.
    let piece = |one: f64, two: f64| {
        let cos = (apart * apart + one * one - two * two) / (2.0 * apart * one);
        one * one * cos.clamp(-1.0, 1.0).acos()
    };
    let crossed = (disc + other - apart)
        * (apart + disc - other)
        * (apart - disc + other)
        * (apart + disc + other);
    let lens = piece(disc, other) + piece(other, disc) - 0.5 * crossed.max(0.0).sqrt();
    (lens / (PI * disc * disc)).clamp(0.0, 1.0)
}

/// The share of the sun's disc that is behind the moon at a moment, from 0 to 1, for
/// an eye in Earth-centred metres.
pub fn sun_covered(time: WorldTime, eye: DVec3) -> f64 {
    let away_m = sun_distance_m(time);
    let to_sun = sun_direction(time) * away_m - eye;
    let to_moon = moon(time).position - eye;
    let apart = to_sun.cross(to_moon).length().atan2(to_sun.dot(to_moon));
    covered(
        (SUN_RADIUS_M / to_sun.length()).asin(),
        (MOON_RADIUS_M / to_moon.length().max(MOON_RADIUS_M)).asin(),
        apart,
    )
}

/// How wide the shadow of the Earth is so many metres behind it: the radius within
/// which no part of the sun is seen, and that within which some of it is hidden, in
/// metres.
fn shadow_m(behind_m: f64, time: WorldTime) -> (f64, f64) {
    let away_m = sun_distance_m(time);
    let earth_m = EARTH_RADIUS_M * AIR_WIDENS;
    (
        earth_m - behind_m * (SUN_RADIUS_M - EARTH_RADIUS_M) / away_m,
        earth_m + behind_m * (SUN_RADIUS_M + EARTH_RADIUS_M) / away_m,
    )
}

/// How dark it is in the shadow of the Earth at a point beyond it, in Earth-centred
/// metres: 0 in full sunlight to 1 where no part of the sun is seen.
pub fn earth_shade(point: DVec3, time: WorldTime) -> f64 {
    let sun = sun_direction(time);
    let behind_m = -point.dot(sun);
    if behind_m <= 0.0 {
        return 0.0;
    }
    let off_m = (point + sun * behind_m).length();
    let (dark_m, dim_m) = shadow_m(behind_m, time);
    1.0 - smoothstep(dark_m, dim_m, off_m)
}

/// The share of the moon's width that is in the full shadow of the Earth at a moment,
/// from 0 to 1.
pub fn moon_in_shadow(time: WorldTime) -> f64 {
    let at = moon(time).position;
    let sun = sun_direction(time);
    let behind_m = -at.dot(sun);
    if behind_m <= 0.0 {
        return 0.0;
    }
    let off_m = (at + sun * behind_m).length();
    let (dark_m, _) = shadow_m(behind_m, time);
    ((dark_m + MOON_RADIUS_M - off_m) / (2.0 * MOON_RADIUS_M)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::Geodetic;

    fn over(latitude_deg: f64, longitude_deg: f64, time: WorldTime) -> f64 {
        let eye = Geodetic::from_degrees(latitude_deg, longitude_deg, 0.0).to_ecef();
        sun_covered(time, eye)
    }

    #[test]
    fn a_disc_covers_what_it_should_of_another() {
        assert_eq!(covered(1.0, 1.0, 2.0), 0.0);
        assert_eq!(covered(1.0, 1.1, 0.05), 1.0);
        assert!((covered(1.0, 0.5, 0.2) - 0.25).abs() < 1.0e-12);
        // Two equal discs, the edge of each through the middle of the other.
        assert!((covered(1.0, 1.0, 1.0) - 0.391).abs() < 0.001);
    }

    #[test]
    fn los_angeles_saw_the_eclipses_it_saw() {
        // The eclipse, and the share of the sun that was covered at most.
        for (time, most) in [
            (WorldTime::from_utc(2017, 8, 21, 17, 21, 0.0), 0.62),
            (WorldTime::from_utc(2024, 4, 8, 18, 12, 0.0), 0.49),
        ] {
            let share = over(34.05, -118.24, time);
            assert!((share - most).abs() < 0.03, "{share} and not {most}");
            for hours in [-2.0, 2.0] {
                assert_eq!(
                    over(34.05, -118.24, time.plus_seconds(hours * 3_600.0)),
                    0.0
                );
            }
        }
    }

    #[test]
    fn it_was_dark_in_dallas_for_four_minutes() {
        let from = WorldTime::from_utc(2024, 4, 8, 18, 38, 0.0);
        let dark: Vec<u32> = (0..600)
            .step_by(5)
            .filter(|s| over(32.78, -96.80, from.plus_seconds(f64::from(*s))) >= 1.0)
            .collect();
        // From 18:40:43 to 18:44:33.
        let (first, last) = (dark[0], dark[dark.len() - 1]);
        assert!(first.abs_diff(163) < 25, "{first}");
        assert!(last.abs_diff(393) < 25, "{last}");
    }

    #[test]
    fn the_shadow_of_the_earth_covered_the_moon_in_march_2025_and_not_in_april() {
        let middle = WorldTime::from_utc(2025, 3, 14, 6, 59, 0.0);
        let shade = |time: WorldTime| earth_shade(moon(time).position, time);
        assert_eq!(shade(middle), 1.0);
        assert_eq!(moon_in_shadow(middle), 1.0);
        // In September 2024 only its edge went in: 8 percent of its width.
        let edge = moon_in_shadow(WorldTime::from_utc(2024, 9, 18, 2, 44, 0.0));
        assert!((edge - 0.08).abs() < 0.02, "{edge}");
        assert_eq!(shade(middle.plus_seconds(4.0 * 3_600.0)), 0.0);
        let next_full = WorldTime::from_utc(2025, 4, 13, 0, 22, 0.0);
        assert_eq!(shade(next_full), 0.0);
        // The edge of the moon came out of the dark at 07:31.
        let far_edge = |time: WorldTime| {
            let at = moon(time).position;
            let sun = sun_direction(time);
            let off = at - sun * at.dot(sun);
            earth_shade(at + off.normalize_or(DVec3::Z) * MOON_RADIUS_M, time)
        };
        assert!(far_edge(middle) >= 1.0);
        assert!(far_edge(middle.plus_seconds(45.0 * 60.0)) < 1.0);
    }
}
