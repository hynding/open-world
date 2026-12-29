//! Street sweepers: some days after a neighbourhood has had its bins emptied, one goes along
//! its streets by the kerb, no faster than a person runs, and drivers go round it.

use super::{CarShape, Lane, Ride, Slot, Traffic, TrafficCar};
use crate::play::server::open_ground::from_side_m;
use crate::sweeper_mesh::SWEEPER_M;
use ow_geo::TileId;
use ow_math::{DVec3, SeededRng};
use ow_traffic::RoadClass;

/// What sweepers are painted.
pub(super) const SWEEPER_PAINT: [f32; 4] = [0.75, 0.76, 0.74, 1.0];
/// The fewest houses on a street for a sweeper to begin its round there.
const HOMES_FROM: usize = 2;
/// Between which shares of the street from its start one begins.
const BEGINS: (f64, f64) = (0.05, 0.12);
/// How far from the middle of a lane a car parked beside it is at most, in metres.
const BESIDE_LANE_M: f64 = 5.0;
/// Mixed into the number of a tile for its sweepers.
const SWEEPER_SALT: u64 = 0x7377_6565_7073;

/// The size and stance of a sweeper whose balance point is `ground_drop` metres above the
/// road.
pub(super) fn shape(ground_drop: f32) -> CarShape {
    CarShape {
        size: SWEEPER_M,
        ground_drop,
    }
}

/// Puts places for sweepers to appear at on the streets of a tile, once the bins of its
/// houses are on them.
pub(super) fn add_rounds(lanes: &mut [Lane], seed: u64) {
    for (number, lane) in lanes.iter_mut().enumerate() {
        if lane.class != RoadClass::Street || lane.bins_m.len() < HOMES_FROM {
            continue;
        }
        let mut rng = SeededRng::new(seed ^ SWEEPER_SALT).fork(number as u64);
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
            ride: Ride::Sweeper,
        });
    }
}

impl Lane {
    /// Whether a sweeper begins on it.
    fn is_swept(&self) -> bool {
        self.slots.iter().any(|slot| slot.ride == Ride::Sweeper)
    }

    /// Whether somewhere, in Earth-centred metres, is where a car would park beside it.
    fn is_parked_beside(&self, at: DVec3) -> bool {
        let local = self.frame.to_local(at);
        let point = (local.x, -local.z);
        let within_m = self.side_m.abs() + BESIDE_LANE_M;
        self.line.windows(2).any(|pair| match pair {
            [a, b] => from_side_m(point, *a, *b) < within_m,
            _ => false,
        })
    }
}

/// Where the sweepers among the cars in traffic are, in Earth-centred metres.
pub(super) fn places(cars: &[TrafficCar]) -> Vec<DVec3> {
    let sweepers = cars.iter().filter(|car| car.ride == Ride::Sweeper);
    sweepers.map(|car| car.place.to_ecef()).collect()
}

impl Traffic {
    /// The fastest a sweeper goes on a lane, in metres per second: on the streets it sweeps
    /// it is slow.
    pub(super) fn sweeps_m_s(&self, car: &TrafficCar, lane: &Lane) -> f64 {
        if car.ride == Ride::Sweeper && lane.class == RoadClass::Street {
            self.collection.sweeper_m_s.max(0.5)
        } else {
            f64::MAX
        }
    }

    /// Whether a place in a tile, in Earth-centred metres, is at the kerb of a street that is
    /// swept at this hour, so that nobody may park there.
    pub(in crate::play::server) fn is_swept_now(&self, tile: TileId, at: DVec3) -> bool {
        self.sweeping.contains(&tile)
            && self.lanes.get(&tile).is_some_and(|lanes| {
                let mut swept = lanes.iter().filter(|lane| lane.is_swept());
                swept.any(|lane| lane.is_parked_beside(at))
            })
    }

    /// Counts how far the sweepers have gone in `dt` seconds.
    pub(super) fn count_swept(&mut self, dt: f64) {
        let sweepers = self.cars.iter().filter(|car| car.ride == Ride::Sweeper);
        self.watch.swept_m += sweepers.map(|car| car.driver.speed_m_s).sum::<f64>() * dt;
    }
}
