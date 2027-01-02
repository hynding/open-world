//! The streets a driver can come along the wrong way.

use super::super::occasions::nearest_m;
use super::Traffic;
use super::works::on_lane;
use ow_geo::Geodetic;
use ow_math::DVec3;
use std::f64::consts::PI;

/// How far apart the places of such a way are, and how long it is at least, in metres.
const EVERY_M: f64 = 2.0;
const LEAST_M: f64 = 70.0;
/// How far from the ends of the lane it stays, in metres.
const FROM_ENDS_M: f64 = 9.0;
/// How near a player it comes, at most, and how far off it begins, at least, in metres.
const PASSES_WITHIN_M: f64 = 45.0;
const BEGINS_BEYOND_M: f64 = 55.0;

/// Places one after the other, each with the heading of whoever goes there, in radians.
type Way = Vec<(Geodetic, f64)>;

impl Traffic {
    /// The way along a lane near one of `players` against the direction of its traffic: each
    /// place with the heading of whoever goes there, in radians. One-way streets come first,
    /// then those whose way is longest.
    pub(in crate::play::server) fn wrong_way_near(&self, players: &[DVec3]) -> Option<Way> {
        let mut best: Option<((bool, f64), Way)> = None;
        for lanes in self.lanes.values() {
            for lane in lanes.iter().filter(|lane| lane.index == 0) {
                let first_m = lane.start_back_m + FROM_ENDS_M;
                let last_m = lane.length_m - lane.end_back_m - FROM_ENDS_M;
                let long_m = last_m - first_m;
                if long_m < LEAST_M {
                    continue;
                }
                let is_one_way = !lanes
                    .iter()
                    .any(|other| other.road == lane.road && other.forward != lane.forward);
                let rank = (is_one_way, long_m);
                if best.as_ref().is_some_and(|(least, _)| *least >= rank) {
                    continue;
                }
                let steps = (long_m / EVERY_M) as u32;
                let way: Way = (0..=steps)
                    .filter_map(|step| on_lane(lane, last_m - f64::from(step) * EVERY_M, 0.0))
                    .map(|(at, heading_rad)| (at, heading_rad + PI))
                    .collect();
                let away_m = |at: &Geodetic| nearest_m(players, at.to_ecef());
                let passes_m = way
                    .iter()
                    .map(|(at, _)| away_m(at))
                    .fold(f64::MAX, f64::min);
                let begins_m = way.first().map_or(0.0, |(at, _)| away_m(at));
                if passes_m < PASSES_WITHIN_M && begins_m > BEGINS_BEYOND_M {
                    best = Some((rank, way));
                }
            }
        }
        best.map(|(_, way)| way)
    }
}
