//! The two frames of bars of a playground: the bars, along which a player goes hand over hand,
//! and the dome, which they climb and sit on top of.

use super::{AtPlay, HAND_UP_M, Key, On, PlayServer, SEAT_OVER_FEET_M, Spot, Thing};
use ow_built::{BARS_HALF_M, BARS_UP_M, DOME_RINGS_M};
use ow_geo::LocalFrame;
use ow_math::{DQuat, DVec3, Transform, hypot};
use ow_port_net::PeerId;
use ow_session::StandIn;
use std::f64::consts::{FRAC_PI_2, PI};

/// How far along the bars somebody can hang, clear of the ladders at their ends, or they would
/// stand in one when they let go; how far apart their rungs are, and how
/// near an end counts as having been there, in metres.
const ENDS_AT_M: f64 = BARS_HALF_M - 0.6;
const RUNG_M: f64 = BARS_HALF_M / 5.0;
const AT_END_M: f64 = 0.1;
/// How far somebody on the bars swings to and fro from rung to rung, in radians.
const SWINGS_RAD: f64 = 0.16;
/// How far off the bars of a dome somebody on it is, and how much of it they span, in metres.
const OFF_DOME_M: f64 = 0.22;
const SPANS_M: f64 = 1.3;
/// How far from the foot of a dome somebody lands who leaves it, in metres.
const LANDS_OUT_M: f64 = 0.6;

/// Somebody who hangs from the bars.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Along {
    /// How far along them from their middle, in metres.
    pub(super) along_m: f64,
    /// Which way they face: 1 along the bars and -1 back.
    faces: f64,
    /// The end they were at last: 1 the front one, -1 the back one, 0 neither.
    end: i8,
}

impl Along {
    /// Somebody who takes hold so far along, looking so far off the way the bars run, in
    /// radians.
    pub(super) fn from(along_m: f64, faces_rad: f64) -> Self {
        let along_m = along_m.clamp(-ENDS_AT_M, ENDS_AT_M);
        let end = Self::end_at(along_m);
        let faces = match end {
            0 if faces_rad.cos() < 0.0 => -1.0,
            0 => 1.0,
            // From an end there is one way to go.
            _ => -f64::from(end),
        };
        Self {
            along_m,
            faces,
            end,
        }
    }

    fn end_at(along_m: f64) -> i8 {
        if along_m.abs() < ENDS_AT_M - AT_END_M {
            0
        } else if along_m < 0.0 {
            -1
        } else {
            1
        }
    }

    /// Goes on for `dt` seconds, forward for a push over 0. Returns whether they have come from
    /// one end to the other.
    pub(super) fn goes(&mut self, push: f64, speed_m_s: f64, dt: f64) -> bool {
        // Backward goes slower.
        let share = push.clamp(-0.5, 1.0);
        let along_m = self.along_m + self.faces * share * speed_m_s.max(0.0) * dt;
        self.along_m = along_m.clamp(-ENDS_AT_M, ENDS_AT_M);
        let end = Self::end_at(self.along_m);
        let is_over = end != 0 && self.end != 0 && end != self.end;
        if end != 0 {
            self.end = end;
        }
        is_over
    }

    /// Whether there are bars left ahead of them.
    pub(super) fn can_go_on(&self) -> bool {
        self.along_m * self.faces < ENDS_AT_M - AT_END_M
    }

    pub(super) fn turned_rad(&self) -> f64 {
        if self.faces < 0.0 { PI } else { 0.0 }
    }
}

/// Somebody on a dome.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Over {
    /// On which side of it, as a turn to the left from the way it runs, in radians.
    round_rad: f64,
    /// How far up its bars their feet are, in metres.
    up_m: f64,
}

/// The place so far up the bars of a dome: how far out it is and how high, in metres. It is
/// negative beyond the middle.
fn on_dome(up_m: f64) -> (f64, f64) {
    let mut left_m = up_m.max(0.0);
    for ends in DOME_RINGS_M.windows(2) {
        let [from, to] = ends else { continue };
        let long_m = hypot(to.0 - from.0, to.1 - from.1);
        if left_m <= long_m {
            let share = left_m / long_m;
            return (
                from.0 + (to.0 - from.0) * share,
                from.1 + (to.1 - from.1) * share,
            );
        }
        left_m -= long_m;
    }
    let top = DOME_RINGS_M[DOME_RINGS_M.len() - 1];
    (top.0 - left_m, top.1)
}

/// How far it is up the bars of a dome to its top, in metres.
fn to_top_m() -> f64 {
    let ends = DOME_RINGS_M.windows(2);
    ends.map(|ends| match ends {
        [from, to] => hypot(to.0 - from.0, to.1 - from.1),
        _ => 0.0,
    })
    .sum()
}

impl Over {
    /// Somebody who begins to climb from a side.
    pub(super) fn from(round_rad: f64) -> Self {
        Self {
            round_rad,
            up_m: 0.05,
        }
    }

