//! The open motorboats on the berths of a harbour, which players can take.
//!
//! One that lies there is part of the tile, as a street light is, so nothing is sent about it.
//! Once somebody takes it, its berth is recorded as empty and a boat to steer is there in its
//! place. A boat that has been left goes back to its berth when no player is near either.

use super::craft::Craft;
use super::{PlayServer, Player};
use crate::ServerContext;
use crate::play::near_tiles::NearTiles;
use ow_built::{BerthedBoat, berthed_boats, is_a_boat};
use ow_character::heading_vector;
use ow_destruction::{Condition, ObjectKey, ObjectKind};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame, MEAN_RADIUS_M, TileId};
use ow_math::DVec3;
use ow_vehicles::Boat;
use std::collections::BTreeMap;

/// How near the line from the stern to the bow of a boat on its berth a player must be to take
/// it, in metres.
const REACH_M: f64 = 2.8;
/// How often the berths are looked over, in ticks.
const LOOKED_OVER_EVERY_TICKS: u64 = 30;

/// The boats on their berths near players, and those that have been taken.
#[derive(Default)]
pub(super) struct Berths {
    boats: BTreeMap<TileId, Vec<BerthedBoat>>,
    /// The boat that stands for each one taken.
    out: BTreeMap<(TileId, u32), Entity>,
}

impl Berths {
    /// Whether a boat was taken off a berth, to which it goes back by itself.
    pub(super) fn sent_out(&self, boat: Entity) -> bool {
        self.out.values().any(|out| *out == boat)
    }
}

fn key_of(number: u32) -> ObjectKey {
    ObjectKey::new(ObjectKind::Prop, number)
}

impl PlayServer {
    /// Keeps up with which berths there are and which are empty, and has boats that were left
    /// go back.
    pub(super) fn step_berths(&mut self, context: &mut ServerContext<'_>) {
        if !context
            .clock
            .tick()
            .0
            .is_multiple_of(LOOKED_OVER_EVERY_TICKS)
        {
            return;
        }
        let mut before = std::mem::take(&mut self.berths.boats);
        for tile in self.ground.built_tiles() {
            let boats = before.remove(&tile.id);
            let boats = boats.unwrap_or_else(|| berthed_boats(tile));
            self.berths.boats.insert(tile.id, boats);
        }
        for (tile, number) in self.berths_left() {
            let out = self.berths.out.remove(&(tile, number));
            let index = self.crafts.iter().position(|unit| Some(unit.entity) == out);
            if let Some(index) = index {
                self.send_off_craft(index, context);
            }
            let key = key_of(number);
            self.damage.book.set(tile, key, Condition::AS_BUILT);
        }
        self.empty_the_berths();
    }

    /// The empty berths whose boat may come back, for nobody would see it.
    fn berths_left(&self) -> Vec<(TileId, u32)> {
        let near_m = self.gear.boat.returns_m.max(0.0);
        let here: Vec<Geodetic> = self.players.values().map(|player| player.place).collect();
        let is_near = |at: DVec3| {
            let mut places = here.iter().chain(&self.viewers);
            places.any(|place| place.to_ecef().distance(at) < near_m)
        };
        let mut left = Vec::new();
        for (tile, damage) in self.damage.book.tiles() {
            let numbers = damage.iter().map(|(key, _)| key);
            let gone = numbers.filter(|key| key.kind == ObjectKind::Prop && is_a_boat(key.index));
            let gone: Vec<u32> = gone.map(|key| key.index).collect();
            if gone.is_empty() {
                continue;
            }
            let bounds = tile.bounds();
            let aside = near_m / MEAN_RADIUS_M / bounds.center().latitude_rad.cos().max(0.1);
            let bounds = bounds.expanded(aside);
            let mut places = here.iter().chain(&self.viewers);
            let is_far = !places.any(|at| bounds.contains(at.latitude_rad, at.longitude_rad));
            let boats = self.berths.boats.get(&tile).map_or(&[][..], Vec::as_slice);
            left.extend(gone.into_iter().filter_map(|number| {
                let boat = boats.iter().find(|boat| boat.number == number);
                let is_far = is_far || boat.is_some_and(|boat| !is_near(boat.at.to_ecef()));
                is_far.then_some((tile, number))
            }));
        }
        left.retain(|berth| {
            let out = self.berths.out.get(berth);
            let unit = self.crafts.iter().find(|unit| Some(&unit.entity) == out);
            unit.is_none_or(|unit| unit.rider.is_none() && !is_near(unit.place.to_ecef()))
        });
        left
    }

    /// Has the ground know which berths are empty.
    fn empty_the_berths(&mut self) {
        let mut gone: BTreeMap<TileId, Vec<u32>> = BTreeMap::new();
        for (tile, boats) in &self.berths.boats {
            let Some(damage) = self.damage.book.tile(*tile).filter(|_| !boats.is_empty()) else {
                continue;
            };
            let numbers = boats.iter().map(|boat| boat.number);
            let numbers: Vec<u32> = numbers
                .filter(|number| damage.condition(key_of(*number)).is_destroyed())
                .collect();
            if !numbers.is_empty() {
                gone.insert(*tile, numbers);
            }
        }
        self.ground.set_boats_gone(gone);
    }

    /// The nearest boat on its berth that a player can reach.
    pub(super) fn berth_in_reach(&self, player: &Player) -> Option<(TileId, BerthedBoat)> {
        let here = player.place.to_ecef();
        let sea_m = self.tide_level_m();
        let half_m = self.gear.boat.length_m * 0.5;
        let mut nearest: Option<(f64, TileId, BerthedBoat)> = None;
        let near = NearTiles::new(player.place, half_m + REACH_M);
        let by = self
            .berths
            .boats
            .iter()
            .filter(|(tile, _)| near.has(**tile));
        for (tile, boats) in by {
            for boat in boats {
                let mut at = boat.at;
                at.height_m = sea_m;
                if at.to_ecef().distance(here) > half_m + REACH_M {
                    continue;
                }
                let to = LocalFrame::at(at).to_local(here);
                let ahead = heading_vector(boat.heading_rad);
                let along_m = to.dot(ahead).clamp(-half_m, half_m);
                let away_m = to.distance(ahead * along_m);
                if away_m > REACH_M || nearest.is_some_and(|(least_m, ..)| least_m <= away_m) {
                    continue;
                }
                let berth = self.damage.book.condition(*tile, key_of(boat.number));
                if !berth.is_destroyed() {
                    nearest = Some((away_m, *tile, *boat));
                }
            }
        }
        nearest.map(|(_, tile, boat)| (tile, boat))
    }

    /// Takes a boat off its berth. Returns its number among the vehicles.
    pub(super) fn take_off_berth(
        &mut self,
        (tile, boat): (TileId, BerthedBoat),
        context: &mut ServerContext<'_>,
    ) -> usize {
        let taken = Condition {
            integrity: 0.0,
            ..Condition::AS_BUILT
        };
        let key = key_of(boat.number);
        self.damage.book.set(tile, key, taken);
        self.empty_the_berths();
        let sea_m = self.tide_level_m();
        let mut place = boat.at;
        place.height_m = sea_m;
        let craft = Craft::Boat(Boat::new(DVec3::new(0.0, sea_m, 0.0), boat.heading_rad));
        let index = self.add_craft(context, craft, place, boat.heading_rad);
        let entity = self.crafts[index].entity;
        self.berths.out.insert((tile, boat.number), entity);
        index
    }
}
