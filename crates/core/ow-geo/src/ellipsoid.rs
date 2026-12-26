//! The WGS 84 ellipsoid and conversion to and from Earth-centred coordinates.

use ow_math::{DVec3, length_2d};

/// The equatorial radius of the WGS 84 ellipsoid, in metres.
pub const WGS84_A_M: f64 = 6_378_137.0;
/// The flattening of the WGS 84 ellipsoid.
pub const WGS84_F: f64 = 1.0 / 298.257_223_563;
/// The polar radius of the WGS 84 ellipsoid, in metres.
pub const WGS84_B_M: f64 = WGS84_A_M * (1.0 - WGS84_F);
/// The square of the first eccentricity of the WGS 84 ellipsoid.
pub const WGS84_E2: f64 = WGS84_F * (2.0 - WGS84_F);

/// How close the latitude iteration must get, in radians (about a hundredth
/// of a millimetre on the ground).
const LATITUDE_TOLERANCE_RAD: f64 = 1.0e-12;
/// The most iterations the latitude solve may take; it converges in three or
/// four for any height near the surface.
const MAX_LATITUDE_ITERATIONS: u32 = 12;

/// A position as latitude, longitude and height above the ellipsoid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geodetic {
    /// Latitude in radians, positive north, from -π/2 to π/2.
    pub latitude_rad: f64,
    /// Longitude in radians, positive east, from -π to π.
    pub longitude_rad: f64,
    /// Height above the ellipsoid in metres.
    pub height_m: f64,
}

impl Geodetic {
    /// A position from radians and metres.
    pub const fn new(latitude_rad: f64, longitude_rad: f64, height_m: f64) -> Self {
        Self {
            latitude_rad,
            longitude_rad,
            height_m,
        }
    }

    /// A position from degrees and metres.
    pub fn from_degrees(latitude_deg: f64, longitude_deg: f64, height_m: f64) -> Self {
        Self::new(
            latitude_deg.to_radians(),
            longitude_deg.to_radians(),
            height_m,
        )
    }

    /// Latitude in degrees.
    pub fn latitude_deg(&self) -> f64 {
        self.latitude_rad.to_degrees()
    }

    /// Longitude in degrees.
    pub fn longitude_deg(&self) -> f64 {
        self.longitude_rad.to_degrees()
    }

    /// The radius of curvature in the prime vertical at a latitude, in metres.
    fn prime_vertical_radius_m(sin_latitude: f64) -> f64 {
        WGS84_A_M / (1.0 - WGS84_E2 * sin_latitude * sin_latitude).sqrt()
    }

    /// The position in Earth-centred, Earth-fixed metres.
    pub fn to_ecef(&self) -> DVec3 {
        let (sin_lat, cos_lat) = self.latitude_rad.sin_cos();
        let (sin_lon, cos_lon) = self.longitude_rad.sin_cos();
        let n = Self::prime_vertical_radius_m(sin_lat);
        DVec3::new(
            (n + self.height_m) * cos_lat * cos_lon,
            (n + self.height_m) * cos_lat * sin_lon,
            (n * (1.0 - WGS84_E2) + self.height_m) * sin_lat,
        )
    }

