//! Who turns left from where at a junction with lights, and how traffic keeps to the lane in
//! the middle of a street or goes by beside it.

use super::junctions::{RoadEnd, Stop, is_corner, is_left};
use super::timing::{Lit, along_street_m};
use super::{Lane, SHORTEST_LANE_M, SHORTEST_ONE_WAY_M, TWO_WAY_FROM_M};
use ow_built::{LeftLane, Pocket, Road, Ways};
use ow_geo::TileId;
use ow_math::{DVec3, wrap_angle};
use ow_traffic::{Arm, Control, RoadClass, SignalSite};
use std::f64::consts::PI;

/// Cars do not take a road that leads back by more than this, in radians.
const LEADS_BACK_RAD: f64 = 2.0 * PI / 3.0;
/// How much of the other side of a street those who come there need from the middle of their
/// way, in metres: half a car and some room.
const COMES_BY_M: f64 = 1.05;
/// How far left of the middle of their lane they drive beside one for turning left, in metres:
/// then a bicycle has room on their other side also where the street is narrow.
const LEAVES_BICYCLES_M: f64 = 0.25;

/// The end of a road where it meets others.
#[derive(Debug, Clone, Copy)]
pub(super) struct End {
    pub(super) end: RoadEnd,
    pub(super) arm: Arm,
    /// How wide and how long the road is, in metres.
    pub(super) width_m: f64,
    pub(super) length_m: f64,
    /// Whether cars come to the junction by it, and whether they leave by it.
    pub(super) comes: bool,
    pub(super) leaves: bool,
}

impl End {
    /// Whether there are lanes on it that cars come to the junction by, and ones they leave by:
    /// none where a road is too short, and one way alone where it is narrow.
    fn has_lanes(&self) -> (bool, bool) {
        let is_two_way = self.comes && self.leaves;
        let (_, at_end) = self.end;
        if is_two_way {
            let is_long = self.length_m >= SHORTEST_LANE_M;
            let is_wide = self.width_m >= TWO_WAY_FROM_M;
            (
                is_long && (is_wide || at_end),
                is_long && (is_wide || !at_end),
            )
        } else {
            let is_long = self.length_m >= SHORTEST_ONE_WAY_M;
            (self.comes && is_long, self.leaves && is_long)
        }
    }

    /// Which ways cars that come by it may go on by the others.
    fn ways(&self, others: &[Self]) -> Ways {
        let mut ways = Ways::default();
        if !self.has_lanes().0 {
            return ways;
        }
        let from_rad = self.arm.heading_rad + PI;
        for other in others.iter().filter(|other| other.has_lanes().1) {
            let to_rad = other.arm.heading_rad;
            if other.end == self.end || wrap_angle(to_rad - from_rad).abs() > LEADS_BACK_RAD {
                continue;
            }
            if is_left(from_rad, to_rad) {
                ways.left = true;
            } else if is_corner(from_rad, to_rad) {
                ways.right = true;
            } else {
                ways.on = true;
            }
        }
        ways
    }

    /// Whether cars that come by another end come towards those that come by this one.
    fn faces(&self, other: &Self) -> bool {
        (self.arm.heading_rad - other.arm.heading_rad).cos() < 0.0
    }
}

