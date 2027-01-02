//! Shops that are shut for the night: a shutter comes down in the doorway and the keeper goes
//! home.
//!
//! Shutters hang only where a shop near a player is shut. None comes down on anybody, and
//! whoever is still inside finds it go up before them.

use super::fixtures::{Leaf, Swing, hang};
use super::{NOWHERE, ShopUnit, apart};
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_built::{DOOR_HEIGHT_M, DOOR_WIDTH_M, DoorPart, Spot};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::DVec3;
use ow_props::Prop;
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

/// How near a player comes before the shutter of a shop is hung, and how far everybody has gone
/// before it is taken down, in metres.
const HUNG_WITHIN_M: f64 = 160.0;
const GONE_BEYOND_M: f64 = 200.0;
/// How often it is looked which shops are shut, in ticks.
const LOOK_EVERY_TICKS: u64 = 30;
/// How near the counter a player keeps the shop from being shut up for the night, in metres.
const STAYS_WITHIN_M: f64 = 8.0;
/// How near the doorway somebody of the town keeps a shutter up, in metres.
const NEAR_DOOR_M: f64 = 1.2;
/// The colour of a shutter, as linear red, green, blue and alpha: bare metal.
const SHUTTER_COLOR: [f32; 4] = [0.33, 0.35, 0.37, 1.0];
/// How far behind the front of the wall it hangs, in metres.
const SET_BACK_M: f64 = 0.12;

/// The shutters near the players, kept as a resource of the server's world for checks and tools
/// to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShutterWatch {
    /// Where the middle of the sill of each is, the compass direction it looks in radians, and
    /// how far open it stands, 0 to 1.
    pub shutters: Vec<(Geodetic, f64, f64)>,
    /// How many keepers of shops that are there have gone home.
    pub keepers_away: usize,
}

/// Which shop: its tile and its number there.
type ShopKey = (TileId, u32);

/// What hangs in the doorways of shops.
#[derive(Default)]
pub(super) struct Shutters {
    hung: BTreeMap<ShopKey, Leaf>,
    /// The shops that players have seen open.
    seen_open: BTreeSet<ShopKey>,
    ticks: u64,
}

fn shutter(unit: &ShopUnit, context: &mut ServerContext<'_>) -> Leaf {
    let outward_rad = unit.inward_rad + PI;
    let inward = DVec3::new(unit.inward_rad.sin(), 0.0, -unit.inward_rad.cos());
    let at = LocalFrame::at(unit.door).to_world(inward * SET_BACK_M);
    let part = DoorPart {
        shut: Spot {
            at,
            heading_rad: outward_rad,
        },
        size_m: (DOOR_WIDTH_M, DOOR_HEIGHT_M),
        color: SHUTTER_COLOR,
    };
    hang(part, Swing::Up, Prop::GarageDoor, context)
}

impl ShopUnit {
    fn key(&self) -> ShopKey {
        (self.tile, self.seed)
    }

    /// Sends its keeper home, or has them come to work.
    fn has_keeper_at_work(&mut self, is_at_work: bool, world: &mut World, size: ow_math::Vec3) {
        if is_at_work && self.at_work.is_none() {
            self.at_work = Some(self.put_out_keeper(world, size));
        } else if !is_at_work && let Some(keeper) = self.at_work.take() {
            world.despawn(keeper);
        }
    }
}

