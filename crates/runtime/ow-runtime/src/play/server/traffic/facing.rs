//! Who lets whom by where something stands in a street and a driver who goes round it meets
//! somebody who comes the other way.
//!
//! One who is not yet beside what they go round falls back into their own lane. One who is there
//! already has nowhere to go but on: whoever comes stops well before them and keeps to the edge
//! of the road until they are by.

use super::{Lane, Placed, Ride, TrafficCar};

/// How far over the middle of the road the side of a car is for it to be on the other side, in
/// metres.
const OVER_FROM_M: f64 = 0.3;
/// How far off somebody who is there is minded by whoever comes, in metres, and how far from the
/// middle of the lane they are at the most.
const MINDS_WITHIN_M: f64 = 40.0;
const IN_LANE_M: f64 = 3.0;
/// How much more room than behind another car whoever comes leaves them, in metres: enough to get
/// by what they go round and back in.
const LEAVES_M: f64 = 12.0;
/// The room somebody who lets another by leaves to the edge of the road, in metres.
const TO_EDGE_M: f64 = 0.2;
/// How long somebody lets another by at the most, in seconds. Then they try to get on as well.
const LETS_BY_FOR_S: f64 = 30.0;
/// How far behind what they go round a driver still has room to fall back into their lane, in
/// metres between the two.
const FALLS_BACK_FROM_M: f64 = 2.0;
/// How near somebody who comes is for that, in metres, besides how far they go in this many
/// seconds.
const MEETS_WITHIN_M: f64 = 24.0;
const MEETS_WITHIN_S: f64 = 3.0;
/// How long the two stand nose to nose before whoever lets the other by backs up, in seconds,
/// and how fast they do, in metres per second.
const BACKS_AFTER_S: f64 = 1.5;
const BACKS_M_S: f64 = 1.2;
/// The room they leave behind them, in metres.
const BEHIND_LEAST_M: f64 = 0.8;
/// How near in front of somebody one is that backs up for them to do so as well, in metres
/// between the two.
const BACKS_WITH_M: f64 = 3.5;
/// How near two stand before each other who keep each other from going on, in metres between
/// them.
const NOSE_TO_NOSE_M: f64 = 4.0;

impl TrafficCar {
    /// Whether it goes round something on the other side of the road.
    pub(super) fn is_over(&self, lane: &Lane) -> bool {
        let left_side_m = lane.side_m + self.aside_m - self.half_m.0;
        self.rounding && self.turn.is_none() && lane.is_one_each_way() && left_side_m < -OVER_FROM_M
    }

    /// Whether it lets somebody by who goes round something on its side of the road and is
    /// `along_m` metres ahead and `in_lane_m` right of the middle of its lane.
    pub(super) fn lets_by(
        &self,
        lane: &Lane,
        other: &Placed,
        (along_m, in_lane_m): (f64, f64),
    ) -> bool {
        // Of two who are both over there the one with the lower number goes on.
        let goes_first = self.is_over(lane) && self.id < other.id;
        other.is_over
            && !goes_first
            && self.ride != Ride::Bicycle
            && !self.hurries()
            && self.turn.is_none()
            && lane.is_one_each_way()
            && self.faced_s < LETS_BY_FOR_S
            && (0.0..MINDS_WITHIN_M).contains(&along_m)
            && in_lane_m.abs() < IN_LANE_M
    }

    /// How far right of the middle of its lane it keeps meanwhile, in metres.
    pub(super) fn by_the_edge_m(&self, lane: &Lane) -> f64 {
        (lane.half_wide_m - self.half_m.0 - TO_EDGE_M).max(0.0)
    }

    /// Backs up along its lane for `dt` seconds, but not out of it.
    pub(super) fn backs_up(&mut self, lane: &Lane, dt: f64) {
        let step_m = BACKS_M_S * dt;
        let gone_m = lane.gone_m(self.driver.along_m);
        if gone_m - step_m > self.half_m.1 {
            self.driver.speed_m_s = 0.0;
            self.driver.along_m += if lane.forward { -step_m } else { step_m };
        }
    }

    /// Whether somebody who comes so far ahead, in metres, and so fast, in metres per second,
    /// has it fall back into its lane, when what it goes round is `to_it_m` ahead of its front.
    pub(super) fn falls_back(&self, to_it_m: f64, (along_m, comes_m_s): (f64, f64)) -> bool {
        self.rounding
            && !self.hurries()
            && to_it_m > FALLS_BACK_FROM_M
            && along_m < MEETS_WITHIN_M + comes_m_s * MEETS_WITHIN_S
    }
}

/// How much room there is before and behind somebody who lets another by, for backing up.
#[derive(Debug, Clone, Copy)]
pub(super) struct BackingRoom {
    /// How far off the nearest is that comes, and the nearest behind, in metres between them.
    before_m: f64,
    behind_m: f64,
    /// Whether the one right in front backs up as well.
    is_pushed: bool,
}

impl Default for BackingRoom {
    fn default() -> Self {
        Self {
            before_m: f64::INFINITY,
            behind_m: f64::INFINITY,
            is_pushed: false,
        }
    }
}

impl BackingRoom {
    /// Takes in another car that is so far ahead and so far right, in metres. Both are so long,
    /// as half of that in metres, and `along` is the cosine of the angle between them.
    pub(super) fn note(
        &mut self,
        (along_m, aside_m): (f64, f64),
        (own_half_m, its_half_m): (f64, f64),
        other: &Placed,
        along: f64,
    ) {
        if aside_m.abs() > super::IN_THE_WAY_M {
            return;
        }
        let gap_m = along_m.abs() - own_half_m - its_half_m;
        if along_m < 0.0 {
            self.behind_m = self.behind_m.min(gap_m);
        } else if along < 0.0 {
            self.before_m = self.before_m.min(gap_m);
        } else {
            self.is_pushed |= other.backs && gap_m < BACKS_WITH_M;
        }
    }

    /// Takes in somebody or something else that is so far ahead and so far right, in metres, of
    /// one half as long as that, in metres.
    pub(super) fn note_behind(&mut self, (along_m, aside_m): (f64, f64), own_half_m: f64) {
        if along_m < 0.0 && aside_m.abs() <= super::IN_THE_WAY_M {
            self.behind_m = self
                .behind_m
                .min(-along_m - own_half_m - super::PERSON_REACH_M);
        }
    }

    /// Whether somebody who lets another by backs up now: once the two have stood nose to nose
    /// for a moment, and until the other has room to get by.
    pub(super) fn backs(&self, car: &TrafficCar) -> bool {
        let wants = car.backs && self.before_m < LEAVES_M || car.faced_s > BACKS_AFTER_S;
        (wants || self.is_pushed) && self.behind_m > BEHIND_LEAST_M
    }
}

/// The room beyond the usual that whoever lets somebody by leaves before them, in metres.
pub(super) fn leaves_m(lets_by: bool) -> f64 {
    if lets_by { LEAVES_M } else { 0.0 }
}

/// Whether two that face each other and stand `gap_m` metres apart, `aside_m` metres to the side
/// of each other, keep each other from going on.
pub(super) fn is_nose_to_nose(gap_m: f64, aside_m: f64) -> bool {
    gap_m < NOSE_TO_NOSE_M && aside_m.abs() < super::IN_THE_WAY_M
}
