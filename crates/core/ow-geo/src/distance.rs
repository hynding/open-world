//! Distances and bearings over the surface.

use crate::Geodetic;

/// The mean radius of the Earth, in metres, for calculations that treat it as
/// a sphere.
pub const MEAN_RADIUS_M: f64 = 6_371_008.8;

/// The shortest distance over the surface between two positions, in metres,
/// treating the Earth as a sphere. The error is under half a percent.
pub fn great_circle_distance_m(a: Geodetic, b: Geodetic) -> f64 {
    let half_lat = (b.latitude_rad - a.latitude_rad) / 2.0;
    let half_lon = (b.longitude_rad - a.longitude_rad) / 2.0;
    let h = half_lat.sin().powi(2)
        + a.latitude_rad.cos() * b.latitude_rad.cos() * half_lon.sin().powi(2);
    2.0 * MEAN_RADIUS_M * h.sqrt().min(1.0).asin()
}

/// The compass direction to set out in from `a` to reach `b` by the shortest
/// route, in radians clockwise from north, from 0 to 2π.
pub fn initial_bearing_rad(a: Geodetic, b: Geodetic) -> f64 {
    let delta = b.longitude_rad - a.longitude_rad;
    let y = delta.sin() * b.latitude_rad.cos();
    let x = a.latitude_rad.cos() * b.latitude_rad.sin()
        - a.latitude_rad.sin() * b.latitude_rad.cos() * delta.cos();
    y.atan2(x).rem_euclid(std::f64::consts::TAU)
}

/// How far away the horizon is for an eye at a height above a smooth Earth,
/// in metres along the line of sight. Zero at or below the surface.
pub fn horizon_distance_m(height_m: f64) -> f64 {
    if height_m <= 0.0 {
        return 0.0;
    }
    (height_m * (2.0 * MEAN_RADIUS_M + height_m)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quarter_of_the_equator_is_a_quarter_of_the_circumference() {
        let a = Geodetic::from_degrees(0.0, 0.0, 0.0);
        let b = Geodetic::from_degrees(0.0, 90.0, 0.0);
        let expected = std::f64::consts::FRAC_PI_2 * MEAN_RADIUS_M;
        assert!((great_circle_distance_m(a, b) - expected).abs() < 1.0);
    }

    #[test]
    fn santa_monica_to_catalina_is_about_seventy_five_kilometres() {
        let pier = Geodetic::from_degrees(34.0086, -118.4986, 0.0);
        let avalon = Geodetic::from_degrees(33.3428, -118.3282, 0.0);
        let distance = great_circle_distance_m(pier, avalon);
        assert!((70_000.0..80_000.0).contains(&distance), "{distance}");
        let bearing = initial_bearing_rad(pier, avalon).to_degrees();
        assert!((160.0..175.0).contains(&bearing), "{bearing}");
    }

    #[test]
    fn bearings_follow_the_compass() {
        let origin = Geodetic::from_degrees(10.0, 10.0, 0.0);
        let north = Geodetic::from_degrees(11.0, 10.0, 0.0);
        let east = Geodetic::from_degrees(10.0, 11.0, 0.0);
        assert!(initial_bearing_rad(origin, north).to_degrees() < 0.01);
        assert!((initial_bearing_rad(origin, east).to_degrees() - 90.0).abs() < 0.2);
    }

    #[test]
    fn the_horizon_from_eye_height_is_a_few_kilometres() {
        let distance = horizon_distance_m(1.7);
        assert!((4_600.0..4_700.0).contains(&distance), "{distance}");
        assert_eq!(horizon_distance_m(-5.0), 0.0);
    }
}
