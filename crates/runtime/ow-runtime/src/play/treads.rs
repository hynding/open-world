//! Going up and down steps without a jolt.
//!
//! The feet of somebody who walks up a kerb or a flight of stairs are on the next
//! step at once, and the camera with them. The client draws its own player so that
//! they come up to it over a moment instead.

use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;

/// Between these many metres up or down from one frame to the next it is a step.
const STEP_M: (f64, f64) = (0.03, 0.6);
/// Steeper than this, in metres up for each metre along, it is a step and no slope.
const STEEPER_THAN: f64 = 1.25;
/// Somebody this much farther on at the next frame has been put there, in metres.
const PUT_THERE_M: f64 = 1.5;
/// How quickly what is left of a step is taken up, per second, and how much quicker for
/// each metre that is left: whoever runs up stairs is not to sink into them.
const TAKES_UP_PER_S: f64 = 13.0;
const QUICKER_PER_S_M: f64 = 60.0;
/// The most that somebody is drawn off their real height, in metres.
const MOST_M: f64 = 0.45;

/// What smooths out the steps of a client's own player.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Treads {
    /// Where the player last was, in Earth-centred metres, if on their feet.
    last_m: Option<DVec3>,
    /// How far over their real height they are drawn, in metres.
    off_m: f64,
}

impl Treads {
    /// Where to draw somebody who is at `at_m`, in Earth-centred metres,
    /// `elapsed_s` seconds after the last time. Only who is `on_foot` takes steps.
    pub(crate) fn drawn(&mut self, at_m: DVec3, on_foot: bool, elapsed_s: f64) -> DVec3 {
        if !on_foot {
            *self = Self::default();
            return at_m;
        }
        let elapsed_s = elapsed_s.clamp(0.0, 0.25);
        let rate = TAKES_UP_PER_S + QUICKER_PER_S_M * self.off_m.abs();
        self.off_m *= (-elapsed_s * rate).exp();
        if let Some(last_m) = self.last_m.replace(at_m) {
            let up_m = Geodetic::from_ecef(at_m).height_m - Geodetic::from_ecef(last_m).height_m;
            let gone_m = at_m.distance(last_m);
            let along_m = (gone_m * gone_m - up_m * up_m).max(0.0).sqrt();
            let is_step =
                (STEP_M.0..STEP_M.1).contains(&up_m.abs()) && up_m.abs() > along_m * STEEPER_THAN;
            if gone_m > PUT_THERE_M {
                self.off_m = 0.0;
            } else if is_step {
                self.off_m = (self.off_m - up_m).clamp(-MOST_M, MOST_M);
            }
        }
        at_m + LocalFrame::at_ecef(at_m).up * self.off_m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    /// The heights somebody is drawn at who walks along a way that is as high as
    /// `height_m` says at each metre.
    fn heights(height_m: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 10.0));
        let mut treads = Treads::default();
        (0..120)
            .map(|step| {
                let along_m = f64::from(step) * 1.4 * DT;
                let real_m = height_m(along_m);
                let at = frame.to_world(DVec3::new(0.0, real_m, -along_m));
                let drawn = frame.to_local(treads.drawn(at, true, DT)).y;
                (real_m, drawn)
            })
            .collect()
    }

    #[test]
    fn a_flight_of_stairs_is_gone_up_evenly() {
        let stairs = heights(|along_m| (along_m / 0.3).floor() * 0.17);
        let most = stairs
            .windows(2)
            .map(|two| (two[1].1 - two[0].1).abs())
            .fold(0.0, f64::max);
        assert!(most < 0.07, "{most} m in a frame");
        assert!(
            stairs
                .iter()
                .all(|(real_m, drawn_m)| (real_m - drawn_m).abs() < 0.25)
        );
        // At rest on the last of them they stand on it.
        let kerb = heights(|along_m| if along_m > 0.5 { 0.15 } else { 0.0 });
        let (real_m, drawn_m) = kerb[119];
        assert!((real_m - drawn_m).abs() < 1e-3);
    }

    #[test]
    fn a_slope_is_left_as_it_is() {
        for (real_m, drawn_m) in heights(|along_m| along_m * 0.8) {
            assert!((real_m - drawn_m).abs() < 1e-3, "{real_m} {drawn_m}");
        }
    }

    #[test]
    fn whoever_is_put_somewhere_else_is_drawn_there() {
        let place = |height_m| Geodetic::from_degrees(34.0, -118.5, height_m).to_ecef();
        let mut treads = Treads::default();
        treads.drawn(place(5.0), true, DT);
        assert_ne!(treads.drawn(place(5.3), true, DT), place(5.3));
        assert_eq!(treads.drawn(place(9.0), true, DT), place(9.0));
        treads.drawn(place(9.3), true, DT);
        assert_eq!(treads.drawn(place(9.4), false, DT), place(9.4));
    }
}
