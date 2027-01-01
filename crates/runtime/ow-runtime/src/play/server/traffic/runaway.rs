//! A driver in traffic who runs from the police: the car goes as fast as one with a siren, over
//! red lights and round whoever is in its way, from one place to the next.

use super::emergency::LaneKey;
use super::{Ride, Traffic, TrafficCar};
use crate::play::server::occasions::nearest_m;
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng};
use ow_traffic::RoadClass;

/// How far off the players whoever begins to run may be, in metres.
const BEGINS_M: (f64, f64) = (30.0, 170.0);
/// How far off the players the places are that they run to, in metres, and how long the way
/// there is at least.
const RUNS_TO_M: (f64, f64) = (40.0, 420.0);
const LEAST_WAY_M: f64 = 160.0;
/// How many places are tried.
const TRIES: usize = 12;
/// How far from the ends of a lane such a place is, in metres.
const FROM_ENDS_M: f64 = 12.0;
/// How near the place they run to is when they think of the next one, in metres.
const THINKS_ON_M: f64 = 45.0;

/// How a car is that runs, for those who are after it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Runaway {
    pub(in crate::play::server) place: Geodetic,
    pub(in crate::play::server) heading_rad: f64,
    pub(in crate::play::server) speed_m_s: f64,
    /// How long it has stood, in seconds.
    pub(in crate::play::server) stood_s: f64,
    /// Whether it drives no more.
    pub(in crate::play::server) is_wrecked: bool,
    /// Whether it has come to where its driver wanted to go.
    pub(in crate::play::server) is_there: bool,
    /// Half its width and half its length, in metres.
    pub(in crate::play::server) half_m: (f64, f64),
}

impl TrafficCar {
    /// Whether it is somebody's own car that just drives along.
    fn may_run(&self) -> bool {
        self.ride == Ride::Car
            && self.errand.is_none()
            && self.turn.is_none()
            && self.wreck_s.is_none()
            && self.parks.is_none()
            && self.fills.is_none()
            && self.yard.is_none()
            && self.rider.is_none()
            && self.halted_s <= 0.0
            && !self.is_flat
            && !self.is_broken
            && !self.is_off_the_lanes()
    }
}

impl Traffic {
    /// Has the driver of a car near some players begin to run. Returns its number.
    pub(in crate::play::server) fn begins_to_run(
        &mut self,
        players: &[DVec3],
        rng: &mut SeededRng,
    ) -> Option<u64> {
        let mut near: Vec<(f64, u64)> = (self.cars.iter().filter(|car| car.may_run()))
            .map(|car| (nearest_m(players, car.place.to_ecef()), car.id))
            .filter(|(away_m, _)| (BEGINS_M.0..BEGINS_M.1).contains(away_m))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let ids: Vec<u64> = near.into_iter().map(|(_, id)| id).take(4).collect();
        ids.into_iter().find(|id| self.runs_on(*id, players, rng))
    }

    /// Has one who runs make for somewhere else near the players. Returns whether a way leads
    /// anywhere.
    fn runs_on(&mut self, id: u64, players: &[DVec3], rng: &mut SeededRng) -> bool {
        let Some(from) = self.cars.iter().find(|car| car.id == id).map(|car| {
            let here = (car.tile, car.lane);
            car.turn.as_ref().and(car.next).unwrap_or(here)
        }) else {
            return false;
        };
        let places: Vec<(LaneKey, f64)> = (self.lanes.iter())
            .flat_map(|(tile, list)| {
                let lanes = list.iter().enumerate();
                lanes.map(move |(number, lane)| ((*tile, number), lane))
            })
            .filter(|(key, lane)| {
                let (least_m, most_m) = RUNS_TO_M;
                *key != from
                    && lane.class != RoadClass::Motorway
                    && lane.index + 1 == lane.of
                    && lane.length_m > FROM_ENDS_M * 3.0
                    && (least_m..most_m).contains(&nearest_m(players, lane.end))
            })
            .map(|(key, lane)| (key, lane.length_m - lane.end_back_m - FROM_ENDS_M))
            .filter(|(_, gone_m)| *gone_m > FROM_ENDS_M)
            .collect();
        for _ in 0..TRIES.min(places.len()) {
            let (goal, gone_m) = places[rng.index(places.len())];
            let ways = self.ways_to(goal, gone_m);
            if ways.get(&from).is_some_and(|way_m| *way_m > LEAST_WAY_M) {
                self.set_goal(id, (goal, gone_m), &ways);
                return true;
            }
        }
        false
    }

    /// The car of a number that runs, unless it is gone. Its driver thinks of the next place to
    /// go to before they come to the last one.
    pub(in crate::play::server) fn runaway(
        &mut self,
        id: u64,
        players: &[DVec3],
        rng: &mut SeededRng,
    ) -> Option<Runaway> {
        let car = self.cars.iter().find(|car| car.id == id)?;
        let goal = car.errand_lane();
        let is_nearly_there = car.turn.is_none()
            && goal == Some((car.tile, car.lane))
            && goal
                .and_then(|(tile, number)| self.lanes.get(&tile)?.get(number))
                .and_then(|lane| car.errand_ahead_m(lane, Some(lane)))
                .is_some_and(|ahead_m| ahead_m < THINKS_ON_M);
        let runaway = Runaway {
            place: car.place,
            heading_rad: car.heading_rad,
            speed_m_s: car.driver.speed_m_s,
            stood_s: self.responder(id).map_or(0.0, |car| car.stood_s),
            is_wrecked: car.wreck_s.is_some(),
            is_there: car.is_at_errand(),
            half_m: car.half_m,
        };
        if is_nearly_there && !runaway.is_wrecked {
            self.runs_on(id, players, rng);
        }
        Some(runaway)
    }

    /// The police cars that could go after somebody at a place, the nearest first: those that
    /// drive about within so many metres.
    pub(in crate::play::server) fn patrols_near(&self, at: Geodetic, within_m: f64) -> Vec<u64> {
        let at = at.to_ecef();
        let mut near: Vec<(f64, u64)> = self
            .patrols()
            .map(|(id, place)| (place.to_ecef().distance(at), id))
            .filter(|(away_m, _)| *away_m < within_m)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.into_iter().map(|(_, id)| id).collect()
    }
}
