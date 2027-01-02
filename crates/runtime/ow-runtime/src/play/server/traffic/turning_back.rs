//! Drivers who stand in a street that is shut and turn round there, to find another way.

use super::junctions::Turn;
use super::{InTheWay, Ride, STANDING_M_S, Traffic, TrafficCar, moved_aside};
use ow_math::DVec3;

/// How long a driver stands before the closure before they turn round, in seconds, and how much
/// longer others wait than some.
const TURNS_BACK_AFTER_S: f64 = 6.0;
const SOME_WAIT_S: f64 = 10.0;
/// How long the lane that leads back has to be free of whoever comes along it, in seconds, and
/// how near to where the turn ends nobody is at all, in metres.
const FREE_FOR_S: f64 = 5.0;
const FREE_WITHIN_M: f64 = 9.0;
/// How near whatever stands by the way round is looked at, in metres.
const LOOKS_WITHIN_M: f64 = 30.0;

impl TrafficCar {
    /// How long it stands before a closure until its driver turns round, in seconds.
    fn turns_back_after_s(&self) -> f64 {
        TURNS_BACK_AFTER_S + (self.id % 64) as f64 / 64.0 * SOME_WAIT_S
    }
}

impl Traffic {
    /// Has those who have stood in a shut street for long enough turn round onto the lane that
    /// leads back, one at a time and where there is room. `others` is what else is in the way.
    pub(super) fn turn_back(&mut self, dt: f64, others: &[(DVec3, &InTheWay)]) {
        if self.shut.is_empty() {
            return;
        }
        let mut turns = None;
        for index in 0..self.cars.len() {
            let is_shut = {
                let Some(car) = self.cars.get(index) else {
                    continue;
                };
                self.is_shut((car.tile, car.lane))
            };
            let Some(car) = self.cars.get_mut(index) else {
                continue;
            };
            let waits = is_shut
                && matches!(car.ride, Ride::Car | Ride::Motorcycle)
                && car.turn.is_none()
                && car.errand.is_none()
                && !car.is_broken
                && !car.goes_nowhere()
                && !car.is_off_the_lanes()
                && car.driver.speed_m_s < STANDING_M_S;
            car.shut_in_s = if waits { car.shut_in_s + dt } else { 0.0 };
            if turns.is_none() && waits && car.shut_in_s > car.turns_back_after_s() {
                turns = self.way_back(index, others).map(|way| (index, way));
            }
        }
        let Some((index, (number, turn))) = turns else {
            return;
        };
        let Some(car) = self.cars.get_mut(index) else {
            return;
        };
        car.from = Some((car.tile, car.lane));
        car.lane = number;
        car.driver.forward = !car.driver.forward;
        car.turn = Some(turn);
        (car.goes, car.waits_at_m, car.came_by, car.next) = (None, None, None, None);
        (car.aside_m, car.lean_rad, car.rounding, car.passing) =
            (turn.ends_aside_m, 0.0, false, None);
        (car.stuck_s, car.waited_s, car.held_s, car.slowed_s) = (0.0, 0.0, 0.0, 0.0);
        (car.shut_in_s, car.let_go, car.has_queued) = (0.0, false, false);
        self.watch.turned_back += 1;
    }

    /// The lane of its road that leads back from where a car is, with the way round onto it, if
    /// nobody is in the way or comes along it soon.
    fn way_back(&self, index: usize, others: &[(DVec3, &InTheWay)]) -> Option<(usize, Turn)> {
        let car = self.cars.get(index)?;
        let list = self.lanes.get(&car.tile)?;
        let lane = list.get(car.lane)?;
        // Only from beside the middle of the road, and into the outermost lane beyond it.
        let back = list.iter().enumerate().filter(|(_, other)| {
            other.road == lane.road
                && other.forward != lane.forward
                && other.index + 1 == other.of
                && lane.index == 0
                && lane.ring.is_none()
        });
        let (number, back) = back.last()?;
        let (place, heading_rad) = back.place(car.driver.along_m, car.place.height_m)?;
        let keeps_m = car.ride.keeps_m(back);
        let to = (moved_aside(place, heading_rad, keeps_m), heading_rad);
        let turn = Turn::between(None, (car.place, car.heading_rad), to, keeps_m);
        let (own_at, ends_at) = (car.place.to_ecef(), to.0.to_ecef());
        let along = |heading: f64| (heading - heading_rad).cos();
        let is_free = |at: DVec3, speed_m_s: f64| {
            let within_m = FREE_WITHIN_M.max(speed_m_s * FREE_FOR_S);
            ends_at.distance(at) > within_m
        };
        let is_clear = |at: DVec3| own_at.distance(at) > LOOKS_WITHIN_M || turn.is_clear([at]);
        let cars = self.cars.iter().enumerate();
        let cars_let = cars.filter(|(other, _)| *other != index).all(|(_, other)| {
            let at = other.place.to_ecef();
            let comes_m_s = other.driver.speed_m_s * along(other.heading_rad).max(0.0);
            is_clear(at) && (along(other.heading_rad) < 0.5 || is_free(at, comes_m_s))
        });
        let others_let = others.iter().all(|(at, thing)| {
            is_clear(*at) && (!thing.driven || is_free(*at, thing.speed_m_s.abs()))
        });
        (cars_let && others_let).then_some((number, turn))
    }
}
