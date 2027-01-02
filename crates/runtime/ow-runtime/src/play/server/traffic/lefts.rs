//! How those who turn left at a junction wait for the ones who come the other way: out in the
//! junction, where one or two get round as the light changes, and to the left of a wide lane, so
//! that whoever comes behind them goes by on the right.

use super::junctions::{GOES_ON_RAD, Junctions, Stop, Turn, is_left};
use super::timing::LightsNow;
use super::{Lane, Ride, TrafficCar};
use ow_geo::LocalFrame;
use ow_traffic::{Ahead, Lamp};

/// How far before a junction drivers take their side of a wide lane, in metres.
const TAKES_SIDE_WITHIN_M: f64 = 45.0;
/// The room they leave to the edge of the lane, in metres, and how far out of its middle they
/// go at most.
const LEAVES_TO_EDGE_M: f64 = 0.3;
const MOST_TO_SIDE_M: f64 = 1.15;
/// How far apart the middles of two cars abreast are at least, in metres.
const ABREAST_M: f64 = 1.95;
/// The speed from which a car moves to the side as fast as it can, in metres per second, and the
/// least share of that it moves at.
const MOVES_OVER_AT_M_S: f64 = 2.0;
const MOVES_OVER_LEAST: f64 = 0.1;
/// How near the middle of the road the corner of a waiting car comes, in metres.
const OFF_THE_MIDDLE_M: f64 = 0.15;
/// How closely its way is looked along for that, as a share of it, and the most of it that it
/// has behind it where it waits.
const LOOKS_EVERY: f64 = 0.02;
const WAITS_BEFORE: f64 = 0.45;
/// The room that someone who only crosses the lanes of those who come wants, as a share of that
/// of someone who falls in with them.
const LEFT_GAP_SHARE: f64 = 0.85;

/// The gap in seconds that a driver who wants `gap_s` seconds to fall in with others wants to
/// turn left before those who come the other way.
pub(super) fn left_gap_s(gap_s: f64) -> f64 {
    gap_s * LEFT_GAP_SHARE
}

impl Stop {
    /// Whether those who turn left here wait out in the junction.
    pub(super) fn waits_within(&self) -> bool {
        self.has_lights() || self.goes_first()
    }
}

impl Turn {
    /// How far along this way to the left a car of half the width and length `half_m` can come
    /// and not reach over the middle of the road, which is `middle_m` metres left of where the
    /// way starts, in metres.
    pub(super) fn waits_at_m(&self, half_m: (f64, f64), middle_m: f64) -> f64 {
        let mut start = *self;
        start.at_m = 0.0;
        let (from, from_rad) = start.place();
        let frame = LocalFrame::at(from);
        let (sine, cosine) = from_rad.sin_cos();
        let mut best_m = 0.0;
        let mut share = LOOKS_EVERY;
        while share < WAITS_BEFORE {
            let mut there = *self;
            there.at_m = share * self.length_m();
            let (place, heading_rad) = there.place();
            let at = frame.to_local(place.to_ecef());
            // To the left of the line it came by.
            let over_m = -(at.x * cosine + at.z * sine);
            let (turned_sine, turned_cosine) =
                ow_math::wrap_angle(from_rad - heading_rad).sin_cos();
            let reaches_m =
                over_m + half_m.1 * turned_sine.max(0.0) + half_m.0 * turned_cosine.abs();
            if reaches_m > middle_m - OFF_THE_MIDDLE_M {
                break;
            }
            best_m = there.at_m;
            share += LOOKS_EVERY;
        }
        best_m
    }
}

