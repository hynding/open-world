//! The lines of cars before traffic lights, and how fast they get through.

use super::{STANDING_M_S, Traffic};
use ow_geo::TileId;
use ow_traffic::Lamp;
use std::collections::BTreeSet;

impl Traffic {
    /// Notes who stands in line before lights, and for how long it is green to them.
    pub(super) fn count_queues(&mut self, dt: f64, seconds: f64) {
        let mut queues: BTreeSet<(TileId, usize)> = BTreeSet::new();
        for car in self.cars.iter_mut().filter(|car| car.turn.is_none()) {
            let lane = self.lanes.get(&car.tile).and_then(|l| l.get(car.lane));
            let Some(stop) = lane.and_then(|lane| lane.stop) else {
                continue;
            };
            if !stop.run(&self.dark).has_lights() || car.goes_nowhere() {
                continue;
            }
            car.has_queued |= car.driver.speed_m_s < STANDING_M_S;
            if car.has_queued && stop.lamp(&self.rules, seconds) == Some(Lamp::Green) {
                queues.insert((car.tile, car.lane));
            }
        }
        self.watch.green_to_queues_s += dt * queues.len() as f64;
    }
}
