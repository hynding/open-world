//! What trains are made up of: locomotives, cars for people and cars for
//! goods, how large each is and what it is painted.

use ow_math::{SeededRng, Vec3};
use ow_session::StandIn;

/// What a train carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Load {
    Passengers,
    Freight,
}

/// A locomotive or a car as it is to be coupled into a train.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Vehicle {
    pub(super) kind: StandIn,
    /// Its width, its height above the rails and its length, in metres.
    pub(super) size: Vec3,
    pub(super) color: [f32; 4],
    /// Whether its front is towards the tail of the train.
    pub(super) faces_back: bool,
}

/// The room between two cars, in metres.
pub(super) const COUPLING_M: f64 = 0.9;
/// The size of a locomotive for passenger trains, in metres.
const PASSENGER_LOCOMOTIVE_M: Vec3 = Vec3::new(3.05, 4.6, 18.0);
/// The size of a car with two decks for people, in metres.
const PASSENGER_CAR_M: Vec3 = Vec3::new(3.0, 4.85, 25.9);
/// The size of a locomotive for freight trains, in metres.
const FREIGHT_LOCOMOTIVE_M: Vec3 = Vec3::new(3.1, 4.8, 22.3);
/// The size of a closed car for goods, in metres.
const BOX_CAR_M: Vec3 = Vec3::new(3.05, 4.7, 17.0);
/// The size of a car with a tank, in metres.
const TANK_CAR_M: Vec3 = Vec3::new(3.0, 4.6, 17.5);
/// The size of a car for grain or gravel, in metres.
const HOPPER_CAR_M: Vec3 = Vec3::new(3.1, 4.7, 16.0);
/// The size of a low car with two containers on it, in metres.
const CONTAINER_CAR_M: Vec3 = Vec3::new(2.9, 5.6, 19.5);

const PASSENGER_PAINT: [f32; 4] = [0.78, 0.8, 0.82, 1.0];
/// What freight locomotives are painted: an orange and a yellow.
const LOCOMOTIVE_PAINTS: [[f32; 4]; 2] = [[0.8, 0.24, 0.03, 1.0], [0.82, 0.56, 0.05, 1.0]];
const BOX_PAINTS: [[f32; 4]; 4] = [
    [0.35, 0.1, 0.06, 1.0],
    [0.45, 0.2, 0.07, 1.0],
    [0.12, 0.2, 0.3, 1.0],
    [0.5, 0.42, 0.12, 1.0],
];
const TANK_PAINTS: [[f32; 4]; 2] = [[0.05, 0.05, 0.055, 1.0], [0.7, 0.7, 0.68, 1.0]];
const HOPPER_PAINTS: [[f32; 4]; 2] = [[0.5, 0.5, 0.48, 1.0], [0.42, 0.36, 0.28, 1.0]];
const CONTAINER_PAINTS: [[f32; 4]; 5] = [
    [0.45, 0.07, 0.05, 1.0],
    [0.05, 0.17, 0.4, 1.0],
    [0.7, 0.3, 0.04, 1.0],
    [0.08, 0.3, 0.17, 1.0],
    [0.6, 0.6, 0.58, 1.0],
];

fn one_of<T: Copy>(rng: &mut SeededRng, from: &[T], other: T) -> T {
    let at = (rng.next_f64() * from.len() as f64) as usize;
    from.get(at).copied().unwrap_or(other)
}

impl Vehicle {
    fn new(kind: StandIn, size: Vec3, color: [f32; 4], faces_back: bool) -> Self {
        Self {
            kind,
            size,
            color,
            faces_back,
        }
    }

    pub(super) fn length_m(&self) -> f64 {
        f64::from(self.size.z)
    }
}

