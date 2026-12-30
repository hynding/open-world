//! The boats out at sea are solid for players who come near them.

use super::PlayServer;
use crate::ServerContext;
use crate::voyages::{LOOKS, SeaSort, SeaWays, deck_m, lies, long_m, wide_m};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use std::collections::BTreeMap;

/// How near a player the end of a boat is that is solid, in metres.
const SOLID_WITHIN_M: f64 = 250.0;
/// How far under the water the hull of a boat and of a ship goes, in metres.
const DRAUGHT_M: f64 = 0.7;
const SHIP_DRAUGHT_M: f64 = 9.0;

/// The ways of the boats, and the bodies of those near players by the numbers of the boats.
#[derive(Default)]
pub(super) struct Hulls {
    ways: Option<SeaWays>,
    solid: BTreeMap<u64, BodyId>,
}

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
        let now = (
            simulated_seconds,
            self.hour(simulated_seconds),
            self.weather().gust_m_s,
        );
        let routes = &self.config.sea_routes;
        let ways = self.hulls.ways.get_or_insert_with(|| SeaWays::of(routes));
        let boats = ways.out(now, &players, |sort| {
            SOLID_WITHIN_M + long_m(sort, LOOKS) * 0.5
        });
        let physics = context.ports.physics.as_mut();
        let mut near = BTreeMap::new();
        for boat in boats {
            let solid_m = SOLID_WITHIN_M + long_m(boat.sort, boat.look) * 0.5;
            let is_near = |player: &DVec3| player.distance(boat.at) < solid_m;
            if !players.iter().any(is_near) {
                continue;
            }
            let at = lies(&boat, 0.0, &self.config.ocean, simulated_seconds);
            let body = match self.hulls.solid.remove(&boat.id) {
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
        for body in std::mem::replace(&mut self.hulls.solid, near).into_values() {
            let _ = physics.remove_body(body);
        }
        let solid = self.hulls.solid.len();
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
    let draught_m = if sort == SeaSort::Ships {
        SHIP_DRAUGHT_M
    } else {
        DRAUGHT_M
    };
    let size = Vec3::new(
        wide_m(sort, long_m) as f32,
        (deck_m + draught_m) as f32,
        long_m as f32,
    );
    let mut collider = ColliderDesc::new(Shape::Cuboid {
        half_extents_m: size * 0.5,
    });
    collider.offset_m = Vec3::new(0.0, (deck_m - draught_m) as f32 * 0.5, 0.0);
    let _ = physics.add_collider(body, collider);
    Some(body)
}