impl PlayServer {
    /// What is told to somebody at a shutter that is down.
    pub(super) fn shutter_prompt(&self, place: Geodetic) -> Option<String> {
        let at = place.to_ecef();
        let hung = self.town.shutters.hung.iter();
        let shut = hung.filter(|(_, leaf)| leaf.wanted < 0.5 && !leaf.is_behind(at));
        let (key, _) = shut
            .filter_map(|(key, leaf)| Some((key, leaf.away_m(at)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let unit = self.town.shops.iter().find(|unit| unit.key() == *key)?;
        Some(unit.closed_words())
    }

    /// Shuts the shops near players outside their hours, and opens them again.
    pub(super) fn step_shutters(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.town.shutters.ticks += 1;
        if (self.town.shutters.ticks - 1).is_multiple_of(LOOK_EVERY_TICKS) {
            self.look_at_shutters(context);
        }
        let on_foot = self.on_foot();
        let mut watch = ShutterWatch::default();
        let mut hung = std::mem::take(&mut self.town.shutters.hung);
        let mut risen = Vec::new();
        for (key, leaf) in &mut hung {
            let was = leaf.wanted;
            let here = Geodetic::from_ecef(leaf.part.shut.at);
            let is_shut = !self.town.shutters.seen_open.contains(key);
            // From within it goes up for whoever comes to it.
            let lets_out = |at: &DVec3| leaf.away_m(*at).is_some() && leaf.is_behind(*at);
            let is_blocked = leaf.open > 0.0
                && (on_foot.iter().any(|at| leaf.would_hit(*at))
                    || self.town.person_near(here, NEAR_DOOR_M, None).is_some());
            leaf.wanted = if is_shut && !is_blocked && !on_foot.iter().any(lets_out) {
                0.0
            } else {
                1.0
            };
            if leaf.wanted != was {
                self.noise
                    .make(NoiseKind::GarageDoor, leaf.part.shut.at, 0.0);
            }
            leaf.moves(dt, &on_foot, context);
            watch.shutters.push(leaf.watched());
            if !is_shut && leaf.open >= 1.0 {
                risen.push(*key);
            }
        }
        for key in risen {
            if let Some(leaf) = hung.remove(&key) {
                leaf.take_down(context);
            }
        }
        self.town.shutters.hung = hung;
        let shops = self.town.shops.iter();
        watch.keepers_away = shops
            .filter(|unit| unit.is_indoors() && unit.is_set_up() && unit.at_work.is_none())
            .count();
        context.world.insert_resource(watch);
    }

    /// Looks which shops near players are shut, hangs a shutter in each and sends its keeper
    /// home.
    fn look_at_shutters(&mut self, context: &mut ServerContext<'_>) {
        let hour = self.hour(context.clock.simulated_seconds());
        let size = self.person_size();
        let watchers = self.watchers();
        let on_foot = self.on_foot();
        let town = &mut self.town;
        let mut keep = BTreeSet::new();
        for unit in &mut town.shops {
            if !unit.is_indoors() || !unit.is_set_up() || unit.door == NOWHERE || !unit.has_room {
                continue;
            }
            let door = unit.door.to_ecef();
            let nearest_m = watchers
                .iter()
                .map(|at| at.distance(door))
                .fold(f64::INFINITY, f64::min);
            if nearest_m > GONE_BEYOND_M {
                continue;
            }
            let key = unit.key();
            let is_hung = town.shutters.hung.contains_key(&key);
            if nearest_m > HUNG_WITHIN_M && !is_hung {
                continue;
            }
            let is_open = unit.shop.is_open(hour, &town.economy);
            let was_open = town.shutters.seen_open.contains(&key);
            let is_there = |at: &DVec3| {
                let (flat_m, up_m) = apart(Geodetic::from_ecef(*at), unit.counter);
                flat_m < STAYS_WITHIN_M && up_m.abs() < DOOR_HEIGHT_M
            };
            // Nobody is shut in while they look round, or out while the keeper serves them.
            let stays = was_open && on_foot.iter().any(is_there);
            keep.insert(key);
            if is_open || stays {
                town.shutters.seen_open.insert(key);
                unit.has_keeper_at_work(true, context.world, size);
                continue;
            }
            town.shutters.seen_open.remove(&key);
            unit.has_keeper_at_work(false, context.world, size);
            if !is_hung {
                let mut leaf = shutter(unit, context);
                // It comes down before whoever saw the shop open.
                if was_open {
                    (leaf.open, leaf.wanted) = (1.0, 1.0);
                }
                town.shutters.hung.insert(key, leaf);
            }
        }
        town.shutters.seen_open.retain(|key| keep.contains(key));
        let gone: Vec<ShopKey> = town
            .shutters
            .hung
            .keys()
            .filter(|key| !keep.contains(*key))
            .copied()
            .collect();
        for key in gone {
            if let Some(leaf) = town.shutters.hung.remove(&key) {
                leaf.take_down(context);
            }
        }
    }
}
