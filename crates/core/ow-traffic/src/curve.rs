//! The way a car drives where there is no lane: from one place and direction to another in one
//! smooth sweep.

use ow_math::hypot;

/// Into how many pieces a way is cut to measure it.
const PIECES: usize = 32;

/// Where something is on the ground and which way it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// How far east and north it is, in metres.
    pub at_m: (f64, f64),
    /// The compass direction it faces, in radians.
    pub heading_rad: f64,
}

/// A way that leaves one pose straight ahead and comes into another straight ahead.
#[derive(Debug, Clone, PartialEq)]
pub struct Curve {
    /// Places along it, in metres east and north, and how far along each is, in metres.
    points: Vec<((f64, f64), f64)>,
}

impl Curve {
    /// The way from one pose to another. `sweep` is how far it runs on straight at either end,
    /// as a share of the distance between them: about 0.3 to 0.6.
    pub fn between(from: Pose, to: Pose, sweep: f64) -> Self {
        let far_m = hypot(to.at_m.0 - from.at_m.0, to.at_m.1 - from.at_m.1) * sweep;
        let ahead = |pose: Pose, by_m: f64| {
            let (sin, cos) = pose.heading_rad.sin_cos();
            (pose.at_m.0 + sin * by_m, pose.at_m.1 + cos * by_m)
        };
        let corners = [from.at_m, ahead(from, far_m), ahead(to, -far_m), to.at_m];
        let mut points: Vec<((f64, f64), f64)> = Vec::with_capacity(PIECES + 1);
        for piece in 0..=PIECES {
            let on = piece as f64 / PIECES as f64;
            let left = 1.0 - on;
            let weighs = [
                left * left * left,
                3.0 * left * left * on,
                3.0 * left * on * on,
                on * on * on,
            ];
            let at = corners
                .iter()
                .zip(weighs)
                .fold((0.0, 0.0), |sum, (c, w)| (sum.0 + c.0 * w, sum.1 + c.1 * w));
            let gone_m = points.last().map_or(0.0, |(last, gone_m)| {
                gone_m + hypot(at.0 - last.0, at.1 - last.1)
            });
            points.push((at, gone_m));
        }
        Self { points }
    }

    /// How long it is, in metres.
    pub fn length_m(&self) -> f64 {
        self.points.last().map_or(0.0, |(_, gone_m)| *gone_m)
    }

    /// Where a car is that has gone so many metres along it, and which way it faces.
    pub fn pose(&self, gone_m: f64) -> Pose {
        let next = self
            .points
            .iter()
            .position(|(_, at_m)| *at_m >= gone_m)
            .unwrap_or(PIECES)
            .clamp(1, PIECES);
        let get = |index: usize| self.points.get(index).copied().unwrap_or_default();
        let ((a, a_m), (b, b_m)) = (get(next - 1), get(next));
        let share = ((gone_m - a_m) / (b_m - a_m).max(1e-9)).clamp(0.0, 1.0);
        // The direction changes evenly from the middle of one piece to that of the next.
        let way = |piece: usize| {
            let piece = piece.clamp(1, PIECES);
            let (from, to) = (get(piece - 1).0, get(piece).0);
            (to.0 - from.0).atan2(to.1 - from.1)
        };
        let (other, by) = if share < 0.5 {
            (next - 1, 0.5 - share)
        } else {
            (next + 1, share - 0.5)
        };
        let here = way(next);
        let heading_rad = here + ow_math::wrap_angle(way(other) - here) * by;
        Pose {
            at_m: (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share),
            heading_rad: ow_math::wrap_angle(heading_rad),
        }
    }

    /// The tightest it turns, as the radius of that turn in metres.
    pub fn tightest_m(&self) -> f64 {
        self.points
            .windows(3)
            .filter_map(|three| match three {
                [(a, a_m), (b, _), (c, c_m)] => {
                    let first = (b.0 - a.0).atan2(b.1 - a.1);
                    let then = (c.0 - b.0).atan2(c.1 - b.1);
                    let turned = ow_math::wrap_angle(then - first).abs();
                    Some((c_m - a_m) * 0.5 / turned.max(1e-6))
                }
                _ => None,
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// Poses along it, at most `every_m` metres apart, from its start to its end.
    pub fn poses(&self, every_m: f64) -> impl Iterator<Item = Pose> + '_ {
        let long_m = self.length_m();
        let steps = (long_m / every_m.max(0.1)).ceil().max(1.0) as u32;
        (0..=steps).map(move |step| self.pose(long_m * f64::from(step) / f64::from(steps)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    fn pose(east_m: f64, north_m: f64, heading_rad: f64) -> Pose {
        Pose {
            at_m: (east_m, north_m),
            heading_rad,
        }
    }

    #[test]
    fn it_leaves_and_comes_in_straight_ahead_without_a_jump() {
        let (from, to) = (pose(0.0, 0.0, 0.0), pose(12.0, 24.0, 0.0));
        let curve = Curve::between(from, to, 0.45);
        assert!(curve.length_m() > 26.0 && curve.length_m() < 32.0);
        let ends = [(0.0, from), (curve.length_m(), to)];
        for (at_m, expected) in ends {
            let is = curve.pose(at_m);
            assert!((is.at_m.0 - expected.at_m.0).abs() < 1e-6);
            assert!((is.at_m.1 - expected.at_m.1).abs() < 1e-6);
            assert!((is.heading_rad - expected.heading_rad).abs() < 0.08);
        }
        let poses: Vec<Pose> = curve.poses(0.2).collect();
        for pair in poses.windows(2) {
            let turned = (pair[1].heading_rad - pair[0].heading_rad).abs();
            assert!(turned < 0.06, "{turned}");
        }
    }

    #[test]
    fn a_corner_is_as_tight_as_there_is_room_for() {
        let wide = Curve::between(pose(0.0, 0.0, 0.0), pose(12.0, 12.0, FRAC_PI_2), 0.39);
        let tight = Curve::between(pose(0.0, 0.0, 0.0), pose(4.0, 4.0, FRAC_PI_2), 0.39);
        assert!(
            (10.0..13.5).contains(&wide.tightest_m()),
            "{}",
            wide.tightest_m()
        );
        assert!((tight.tightest_m() * 3.0 - wide.tightest_m()).abs() < 0.1);
    }
}
