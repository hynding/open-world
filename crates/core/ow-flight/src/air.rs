//! The air itself.

use ow_math::DVec3;

/// The pull of gravity in metres per second squared.
pub const GRAVITY_M_S2: f64 = 9.806_65;
/// The density of air at sea level in kilograms per cubic metre.
const SEA_LEVEL_DENSITY_KG_M3: f64 = 1.225;
/// The height over which the air thins by a factor of e, in metres.
const SCALE_HEIGHT_M: f64 = 8_500.0;
/// The greatest height the thinning is worked out for, in metres.
const TOP_M: f64 = 40_000.0;

/// The density of the air at a height above sea level, in kilograms per
/// cubic metre. It thins by about a tenth for each kilometre climbed.
pub fn air_density_kg_m3(height_m: f64) -> f64 {
    let height = if height_m.is_finite() {
        height_m.clamp(-500.0, TOP_M)
    } else {
        0.0
    };
    SEA_LEVEL_DENSITY_KG_M3 * (-height / SCALE_HEIGHT_M).exp()
}

/// The compass heading a velocity points along, in radians clockwise from
/// north, or `None` when it has almost no sideways part.
pub fn heading_of(velocity: DVec3) -> Option<f64> {
    (velocity.x.hypot(velocity.z) > 0.5).then(|| velocity.x.atan2(-velocity.z))
}

/// The unit vector along a compass heading: north is -Z, east is +X.
pub(crate) fn ahead(heading_rad: f64) -> DVec3 {
    DVec3::new(heading_rad.sin(), 0.0, -heading_rad.cos())
}

/// The unit vector to the right of a compass heading.
pub(crate) fn right_of(heading_rad: f64) -> DVec3 {
    DVec3::new(heading_rad.cos(), 0.0, heading_rad.sin())
}

/// A control value pulled into a range; anything not a number is zero.
pub(crate) fn control(value: f64, low: f64, high: f64) -> f64 {
    if value.is_finite() {
        value.clamp(low, high)
    } else {
        0.0
    }
}

/// The longest step the models integrate in one go, in seconds. Longer
/// frames are cut into steps of at most this.
pub(crate) const MAX_STEP_S: f64 = 1.0 / 120.0;

/// Cuts a frame into equal steps no longer than [`MAX_STEP_S`]: how many,
/// and how long each is. A frame that is not a positive time has no steps.
pub(crate) fn substeps(dt_seconds: f64) -> (u32, f64) {
    if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
        return (0, 0.0);
    }
    let count = (dt_seconds / MAX_STEP_S).ceil().clamp(1.0, 240.0);
    (count as u32, dt_seconds / count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_air_thins_with_height() {
        assert!((air_density_kg_m3(0.0) - 1.225).abs() < 1e-9);
        let at_3_km = air_density_kg_m3(3_000.0);
        assert!((0.82..0.92).contains(&at_3_km), "{at_3_km}");
        assert!(air_density_kg_m3(f64::NAN) > 1.0);
    }

    #[test]
    fn headings_run_clockwise_from_north() {
        assert!(ahead(0.0).approx_eq(DVec3::new(0.0, 0.0, -1.0), 1e-12));
        assert!(right_of(0.0).approx_eq(DVec3::X, 1e-12));
        let east = heading_of(DVec3::new(10.0, -3.0, 0.0)).unwrap();
        assert!((east - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        assert_eq!(heading_of(DVec3::new(0.0, -50.0, 0.1)), None);
    }

    #[test]
    fn frames_are_cut_into_short_steps() {
        assert_eq!(substeps(0.0).0, 0);
        assert_eq!(substeps(f64::NAN).0, 0);
        let (count, each) = substeps(1.0 / 60.0);
        assert_eq!(count, 2);
        assert!((each * 2.0 - 1.0 / 60.0).abs() < 1e-12);
    }
}
