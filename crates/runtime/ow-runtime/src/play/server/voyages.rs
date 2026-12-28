//! The boats out at sea are solid for players who come near them.

use super::PlayServer;
use crate::ServerContext;
use crate::voyages::{SeaSort, deck_m, lies, long_m, voyages, wide_m};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use std::collections::BTreeMap;

/// How near a player a boat is solid, in metres.
const SOLID_WITHIN_M: f64 = 250.0;
/// How far under the water its hull goes, in metres.
const DRAUGHT_M: f64 = 0.7;
/// The height above the sea of the wind boats go by, in metres.
const WIND_AT_M: f64 = 10.0;

/// The bodies of the boats near players, by the numbers of the boats.
#[derive(Default)]
pub(super) struct Hulls(BTreeMap<u64, BodyId>);

/// What is known of the boats out at sea.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VoyageWatch {
    /// How many are near enough to a player to be solid.
    pub solid: usize,
}

impl PlayServer {
    /// One tick of the boats out at sea, after `simulated_seconds` of play.
    pub(super) fn step_voyages(&mut self, simulated_seconds: f64, context: &mut ServerContext<'_>) {
        if self.config.sea_routes.is_empty() {
            return;
        }
        let players: Vec<DVec3> = self
            .players
            .values()
            .filter(|player| player.world_known)
            .map(|player| player.place.to_ecef())
            .collect();
        let boats = voyages(
            &self.config.sea_routes,
            simulated_seconds,
            self.hour(simulated_seconds),
            self.wind_at(WIND_AT_M).length(),
        );
        let physics = context.ports.physics.as_mut();
        let mut near = BTreeMap::new();
        for boat in boats {
            let is_near = |player: &DVec3| player.distance(boat.at) < SOLID_WITHIN_M;
            if !players.iter().any(is_near) {
                continue;
            }
            let at = lies(&boat, 0.0, &self.config.ocean, simulated_seconds);
            let body = match self.hulls.0.remove(&boat.id) {
                Some(body) => {
                    let _ = physics.set_body_transform(body, at);
                    Some(body)
                }
                None => hull(physics, at, boat.sort, boat.look),
            };
            if let Some(body) = body {
                near.insert(boat.id, body);
            }
        }
        for body in std::mem::replace(&mut self.hulls.0, near).into_values() {
            let _ = physics.remove_body(body);
        }
        let solid = self.hulls.0.len();
        context.world.insert_resource(VoyageWatch { solid });
    }
}

/// The solid of a boat of a look: a box from under the water up to its deck.
fn hull(physics: &mut dyn PhysicsPort, at: Transform, sort: SeaSort, look: u64) -> Option<BodyId> {
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Kinematic, at))
        .ok()?;
    let long_m = long_m(sort, look);
    let deck_m = deck_m(sort, long_m);
    let size = Vec3::new(
        wide_m(sort, long_m) as f32,
        (deck_m + DRAUGHT_M) as f32,
        long_m as f32,
    );
    let mut collider = ColliderDesc::new(Shape::Cuboid {
        half_extents_m: size * 0.5,
    });
    collider.offset_m = Vec3::new(0.0, (deck_m - DRAUGHT_M) as f32 * 0.5, 0.0);
    let _ = physics.add_collider(body, collider);
    Some(body)
}
