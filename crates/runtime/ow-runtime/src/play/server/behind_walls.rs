//! What a player cannot get at because a wall stands between: the car at the kerb outside a
//! shop is an arm's length away from somebody inside it, and still out of reach.

use super::kerb::PlaceKey;
use super::{CAR_REACH_M, PlayServer, Player};
use crate::ServerContext;
use ow_geo::LocalFrame;
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::NetId;

/// How high over the feet the lines go that feel for a wall, and how high over the foot of a
/// vehicle they end, in metres: over a garden wall that one can reach across.
const FROM_UP_M: f64 = 1.3;
const TO_UP_M: f64 = 1.1;
/// How far beside the middle one the other two lines go, in metres. A lamp post or a tree stands
/// in the way of one of them and is no wall.
const BESIDE_M: f64 = 0.45;
/// How much farther off than a car something may be that is looked at, in metres: an aeroplane is
/// got into from farther away, and a long car from either end.
const LOOKED_AT_BEYOND_M: f64 = 4.0;

/// What is out of a player's reach behind a wall, or because it was put out for somebody else.
#[derive(Debug, Default)]
pub(super) struct BehindWalls {
    vehicles: Vec<NetId>,
    /// The vehicles of the missions and challenges of others.
    others: Vec<NetId>,
    parked: Option<PlaceKey>,
}

impl BehindWalls {
    /// Whether a wall stands between the player and a vehicle, or it is for others.
    pub(super) fn has(&self, vehicle: NetId) -> bool {
        self.vehicles.contains(&vehicle) || self.others.contains(&vehicle)
    }

    /// Whether a wall stands between the player and a car at the kerb.
    pub(super) fn has_parked(&self, place: PlaceKey) -> bool {
        self.parked == Some(place)
    }
}

impl PlayServer {
    /// Finds out for everybody on foot what near them stands behind a wall.
    pub(super) fn step_behind_walls(&mut self, context: &ServerContext<'_>) {
        for peer in self.players.keys().copied().collect::<Vec<_>>() {
            let friends = self.friends.of(peer);
            let is_ours = |owner| owner == peer || friends.iter().any(|(it, _)| *it == owner);
            let others = self.stage.put_out_for_others(is_ours);
            if let Some(player) = self.players.get_mut(&peer) {
                player.behind_walls.others = others;
            }
        }
        let physics = context.ports.physics.as_ref();
        if !physics.capabilities().collisions {
            return;
        }
        let found: Vec<_> = self
            .players
            .iter()
            .map(|(peer, player)| (*peer, self.behind_walls_of(player, physics)))
            .collect();
        for (peer, behind) in found {
            if let Some(player) = self.players.get_mut(&peer) {
                let others = std::mem::take(&mut player.behind_walls.others);
                player.behind_walls = BehindWalls { others, ..behind };
            }
        }
    }

    fn behind_walls_of(&self, player: &Player, physics: &dyn PhysicsPort) -> BehindWalls {
        if !player.is_on_own_feet() {
            return BehindWalls::default();
        }
        let here = player.place.to_ecef();
        let is_near = |at: DVec3| at.distance(here) < CAR_REACH_M + LOOKED_AT_BEYOND_M;
        let is_behind = |at: DVec3| is_near(at) && self.is_walled_off(here, at, physics);
        let cars = self.cars.iter().filter(|unit| !unit.gone);
        let cars = cars.map(|unit| (unit.net_id, unit.place));
        let crafts = self.crafts.iter().filter(|unit| unit.rider.is_none());
        let crafts = crafts.map(|unit| (unit.net_id, unit.place));
        let vehicles = cars.chain(crafts);
        BehindWalls {
            others: Vec::new(),
            vehicles: vehicles
                .filter(|(_, place)| is_behind(place.to_ecef()))
                .map(|(net_id, _)| net_id)
                .collect(),
            parked: self
                .kerb
                .in_reach(here)
                .map(|(key, _)| key)
                .filter(|key| self.kerb.at(*key).is_some_and(is_behind)),
        }
    }

    /// Whether something of the town that is as wide as a wall stands between two places.
    fn is_walled_off(&self, here: DVec3, there: DVec3, physics: &dyn PhysicsPort) -> bool {
        let up = LocalFrame::at(ow_geo::Geodetic::from_ecef(here)).up;
        let (from, to) = (here + up * FROM_UP_M, there + up * TO_UP_M);
        let far_m = from.distance(to);
        let way = (to - from) / far_m.max(1e-6);
        let beside = way.cross(up).normalize_or(DVec3::ZERO) * BESIDE_M;
        far_m > 1e-3
            && [DVec3::ZERO, beside, -beside].into_iter().all(|off| {
                physics
                    .raycast(from + off, way.as_vec3(), far_m, None)
                    .is_some_and(|hit| self.ground.is_town(hit.body))
            })
    }
}
