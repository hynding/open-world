//! From the fixed frame of the stars to the turning one of the Earth.

use crate::WorldTime;
use ow_math::DVec3;

/// The Julian day of the epoch the formulas count from: noon on 1 January 2000.
pub(crate) const J2000_JULIAN_DAY: f64 = 2_451_545.0;

/// How far the equinox moves along the ecliptic in a century, in degrees.
const SWINGS_DEG_PER_CENTURY: f64 = 1.397;

/// How many days it is after the epoch.
pub(crate) fn days_since_epoch(time: WorldTime) -> f64 {
    time.julian_day() - J2000_JULIAN_DAY
}

/// How far the Earth has turned: the angle from the equinox to Greenwich at a
/// moment, in radians, from 0 to a full turn.
pub fn greenwich_rad(time: WorldTime) -> f64 {
    (280.460_618_37 + 360.985_647_366_29 * days_since_epoch(time))
        .rem_euclid(360.0)
        .to_radians()
}

/// The unit vector towards a right ascension and a declination, in radians, in
/// the frame that does not turn: X towards the equinox and Z towards the north
/// pole of the sky.
pub fn toward_star(right_ascension_rad: f64, declination_rad: f64) -> DVec3 {
    let (sin, cos) = right_ascension_rad.sin_cos();
    DVec3::new(
        declination_rad.cos() * cos,
        declination_rad.cos() * sin,
        declination_rad.sin(),
    )
}

/// A direction in the frame of the year 2000 that does not turn, such as that of
/// a star, as it is in the Earth-centred, Earth-fixed frame at a moment.
pub fn earth_fixed(direction: DVec3, time: WorldTime) -> DVec3 {
    let days = days_since_epoch(time);
    let along = along_ecliptic(direction, days);
    turned(from_ecliptic(moved_on(along, days), days), time)
}

/// A direction from the equinox of its own date, as it is in the Earth-fixed
/// frame at a moment.
pub(crate) fn turned(direction: DVec3, time: WorldTime) -> DVec3 {
    let (sin, cos) = greenwich_rad(time).sin_cos();
    DVec3::new(
        direction.x * cos + direction.y * sin,
        direction.y * cos - direction.x * sin,
        direction.z,
    )
}

/// A place given along the ecliptic from the equinox of the year 2000, from that
/// of a date: the Earth's axis swings round once in 26,000 years.
pub(crate) fn moved_on(at: DVec3, days: f64) -> DVec3 {
    let (sin, cos) = (SWINGS_DEG_PER_CENTURY * days / 36_525.0)
        .to_radians()
        .sin_cos();
    DVec3::new(at.x * cos - at.y * sin, at.x * sin + at.y * cos, at.z)
}

fn tilt_rad(days: f64) -> f64 {
    (23.439 - 0.000_000_4 * days).to_radians()
}

/// A place in the frame of the sky's equator, along the ecliptic.
fn along_ecliptic(at: DVec3, days: f64) -> DVec3 {
    let (sin, cos) = tilt_rad(days).sin_cos();
    DVec3::new(at.x, at.y * cos + at.z * sin, at.z * cos - at.y * sin)
}

/// A place given along the ecliptic, the plane the Earth goes round the sun in,
/// in the frame of the sky's equator.
pub(crate) fn from_ecliptic(at: DVec3, days: f64) -> DVec3 {
    let (sin, cos) = tilt_rad(days).sin_cos();
    DVec3::new(at.x, at.y * cos - at.z * sin, at.y * sin + at.z * cos)
}
