//! The coordinate systems that maps and surveys are handed over in, by the
//! numbers they have in the EPSG register.
//!
//! Datums made for one continent (NAD 83, ETRS 89, JGD 2011) are taken to be
//! WGS 84. They lie within about two metres of it.

use crate::{Geodetic, TransverseMercator, UtmZone, WGS84_A_M, WGS84_E2};
use std::f64::consts::FRAC_PI_4;

/// The length of a foot of the United States survey, in metres.
const SURVEY_FOOT_M: f64 = 1200.0 / 3937.0;

/// How places are written in a survey.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Plane {
    /// As longitude and latitude in degrees.
    Degrees,
    /// On a transverse Mercator projection.
    Transverse(TransverseMercator),
    /// On Lambert's conic projection.
    Conic(Conic),
    /// On the Mercator projection of a ball that maps on the web have.
    Web,
}

/// Lambert's conformal conic projection, as the western states of the United
/// States use it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Conic {
    /// How quickly the meridians close on each other.
    n: f64,
    /// The distance from the tip of the cone is this times a power of the
    /// conformal latitude, in metres.
    f_m: f64,
    /// The distance from the tip to the origin, in metres.
    rho0_m: f64,
    middle_rad: f64,
    false_easting_m: f64,
    false_northing_m: f64,
}

/// The tangent that the conformal latitude is worked out with.
fn conformal(latitude_rad: f64) -> f64 {
    let e = WGS84_E2.sqrt();
    let sine = e * latitude_rad.sin();
    (FRAC_PI_4 - latitude_rad * 0.5).tan() / ((1.0 - sine) / (1.0 + sine)).powf(e * 0.5)
}

impl Conic {
    /// From the latitudes of its origin and its two parallels and the
    /// longitude of its middle, in degrees, and the numbers given to the
    /// origin, in metres.
    fn new(
        origin_deg: f64,
        parallels_deg: [f64; 2],
        middle_deg: f64,
        (false_easting_m, false_northing_m): (f64, f64),
    ) -> Self {
        let [first, second] = parallels_deg.map(f64::to_radians);
        let m = |at: f64| at.cos() / (1.0 - WGS84_E2 * at.sin().powi(2)).sqrt();
        let n = (m(first).ln() - m(second).ln()) / (conformal(first).ln() - conformal(second).ln());
        let f_m = WGS84_A_M * m(first) / (n * conformal(first).powf(n));
        Self {
            n,
            f_m,
            rho0_m: f_m * conformal(origin_deg.to_radians()).powf(n),
            middle_rad: middle_deg.to_radians(),
            false_easting_m,
            false_northing_m,
        }
    }

    fn inverse(&self, easting_m: f64, northing_m: f64) -> Geodetic {
        let x = easting_m - self.false_easting_m;
        let y = self.rho0_m - (northing_m - self.false_northing_m);
        let rho = x.hypot(y) * self.n.signum();
        let t = (rho / self.f_m).powf(1.0 / self.n);
        let mut latitude_rad = 2.0 * (FRAC_PI_4 - t.atan());
        // Each step is some 150 times nearer than the one before.
        for _ in 0..6 {
            let e = WGS84_E2.sqrt();
            let sine = e * latitude_rad.sin();
            let bent = ((1.0 - sine) / (1.0 + sine)).powf(e * 0.5);
            latitude_rad = 2.0 * (FRAC_PI_4 - (t * bent).atan());
        }
        Geodetic {
            latitude_rad,
            longitude_rad: self.middle_rad + (x / y).atan() / self.n,
            height_m: 0.0,
        }
    }
}

/// A coordinate system of a survey.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Survey {
    plane: Plane,
    /// How long its unit is, in metres, across and up.
    unit_m: f64,
}