    /// The latitude, longitude and height of a point given in Earth-centred,
    /// Earth-fixed metres. At the centre of the Earth, where direction has no
    /// meaning, latitude and longitude are zero.
    pub fn from_ecef(ecef: DVec3) -> Self {
        // `f64::hypot` is slow in a browser. Elsewhere it stays, so that worlds
        // go on the same to the last digit as those recorded before.
        let p = if cfg!(target_family = "wasm") {
            length_2d(ecef.x, ecef.y)
        } else {
            ecef.x.hypot(ecef.y)
        };
        let longitude_rad = if p == 0.0 { 0.0 } else { ecef.y.atan2(ecef.x) };
        if p < 1.0e-9 {
            // On the polar axis the iteration below divides by zero.
            let latitude_rad = if ecef.z >= 0.0 {
                std::f64::consts::FRAC_PI_2
            } else {
                -std::f64::consts::FRAC_PI_2
            };
            let height_m = ecef.z.abs() - WGS84_B_M;
            return if ecef.z == 0.0 {
                Self::new(0.0, 0.0, -WGS84_A_M)
            } else {
                Self::new(latitude_rad, longitude_rad, height_m)
            };
        }
        let mut latitude_rad = ecef.z.atan2(p * (1.0 - WGS84_E2));
        for _ in 0..MAX_LATITUDE_ITERATIONS {
            let sin_lat = latitude_rad.sin();
            let n = Self::prime_vertical_radius_m(sin_lat);
            let height_m = p / latitude_rad.cos() - n;
            let next = ecef.z.atan2(p * (1.0 - WGS84_E2 * n / (n + height_m)));
            let change = (next - latitude_rad).abs();
            latitude_rad = next;
            if change < LATITUDE_TOLERANCE_RAD {
                break;
            }
        }
        // Near the poles cos(latitude) is tiny and the height above is poorly
        // conditioned, so use the form that divides by sin(latitude) there.
        let (sin_lat, cos_lat) = latitude_rad.sin_cos();
        let n = Self::prime_vertical_radius_m(sin_lat);
        let height_m = if cos_lat.abs() < 0.1 {
            ecef.z / sin_lat - n * (1.0 - WGS84_E2)
        } else {
            p / cos_lat - n
        };
        Self::new(latitude_rad, longitude_rad, height_m)
    }

    /// The unit vector pointing straight up from the ellipsoid here, in the
    /// Earth-centred frame.
    pub fn up(&self) -> DVec3 {
        let (sin_lat, cos_lat) = self.latitude_rad.sin_cos();
        let (sin_lon, cos_lon) = self.longitude_rad.sin_cos();
        DVec3::new(cos_lat * cos_lon, cos_lat * sin_lon, sin_lat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_points_convert_to_earth_centred_metres() {
        let equator = Geodetic::from_degrees(0.0, 0.0, 0.0).to_ecef();
        assert!(equator.approx_eq(DVec3::new(WGS84_A_M, 0.0, 0.0), 1.0e-6));
        let pole = Geodetic::from_degrees(90.0, 0.0, 0.0).to_ecef();
        assert!(pole.approx_eq(DVec3::new(0.0, 0.0, 6_356_752.314_245), 1.0e-3));
        let east = Geodetic::from_degrees(0.0, 90.0, 100.0).to_ecef();
        assert!(east.approx_eq(DVec3::new(0.0, WGS84_A_M + 100.0, 0.0), 1.0e-6));
    }

    #[test]
    fn conversion_round_trips_everywhere() {
        for latitude in [
            -90.0, -89.999, -60.0, -34.0, 0.0, 0.001, 34.0086, 75.0, 89.9999, 90.0,
        ] {
            for longitude in [-180.0, -118.4986, -1.0, 0.0, 45.0, 179.999] {
                for height in [-11_000.0, 0.0, 8_848.0, 400_000.0, 20_000_000.0] {
                    let start = Geodetic::from_degrees(latitude, longitude, height);
                    let ecef = start.to_ecef();
                    let back = Geodetic::from_ecef(ecef);
                    assert!(
                        back.to_ecef().distance(ecef) < 1.0e-4,
                        "{latitude} {longitude} {height}: {back:?}"
                    );
                    assert!(
                        (back.height_m - height).abs() < 1.0e-3,
                        "{latitude} {longitude} {height}: {back:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn up_is_perpendicular_to_the_surface() {
        let here = Geodetic::from_degrees(34.0086, -118.4986, 0.0);
        let step = 1.0e-6;
        let north = Geodetic::new(here.latitude_rad + step, here.longitude_rad, 0.0).to_ecef()
            - here.to_ecef();
        let east = Geodetic::new(here.latitude_rad, here.longitude_rad + step, 0.0).to_ecef()
            - here.to_ecef();
        let up = here.up();
        assert!((up.length() - 1.0).abs() < 1.0e-12);
        assert!(up.dot(north.normalize_or(DVec3::X)).abs() < 1.0e-6);
        assert!(up.dot(east.normalize_or(DVec3::X)).abs() < 1.0e-6);
    }

    #[test]
    fn the_centre_of_the_earth_does_not_produce_nonsense() {
        let centre = Geodetic::from_ecef(DVec3::ZERO);
        assert!(
            centre.latitude_rad.is_finite()
                && centre.longitude_rad.is_finite()
                && centre.height_m.is_finite()
        );
    }
}
