//! Where the land of a region ends, coarsely: enough to say how far from
//! the sea a place is, on a server and a client alike, before any of the
//! map is there.

/// Metres in a radian of latitude.
const METRES_PER_RAD: f64 = 6_371_000.0;

/// How far from its shore an outline still says something, in metres.
const KNOWN_WITHIN_M: f64 = 400_000.0;

/// An outline of the land, and the place weather is told for.
#[derive(Debug, Clone, PartialEq)]
pub struct Coast {
    /// The corners of the land in order, as degrees north and east. The
    /// first `shore` sides are shore; the rest only close the outline.
    corners: Vec<(f64, f64)>,
    shore: usize,
    /// Degrees north and east of the place the region's weather is told
    /// for.
    middle: (f64, f64),
}

impl Coast {
    /// The land behind a shore, its corners in degrees north and east. `shore` goes along the
    /// water, and `far` closes the outline behind it, from the end of the shore back to its
    /// beginning. The weather is told for `middle`.
    pub fn new(shore: &[(f64, f64)], far: &[(f64, f64)], middle: (f64, f64)) -> Self {
        Self {
            corners: shore.iter().chain(far).copied().collect(),
            shore: shore.len().saturating_sub(1),
            middle,
        }
    }

    /// The shore of [`crate::Climate::sample`]: a bay between two capes, open to the
    /// south-west.
    pub fn sample() -> Self {
        Self::new(
            &[
                (34.45, -120.47),
                (34.00, -118.81),
                (34.04, -118.57),
                (34.01, -118.50),
                (33.84, -118.39),
                (33.73, -118.35),
                (33.75, -118.12),
                (32.53, -117.12),
            ],
            &[(32.53, -114.0), (37.0, -114.0), (37.0, -120.47)],
            (34.01, -118.50),
        )
    }

    /// How far a place is from the shore, in metres: more than 0 inland and
    /// less over the sea, and 0 so far off that the outline says nothing of it.
    /// The place is given by its latitude and longitude,
    /// in radians.
    pub fn inland_m(&self, latitude_rad: f64, longitude_rad: f64) -> f64 {
        let shrinks = latitude_rad.cos();
        // The outline round the place, in metres east and north of it.
        let local = |(north, east): (f64, f64)| {
            (
                (east.to_radians() - longitude_rad) * shrinks * METRES_PER_RAD,
                (north.to_radians() - latitude_rad) * METRES_PER_RAD,
            )
        };
        let mut nearest = f64::MAX;
        let mut is_inland = false;
        let ends = self.corners.iter().cycle().skip(1);
        for (index, (from, to)) in self.corners.iter().zip(ends).enumerate() {
            let (a, b) = (local(*from), local(*to));
            let along = (b.0 - a.0, b.1 - a.1);
            if index < self.shore {
                let length_squared = (along.0 * along.0 + along.1 * along.1).max(1e-9);
                let t = (-(a.0 * along.0 + a.1 * along.1) / length_squared).clamp(0.0, 1.0);
                nearest = nearest.min((a.0 + along.0 * t).hypot(a.1 + along.1 * t));
            }
            // A ray to the east crosses the outline an odd number of times
            // from within.
            if (a.1 > 0.0) != (b.1 > 0.0) && a.0 - a.1 * along.0 / along.1 > 0.0 {
                is_inland = !is_inland;
            }
        }
        if nearest > KNOWN_WITHIN_M {
            0.0
        } else if is_inland {
            nearest
        } else {
            -nearest
        }
    }

    /// How far a place is from the middle toward a compass bearing, in
    /// metres.
    pub fn toward_m(&self, latitude_rad: f64, longitude_rad: f64, bearing_rad: f64) -> f64 {
        let (north, east) = (self.middle.0.to_radians(), self.middle.1.to_radians());
        let north_m = (latitude_rad - north) * METRES_PER_RAD;
        let east_m = (longitude_rad - east) * north.cos() * METRES_PER_RAD;
        east_m * bearing_rad.sin() + north_m * bearing_rad.cos()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inland_m(latitude: f64, longitude: f64) -> f64 {
        Coast::sample().inland_m(latitude.to_radians(), longitude.to_radians())
    }

    #[test]
    fn places_are_as_far_from_the_sea_as_they_are() {
        assert!((20_000.0..27_000.0).contains(&inland_m(34.05, -118.24)));
        assert!((-10_000.0..-4_000.0).contains(&inland_m(33.96, -118.55)));
        assert!(inland_m(33.39, -118.42) < -25_000.0);
        // Nothing is known of a place half the world away.
        assert_eq!(inland_m(51.5, -0.1), 0.0);
    }

    #[test]
    fn a_coast_of_no_corners_says_nothing() {
        let coast = Coast::new(&[], &[], (0.0, 0.0));
        assert_eq!(coast.inland_m(0.0, 0.0), 0.0);
    }

    #[test]
    fn a_place_to_the_west_is_nearer_what_comes_from_there() {
        let coast = Coast::sample();
        let west = std::f64::consts::PI * 1.5;
        let at = |east: f64| coast.toward_m(34.01_f64.to_radians(), east.to_radians(), west);
        assert!(at(-118.8) > 25_000.0 && at(-118.2) < -25_000.0);
    }
}
