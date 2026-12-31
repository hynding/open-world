//! Grown-up people who wait before a school when it begins and ends, and talk.

use super::buskers::{Music, Stage, StageKind, is_in_building, is_on_road};
use super::{APPEAR_WITHIN_M, INDOORS_BEYOND_M, Person, Town, is_by_a_car};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use ow_entity::World;
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng};
use ow_session::ServerArea;

/// Where they stand: which way from the middle of them, in radians, and how far, in metres.
/// Two groups of three, each round a middle of its own.
pub(super) const WAITS_AT: [(f64, f64); 8] = [
    (1.15, 1.9),
    (-1.15, 1.9),
    (1.57, 3.1),
    (-1.57, 3.1),
    (2.0, 1.9),
    (-2.0, 1.9),
    (0.0, 1.2),
    (3.0, 1.0),
];
/// How far from the middle of all of them the middle of each group is, to either side, in
/// metres.
const GROUP_ASIDE_M: f64 = 2.0;
/// Mixed into the number of a gate for who waits there, and for how long.
const WAITS_SALT: u64 = 0x7761_6974;

/// Which way somebody looks who stands at one of the places: to the middle of their group. It
/// is added to the way the gate faces, in radians.
pub(super) fn looks_to(place: usize) -> f64 {
    let (way_rad, away_m) = WAITS_AT.get(place).copied().unwrap_or((0.0, 1.0));
    let (aside, ahead) = (way_rad.sin() * away_m, way_rad.cos() * away_m);
    let middle = GROUP_ASIDE_M.copysign(aside);
    (middle - aside).atan2(-ahead)
}

impl Person {
    /// Whether they wait before a school.
    pub(super) fn waits_at_gate(&self) -> bool {
        matches!(
            self.music,
            Some(Music::Stops {
                kind: StageKind::Gate,
                ..
            })
        )
    }
}

impl Town {
    /// Puts people at the gates of schools near `players`, once in every school run, unless
    /// somebody would see them appear. Returns how many came where.
    pub(super) fn set_gates_out(
        &mut self,
        (most, waits_s): (f64, f64),
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
        world: &mut World,
    ) -> Vec<(usize, Geodetic)> {
        let mut begun = Vec::new();
        let is_gate = |stage: &&Stage| stage.kind == StageKind::Gate;
        let gates: Vec<Stage> = self.sights.iter().filter(is_gate).copied().collect();
        self.gates_met
            .retain(|id| gates.iter().any(|gate| gate.id == *id));
        for gate in gates {
            let at = gate.at.to_ecef();
            let near_m = players.iter().map(|eye| eye.distance(at));
            let near_m = near_m.fold(f64::MAX, f64::min);
            if self.gates_met.contains(&gate.id)
                || near_m > APPEAR_WITHIN_M
                || PlayServer::is_ceded(ceded, at)
            {
                continue;
            }
            self.gates_met.push(gate.id);
            if near_m < INDOORS_BEYOND_M && self.has_looked_for_gates {
                continue;
            }
            let before = self.people.len();
            let mut rng = SeededRng::new(gate.id ^ WAITS_SALT).fork(self.today as u64);
            for place in 0..gate.places().min(most.max(0.0) as usize) {
                let (id, for_s) = (rng.next_u64(), waits_s.max(0.0) * rng.range(0.4, 1.8));
                let (mut at, faces_rad) = gate.spot(place);
                let height = ground.surface_m(at.latitude_rad, at.longitude_rad, at.height_m);
                let (Some(height_m), false) = (height, self.people.iter().any(|it| it.id == id))
                else {
                    continue;
                };
                at.height_m = height_m;
                if is_on_road(&self.stretches, at)
                    || is_in_building(ground, at)
                    || is_by_a_car(&self.parked, at)
                {
                    continue;
                }
                let mut person = self.someone_at(id, at, faces_rad, world);
                person.heard = Some(gate.id);
                person.music = Some(Music::stops(&gate, place, (at, faces_rad), for_s, 0));
                self.people.push(person);
            }
            begun.push((self.people.len() - before, gate.at));
        }
        self.has_looked_for_gates = true;
        begun
    }
}
