//! The lines of cars before traffic lights, and how fast they get through.

use super::{STANDING_M_S, Traffic, Way};
use ow_geo::TileId;
use ow_traffic::Lamp;
use std::collections::BTreeSet;

impl Traffic {
    /// Notes who stands in line before lights, and for how long it is green to them.
    pub(super) fn count_queues(&mut self, dt: f64, seconds: f64) {
        let mut queues: BTreeSet<(TileId, usize, bool)> = BTreeSet::new();
        let now = self.lights_at(seconds);
        let lefts: Vec<bool> = (self.cars.iter())
            .map(|car| car.turn.is_none() && self.way_ahead(car) == Some(Way::Left))
            .collect();
        for (car, is_left) in self.cars.iter_mut().zip(lefts) {
            if car.turn.is_some() {
                continue;
            }
            let lane = self.lanes.get(&car.tile).and_then(|l| l.get(car.lane));
            let Some(stop) = lane.and_then(|lane| lane.stop) else {
                continue;
            };
            if !stop.run(&self.dark).has_lights() || car.goes_nowhere() {
                continue;
            }
            car.has_queued |= car.driver.speed_m_s < STANDING_M_S;
            let is_left = is_left && lane.is_some_and(|lane| lane.pocket_ahead.is_some());
            if car.has_queued && stop.lamp_for(is_left, &now) == Some(Lamp::Green) {
                queues.insert((car.tile, car.lane, is_left));
            }
        }
        self.watch.green_to_queues_s += dt * queues.len() as f64;
    }
}