    pub(super) fn is_on_top(&self) -> bool {
        self.up_m >= to_top_m()
    }

    /// Climbs for `dt` seconds: up for a first push over 0 and to the right for a second one.
    /// Returns whether they have come down to the ground.
    pub(super) fn goes(&mut self, (up, right): (f64, f64), speed_m_s: f64, dt: f64) -> bool {
        let step_m = speed_m_s.max(0.0) * dt;
        let up = if self.is_on_top() { up.min(0.0) } else { up };
        self.up_m = (self.up_m + up.clamp(-1.0, 1.0) * step_m).min(to_top_m());
        if !self.is_on_top() {
            // Their right is round to the left of whoever looks out from the middle.
            let out_m = on_dome(self.up_m).0.max(0.5);
            self.round_rad += right.clamp(-1.0, 1.0) * step_m / out_m;
        }
        self.up_m < 0.0
    }

    /// The same a step under the top, on the way down.
    pub(super) fn back(mut self) -> Self {
        self.up_m = to_top_m() - 0.3;
        self
    }

    /// Where they stand who leave it: along the way it runs and to its left, in metres.
    pub(super) fn lands(&self) -> (f64, f64) {
        let out_m = DOME_RINGS_M[0].0 + LANDS_OUT_M;
        let (sin, cos) = self.round_rad.sin_cos();
        (out_m * cos, out_m * sin)
    }

    /// How far to the right of the way it runs they face, in radians: to its middle.
    pub(super) fn turned_rad(&self) -> f64 {
        PI - self.round_rad
    }
}

impl Thing {
    /// How far along the way it runs and to its left somebody is, in metres.
    pub(super) fn stands(&self, place: DVec3) -> (f64, f64) {
        let local = LocalFrame::at(self.foot()).to_local(place);
        let own = DQuat::from_rotation_y(self.laid.heading_rad) * local;
        (-own.z, -own.x)
    }

    /// Somebody who hangs from the bars.
    pub(super) fn on_bars(&self, on: &Along) -> Transform {
        let leans_rad = SWINGS_RAD * (on.along_m / RUNG_M * PI).sin();
        let (sin, cos) = leans_rad.sin_cos();
        let feet: Spot = (
            on.along_m + HAND_UP_M * sin,
            0.0,
            BARS_UP_M - HAND_UP_M * cos,
        );
        self.placed(feet, (on.turned_rad(), leans_rad * on.faces))
    }

    /// Somebody on a dome, and the figure they make.
    pub(super) fn on_dome(&self, on: &Over) -> (Transform, StandIn) {
        let (out_m, high_m) = on_dome(on.up_m);
        let (sin, cos) = on.round_rad.sin_cos();
        let left_rad = on.round_rad + PI;
        if on.is_on_top() {
            let feet = (out_m * cos, out_m * sin, high_m - SEAT_OVER_FEET_M);
            return (self.placed(feet, (left_rad, 0.0)), StandIn::Sitting);
        }
        // They lie along the bars they have in their hands and under their feet.
        let (ahead_m, above_m) = on_dome(on.up_m + SPANS_M);
        let slope_rad = (above_m - high_m).atan2(out_m - ahead_m);
        let out_m = out_m + OFF_DOME_M * slope_rad.sin();
        let feet = (
            out_m * cos,
            out_m * sin,
            high_m + OFF_DOME_M * slope_rad.cos(),
        );
        let shown = self.placed(feet, (left_rad, slope_rad - FRAC_PI_2));
        (shown, StandIn::Climbing)
    }
}

impl PlayServer {
    /// Puts a player on a dome elsewhere on it.
    pub(super) fn goes_over(&mut self, peer: PeerId, key: Key, over: Over) {
        let player = self.players.get_mut(&peer);
        if let Some(AtPlay { on, .. }) = player.and_then(|player| player.at_play.as_mut()) {
            *on = On::Dome(key, over);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_goes_from_one_end_of_the_bars_to_the_other_has_gone_along_them() {
        let mut on = Along::from(-3.0, PI);
        let times = (0..300).filter(|_| on.goes(1.0, 1.0, 0.02)).count();
        assert_eq!((times, on.along_m), (1, ENDS_AT_M));
        assert!(!on.can_go_on() && Along::from(-3.0, PI).can_go_on());
        let mut from_middle = Along::from(0.0, PI);
        assert!(!(0..300).any(|_| from_middle.goes(1.0, 1.0, 0.02)));
        assert_eq!(from_middle.along_m, -ENDS_AT_M);
    }

    #[test]
    fn a_dome_is_climbed_to_its_top_and_left_at_its_foot() {
        let mut on = Over::from(0.3);
        for _ in 0..400 {
            assert!(!on.goes((1.0, 0.0), 0.7, 0.02));
        }
        assert!(on.is_on_top());
        assert!((on_dome(on.up_m).1 - 1.6).abs() < 1e-6);
        let mut down = on.back();
        assert!((0..400).any(|_| down.goes((-1.0, 0.0), 0.7, 0.02)));
    }
}
