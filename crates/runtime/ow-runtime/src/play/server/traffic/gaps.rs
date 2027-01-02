//! Bridges that are down, as traffic meets them: nobody drives into a lane that ends in the
//! air, and whoever was on a part that fell stays on it.

use super::Traffic;
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, hypot};
use ow_port_physics::PhysicsPort;
use std::collections::BTreeSet;

/// How far over or under a gap a lane is another road, in metres.
const SAME_LEVEL_M: f64 = 3.0;

/// How far a place is from a line, both in metres east and north, and how far along it the
/// nearest place of the line is, in metres.
fn beside_m(line: &[(f64, f64)], at: (f64, f64)) -> (f64, f64) {
    let (mut nearest, mut gone_m) = ((f64::INFINITY, 0.0), 0.0);
    for pair in line.windows(2) {
        let [from, to] = pair else { continue };
        let (east, north) = (to.0 - from.0, to.1 - from.1);
        let long_m = hypot(east, north).max(1e-9);
        let share = ((at.0 - from.0) * east + (at.1 - from.1) * north) / (long_m * long_m);
        let share = share.clamp(0.0, 1.0);
        let away_m = hypot(from.0 + east * share - at.0, from.1 + north * share - at.1);
        if away_m < nearest.0 {
            nearest = (away_m, gone_m + long_m * share);
        }
        gone_m += long_m;
    }
    nearest
}

impl Traffic {
    /// Has nobody drive into the lanes that come so many metres near to one of some places, at
    /// its height.
    pub(in crate::play::server) fn keep_off(&mut self, gaps: Vec<(Geodetic, f64)>) {
        self.gaps = gaps
            .into_iter()
            .map(|(at, within_m)| {
                let level = Geodetic {
                    height_m: 0.0,
                    ..at
                };
                (level.to_ecef(), at.height_m, within_m)
            })
            .collect();
        self.find_shut_lanes();
        for car in self.cars.iter_mut().filter(|car| car.turn.is_none()) {
            car.next = None;
        }
    }

    /// Adds the lanes that are shut for a gap to those that are for another reason.
    pub(super) fn find_gaps(&mut self) {
        for (tile, lanes) in &self.lanes {
            for (number, lane) in lanes.iter().enumerate() {
                let is_shut = self.gaps.iter().any(|(at, height_m, within_m)| {
                    let local = lane.frame.to_local(*at);
                    let (away_m, along_m) = beside_m(&lane.line, (local.x, -local.z));
                    away_m <= *within_m && (lane.height_m(along_m) - height_m).abs() < SAME_LEVEL_M
                });
                if is_shut {
                    self.shut.insert((*tile, number));
                }
            }
        }
    }

    /// Everything that drives: its number, where it is, and what is seen of it.
    pub(in crate::play::server) fn shown_at(
        &self,
    ) -> impl Iterator<Item = (u64, Geodetic, Entity)> + '_ {
        (self.cars.iter()).map(|car| (car.id, car.place, car.entity))
    }

    /// Has some vehicles drive no more: they go where they are put.
    pub(in crate::play::server) fn strand(&mut self, all: &BTreeSet<u64>) {
        for car in self.cars.iter_mut().filter(|car| all.contains(&car.id)) {
            car.driver.speed_m_s = 0.0;
            car.turn = None;
            car.wreck_s.get_or_insert(0.0);
        }
    }

    /// Puts a vehicle that is stranded somewhere, as what it stands on has it.
    pub(in crate::play::server) fn put_at(
        &mut self,
        id: u64,
        at: Transform,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let Some(car) = self.cars.iter_mut().find(|car| car.id == id) else {
            return;
        };
        let Some(shown) = world.get_mut::<Transform>(car.entity) else {
            return;
        };
        let stands_m = Geodetic::from_ecef(shown.translation).height_m - car.place.height_m;
        *shown = at;
        let middle = Geodetic::from_ecef(at.translation);
        car.place = Geodetic {
            height_m: middle.height_m - stands_m,
            ..middle
        };
        let ahead = (at.rotation * ow_math::Vec3::new(0.0, 0.0, -1.0)).as_dvec3();
        let ahead: DVec3 = LocalFrame::at(car.place).direction_to_local(ahead);
        car.slope_rad = ahead.y.clamp(-1.0, 1.0).asin();
        if let Some(body) = car.body {
            let _ = physics.set_body_transform(body, at);
        }
        if let Some(rider) = &car.rider {
            rider.go_with(&at, world);
        }
    }

    /// Takes vehicles out that something heavy came down on. Returns how many there were.
    pub(in crate::play::server) fn crush(
        &mut self,
        all: &[u64],
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) -> usize {
        let taken = all.iter().filter(|id| self.take_out(**id, world, physics));
        taken.count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_so_far_from_a_line_and_so_far_along_it() {
        let line = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)];
        assert_eq!(beside_m(&line, (5.0, 3.0)), (3.0, 5.0));
        assert_eq!(beside_m(&line, (12.0, 5.0)), (2.0, 15.0));
        assert_eq!(beside_m(&line[..1], (0.0, 0.0)).0, f64::INFINITY);
    }
}
