//! Drivers who pass something slow on the other side of the road.
//!
//! Where a road has one lane each way, whoever is stuck behind a slow car
//! or a rider goes by on the wrong side of the road, but only if they can
//! see that there is room: a straight road with nobody coming, and a gap to
//! pull back into. One who sees that it will not do after all drops back.

use super::{Lane, ROUND_CLEAR_M};
use ow_traffic::Ahead;

/// Someone is worth passing below this share of the road's usual speed.
const SLOW_ENOUGH_SHARE: f64 = 0.6;
/// How near the end of the road, or a stop line, a driver is back in their
/// lane, in metres.
const BACK_BEFORE_M: f64 = 15.0;
/// How far beyond what they passed drivers pull back in, in metres.
pub(super) const PULLS_IN_AFTER_M: f64 = 4.0;
/// How long pulling back in takes, in seconds.
const PULLS_IN_S: f64 = 2.5;
/// How much room there is to be left to whoever comes the other way, in
/// metres.
const FACING_ROOM_M: f64 = 25.0;
/// How far behind the driver the other side has to be empty, in metres:
/// someone may be passing them.
const BEHIND_M: f64 = 20.0;
/// How far the road may turn as far as the driver has to see, in radians.
const STRAIGHT_RAD: f64 = 0.12;
/// How far the road may rise into the line of sight, in metres.
const CREST_M: f64 = 1.0;
/// How far apart the places are at which the road ahead is looked at, in
/// metres.
const SIGHT_STEP_M: f64 = 10.0;
/// How far a thing may be from where it was a moment ago, as the driver
/// passing it sees it, in metres.
pub(super) const SAME_THING_M: f64 = 2.0;

/// Something slow that goes the driver's way in their lane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Slow {
    /// How far ahead its middle is, in metres.
    pub(super) along_m: f64,
    /// How far right of the middle of the lane it is, in metres.
    pub(super) in_lane_m: f64,
    /// How far it reaches to each side, in metres.
    pub(super) reach_m: f64,
    /// How fast it goes, in metres per second.
    pub(super) speed_m_s: f64,
    /// Half its length and half the driver's own car's, together, in metres.
    pub(super) lengths_m: f64,
}

/// Something else on the road, as the driver sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Seen {
    /// How far ahead it is, in metres.
    pub(super) along_m: f64,
    /// How far right of the middle of the lane it is, in metres.
    pub(super) in_lane_m: f64,
    /// How fast it comes towards the driver, in metres per second.
    pub(super) comes_m_s: f64,
}

impl Slow {
    /// How far the driver goes until they are back in their lane beyond it,
    /// in metres, and how long that takes, in seconds. None if it is not
    /// slow enough to pass.
    pub(super) fn takes(&self, usual_m_s: f64, picks_up_m_s2: f64) -> Option<(f64, f64)> {
        if self.speed_m_s > usual_m_s * SLOW_ENOUGH_SHARE {
            return None;
        }
        let faster_m_s = usual_m_s - self.speed_m_s;
        let gains_m = (self.along_m + self.lengths_m + PULLS_IN_AFTER_M).max(0.0);
        // As if from its own speed, picking up evenly.
        let picking_up_s = faster_m_s / picks_up_m_s2.max(0.1);
        let while_m = 0.5 * faster_m_s * picking_up_s;
        let gaining_s = if while_m >= gains_m {
            (2.0 * gains_m / picks_up_m_s2.max(0.1)).sqrt()
        } else {
            picking_up_s + (gains_m - while_m) / faster_m_s
        };
        let own_m = gains_m + self.speed_m_s * gaining_s + usual_m_s * PULLS_IN_S;
        Some((own_m, gaining_s + PULLS_IN_S))
    }

