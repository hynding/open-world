//! Police cars that stand across a road, so that nobody drives by them on it.
//!
//! They are cars of the traffic like the others: each has come to its place on its lane and
//! stays there, turned across it, until it is let go. So those who drive up behind it wait,
//! and whoever runs into it wrecks it as any other car.

use super::emergency::{LaneKey, Service, standing_at};
use super::{
    JOIN_WITHIN_M, LEVELS_APART_M, PutOut, Shapes, Traffic, TrafficCar, moved_aside, put_out,
};
use ow_entity::World;
use ow_geo::Geodetic;
use ow_math::{DVec3, wrap_angle};
use ow_port_physics::PhysicsPort;
use ow_traffic::RoadClass;

/// How far a car that stands across its lane is turned from the way the lane goes, in radians:
/// to the left, so that they stand nose to nose over the middle of the road.
const ACROSS_RAD: f64 = -1.25;
/// The most lanes the police close, both ways together.
const MOST_LANES: usize = 4;
/// How far from each end of a road they stand at least, in metres.
const FROM_ENDS_M: f64 = 16.0;
/// How many roads on they look for a place.
const ROADS_ON: usize = 8;
/// How near its place no other car may be, in metres.
const ROOM_M: f64 = 9.0;
/// How far a car drives while it turns back into its lane, in metres.
const STRAIGHTENS_IN_M: f64 = 6.0;

/// Where the police have closed a road.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::play::server) struct Closed {
    /// The numbers of their cars, and where each stands.
    pub(in crate::play::server) cars: Vec<(u64, Geodetic)>,
    /// The compass direction whoever is to be stopped comes in, in radians.
    pub(in crate::play::server) heading_rad: f64,
}

impl TrafficCar {
    /// How far it is turned across its lane, in radians, after it has driven `step_m` more
    /// metres. One that was let go turns back into the lane as it drives.
    pub(super) fn turned_across(&mut self, step_m: f64) -> f64 {
        if !self.is_wanted() {
            let left = 1.0 - (step_m / STRAIGHTENS_IN_M).clamp(0.0, 1.0);
            self.across_rad *= left;
            if self.across_rad.abs() < 0.01 {
                self.across_rad = 0.0;
            }
        }
        self.across_rad
    }
}

impl Traffic {
    /// The lane somebody drives along who is at a place and faces a compass direction, in
    /// radians, and how far along it they are, in metres.
    fn lane_driven(&self, place: Geodetic, heading_rad: f64) -> Option<(LaneKey, f64)> {
        let at = place.to_ecef();
        let lanes = self.lanes.iter().flat_map(|(tile, list)| {
            let lanes = list.iter().enumerate();
            lanes.map(move |(number, lane)| ((*tile, number), lane))
        });
        lanes
            .filter_map(|(key, lane)| {
                let (off_m, gone_m) = lane.is_driven_by(place, heading_rad, at)?;
                Some((off_m, key, gone_m))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, key, gone_m)| (key, gone_m))
    }

    /// The lane that goes on the straightest from the end of another.
    fn straight_on(&self, from: LaneKey) -> Option<LaneKey> {
        let lane = self.lanes.get(&from.0)?.get(from.1)?;
        let way = lane.end_direction()?;
        let mut best: Option<(f64, LaneKey)> = None;
        for (tile, list) in &self.lanes {
            for (number, other) in list.iter().enumerate() {
                let straight = other.start_direction.dot(way);
                let leads = (*tile, number) != from
                    && other.start.distance(lane.end) <= JOIN_WITHIN_M
                    && (other.entry_height_m() - lane.exit_height_m()).abs() <= LEVELS_APART_M
                    && straight > 0.0;
                if leads && best.is_none_or(|(known, _)| straight > known) {
                    best = Some((straight, (*tile, number)));
                }
            }
        }
        best.map(|(_, key)| key)
    }

