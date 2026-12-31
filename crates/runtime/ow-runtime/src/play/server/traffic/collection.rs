//! Garbage trucks: on the morning a neighbourhood has its bins emptied, one goes along its
//! streets, stands before each house, and lifts the bin there with an arm on its right side.
//!
//! One is a car in traffic that keeps to streets with bins and stops at them as a bus does
//! at its stops, only that nobody gets on.

use super::{CarShape, Lane, Ride, Slot, Traffic, TrafficCar};
use crate::garbage_truck_mesh::{ARM_BEHIND_FRONT_M, GARBAGE_TRUCK_M, KEEPS_OFF_EDGE_M};
use ow_built::{BINS_APART_M, KerbBins};
use ow_entity::World;
use ow_geo::{Geodetic, TileId};
use ow_math::{DVec3, SeededRng};
use ow_session::{Appearance, StandIn};
use ow_traffic::{CollectionRules, RoadClass, round_of};
use std::collections::BTreeSet;

/// What the trucks are painted.
pub(super) const TRUCK_PAINT: [f32; 4] = [0.72, 0.74, 0.72, 1.0];
/// How far past the edge of a lane the bins that stand by it are, at most, in metres.
const BINS_BESIDE_M: f64 = 3.0;
/// The fewest houses with bins on a street for a truck to begin its round there.
const BEGINS_FROM: usize = 2;
/// Between which shares of the street from its start a truck begins.
const BEGINS: (f64, f64) = (0.05, 0.3);
/// How far ahead of its front a driver sees the next bins, in metres.
const SEES_BINS_M: f64 = 40.0;
/// Of the time a truck stands before a house, from which share to which the arm is out,
/// and from which to which the bin is up over the truck.
const REACHES: (f64, f64) = (0.12, 0.88);
const TIPS: (f64, f64) = (0.34, 0.66);
/// How many times a tile is halved to make a neighbourhood that is all on one round.
const NEIGHBOURHOOD_LEVELS: u8 = 2;
/// Mixed into the number of a tile for its trucks.
const TRUCK_SALT: u64 = 0x6269_6e73;

/// Which round the houses of a tile are on.
pub(crate) fn round_of_tile(tile: TileId) -> u8 {
    let mut whole = tile;
    for _ in 0..NEIGHBOURHOOD_LEVELS {
        whole = whole.parent().unwrap_or(whole);
    }
    round_of((u64::from(whole.x) << 32) | u64::from(whole.y))
}

/// The size and stance of a garbage truck whose balance point is `ground_drop` metres above
/// the road.
pub(super) fn shape(ground_drop: f32) -> CarShape {
    CarShape {
        size: GARBAGE_TRUCK_M,
        ground_drop,
    }
}

/// How far right of the middle of a lane a truck `wide_m` metres wide keeps that stops at the
/// kerb along it, in metres.
pub(super) fn keeps_m(lane: &Lane, wide_m: f32) -> f64 {
    if lane.class == RoadClass::Street && lane.index + 1 == lane.of {
        let half_m = f64::from(wide_m) * 0.5;
        (lane.half_wide_m - half_m - KEEPS_OFF_EDGE_M).max(0.0)
    } else {
        0.0
    }
}

