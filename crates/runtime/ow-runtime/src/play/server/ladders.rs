//! The ladders players can climb, those down the sides of the map's piers, and the
//! escalators that carry them.

use super::PlayServer;
use ow_built::{Escalator, Ladder};
use ow_geo::{LocalFrame, TileId};
use ow_math::DVec3;
use std::collections::BTreeSet;

/// How near a ladder has to be for a player to be told of it, in metres along the
/// ground.
const NEAR_M: f64 = 3.0;

/// The ladders and escalators of the tiles that are here.
#[derive(Default)]
pub(super) struct Ladders {
    settled: BTreeSet<TileId>,
    all: Vec<Ladder>,
    escalators: Vec<Escalator>,
}

impl Ladders {
    pub(super) fn all(&self) -> &[Ladder] {
        &self.all
    }

    pub(super) fn escalators(&self) -> &[Escalator] {
        &self.escalators
    }
}

/// The nearest of some ladders to a place in a frame, as a character has it.
pub(super) fn nearest(
    ladders: &[Ladder],
    frame: &LocalFrame,
    at: DVec3,
) -> Option<ow_character::Ladder> {
    let flat = |way: DVec3| DVec3::new(way.x, 0.0, way.z);
    let here = frame.to_world(at);
    ladders
        .iter()
        // Cheaply first: a ladder is no taller than this.
        .filter(|ladder| ladder.top.distance(here) < ladder.tall_m + NEAR_M)
        .map(|ladder| (ladder, frame.to_local(ladder.top)))
        .map(|(ladder, top)| (flat(top - at).length(), ladder, top))
        .filter(|(away_m, ..)| *away_m < NEAR_M)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .and_then(|(_, ladder, top)| {
            Some(ow_character::Ladder {
                top,
                way: flat(frame.direction_to_local(ladder.inward)).try_normalize()?,
                tall_m: ladder.tall_m,
            })
        })
}

impl PlayServer {
    /// Learns of the ladders and escalators in the tiles that are here.
    pub(super) fn settle_ladders(&mut self) {
        let count = self.ground.built_tiles().count();
        let is_same = count == self.ladders.settled.len()
            && self
                .ground
                .built_tiles()
                .all(|tile| self.ladders.settled.contains(&tile.id));
        if is_same {
            return;
        }
        self.ladders.settled = self.ground.built_tiles().map(|tile| tile.id).collect();
        self.ladders.all = self
            .ground
            .built_tiles()
            .flat_map(ow_built::ladders)
            .collect();
        self.ladders.escalators = self
            .ground
            .built_tiles()
            .flat_map(ow_built::escalators)
            .collect();
    }
}
