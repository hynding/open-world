//! The transverse Mercator projection, which survey data and satellite
//! imagery are commonly delivered in (as UTM zones).
//!
//! The series are Krüger's, to third order in the flattening, which is exact
//! to well under a millimetre inside a UTM zone.

use crate::{Geodetic, WGS84_A_M, WGS84_F};

/// The scale factor on the central meridian of every UTM zone.
const UTM_SCALE: f64 = 0.9996;
/// The easting given to the central meridian of every UTM zone, in metres.
const UTM_FALSE_EASTING_M: f64 = 500_000.0;
/// The northing given to the equator in southern UTM zones, in metres.
const UTM_SOUTH_FALSE_NORTHING_M: f64 = 10_000_000.0;
/// The width of a UTM zone, in degrees of longitude.
const UTM_ZONE_WIDTH_DEG: f64 = 6.0;

/// A transverse Mercator projection of the WGS 84 ellipsoid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransverseMercator {
    /// The longitude of the central meridian, in radians.
    pub central_meridian_rad: f64,
    /// The scale factor on the central meridian.
    pub scale: f64,
    /// The easting given to the central meridian, in metres.
    pub false_easting_m: f64,
    /// The northing given to the equator, in metres.
    pub false_northing_m: f64,
}

/// One zone of the Universal Transverse Mercator system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UtmZone {
    /// The zone number, from 1 to 60.
    pub number: u8,
    /// Whether the zone is the northern half.
    pub north: bool,
}

impl UtmZone {
    /// The zone that contains a position.
    pub fn containing(position: Geodetic) -> Self {
        let degrees = position.longitude_deg().rem_euclid(360.0);
        let shifted = (degrees + 180.0).rem_euclid(360.0);
        let number = ((shifted / UTM_ZONE_WIDTH_DEG).floor() as u8).min(59) + 1;
        Self {
            number,
            north: position.latitude_rad >= 0.0,
        }
    }

    /// The projection for this zone. Zone numbers outside 1 to 60 are clamped.
    pub fn projection(&self) -> TransverseMercator {
        let number = f64::from(self.number.clamp(1, 60));
        TransverseMercator {
            central_meridian_rad: (number * UTM_ZONE_WIDTH_DEG - 183.0).to_radians(),
            scale: UTM_SCALE,
            false_easting_m: UTM_FALSE_EASTING_M,
            false_northing_m: if self.north {
                0.0
            } else {
                UTM_SOUTH_FALSE_NORTHING_M
            },
        }
    }
}

/// The third flattening and the constants derived from it.
struct Series {
    /// The radius of the sphere the ellipsoid is mapped to, in metres.
    radius_m: f64,
    alpha: [f64; 3],
    beta: [f64; 3],
    delta: [f64; 3],
    /// 2√n / (1 + n), used by the conformal latitude.
    conformal: f64,
}

impl Series {
    fn wgs84() -> Self {
        let n = WGS84_F / (2.0 - WGS84_F);
        let (n2, n3) = (n * n, n * n * n);
        Self {
            radius_m: WGS84_A_M / (1.0 + n) * (1.0 + n2 / 4.0 + n2 * n2 / 64.0),
            alpha: [
                n / 2.0 - 2.0 * n2 / 3.0 + 5.0 * n3 / 16.0,
                13.0 * n2 / 48.0 - 3.0 * n3 / 5.0,
                61.0 * n3 / 240.0,
            ],
            beta: [
                n / 2.0 - 2.0 * n2 / 3.0 + 37.0 * n3 / 96.0,
                n2 / 48.0 + n3 / 15.0,
                17.0 * n3 / 480.0,
            ],
            delta: [
                2.0 * n - 2.0 * n2 / 3.0 - 2.0 * n3,
                7.0 * n2 / 3.0 - 8.0 * n3 / 5.0,
                56.0 * n3 / 15.0,
            ],
            conformal: 2.0 * n.sqrt() / (1.0 + n),
        }
    }
}

