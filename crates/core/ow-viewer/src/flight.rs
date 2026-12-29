//! Flying from one view to another.
//!
//! The way is that of van Wijk and Nuij, "Smooth and efficient zooming and
//! panning" (2003): the camera rises just as far as makes the ground seem to pass
//! at one steady rate, so a flight across a street stays low and one across an
//! ocean goes out to space.

use crate::pose::CameraPose;
use ow_geo::{Geodetic, MEAN_RADIUS_M, great_circle_distance_m};
use ow_math::{DVec3, smoothstep, wrap_angle};
use std::f64::consts::{FRAC_PI_2, PI};

/// How readily the camera rises to go far. What people liked best in the paper.
const RHO: f64 = 1.42;
/// How much of the ground is taken to be seen from a height, as a multiple of it.
const SEEN_PER_HEIGHT: f64 = 1.0;
/// How far a flight goes in a second, in the measure of the paper, in which coming
/// nearer by a factor of e is 1/RHO.
const PACE_PER_S: f64 = 1.5;
/// The shortest and the longest a flight takes, in seconds.
const SHORTEST_S: f64 = 1.2;
const LONGEST_S: f64 = 9.0;
/// The least height over the ground that heights are compared from, in metres.
const LEAST_HEIGHT_M: f64 = 1.5;
/// How many times higher than both its ends a flight is where the camera has
/// turned to look straight down.
const LOOKS_DOWN_FROM: f64 = 8.0;
/// Two ends nearer together than this share of the lower height are the same place.
const SAME_PLACE: f64 = 1.0e-4;

/// A flight of the camera from one view to another.
#[derive(Debug, Clone, PartialEq)]
pub struct Flight {
    from: CameraPose,
    to: CameraPose,
    /// The heights of the ground at the two ends, in metres above the ellipsoid.
    ground_m: (f64, f64),
    /// How far it is over the ground, in metres.
    far_m: f64,
    /// How long the way is, in the measure of the paper.
    long: f64,
    seconds: f64,
}

/// A place as a unit vector, as if the Earth were a ball.
fn unit(at: Geodetic) -> DVec3 {
    let (latitude, longitude) = (at.latitude_rad, at.longitude_rad);
    DVec3::new(
        latitude.cos() * longitude.cos(),
        latitude.cos() * longitude.sin(),
        latitude.sin(),
    )
}

/// The place a share of the way along the shortest way over the ground.
fn along(from: Geodetic, to: Geodetic, share: f64) -> (f64, f64) {
    let (a, b) = (unit(from), unit(to));
    let apart = a.dot(b).clamp(-1.0, 1.0).acos();
    let at = if apart < 1.0e-9 {
        a.lerp(b, share)
    } else if PI - apart < 1.0e-6 {
        // Any way round is as short: over the pole is one.
        let over = DVec3::new(0.0, 0.0, 1.0);
        let turn = apart * share;
        let aside = (over - a * over.dot(a)).try_normalize().unwrap_or(DVec3::X);
        a * turn.cos() + aside * turn.sin()
    } else {
        a * ((1.0 - share) * apart).sin() / apart.sin() + b * (share * apart).sin() / apart.sin()
    };
    (at.z.atan2(at.x.hypot(at.y)), at.y.atan2(at.x))
}

impl Flight {
    /// A flight between two views. `ground_m` are the heights of the ground under
    /// them, in metres above the ellipsoid.
    pub fn between(from: CameraPose, to: CameraPose, ground_m: (f64, f64)) -> Self {
        let mut flight = Self {
            from,
            to,
            ground_m,
            far_m: great_circle_distance_m(from.position, to.position),
            long: 0.0,
            seconds: 0.0,
        };
        let (low, high) = flight.widths();
        flight.long = if flight.far_m < low.min(high) * SAME_PLACE {
            flight.far_m = 0.0;
            (high / low).ln().abs() / RHO
        } else {
            let (r0, r1) = flight.ends();
            (r1 - r0).abs() / RHO
        };
        let turned = wrap_angle(to.heading_rad - from.heading_rad).abs()
            + (to.pitch_rad - from.pitch_rad).abs();
        flight.seconds = if flight.long < 1.0e-6 && turned < 1.0e-6 {
            0.0
        } else {
            (flight.long / PACE_PER_S).clamp(SHORTEST_S, LONGEST_S)
        };
        flight
    }

    /// How much is seen at each end, in metres.
    fn widths(&self) -> (f64, f64) {
        let width = |pose: &CameraPose, ground_m: f64| {
            (pose.position.height_m - ground_m).max(LEAST_HEIGHT_M) * SEEN_PER_HEIGHT
        };
        (
            width(&self.from, self.ground_m.0),
            width(&self.to, self.ground_m.1),
        )
    }

    /// Where the ends lie on the curve of the paper.
    fn ends(&self) -> (f64, f64) {
        let (w0, w1) = self.widths();
        let u = self.far_m;
        let rho2 = RHO * RHO;
        let b = |sign: f64, w: f64| {
            (w1 * w1 - w0 * w0 + sign * rho2 * rho2 * u * u) / (2.0 * w * rho2 * u)
        };
        // -asinh(b) is ln(sqrt(b² + 1) - b), and does not run out of digits.
        (-b(1.0, w0).asinh(), -b(-1.0, w1).asinh())
    }

    /// How long it takes, in seconds. Zero between equal views.
    pub fn seconds(&self) -> f64 {
        self.seconds
    }