    /// Has police cars numbered from `first` on stand across the road that somebody drives
    /// along who is at `place` and faces `heading_rad`, at least `ahead_m` metres on. They are
    /// put out where none of `players` is near enough to see it. Nothing when there is no
    /// place for them.
    pub(in crate::play::server) fn close_road(
        &mut self,
        first: u64,
        (place, heading_rad): (Geodetic, f64),
        ahead_m: f64,
        players: &[DVec3],
        shapes: &Shapes,
        (world, physics): (&mut World, &mut dyn PhysicsPort),
    ) -> Option<Closed> {
        let (mut key, gone_m) = self.lane_driven(place, heading_rad)?;
        // How far on along the lane it is to be at least; less than 0 for further back.
        let mut from_m = gone_m + ahead_m;
        let mut found = None;
        for _ in 0..ROADS_ON {
            let lane = self.lanes.get(&key.0)?.get(key.1)?;
            let at_m = from_m.max(lane.start_back_m + FROM_ENDS_M);
            let is_long_enough = at_m <= lane.length_m - lane.end_back_m - FROM_ENDS_M;
            if is_long_enough
                && lane.class != RoadClass::Motorway
                && let Some(spots) = self.across(key, at_m)
                && self.is_out_of_the_way(&spots, players)
            {
                found = Some(spots);
                break;
            }
            from_m -= lane.length_m;
            key = self.straight_on(key)?;
        }
        let spots = found?;
        let heading_rad = spots
            .iter()
            .find(|spot| spot.0 == key)
            .map_or(0.0, |spot| spot.3);
        let mut cars = Vec::new();
        for (index, (lane_key, along_m, at, way_rad)) in spots.into_iter().enumerate() {
            let Some(lane) = self
                .lanes
                .get(&lane_key.0)
                .and_then(|list| list.get(lane_key.1))
            else {
                continue;
            };
            let id = first + index as u64;
            let mut car = put_out(
                PutOut {
                    id,
                    home: (lane_key.0, lane_key.1, usize::MAX),
                    ride: Service::Police.ride(),
                    shape: shapes.car,
                    person_m: shapes.person,
                },
                lane,
                (along_m, at, wrap_angle(way_rad + ACROSS_RAD)),
                &self.rules,
                None,
                world,
                physics,
            );
            car.driver.speed_m_s = 0.0;
            car.across_rad = ACROSS_RAD;
            car.errand = Some(standing_at(lane_key, lane.gone_m(along_m) + car.half_m.1));
            cars.push((id, at));
            self.cars.push(car);
        }
        Some(Closed { cars, heading_rad })
    }

    /// A place on each lane of the road that a lane is of, beside `gone_m` metres along it:
    /// the lane, how far along its line, where that is and which way the lane goes there.
    /// Nothing when there are too many.
    fn across(&self, key: LaneKey, gone_m: f64) -> Option<Vec<(LaneKey, f64, Geodetic, f64)>> {
        let list = self.lanes.get(&key.0)?;
        let lane = list.get(key.1)?;
        let on_line_m = lane.gone_m(gone_m);
        let of_road = list
            .iter()
            .enumerate()
            .filter(|(_, other)| other.road == lane.road);
        let spots: Vec<_> = of_road
            .filter_map(|(number, other)| {
                let (at, way_rad) = other.place(on_line_m, other.height_m(on_line_m))?;
                Some(((key.0, number), on_line_m, at, way_rad))
            })
            .collect();
        (spots.len() <= MOST_LANES).then_some(spots)
    }

    /// Whether no player is near enough to see what is put out at these places, and no car
    /// is in the way.
    fn is_out_of_the_way(
        &self,
        spots: &[(LaneKey, f64, Geodetic, f64)],
        players: &[DVec3],
    ) -> bool {
        spots.iter().all(|(_, _, at, _)| {
            let at = at.to_ecef();
            let is_near = |other: &DVec3| other.distance(at) <= self.emergency.out_of_sight_m;
            !players.iter().any(is_near)
                && (self.cars.iter()).all(|car| car.place.to_ecef().distance(at) > ROOM_M)
        })
    }

    /// Whether the car of a number still stands across its road, as whole as it came.
    pub(in crate::play::server) fn blocks(&self, id: u64) -> bool {
        let car = self.cars.iter().find(|car| car.id == id);
        car.is_some_and(|car| car.is_at_errand() && car.wreck_s.is_none())
    }
}

/// A place beside another, `ahead_m` metres on and `right_m` to the right for whoever faces
/// `heading_rad`, on the same level.
pub(in crate::play::server) fn placed(
    at: Geodetic,
    heading_rad: f64,
    ahead_m: f64,
    right_m: f64,
) -> Geodetic {
    let on = moved_aside(at, heading_rad - std::f64::consts::FRAC_PI_2, ahead_m);
    moved_aside(on, heading_rad, right_m)
}