/// Works out for the stops of a junction with lights, in the order of its `ends`, from where
/// cars turn left and how its lights are run. `road` gives a road by its number.
pub(super) fn lay_left_lanes<'a>(
    stops: &mut [Stop],
    ends: &[End],
    road: impl Fn(usize) -> Option<&'a Road>,
    (tile, middle): (TileId, DVec3),
) {
    let group_of = |stop: &Stop| match stop.control {
        Control::Lights(group) => Some(group),
        _ => None,
    };
    let groups: Vec<Option<u8>> = stops.iter().map(group_of).collect();
    for (stop, end) in stops.iter_mut().zip(ends) {
        stop.ways = end.ways(ends);
        stop.left = road(end.end.0).map_or(LeftLane::Shared, |road| {
            LeftLane::of(road, end.length_m, stop.ways, stop.back_m)
        });
    }
    // Those of the same street who come the other way.
    let facing = |of: usize| {
        let (group, end) = (groups.get(of).copied().flatten(), ends.get(of));
        let groups = groups.iter().copied().enumerate();
        groups.filter_map(move |(other, its)| {
            let (one, two) = (end?, ends.get(other)?);
            (other != of && group.is_some() && its == group && one.faces(two)).then_some(other)
        })
    };
    let all: Vec<(Ways, LeftLane)> = stops.iter().map(|stop| (stop.ways, stop.left)).collect();
    let has_arrow: Vec<bool> = (0..all.len())
        .map(|of| {
            let is_crossed = facing(of).any(|other| {
                all.get(other)
                    .is_some_and(|(ways, _)| ways.on || ways.right)
            });
            is_crossed && all.get(of).is_some_and(|(_, left)| left.is_own())
        })
        .collect();
    let mut site = SignalSite {
        own: stops
            .first()
            .map_or(0.0, |stop| (stop.junction % 1_024) as f64 / 1_024.0),
        ..SignalSite::default()
    };
    for (group, has) in groups.iter().zip(&has_arrow) {
        if let Some(lefts) = group.and_then(|group| site.lefts.get_mut(usize::from(group))) {
            *lefts |= has;
        }
    }
    let main = |wanted: u8| {
        ends.iter()
            .zip(&groups)
            .filter(move |(_, group)| **group == Some(wanted))
            .map(|(end, _)| end.arm)
    };
    let size = |wanted: u8| main(wanted).map(|arm| size_of(arm.class)).max();
    site.is_greater = size(0) > size(1);
    site.along_m = main(0)
        .next()
        .map_or(0.0, |arm| along_street_m(tile, middle, arm.heading_rad));
    for (of, (stop, end)) in stops.iter_mut().zip(ends).enumerate() {
        let met = |other: usize| all.get(other).map(|(_, left)| *left);
        stop.lit = Lit {
            site,
            has_arrow: has_arrow.get(of) == Some(&true),
            goes_with_lefts: facing(of).all(|other| has_arrow.get(other) != Some(&true)),
        };
        let others_m = facing(of).filter_map(met).map(|left| match left {
            LeftLane::Middle(pocket) => drives_by_m(&pocket),
            _ => end.width_m * 0.25,
        });
        stop.faces_m = others_m
            .fold(f64::INFINITY, f64::min)
            .min(end.width_m * 0.5)
            - COMES_BY_M;
    }
}

/// How far right of the middle of the street those drive who go by a lane for turning left, in
/// metres.
fn drives_by_m(pocket: &Pocket) -> f64 {
    pocket.others_m() - LEAVES_BICYCLES_M
}

/// How large a road is beside others.
fn size_of(class: RoadClass) -> u8 {
    match class {
        RoadClass::Major => 2,
        RoadClass::Minor => 1,
        RoadClass::Motorway | RoadClass::Street => 0,
    }
}

impl Lane {
    /// The lane for turning left in the middle of its street that this one comes up to, if there
    /// is one, and the one it comes by where it begins.
    pub(super) fn pockets(&self) -> (Option<&Pocket>, Option<&Pocket>) {
        (self.pocket_ahead.as_ref(), self.pocket_behind.as_ref())
    }

    /// How far right of the middle of the lane traffic drives where there is a lane for turning
    /// left beside it or to get into, in metres: none where there is not.
    pub(super) fn bends_to_m(&self, along_m: f64, is_left: bool) -> Option<f64> {
        let gone_m = self.gone_m(along_m);
        let (ahead, behind) = self.pockets();
        let at = |pocket: &Pocket, from_end_m: f64, is_left: bool| {
            let open = pocket.open(from_end_m);
            let to_m = if is_left { 0.0 } else { drives_by_m(pocket) };
            (open > 0.0).then_some((to_m - self.side_m) * open)
        };
        ahead
            .and_then(|pocket| at(pocket, self.length_m - gone_m, is_left))
            .or_else(|| behind.and_then(|pocket| at(pocket, gone_m, false)))
    }

    /// How far before the end of the lane, as [`Lane::left_m`] has it, the lane for turning left
    /// begins to open, in metres, or 0 where there is none.
    pub(super) fn bends_before_m(&self) -> f64 {
        self.pocket_ahead
            .map_or(0.0, |pocket| pocket.reaches_m() - self.end_back_m)
    }

    /// Whether somebody who is so far right of the middle of the street is in the lane for
    /// turning left, when they have gone so far along this one, in metres.
    pub(super) fn is_in_left_lane(&self, gone_m: f64, right_m: f64) -> bool {
        self.pocket_ahead.is_some_and(|pocket| {
            right_m.abs() < pocket.half_wide_m() && pocket.open(self.length_m - gone_m) >= 1.0
        })
    }
}
