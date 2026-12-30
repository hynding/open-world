//! Beach balls that burst under a vehicle, and pieces of broken things that a car crushes.
//!
//! A ball that a car hits rolls and flies off. One that it comes over is another matter: the
//! physics engine takes it for a solid thing, which lifted a low car off the road and turned
//! it round. A real one bursts, and so do these. A length of a felled tree did the same to the
//! car that had brought it down, and threw it on its side: under the weight of a car it goes to
//! splinters.

use super::PlayServer;
use super::struck::Oncoming;
use crate::ServerContext;
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;

/// How far below the middle of a vehicle the middle of a ball under it may be, in metres.
const UNDER_M: f32 = 1.5;

/// Whether a vehicle has come over the middle of a ball.
fn is_over(vehicle: &Oncoming, ball: DVec3) -> bool {
    let offset = vehicle.rotation.inverse() * (ball - vehicle.middle).as_vec3();
    let (wide_m, long_m) = vehicle.outline_m();
    offset.x.abs() < wide_m && offset.z.abs() < long_m && (-UNDER_M..0.0).contains(&offset.y)
}

impl PlayServer {
    /// Crushes the loose pieces of broken things that a moving car has come over.
    pub(super) fn step_crushed(&mut self, context: &mut ServerContext<'_>) {
        if self.damage.loose().next().is_none() {
            return;
        }
        let physics = context.ports.physics.as_ref();
        let mut cars = self.oncoming(physics);
        cars.retain(Oncoming::is_heavy);
        let crushed: Vec<_> = self
            .damage
            .loose()
            .filter(|body| {
                physics.body_state(*body).is_ok_and(|state| {
                    let at = state.transform.translation;
                    cars.iter().any(|car| is_over(car, at))
                })
            })
            .collect();
        if !crushed.is_empty() {
            self.damage.crush(&crushed, context);
        }
    }

    /// Bursts the beach balls that a moving vehicle has come over.
    pub(super) fn step_balls(&mut self, context: &mut ServerContext<'_>) {
        if !self.props.iter().any(|prop| prop.bursts) {
            return;
        }
        let physics = context.ports.physics.as_mut();
        let vehicles = self.oncoming(physics);
        let is_flat = |prop: &super::Prop| {
            let at = prop.bursts.then(|| physics.body_state(prop.body).ok());
            let at = at.flatten()?.transform.translation;
            vehicles
                .iter()
                .any(|vehicle| is_over(vehicle, at))
                .then_some(at)
        };
        let burst: Vec<_> = (self.props.iter())
            .filter_map(|prop| Some((prop.body, prop.entity, is_flat(prop)?)))
            .collect();
        for (body, entity, at) in burst {
            self.props.retain(|prop| prop.body != body);
            let _ = context.ports.physics.remove_body(body);
            context.world.despawn(entity);
            self.noise.make(NoiseKind::Punch, at, 0.0);
            let place = Geodetic::from_ecef(at);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a beach ball burst under a vehicle at {:.6}, {:.6}",
                    place.latitude_deg(),
                    place.longitude_deg()
                ),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::{Quat, Vec3};

    #[test]
    fn a_ball_bursts_under_a_car_and_not_before_or_beside_it() {
        let car = Oncoming {
            by: None,
            name: "a car",
            in_traffic: true,
            middle: DVec3::new(10.0, 0.6, 0.0),
            rotation: Quat::IDENTITY,
            velocity: Vec3::new(0.0, 0.0, -9.0),
            half_m: (1.0, 2.3),
        };
        let over = |x: f64, y: f64, z: f64| is_over(&car, DVec3::new(x, y, z));
        assert!(over(10.4, 0.22, -2.0) && over(9.3, 0.3, 1.0));
        // Before its nose, where it is pushed along; beside it; and on its roof.
        assert!(!over(10.4, 0.22, -2.4) && !over(11.1, 0.22, 0.0) && !over(10.0, 1.5, 0.0));
    }
}
