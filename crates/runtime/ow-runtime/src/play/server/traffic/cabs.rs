//! Cabs in traffic: a car that somebody has called, which goes along the lanes as every other
//! driver does, and picks its way to a place farther off than the roads that are known.

use super::buses::{Carrier, OFF_ASIDE_M, beside};
use super::emergency::LaneKey;
use super::riders::Ride;
use super::{JOIN_WITHIN_M, LEVELS_APART_M, Traffic};
use crate::play::server::PlayServer;
use crate::play::server::cabs::Leg;
use ow_math::DVec3;
use ow_traffic::RoadClass;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

/// What a cab is painted.
pub(super) const CAB_PAINT: [f32; 4] = [0.86, 0.5, 0.02, 1.0];
/// How far along the roads a cab picks its way at one time, in metres, and how short a way is
/// not worth picking.
const PICKS_WITHIN_M: f64 = 1_400.0;
const PICKS_BEYOND_M: f64 = 60.0;
/// How much of the way along the roads is set against how much nearer it leads: a way that is
/// a little longer is taken if it leads on.
const WAY_WEIGHS: f64 = 0.2;
/// How far short of the end of a lane the place is that a cab makes for, in metres.
const SHORT_OF_END_M: f64 = 8.0;
/// How hard a cab brakes to let somebody out, in metres per second squared, and how much
/// farther than that it goes to find the side of the road, in metres.
const BRAKES_M_S2: f64 = 2.0;
const PULLS_OVER_IN_M: f64 = 6.0;

impl Traffic {
    /// The lane the car of a number is in, or is turning into.
    fn lane_under(&self, id: u64) -> Option<LaneKey> {
        let car = self.cars.iter().find(|car| car.id == id)?;
        let here = (car.tile, car.lane);
        Some(car.turn.as_ref().and(car.next).unwrap_or(here))
    }

    /// How far each lane's end is from the start of `from`, in metres, along the ways that
    /// lead on from it.
    fn ways_from(&self, from: LaneKey) -> BTreeMap<LaneKey, f64> {
        let cell = |at: DVec3| [at.x, at.y, at.z].map(|m| (m / JOIN_WITHIN_M).floor() as i64);
        let mut starts: BTreeMap<[i64; 3], Vec<LaneKey>> = BTreeMap::new();
        for (tile, list) in &self.lanes {
            for (number, lane) in list.iter().enumerate() {
                let known = starts.entry(cell(lane.start)).or_default();
                known.push((*tile, number));
            }
        }
        let lane_of = |key: LaneKey| self.lanes.get(&key.0).and_then(|list| list.get(key.1));
        let Some(first) = lane_of(from) else {
            return BTreeMap::new();
        };
        let mut ways = BTreeMap::from([(from, first.length_m)]);
        let mut open = BinaryHeap::from([Reverse(((first.length_m * 1e3) as u64, from))]);
        while let Some(Reverse((_, key))) = open.pop() {
            let (Some(lane), Some(gone_m)) = (lane_of(key), ways.get(&key).copied()) else {
                continue;
            };
            let Some(way) = lane.end_direction().filter(|_| gone_m < PICKS_WITHIN_M) else {
                continue;
            };
            let [x, y, z] = cell(lane.end);
            for by in 0..27_i64 {
                let near = [x + by % 3 - 1, y + by / 3 % 3 - 1, z + by / 9 - 1];
                for next in starts.get(&near).into_iter().flatten() {
                    let Some(onto) = lane_of(*next) else {
                        continue;
                    };
                    let leads = lane.end.distance(onto.start) <= JOIN_WITHIN_M
                        && (lane.exit_height_m() - onto.entry_height_m()).abs() <= LEVELS_APART_M
                        && way.dot(onto.start_direction) > -0.5;
                    let there_m = gone_m + onto.length_m;
                    if leads && ways.get(next).is_none_or(|known| there_m < *known) {
                        ways.insert(*next, there_m);
                        open.push(Reverse(((there_m * 1e3) as u64, *next)));
                    }
                }
            }
        }
        ways
    }

