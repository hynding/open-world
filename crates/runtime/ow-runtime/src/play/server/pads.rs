//! Helicopters that stand on the map's helipads.
//!
//! Which pads have one is worked out from where they are, so everybody finds
//! the same ones. One is put out when a player comes near its pad, and taken
//! back once everybody has gone and it still stands there.

use super::PlayServer;
use super::craft::{Craft, CraftUnit};
use super::traffic::tile_seed;
use crate::ServerContext;
use ow_built::FittingKind;
use ow_geo::{Geodetic, TileId};
use ow_math::{DVec3, SeededRng};
use std::collections::{BTreeMap, BTreeSet};

/// The share of the pads that have a helicopter on them.
const TAKEN_SHARE: f64 = 0.4;
/// How near a player comes before one is put out, in metres.
const PUT_OUT_WITHIN_M: f64 = 450.0;
/// How far everybody has gone before it is taken back, in metres.
const TAKEN_BACK_BEYOND_M: f64 = 650.0;
/// The most that stand on pads at once.
const MOST: usize = 8;
/// How often pads are looked at, in ticks.
const LOOKED_AT_EVERY_TICKS: u64 = 30;
/// How far from its pad a helicopter counts as gone, in metres.
const LEFT_PAD_M: f64 = 1.0;
/// How near the middle of a pad anything else that flies keeps one from being
/// put out there, in metres.
const PAD_CLEAR_M: f64 = 11.0;

/// A pad by its tile and its place in the tile's list.
type PadId = (TileId, usize);

/// A pad with a helicopter of its own.
#[derive(Debug, Clone, Copy)]
struct Pad {
    /// Where it is, in Earth-centred metres.
    at: DVec3,
    place: Geodetic,
    heading_rad: f64,
}

/// The pads near the players.
#[derive(Default)]
pub(super) struct Pads {
    settled: BTreeSet<TileId>,
    /// The pads that have a helicopter.
    known: BTreeMap<PadId, Pad>,
    /// Where every pad is, in Earth-centred metres.
    places: BTreeMap<PadId, DVec3>,
    /// Where the helicopters that were put out stood. Those that players
    /// took are not put out again.
    out: BTreeMap<PadId, DVec3>,
    ticks: u64,
}

impl Pads {
    /// Whether a helicopter at `at`, in Earth-centred metres, is one that
    /// was put out on a pad and still stands there.
    pub(super) fn put_out_at(&self, at: DVec3) -> bool {
        self.out
            .values()
            .any(|stood| stood.distance(at) < LEFT_PAD_M)
    }

    /// Whether the middle of a pad is within `reach_m` metres of a place.
    pub(super) fn has_one_near(&self, place: Geodetic, reach_m: f64) -> bool {
        let here = place.to_ecef();
        self.places.values().any(|at| at.distance(here) <= reach_m)
    }
}

impl PlayServer {
    /// Learns of the pads in the tiles that are here.
    fn settle_pads(&mut self) {
        let here: BTreeSet<TileId> = self.ground.built_tiles().map(|tile| tile.id).collect();
        if here == self.pads.settled {
            return;
        }
        self.pads.known.retain(|(tile, _), _| here.contains(tile));
        self.pads.places.retain(|(tile, _), _| here.contains(tile));
        for tile in self.ground.built_tiles() {
            if self.pads.settled.contains(&tile.id) {
                continue;
            }
            for (index, thing) in tile.standing.iter().enumerate() {
                if thing.kind != FittingKind::Helipad {
                    continue;
                }
                let place = Geodetic::from_degrees(
                    thing.point.latitude_deg,
                    thing.point.longitude_deg,
                    f64::from(thing.base_m),
                );
                self.pads.places.insert((tile.id, index), place.to_ecef());
                let mut rng = SeededRng::new(tile_seed(tile.id) ^ (index as u64 + 1));
                if rng.next_f64() >= TAKEN_SHARE {
                    continue;
                }
                self.pads.known.insert(
                    (tile.id, index),
                    Pad {
                        at: place.to_ecef(),
                        place,
                        heading_rad: rng.range(0.0, std::f64::consts::TAU),
                    },
                );
            }
        }
        self.pads.settled = here;
    }

    /// Puts helicopters on the pads the players come near, and takes back
    /// those that everybody has left.
    pub(super) fn step_pads(&mut self, context: &mut ServerContext<'_>) {
        self.pads.ticks += 1;
        if !self.pads.ticks.is_multiple_of(LOOKED_AT_EVERY_TICKS)
            || self.gear.helicopter.present < 0.5
            || self.scenario_brings_its_own()
        {
            return;
        }
        self.settle_pads();
        let watchers = self.watchers();
        let nearest_m = |at: DVec3| {
            watchers
                .iter()
                .map(|watcher| watcher.distance(at))
                .fold(f64::INFINITY, f64::min)
        };
        let gone: Vec<(PadId, DVec3)> = self
            .pads
            .out
            .iter()
            .filter(|(_, at)| nearest_m(**at) > TAKEN_BACK_BEYOND_M)
            .map(|(id, at)| (*id, *at))
            .collect();
        for (id, at) in gone {
            let stands = |unit: &CraftUnit| {
                unit.rider.is_none()
                    && matches!(unit.craft, Craft::Helicopter { wrecked: false, .. })
                    && unit.place.to_ecef().distance(at) < LEFT_PAD_M
            };
            if let Some(index) = self.crafts.iter().position(stands) {
                self.send_off_craft(index, context);
                self.pads.out.remove(&id);
            }
        }
        let stands_m = self.gear.helicopter.gear_height_m;
        let mut wanted: Vec<(f64, PadId, Pad)> = self
            .pads
            .known
            .iter()
            .filter(|(id, _)| !self.pads.out.contains_key(id))
            .map(|(id, pad)| (nearest_m(pad.at), *id, *pad))
            .filter(|(away_m, ..)| *away_m < PUT_OUT_WITHIN_M)
            .collect();
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Somebody may have landed on it.
        let is_free = |at: DVec3| {
            self.crafts
                .iter()
                .all(|unit| unit.place.to_ecef().distance(at) > PAD_CLEAR_M)
        };
        wanted.retain(|(_, _, pad)| is_free(pad.at));
        let room = MOST.saturating_sub(self.pads.out.len());
        for (_, id, pad) in wanted.into_iter().take(room) {
            let place = Geodetic {
                height_m: pad.place.height_m + stands_m,
                ..pad.place
            };
            let craft = Craft::parked_helicopter(place.height_m, pad.heading_rad);
            self.add_craft(context, craft, place, pad.heading_rad);
            self.pads.out.insert(id, place.to_ecef());
        }
    }
}