    /// Where it ends.
    pub fn to(&self) -> CameraPose {
        self.to
    }

    /// Where the camera is so many seconds after it set out.
    pub fn pose_at(&self, seconds: f64) -> CameraPose {
        if seconds >= self.seconds {
            return self.to;
        }
        let t = smoothstep(0.0, self.seconds, seconds);
        let (w0, w1) = self.widths();
        let (share, width) = if self.far_m == 0.0 {
            (t, w0 * (w1 / w0).powf(t))
        } else {
            let (r0, _) = self.ends();
            let s = self.long * t;
            let r = RHO * s + r0;
            let gone = w0 / (RHO * RHO) * (r0.cosh() * r.tanh() - r0.sinh());
            (
                (gone / self.far_m).clamp(0.0, 1.0),
                w0 * r0.cosh() / r.cosh(),
            )
        };
        let (latitude_rad, longitude_rad) = along(self.from.position, self.to.position, share);
        // No higher than from where all of the globe is seen.
        let above_m = (width / SEEN_PER_HEIGHT).min(3.0 * MEAN_RADIUS_M.max(w0).max(w1));
        let ground_m = self.ground_m.0 + (self.ground_m.1 - self.ground_m.0) * share;
        let ends_m = w0.max(w1) / SEEN_PER_HEIGHT;
        // High over both ends there is only the ground to look at.
        let down = smoothstep(0.0, LOOKS_DOWN_FROM.ln(), (above_m / ends_m).max(1.0).ln());
        let pitch = self.from.pitch_rad + (self.to.pitch_rad - self.from.pitch_rad) * t;
        CameraPose {
            position: Geodetic::new(latitude_rad, longitude_rad, ground_m + above_m),
            heading_rad: wrap_angle(
                self.from.heading_rad + wrap_angle(self.to.heading_rad - self.from.heading_rad) * t,
            ),
            pitch_rad: pitch + (-FRAC_PI_2 - pitch) * down,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn over(latitude_deg: f64, longitude_deg: f64, height_m: f64) -> CameraPose {
        CameraPose::from_degrees(latitude_deg, longitude_deg, height_m, 20.0, -30.0)
    }

    fn highest_m(flight: &Flight) -> f64 {
        (0..=200)
            .map(|step| flight.pose_at(flight.seconds() * f64::from(step) / 200.0))
            .map(|pose| pose.position.height_m)
            .fold(0.0, f64::max)
    }

    #[test]
    fn a_flight_begins_and_ends_where_it_should() {
        for (a, b) in [
            (over(34.0, -118.5, 500.0), over(34.01, -118.49, 300.0)),
            (over(34.0, -118.5, 14_000_000.0), over(48.85, 2.35, 800.0)),
            (over(34.0, 179.0, 2_000.0), over(35.0, -179.0, 2_000.0)),
            (over(0.0, 0.0, 900.0), over(0.0, 180.0, 900.0)),
            (over(34.0, -118.5, 500.0), over(34.0, -118.5, 5.0)),
        ] {
            let flight = Flight::between(a, b, (0.0, 0.0));
            let start = flight.pose_at(0.0);
            assert!(great_circle_distance_m(start.position, a.position) < 1.0);
            assert!((start.position.height_m / a.position.height_m - 1.0).abs() < 1e-6);
            let end = flight.pose_at(flight.seconds() * 0.999_999);
            assert!(great_circle_distance_m(end.position, b.position) < 1.0);
            assert!((end.position.height_m / b.position.height_m - 1.0).abs() < 1e-3);
            assert_eq!(flight.pose_at(99.0), b);
            assert!((SHORTEST_S..=LONGEST_S).contains(&flight.seconds()));
        }
    }

    #[test]
    fn the_farther_it_goes_the_higher_it_rises() {
        let near = Flight::between(
            over(34.0, -118.5, 500.0),
            over(34.002, -118.5, 500.0),
            (0.0, 0.0),
        );
        assert!(highest_m(&near) < 700.0, "{}", highest_m(&near));
        let far = Flight::between(
            over(34.0, -118.5, 500.0),
            over(48.85, 2.35, 500.0),
            (0.0, 0.0),
        );
        assert!(highest_m(&far) > 3_000_000.0, "{}", highest_m(&far));
        assert!(highest_m(&far) < 20_000_000.0);
        assert!(far.seconds() > near.seconds());
        // Half way there it looks down on the globe.
        assert!(far.pose_at(far.seconds() / 2.0).pitch_rad < -1.5);
    }

    #[test]
    fn it_never_jumps() {
        let flight = Flight::between(
            over(34.0, -118.5, 14_000_000.0),
            over(34.01, -118.5, 200.0),
            (0.0, 30.0),
        );
        let steps = 600;
        let mut last = flight.pose_at(0.0);
        for step in 1..=steps {
            let now = flight.pose_at(flight.seconds() * f64::from(step) / f64::from(steps));
            let ratio = now.position.height_m / last.position.height_m;
            assert!((0.9..1.1).contains(&ratio), "{step}: {ratio}");
            assert!((now.pitch_rad - last.pitch_rad).abs() < 0.05);
            last = now;
        }
    }

    #[test]
    fn a_flight_to_where_one_is_takes_no_time() {
        let here = over(34.0, -118.5, 500.0);
        assert_eq!(Flight::between(here, here, (0.0, 0.0)).seconds(), 0.0);
    }
}