/// A train of so many cars, from its nose to its tail.
pub(super) fn made_up(load: Load, cars: usize, seed: u64) -> Vec<Vehicle> {
    let mut rng = SeededRng::new(seed);
    match load {
        Load::Passengers => {
            let locomotive = Vehicle::new(
                StandIn::Locomotive,
                PASSENGER_LOCOMOTIVE_M,
                PASSENGER_PAINT,
                false,
            );
            // The last has a cab at its end, to go back with.
            let car = |number: usize| {
                let is_last = number + 1 == cars;
                let kind = if is_last {
                    StandIn::CabCar
                } else {
                    StandIn::PassengerCar
                };
                Vehicle::new(kind, PASSENGER_CAR_M, PASSENGER_PAINT, is_last)
            };
            let mut train: Vec<Vehicle> = [locomotive]
                .into_iter()
                .chain((0..cars.max(1)).map(car))
                .collect();
            // As often as not they come with the locomotive last.
            if rng.next_f64() < 0.5 {
                turned_round(&mut train);
            }
            train
        }
        Load::Freight => {
            let paint = one_of(&mut rng, &LOCOMOTIVE_PAINTS, LOCOMOTIVE_PAINTS[0]);
            let locomotive = |faces_back| {
                Vehicle::new(
                    StandIn::FreightLocomotive,
                    FREIGHT_LOCOMOTIVE_M,
                    paint,
                    faces_back,
                )
            };
            let mut train = vec![locomotive(false)];
            // Cars of a kind go together, as they are put together.
            let mut kind = StandIn::BoxCar;
            for number in 0..cars.max(1) {
                if number == 0 || rng.next_f64() < 0.3 {
                    let kinds = [
                        StandIn::BoxCar,
                        StandIn::TankCar,
                        StandIn::HopperCar,
                        StandIn::ContainerCar,
                        StandIn::ContainerCar,
                    ];
                    kind = one_of(&mut rng, &kinds, kind);
                }
                let (size, paints): (_, &[_]) = match kind {
                    StandIn::TankCar => (TANK_CAR_M, &TANK_PAINTS),
                    StandIn::HopperCar => (HOPPER_CAR_M, &HOPPER_PAINTS),
                    StandIn::ContainerCar => (CONTAINER_CAR_M, &CONTAINER_PAINTS),
                    _ => (BOX_CAR_M, &BOX_PAINTS),
                };
                let color = one_of(&mut rng, paints, PASSENGER_PAINT);
                let faces_back = rng.next_f64() < 0.5;
                train.push(Vehicle::new(kind, size, color, faces_back));
            }
            // One at each end, so that it can go back the way it came.
            train.push(locomotive(true));
            train
        }
    }
}

/// Has the tail of a train be its nose.
fn turned_round(train: &mut [Vehicle]) {
    train.reverse();
    for vehicle in train {
        vehicle.faces_back = !vehicle.faces_back;
    }
}

/// How long a train of these is, in metres.
pub(super) fn length_m(train: &[Vehicle]) -> f64 {
    let cars_m: f64 = train.iter().map(Vehicle::length_m).sum();
    cars_m + COUPLING_M * train.len().saturating_sub(1) as f64
}

/// The most cars of a freight train that is no longer than `within_m` metres.
pub(super) fn freight_cars_within(within_m: f64) -> usize {
    let ends_m = 2.0 * (f64::from(FREIGHT_LOCOMOTIVE_M.z) + COUPLING_M);
    let car_m = f64::from(CONTAINER_CAR_M.z) + COUPLING_M;
    ((within_m - ends_m) / car_m).max(0.0) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_train_has_a_cab_at_both_ends() {
        for seed in 0..20 {
            for load in [Load::Passengers, Load::Freight] {
                let train = made_up(load, 5, seed);
                let (first, last) = (train[0], train[train.len() - 1]);
                let has_cab = |kind| {
                    matches!(
                        kind,
                        StandIn::Locomotive | StandIn::FreightLocomotive | StandIn::CabCar
                    )
                };
                assert!(has_cab(first.kind) && !first.faces_back, "{first:?}");
                assert!(has_cab(last.kind) && last.faces_back, "{last:?}");
            }
        }
    }

    #[test]
    fn a_freight_train_fits_where_it_is_said_to() {
        for within_m in [80.0, 150.0, 400.0] {
            let cars = freight_cars_within(within_m);
            assert!(cars > 0);
            for seed in 0..10 {
                assert!(length_m(&made_up(Load::Freight, cars, seed)) <= within_m);
            }
        }
    }
}
