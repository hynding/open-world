//! How water carries a body.

use crate::GRAVITY_M_S2;

/// The density of sea water in kilograms per cubic metre.
pub const SEA_WATER_DENSITY_KG_M3: f64 = 1_025.0;

/// The share of an upright body that is under water, 0 to 1.
///
/// `bottom_m` is the height of the body's lowest point, `height_m` how tall
/// it is and `surface_m` the height of the water, all in metres.
pub fn submerged_fraction(bottom_m: f64, height_m: f64, surface_m: f64) -> f64 {
    if height_m <= 0.0 {
        return if surface_m > bottom_m { 1.0 } else { 0.0 };
    }
    ((surface_m - bottom_m) / height_m).clamp(0.0, 1.0)
}

/// The upward acceleration in metres per second squared of a body in water,
/// from its weight and the water it pushes aside.
///
/// `submerged` is the share of the body under water, 0 to 1, and
/// `body_density_kg_m3` its average density. A body lighter than water rises
/// when fully under (a positive result) and settles where the two cancel.
pub fn float_acceleration_m_s2(submerged: f64, body_density_kg_m3: f64) -> f64 {
    if body_density_kg_m3 <= 0.0 {
        return 0.0;
    }
    let lift = SEA_WATER_DENSITY_KG_M3 / body_density_kg_m3 * submerged.clamp(0.0, 1.0);
    GRAVITY_M_S2 * (lift - 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_runs_from_dry_to_under() {
        assert_eq!(submerged_fraction(1.0, 2.0, 0.0), 0.0);
        assert_eq!(submerged_fraction(-1.0, 2.0, 0.0), 0.5);
        assert_eq!(submerged_fraction(-5.0, 2.0, 0.0), 1.0);
        assert_eq!(submerged_fraction(-1.0, 0.0, 0.0), 1.0);
    }

    #[test]
    fn a_body_floats_where_lift_meets_weight() {
        // A person at 985 kg per cubic metre floats with about 96 percent under.
        let level = 985.0 / SEA_WATER_DENSITY_KG_M3;
        assert!(float_acceleration_m_s2(level, 985.0).abs() < 1e-9);
        assert!(float_acceleration_m_s2(1.0, 985.0) > 0.0);
        assert!(float_acceleration_m_s2(0.5, 985.0) < 0.0);
        assert!((float_acceleration_m_s2(0.0, 985.0) + GRAVITY_M_S2).abs() < 1e-9);
        // Steel sinks even fully under.
        assert!(float_acceleration_m_s2(1.0, 7_800.0) < 0.0);
    }
}
