//! What a fire does to the vehicles of the traffic. The fires themselves are counted in
//! [`car_fires`](super::super::car_fires).

use super::{Ride, Traffic};
use crate::play::server::car_fires::{Hull, charred};
use ow_destruction::Flaming;
use ow_entity::{Entity, World};
use ow_port_physics::BodyId;
use ow_session::Appearance;

impl Traffic {
    /// What the vehicle with a body is drawn as.
    pub(in crate::play::server) fn drawn_as(&self, body: BodyId) -> Option<Entity> {
        let mut cars = self.cars.iter();
        cars.find(|car| car.body == Some(body))
            .map(|car| car.entity)
    }

    /// Where the vehicles are that have something to burn, each with its number: no bicycles.
    pub(in crate::play::server) fn hulls(&self) -> impl Iterator<Item = (u64, Hull)> + '_ {
        self.cars
            .iter()
            .filter(|car| !matches!(car.ride, Ride::Bicycle))
            .map(|car| {
                (
                    car.id,
                    Hull {
                        place: car.place,
                        heading_rad: car.heading_rad,
                        half_m: car.half_m,
                        speed_m_s: car.driver.speed_m_s,
                        is_electric: car.kind.is_electric(),
                        fuel: car.energy,
                        has_driver: car.parks.is_none(),
                        flaming: Flaming::CAR,
                        on_land: true,
                    },
                )
            })
    }

    /// Has the driver of one that smokes pull over, and takes so much out of its tank, as a
    /// share of a full one.
    pub(in crate::play::server) fn smokes(&mut self, id: u64, lost: f64) {
        for car in self.cars.iter_mut().filter(|car| car.id == id) {
            car.energy = (car.energy - lost).max(0.0);
            if car.wreck_s.is_none() && car.parks.is_none() && car.ride == Ride::Car {
                car.is_broken = true;
            }
        }
    }

    /// Takes so much out of the tank of one, as a share of a full one.
    pub(in crate::play::server) fn loses_fuel(&mut self, id: u64, lost: f64) {
        for car in self.cars.iter_mut().filter(|car| car.id == id) {
            car.energy = (car.energy - lost).max(0.0);
        }
    }

    /// Makes one that burns a wreck that nobody tows while it does, and blackens as much of
    /// it as `spread` says, 0 to 1.
    pub(in crate::play::server) fn burns(&mut self, id: u64, spread: f64, world: &mut World) {
        for car in self.cars.iter_mut().filter(|car| car.id == id) {
            car.wreck_s = Some(0.0);
            car.driver.speed_m_s = 0.0;
            car.health = car.health.min(1.0 - spread).max(0.0);
            let paint = car.ride.paint(car.id);
            if let Some(Appearance::Figure { color, .. }) = world.get_mut::<Appearance>(car.entity)
            {
                *color = charred(paint, spread);
            }
        }
    }
}