impl Survey {
    /// The system with a number in the EPSG register, if it is one of those
    /// known here: WGS 84 and what is as good as it in degrees, UTM, the web's
    /// Mercator and the two zones of California's state plane that the south
    /// of it lies in.
    pub fn of_epsg(code: u32) -> Option<Self> {
        let utm = |number: u32, north: bool| {
            let zone = UtmZone {
                number: u8::try_from(number).ok()?,
                north,
            };
            Some((Plane::Transverse(zone.projection()), 1.0))
        };
        let california = |zone: u8, unit_m: f64| {
            let conic = if zone == 5 {
                let parallels = [34.0 + 2.0 / 60.0, 35.0 + 28.0 / 60.0];
                Conic::new(33.5, parallels, -118.0, (2_000_000.0, 500_000.0))
            } else {
                let parallels = [32.0 + 47.0 / 60.0, 33.0 + 53.0 / 60.0];
                let origin = 32.0 + 10.0 / 60.0;
                Conic::new(origin, parallels, -116.25, (2_000_000.0, 500_000.0))
            };
            Some((Plane::Conic(conic), unit_m))
        };
        let (plane, unit_m) = match code {
            // WGS 84, NAD 83 and its realisation of 2011, ETRS 89 and JGD 2011.
            4326 | 4979 | 4269 | 4258 | 4937 | 6318 | 6319 | 6668 | 6697 => {
                Some((Plane::Degrees, 1.0))
            }
            3857 => Some((Plane::Web, 1.0)),
            32601..=32660 => utm(code - 32600, true),
            32701..=32760 => utm(code - 32700, false),
            25828..=25838 => utm(code - 25800, true),
            26901..=26923 => utm(code - 26900, true),
            6330..=6348 => utm(code - 6329, true),
            // ETRS 89 and a height over the sea.
            5554..=5556 => utm(code - 5523, true),
            26945 | 6423 => california(5, 1.0),
            2229 | 6424 => california(5, SURVEY_FOOT_M),
            26946 | 6425 => california(6, 1.0),
            2230 | 6426 => california(6, SURVEY_FOOT_M),
            _ => None,
        }?;
        Some(Self { plane, unit_m })
    }

    /// Whether it is written in degrees. The register then has the latitude
    /// first, and many files the longitude.
    pub fn is_in_degrees(&self) -> bool {
        self.plane == Plane::Degrees
    }

    /// How long a unit of its heights is, in metres.
    pub fn unit_m(&self) -> f64 {
        self.unit_m
    }

    /// Where a place is: `east` and `north` are its easting and northing in
    /// the units of the survey, or its longitude and latitude in degrees, and
    /// `up` is its height in the units of the survey.
    pub fn place(&self, east: f64, north: f64, up: f64) -> Geodetic {
        let (east_m, north_m) = (east * self.unit_m, north * self.unit_m);
        let on_ground = match self.plane {
            Plane::Degrees => Geodetic::from_degrees(north, east, 0.0),
            Plane::Transverse(projection) => projection.inverse(east_m, north_m),
            Plane::Conic(conic) => conic.inverse(east_m, north_m),
            Plane::Web => Geodetic {
                latitude_rad: (north_m / WGS84_A_M).sinh().atan(),
                longitude_rad: east_m / WGS84_A_M,
                height_m: 0.0,
            },
        };
        Geodetic {
            height_m: up * self.unit_m,
            ..on_ground
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surveys_agree_with_proj() {
        // From PROJ 9, for WGS 84.
        for (code, at, place) in [
            (2229, (6410951.917, 1826175.820), (34.0094, -118.4973)),
            (6423, (1954062.052, 556619.503), (34.0094, -118.4973)),
            (26946, (1920567.949, 592742.444), (33.0, -117.1)),
            (25832, (533941.424, 5816769.501), (52.5, 9.5)),
            (3857, (-13191059.096, 4030064.286), (34.0094, -118.4973)),
            (6340, (361736.884, 3764208.854), (34.0094, -118.4973)),
            (5556, (391440.032, 5820079.667), (52.52, 13.4)),
        ] {
            let survey = Survey::of_epsg(code).unwrap();
            let found = survey.place(at.0, at.1, 0.0);
            let off_deg: (f64, f64) = (
                found.latitude_deg() - place.0,
                found.longitude_deg() - place.1,
            );
            // A millionth of a degree is a tenth of a metre.
            assert!(
                off_deg.0.abs() < 2e-6 && off_deg.1.abs() < 2e-6,
                "{code}: {off_deg:?}"
            );
        }
        assert_eq!(Survey::of_epsg(28992), None);
        assert_eq!(Survey::of_epsg(0), None);
        let feet = Survey::of_epsg(2229).unwrap();
        assert!((feet.place(6.4e6, 1.8e6, 100.0).height_m - 30.48).abs() < 1e-3);
    }

    #[test]
    fn places_that_are_nowhere_do_not_stop_anything() {
        for code in [4326, 3857, 2229, 32611] {
            let survey = Survey::of_epsg(code).unwrap();
            for bad in [f64::NAN, f64::INFINITY, -1e300, 1e12] {
                let _ = survey.place(bad, bad, bad);
            }
        }
    }
}