/// Puts the bins of a tile's houses on the lanes beside them, and places for trucks to
/// appear at on those lanes.
pub(super) fn add_bins(bins: &[KerbBins], lanes: &mut [Lane], seed: u64) {
    if lanes.iter().all(|lane| lane.class != RoadClass::Street) {
        return;
    }
    for bins in bins {
        let at = Geodetic::from_degrees(bins.point.latitude_deg, bins.point.longitude_deg, 0.0)
            .to_ecef();
        let nearest = lanes
            .iter()
            .enumerate()
            .filter(|(_, lane)| lane.class == RoadClass::Street && lane.index + 1 == lane.of)
            .filter_map(|(number, lane)| {
                let (gone_m, beside_m) = lane.beside(at)?;
                (beside_m > 0.0 && beside_m < lane.edge_m() + BINS_BESIDE_M)
                    .then_some((number, gone_m, beside_m))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((number, gone_m, _)) = nearest
            && let Some(lane) = lanes.get_mut(number)
        {
            // Of the two the arm takes the further one.
            let front_m = gone_m + BINS_APART_M * 0.5 + f64::from(ARM_BEHIND_FRONT_M);
            // Not over the line it would wait at for the junction.
            if front_m < lane.length_m - lane.end_back_m {
                lane.bins_m.push(front_m);
            }
        }
    }
    for (number, lane) in lanes.iter_mut().enumerate() {
        lane.bins_m.sort_by(f64::total_cmp);
        if lane.bins_m.len() < BEGINS_FROM {
            continue;
        }
        let mut rng = SeededRng::new(seed ^ TRUCK_SALT).fork(number as u64);
        let id = rng.next_u64();
        let gone_m = lane.length_m * rng.range(BEGINS.0, BEGINS.1);
        let along_m = if lane.forward {
            gone_m
        } else {
            lane.length_m - gone_m
        };
        let Some((home, _)) = lane.place(along_m, 0.0) else {
            continue;
        };
        lane.slots.push(Slot {
            id,
            along_m,
            home: home.to_ecef(),
            off_below: 0.0,
            out: false,
            ride: Ride::GarbageTruck,
        });
    }
}

/// Where the trucks among the cars in traffic are, in Earth-centred metres.
pub(super) fn places(cars: &[TrafficCar]) -> Vec<DVec3> {
    let trucks = cars.iter().filter(|car| car.ride == Ride::GarbageTruck);
    trucks.map(|car| car.place.to_ecef()).collect()
}

impl TrafficCar {
    /// How far through its stand before a house a garbage truck is, 0 to 1, if it stands
    /// before one.
    fn emptied_share(&self, stands_s: f64) -> Option<f64> {
        let stood_s = self.stood_s().filter(|_| self.ride == Ride::GarbageTruck)?;
        Some((stood_s / stands_s.max(1e-3)).clamp(0.0, 1.0))
    }
}

impl Traffic {
    /// Notes which tiles have their bins emptied and which are swept at a moment, whose `local_hours` count the
    /// hours of local time from 1 January 1970.
    pub(super) fn begin_rounds(&mut self, local_hours: f64) {
        let rounds = self.collection.trucks_out(local_hours);
        self.collecting = self.tiles_on(rounds);
        self.sweeping = self.tiles_on(self.collection.sweepers_out(local_hours));
    }

    /// The tiles there are that are on one of some rounds, one bit for each.
    fn tiles_on(&self, rounds: u8) -> BTreeSet<TileId> {
        if rounds == 0 {
            return BTreeSet::new();
        }
        let tiles = self.lanes.keys().copied();
        tiles
            .filter(|tile| rounds & (1 << round_of_tile(*tile)) != 0)
            .collect()
    }

    /// How a garbage truck's bins are emptied.
    pub(in crate::play::server) fn collection(&self) -> &CollectionRules {
        &self.collection
    }

    /// The garbage and the ice cream trucks and the sweepers that are out, by their numbers, and where each is.
    pub(super) fn trucks(&self) -> Vec<(u64, Ride, Geodetic)> {
        let is_one = |ride| {
            matches!(
                ride,
                Ride::GarbageTruck | Ride::IceCreamTruck | Ride::Sweeper
            )
        };
        let trucks = self.cars.iter().filter(|car| is_one(car.ride));
        trucks.map(|car| (car.id, car.ride, car.place)).collect()
    }

    /// Whether a truck may come out at a place, given where those that are out are.
    pub(super) fn has_room_for_truck(rules: &CollectionRules, out: &[DVec3], at: DVec3) -> bool {
        out.iter()
            .all(|other| other.distance(at) > rules.trucks_apart_m)
    }

    /// The fastest a car goes for the bins on its lane, in metres per second.
    pub(super) fn round_m_s(&self, car: &TrafficCar, lane: &Lane) -> f64 {
        let is_near = car.ride == Ride::GarbageTruck
            && self
                .stop_ahead_of(car, lane)
                .is_some_and(|(_, gap_m)| gap_m < SEES_BINS_M);
        if is_near {
            self.collection.round_m_s.max(1.0)
        } else {
            f64::MAX
        }
    }

    /// The next place a bus or a garbage truck is to stand at on the lane it is on, and how
    /// far its front has to go to it, in metres.
    pub(super) fn stop_ahead_of(&self, car: &TrafficCar, lane: &Lane) -> Option<(usize, f64)> {
        match car.ride {
            Ride::GarbageTruck if self.collecting.contains(&car.tile) => {
                car.stop_ahead(lane, &lane.bins_m)
            }
            Ride::GarbageTruck => None,
            Ride::IceCreamTruck => self.customer_ahead(car, lane),
            Ride::Car => self.gate_ahead(car, lane),
            _ => car.stop_ahead(lane, &lane.bus_stops),
        }
    }

    /// Has the garbage trucks look as they are: driving, reaching for a bin or tipping it.
    pub(super) fn show_lifts(&self, world: &mut World) {
        let stands_s = self.collection.stands_s;
        for car in self
            .cars
            .iter()
            .filter(|car| car.ride == Ride::GarbageTruck)
        {
            let share = car.emptied_share(stands_s).unwrap_or(0.0);
            let looks = if (TIPS.0..TIPS.1).contains(&share) {
                StandIn::GarbageTruckTipping
            } else if (REACHES.0..REACHES.1).contains(&share) {
                StandIn::GarbageTruckReaching
            } else {
                StandIn::GarbageTruck
            };
            if let Some(Appearance::Figure { kind, .. }) = world.get_mut::<Appearance>(car.entity)
                && *kind != looks
            {
                *kind = looks;
            }
        }
    }
}
