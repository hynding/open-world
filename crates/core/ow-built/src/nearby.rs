//! A quick first look at what is on the map: whether it can be near a place at all.

use crate::tile::GeoPoint;
use ow_geo::{GeoRect, Geodetic};

/// How much wider than asked is looked, so that nothing near is missed for the shape of the
/// Earth: a share of the distance, and some metres.
const WIDER: (f64, f64) = (1.02, 0.1);

/// The square on the map around a place. To see whether points of a tile are in it takes a few
/// comparisons, where it takes much longer to find out how far off they are in metres. What is
/// not in it is farther off than was asked, and what is in it may be too.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nearby {
    least: GeoPoint,
    most: GeoPoint,
}

impl Nearby {
    /// What may be within so many metres of a place.
    pub fn new(at: Geodetic, within_m: f64) -> Self {
        let square = GeoRect::around(at, within_m.max(0.0) * WIDER.0 + WIDER.1);
        Self {
            least: GeoPoint::new(square.west_rad.to_degrees(), square.south_rad.to_degrees()),
            most: GeoPoint::new(square.east_rad.to_degrees(), square.north_rad.to_degrees()),
        }
    }

    /// Whether a point is in the square.
    #[inline]
    pub fn has(&self, point: GeoPoint) -> bool {
        point.latitude_deg >= self.least.latitude_deg
            && point.latitude_deg <= self.most.latitude_deg
            && point.longitude_deg >= self.least.longitude_deg
            && point.longitude_deg <= self.most.longitude_deg
    }

    /// Whether a line or an outline with corners at these points can come into the square.
    #[inline]
    pub fn may_meet<'a>(&self, points: impl IntoIterator<Item = &'a GeoPoint>) -> bool {
        let nowhere = (
            GeoPoint::new(f64::MAX, f64::MAX),
            GeoPoint::new(f64::MIN, f64::MIN),
        );
        let (least, most) = points.into_iter().fold(nowhere, |(least, most), point| {
            (
                GeoPoint::new(
                    least.longitude_deg.min(point.longitude_deg),
                    least.latitude_deg.min(point.latitude_deg),
                ),
                GeoPoint::new(
                    most.longitude_deg.max(point.longitude_deg),
                    most.latitude_deg.max(point.latitude_deg),
                ),
            )
        });
        least.longitude_deg <= self.most.longitude_deg
            && most.longitude_deg >= self.least.longitude_deg
            && least.latitude_deg <= self.most.latitude_deg
            && most.latitude_deg >= self.least.latitude_deg
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::LocalFrame;
    use ow_math::DVec3;

    #[test]
    fn nothing_within_the_distance_is_left_out_and_most_beyond_it_is() {
        let at = Geodetic::from_degrees(34.02, -118.5, 60.0);
        let frame = LocalFrame::at(at);
        let point = |east: f64, north: f64| {
            let place = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)));
            GeoPoint::new(place.longitude_deg(), place.latitude_deg())
        };
        for within_m in [2.0, 40.0, 400.0] {
            let nearby = Nearby::new(at, within_m);
            for way in 0..64 {
                let (sin, cos) = (f64::from(way) * 0.1).sin_cos();
                assert!(nearby.has(point(sin * within_m, cos * within_m)));
                assert!(!nearby.has(point(sin * within_m * 1.6, cos * within_m * 1.6)));
            }
        }
        // A long wall whose corners are both far off goes by the place.
        let wall = [point(-90.0, 5.0), point(80.0, 5.0)];
        assert!(Nearby::new(at, 10.0).may_meet(&wall));
        assert!(!Nearby::new(at, 3.0).may_meet(&wall));
        assert!(!Nearby::new(at, 3.0).may_meet(&[]));
    }
}