impl TransverseMercator {
    /// Projects a position to (easting, northing) in metres. Height is ignored.
    pub fn forward(&self, position: Geodetic) -> (f64, f64) {
        let series = Series::wgs84();
        let sin_lat = position.latitude_rad.sin();
        let t = (sin_lat.atanh() - series.conformal * (series.conformal * sin_lat).atanh()).sinh();
        let delta = position.longitude_rad - self.central_meridian_rad;
        let xi = t.atan2(delta.cos());
        let eta = (delta.sin() / (1.0 + t * t).sqrt()).atanh();
        let (mut easting, mut northing) = (eta, xi);
        for (index, alpha) in series.alpha.iter().enumerate() {
            let k = 2.0 * (index as f64 + 1.0);
            easting += alpha * (k * xi).cos() * (k * eta).sinh();
            northing += alpha * (k * xi).sin() * (k * eta).cosh();
        }
        let scale = self.scale * series.radius_m;
        (
            self.false_easting_m + scale * easting,
            self.false_northing_m + scale * northing,
        )
    }

    /// Finds the position, on the ellipsoid, of an easting and northing in
    /// metres.
    pub fn inverse(&self, easting_m: f64, northing_m: f64) -> Geodetic {
        let series = Series::wgs84();
        let scale = self.scale * series.radius_m;
        let xi = (northing_m - self.false_northing_m) / scale;
        let eta = (easting_m - self.false_easting_m) / scale;
        let (mut xi_p, mut eta_p) = (xi, eta);
        for (index, beta) in series.beta.iter().enumerate() {
            let k = 2.0 * (index as f64 + 1.0);
            xi_p -= beta * (k * xi).sin() * (k * eta).cosh();
            eta_p -= beta * (k * xi).cos() * (k * eta).sinh();
        }
        let chi = (xi_p.sin() / eta_p.cosh()).clamp(-1.0, 1.0).asin();
        let mut latitude_rad = chi;
        for (index, delta) in series.delta.iter().enumerate() {
            latitude_rad += delta * (2.0 * (index as f64 + 1.0) * chi).sin();
        }
        let longitude_rad = self.central_meridian_rad + eta_p.sinh().atan2(xi_p.cos());
        Geodetic::new(latitude_rad, longitude_rad, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn santa_monica_is_in_zone_eleven_north() {
        let zone = UtmZone::containing(Geodetic::from_degrees(34.0086, -118.4986, 0.0));
        assert_eq!(
            zone,
            UtmZone {
                number: 11,
                north: true
            }
        );
        assert!((zone.projection().central_meridian_rad.to_degrees() + 117.0).abs() < 1.0e-9);
        assert_eq!(
            UtmZone::containing(Geodetic::from_degrees(-33.9, 151.2, 0.0)),
            UtmZone {
                number: 56,
                north: false
            }
        );
        assert_eq!(
            UtmZone::containing(Geodetic::from_degrees(0.0, 180.0, 0.0)).number,
            1
        );
    }

    #[test]
    fn the_central_meridian_maps_to_the_false_easting() {
        let projection = UtmZone {
            number: 11,
            north: true,
        }
        .projection();
        let (easting, northing) = projection.forward(Geodetic::from_degrees(0.0, -117.0, 0.0));
        assert!((easting - 500_000.0).abs() < 1.0e-6);
        assert!(northing.abs() < 1.0e-6);
        // The meridian arc from the equator to 45 degrees is 4 984 944.378 m.
        let (easting, northing) = projection.forward(Geodetic::from_degrees(45.0, -117.0, 0.0));
        assert!((easting - 500_000.0).abs() < 1.0e-6);
        assert!(
            (northing - 4_984_944.378 * 0.9996).abs() < 0.01,
            "{northing}"
        );
    }

    #[test]
    fn projection_round_trips_across_a_zone() {
        let projection = UtmZone {
            number: 11,
            north: true,
        }
        .projection();
        for latitude in [0.5, 20.0, 34.0086, 60.0, 80.0] {
            for longitude in [-120.0, -118.4986, -117.0, -114.5] {
                let start = Geodetic::from_degrees(latitude, longitude, 0.0);
                let (easting, northing) = projection.forward(start);
                let back = projection.inverse(easting, northing);
                assert!(
                    back.to_ecef().distance(start.to_ecef()) < 1.0e-3,
                    "{latitude} {longitude}"
                );
            }
        }
    }

    #[test]
    fn eastings_near_the_pier_are_west_of_the_central_meridian() {
        let projection = UtmZone {
            number: 11,
            north: true,
        }
        .projection();
        let (easting, northing) =
            projection.forward(Geodetic::from_degrees(34.0086, -118.4986, 0.0));
        assert!((361_000.0..362_500.0).contains(&easting), "{easting}");
        assert!((3_763_000.0..3_765_500.0).contains(&northing), "{northing}");
    }
}