impl TrafficCar {
    /// Where it has to wait on its way to the left across a junction, as something that stands
    /// there, if somebody comes the other way.
    pub(super) fn waits_to_turn(
        &self,
        turn: &Turn,
        junctions: &Junctions,
        now: &LightsNow,
        stop: Stop,
    ) -> Option<Ahead> {
        let rules = &now.rules;
        let goes = self.goes?;
        let waits_at_m = self.waits_at_m.filter(|at_m| turn.at_m <= at_m + 0.5)?;
        if !is_left(goes.from_rad, goes.to_rad) {
            return None;
        }
        if stop.arrow(now) == Some(Lamp::Green) {
            return None;
        }
        // Once the light changes those who still stand stay where they are.
        let ending = match stop.lamp(now) {
            Some(lamp) => lamp != Lamp::Green,
            None => !stop.goes_first(),
        };
        let gap_s = left_gap_s(rules.gap_wanted_s * self.driver.manner.headway);
        let is_clear = junctions.may_turn_left(&stop, goes.from_rad, gap_s, ending)
            && !junctions.comes_across(&stop, self.id, goes);
        (!is_clear).then(|| Ahead {
            gap_m: (waits_at_m - turn.at_m).max(0.0) + rules.standstill_gap_m,
            speed_m_s: 0.0,
        })
    }

    /// How far right of the middle of its lane it drives up to a junction, in metres, so that
    /// those who turn left and the others stand side by side. `is_left` is whether it turns left
    /// itself, and `behind_one` whether somebody before it does.
    pub(super) fn takes_side_m(&self, lane: &Lane, is_left: bool, behind_one: bool) -> Option<f64> {
        let room_m = lane.half_wide_m - self.half_m.0 - LEAVES_TO_EDGE_M;
        let is_near = lane.left_m(self.driver.along_m) < TAKES_SIDE_WITHIN_M;
        let waits = lane.stop.is_some_and(|stop| stop.waits_within());
        if !(is_near && waits && lane.is_one_each_way() && room_m * 2.0 > ABREAST_M)
            || self.ride == Ride::Bicycle
            || !(is_left || behind_one)
        {
            return None;
        }
        let to_side_m = room_m.min(MOST_TO_SIDE_M);
        Some(if is_left { -to_side_m } else { to_side_m })
    }

    /// How far right of the middle of its lane it drives where there is a lane for turning left
    /// beside it or to get into, in metres, if it is where there is one: `keeps_m` where there
    /// is none, or farther out. `is_left` is whether it turns left.
    pub(super) fn bends_to_m(&self, lane: &Lane, is_left: bool, keeps_m: f64) -> Option<f64> {
        // Who rides a bicycle keeps to the edge of the road, but for turning left.
        if self.ride == Ride::Bicycle && !is_left {
            return None;
        }
        let to_m = lane.bends_to_m(self.driver.along_m, is_left)?;
        Some(if to_m < 0.0 { to_m } else { to_m.max(keeps_m) })
    }

    /// Where a car that comes onto a lane `along_m` along its line drives there, in the same way.
    pub(super) fn enters_to_m(&self, lane: &Lane, along_m: f64, keeps_m: f64) -> f64 {
        let bends_to_m = lane.bends_to_m(along_m, false);
        (bends_to_m.filter(|_| self.ride != Ride::Bicycle))
            .map_or(keeps_m, |to_m| to_m.max(keeps_m))
    }

    /// How much of its speed to the side a car has as it takes its side before a junction.
    pub(super) fn slides(&self) -> f64 {
        (self.driver.speed_m_s / MOVES_OVER_AT_M_S).clamp(MOVES_OVER_LEAST, 1.0)
    }
}

impl Junctions {
    /// Whether somebody who came to `stop` in about this direction waits in the junction to turn
    /// left.
    pub(super) fn left_waits(&self, stop: &Stop, heading_rad: f64) -> bool {
        self.crossing_of(stop.junction).any(|other| {
            other.stands
                && other.goes.is_some_and(|goes| {
                    is_left(goes.from_rad, goes.to_rad)
                        && ow_math::wrap_angle(goes.from_rad - heading_rad).abs() < GOES_ON_RAD
                })
        })
    }
}
