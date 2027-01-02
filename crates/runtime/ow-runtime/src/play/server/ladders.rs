//! The ladders and trunks players can climb, the ladders those down the sides of the map's piers, and the
//! escalators that carry them.

use super::PlayServer;
use super::treetops::HOLDS_OVER_M;
use ow_built::{Escalator, Ladder};
use ow_geo::{LocalFrame, TileId};
use ow_math::DVec3;
use std::collections::BTreeSet;

/// How near a ladder has to be for a player to be told of it, in metres along the
/// ground.
const NEAR_M: f64 = 3.0;
/// The least bare trunk a tree has that people climb, in metres.
const CLIMBED_FROM_M: f64 = 2.8;
/// How near the bark somebody is who may take hold of a trunk, and how much nearer than to a
/// ladder they keep to it, in metres.
const HELD_FROM_M: f64 = 1.2;
const CLASPED_M: f64 = 0.15;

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
                is_trunk: false,
            })
        })
}

/// The bare trunk of a tree near a player that somebody can climb.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Stem {
    /// Its foot, in Earth-centred metres.
    pub(super) foot: DVec3,
    /// How thick it is from its middle, and how high it goes, in metres.
    pub(super) radius_m: f64,
    pub(super) bare_m: f64,
    /// How high the feet of somebody are who stands in its crown, if one can climb there.
    pub(super) crown_m: Option<f64>,
}

impl Stem {
    /// How high it is climbed, by the hands, in metres. `None` for one that is not.
    fn climbed_m(&self) -> Option<f64> {
        self.crown_m
            .map(|up_m| up_m + HOLDS_OVER_M)
            .or((self.bare_m >= CLIMBED_FROM_M).then_some(self.bare_m))
    }
}

/// The nearest of some trunks to a place in a frame, to be climbed on the side the place is on.
pub(super) fn nearest_stem(
    stems: &[Stem],
    frame: &LocalFrame,
    at: DVec3,
) -> Option<ow_character::Ladder> {
    let flat = |way: DVec3| DVec3::new(way.x, 0.0, way.z);
    let here = frame.to_world(at);
    stems
        .iter()
        .filter_map(|stem| Some((stem, stem.climbed_m()?)))
        .filter(|(stem, tall_m)| stem.foot.distance(here) < tall_m + NEAR_M)
        .map(|(stem, tall_m)| (stem, tall_m, frame.to_local(stem.foot)))
        .map(|(stem, tall_m, foot)| {
            let away_m = flat(foot - at).length() - stem.radius_m;
            (away_m, stem, tall_m, foot)
        })
        .filter(|(away_m, ..)| *away_m < HELD_FROM_M)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .and_then(|(_, stem, tall_m, foot)| {
            let way = flat(foot - at).try_normalize()?;
            Some(ow_character::Ladder {
                top: foot + DVec3::Y * tall_m - way * (stem.radius_m - CLASPED_M),
                way,
                tall_m,
                is_trunk: true,
            })
        })
}

impl Ladders {
    /// Has the ladders be looked for again.
    pub(super) fn forget(&mut self) {
        self.settled.clear();
    }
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