    /// Whether there is room to pass it `aside_m` metres to the side: nobody
    /// comes too soon, nothing stands there, and there is a gap to pull back
    /// into.
    pub(super) fn has_room(
        &self,
        aside_m: f64,
        (own_m, takes_s): (f64, f64),
        seen: &[Seen],
    ) -> bool {
        seen.iter().all(|other| {
            let (from_way_m, from_it_m) = (
                (other.in_lane_m - aside_m).abs(),
                (other.in_lane_m - self.in_lane_m).abs(),
            );
            let there = from_way_m < ROUND_CLEAR_M && from_way_m < from_it_m;
            let comes_m = other.comes_m_s.max(0.0) * takes_s;
            if there {
                return other.along_m < -BEHIND_M
                    || other.along_m > own_m + comes_m + FACING_ROOM_M;
            }
            let in_lane = from_it_m < ROUND_CLEAR_M * 0.5;
            // The slow thing itself is among what is seen.
            !in_lane
                || other.along_m < self.along_m + SAME_THING_M
                || other.along_m > own_m + BACK_BEFORE_M
        })
    }

    /// Whether the driver is still wholly behind it.
    pub(super) fn is_ahead(&self) -> bool {
        self.along_m > self.lengths_m
    }

    /// It as what a driver has to keep behind.
    pub(super) fn to_follow(self) -> Ahead {
        Ahead {
            gap_m: self.along_m - self.lengths_m,
            speed_m_s: self.speed_m_s,
        }
    }
}

impl Lane {
    /// Whether the lane has one that comes the other way beside it and none
    /// that goes its own way.
    pub(super) fn is_one_each_way(&self) -> bool {
        self.of == 1 && self.side_m > 0.0
    }

    /// Whether a driver at a place on the lane sees all of the road for so
    /// many metres ahead, and it goes on for as long.
    pub(super) fn is_in_sight(&self, along_m: f64, for_m: f64) -> bool {
        if self.left_m(along_m) < for_m + BACK_BEFORE_M.max(self.bends_before_m()) {
            return false;
        }
        let onward = if self.forward { 1.0 } else { -1.0 };
        let Some((_, heading)) = self.place(along_m, 0.0) else {
            return false;
        };
        let (from_m, to_m) = (
            self.height_m(along_m),
            self.height_m(along_m + onward * for_m),
        );
        let steps = (for_m / SIGHT_STEP_M).ceil().max(1.0) as usize;
        (1..=steps).all(|step| {
            let share = step as f64 / steps as f64;
            let at_m = along_m + onward * for_m * share;
            self.place(at_m, 0.0).is_some_and(|(_, there)| {
                ow_math::wrap_angle(there - heading).abs() < STRAIGHT_RAD
                    && self.height_m(at_m) - (from_m + (to_m - from_m) * share) < CREST_M
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOW: Slow = Slow {
        along_m: 10.0,
        in_lane_m: 0.0,
        reach_m: 0.9,
        speed_m_s: 3.0,
        lengths_m: 4.5,
    };

    #[test]
    fn a_driver_passes_only_with_room_for_whoever_comes() {
        let takes = SLOW.takes(12.0, 1.5).unwrap();
        // 18.5 m gained at up to 9 m/s faster, and back in.
        assert!((7.0..8.0).contains(&takes.1), "{takes:?}");
        assert!((60.0..70.0).contains(&takes.0), "{takes:?}");
        let facing = |along_m: f64| Seen {
            along_m,
            in_lane_m: -3.0,
            comes_m_s: 12.0,
        };
        assert!(SLOW.has_room(-3.0, takes, &[]));
        assert!(!SLOW.has_room(-3.0, takes, &[facing(150.0)]));
        assert!(SLOW.has_room(-3.0, takes, &[facing(200.0)]));
        // Someone already passing the driver.
        assert!(!SLOW.has_room(-3.0, takes, &[facing(-10.0)]));
    }

    #[test]
    fn a_driver_does_not_pass_a_line_of_cars_or_someone_fast() {
        let takes = SLOW.takes(12.0, 1.5).unwrap();
        let before = |along_m: f64| Seen {
            along_m,
            in_lane_m: 0.0,
            comes_m_s: -3.0,
        };
        assert!(SLOW.has_room(-3.0, takes, &[before(10.0)]));
        assert!(!SLOW.has_room(-3.0, takes, &[before(10.0), before(18.0)]));
        let fast = Slow {
            speed_m_s: 9.0,
            ..SLOW
        };
        assert_eq!(fast.takes(12.0, 1.5), None);
    }
}
