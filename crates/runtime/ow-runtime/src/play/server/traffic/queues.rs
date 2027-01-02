//! The lines of cars before traffic lights, and how fast they get through.

use super::junctions::Stop;
use super::{LEVELS_APART_M, Lane, STANDING_M_S, Traffic, Way};
use ow_geo::TileId;
use ow_math::DVec3;
use ow_traffic::Lamp;
use std::collections::{BTreeMap, BTreeSet};

/// How near the line somebody waits for an arrow, in metres.
const WAITS_WITHIN_M: f64 = 25.0;

impl Traffic {
    /// Gives those who turn left their arrow where enough of them wait for it, `players` being
    /// where players are in cars. Once it is their turn that stays as it is.
    pub(super) fn call_arrows(&mut self, seconds: f64, players: &[(DVec3, f64)]) {
        let from_cars = self.rules.arrow_from_cars.max(1.0);
        let mut waits: BTreeMap<u64, (Stop, [f64; 2])> = BTreeMap::new();
        let mut note = |lane: &Lane, counts: f64| {
            let Some(stop) = lane.stop.filter(|stop| stop.lit.has_arrow) else {
                return;
            };
            let (_, count) = waits.entry(stop.junction).or_insert((stop, [0.0; 2]));
            if let Some(count) = stop.street().and_then(|street| count.get_mut(street)) {
                *count += counts;
            }
        };
        for car in self.cars.iter().filter(|car| car.turn.is_none()) {
            let lane = self.lanes.get(&car.tile).and_then(|l| l.get(car.lane));
            if let Some(lane) = lane.filter(|lane| lane.stop.is_some())
                && lane.left_m(car.driver.along_m) < WAITS_WITHIN_M
                && !car.goes_nowhere()
                && self.way_ahead(car) == Some(Way::Left)
            {
                note(lane, 1.0);
            }
        }
        for (at, _) in players {
            let height_m = ow_geo::Geodetic::from_ecef(*at).height_m;
            for lane in self.lanes.values().flatten() {
                if lane.stop.is_some_and(|stop| stop.lit.has_arrow)
                    && lane.end.distance(*at) < WAITS_WITHIN_M * 2.0
                    && let Some((gone_m, right_m)) = lane.beside(*at)
                    && lane.length_m - lane.end_back_m - gone_m < WAITS_WITHIN_M
                    && (lane.is_in_left_lane(gone_m, right_m) || lane.is_for_lefts)
                    && (height_m - lane.exit_height_m()).abs() < LEVELS_APART_M
                {
                    note(lane, from_cars);
                }
            }
        }
        let now = self.lights_at(seconds);
        let before = std::mem::take(&mut self.dark.arrows);
        // Those who have theirs keep it, also when nobody is left to wait for it.
        let had = before.keys().filter_map(|junction| {
            let has = |stop: &Stop| stop.junction == *junction;
            let lanes = self.lanes.values().flatten();
            lanes.filter_map(|lane| lane.stop).find(has)
        });
        let had: Vec<Stop> = had.collect();
        for stop in had {
            waits.entry(stop.junction).or_insert((stop, [0.0; 2]));
        }
        for (junction, (stop, counts)) in waits {
            let turn = stop.arrow_turn(&now);
            let held = before.get(&junction).copied().unwrap_or_default();
            let mut called = counts.map(|count| count >= from_cars);
            if let Some(street) = turn.map(usize::from)
                && let (Some(called), Some(held)) = (called.get_mut(street), held.get(street))
            {
                *called = *held;
            }
            if called.contains(&true) {
                self.dark.arrows.insert(junction, called);
            }
        }
    }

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