    /// Has the cab of a number make for the end of the lane that leads best towards `to`, of
    /// those whose roads are known. Returns whether there is one.
    pub(in crate::play::server) fn head_towards(&mut self, id: u64, to: DVec3) -> bool {
        let Some(from) = self.lane_under(id) else {
            return false;
        };
        let best = self
            .ways_from(from)
            .into_iter()
            .filter(|(key, way_m)| *key != from && *way_m > PICKS_BEYOND_M)
            .filter_map(|(key, way_m)| {
                let lane = self.lanes.get(&key.0)?.get(key.1)?;
                let worth_m = lane.end.distance(to) + way_m * WAY_WEIGHS;
                (lane.class != RoadClass::Motorway).then_some((
                    worth_m,
                    key,
                    (lane.length_m - lane.end_back_m - SHORT_OF_END_M).max(0.0),
                ))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, goal, gone_m)) = best else {
            return false;
        };
        let ways = self.ways_to(goal, gone_m);
        if !ways.contains_key(&from) {
            return false;
        }
        self.set_goal(id, (goal, gone_m), &ways);
        true
    }

    /// How far the cab of a number still has to go to where it makes for, in metres.
    pub(in crate::play::server) fn errand_left_m(&self, id: u64) -> Option<f64> {
        let car = self.cars.iter().find(|car| car.id == id)?;
        let lane = self.lanes.get(&car.tile)?.get(car.lane)?;
        let way_m = car.errand_way_m((car.tile, car.lane))?;
        Some(way_m - lane.gone_m(car.driver.along_m))
    }

    /// Has the cab of a number stop at the side of the road as soon as it can. Returns
    /// whether it has found where.
    pub(in crate::play::server) fn pull_over(&mut self, id: u64) -> bool {
        let Some(car) = self
            .cars
            .iter()
            .find(|car| car.id == id && car.turn.is_none())
        else {
            return false;
        };
        let key = (car.tile, car.lane);
        let Some(lane) = self.lanes.get(&key.0).and_then(|list| list.get(key.1)) else {
            return false;
        };
        let speed_m_s = car.driver.speed_m_s;
        let front_m = lane.gone_m(car.driver.along_m) + car.half_m.1;
        let gone_m = front_m + speed_m_s * speed_m_s / (2.0 * BRAKES_M_S2) + PULLS_OVER_IN_M;
        if gone_m > lane.length_m - lane.end_back_m {
            // Past the junction, then, unless it stands at it.
            return false;
        }
        let ways = BTreeMap::from([(key, gone_m)]);
        self.set_goal(id, (key, gone_m), &ways);
        true
    }

    /// Lets go every cab that is not one of these.
    pub(in crate::play::server) fn dismiss_cabs_but(&mut self, wanted: &BTreeSet<u64>) {
        let free: Vec<u64> = self
            .cars
            .iter()
            .filter(|car| car.ride == Ride::Cab && car.is_wanted() && !wanted.contains(&car.id))
            .map(|car| car.id)
            .collect();
        for id in free {
            self.dismiss_responder(id);
        }
    }
}

impl PlayServer {
    /// Notes where a cab stands open, for the checks.
    pub(in crate::play::server) fn note_cab_doors(&mut self) {
        let open = self.cab_carriers().find(|cab| cab.is_open);
        self.traffic.watch.cab_door = open.and_then(|cab| cab.doors.first().copied());
    }

    /// The cabs that players have called, for those who get in and out of them.
    pub(super) fn cab_carriers(&self) -> impl Iterator<Item = Carrier> + '_ {
        self.cabs_called().filter_map(|(caller, drive)| {
            let car = self.traffic.cars.iter().find(|car| car.id == drive.car)?;
            let aside_m = car.half_m.0 + OFF_ASIDE_M;
            Some(Carrier {
                id: car.id,
                name: "cab",
                place: car.place,
                heading_rad: car.heading_rad,
                speed_m_s: car.driver.speed_m_s,
                // The kerb's side first.
                doors: [aside_m, -aside_m]
                    .map(|right_m| beside(car.place, car.heading_rad, 0.0, right_m))
                    .to_vec(),
                is_open: car.is_at_errand()
                    && car.wreck_s.is_none()
                    && matches!(
                        drive.leg,
                        Leg::Waits(_) | Leg::MovesOff(_) | Leg::PullsOver { .. }
                    ),
                runs: car.wreck_s.is_none(),
                fare: drive.cents as f64 / 100.0,
                cab: None,
                called_by: Some(caller),
            })
        })
    }
}
