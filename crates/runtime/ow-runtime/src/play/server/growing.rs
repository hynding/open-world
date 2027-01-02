//! Trees that grow: those the town plants where one was felled, those that come up by
//! themselves, and those of players; and the limbs that gales tear off.
//!
//! The list of them, a [`Grove`], is the server's. From it and the day the trees of the tiles
//! are worked out here and on every client, so that all see the same. Players are told of a
//! tile when something in its list is new, and once a day that it is another day.

use super::PlayServer;
use super::damage::windfall::Upright;
use crate::ServerContext;
use ow_built::{
    BuiltTile, GeoPoint, Grove, PlantedBy, TREE_LIMBS, TreeKind, TreeSpecies, Young, limb_at,
};
use ow_destruction::Material;
use ow_ecology::{CELL_LEVEL, GrowthRules};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::polygon::holds_point;
use ow_math::{DVec3, Quat, SeededRng, Transform, Vec3};
use ow_port_net::{Delivery, PeerId};
use ow_port_physics::Shape;
use ow_port_telemetry::Severity;
use ow_props::Broken;
use ow_session::{Growing, KeptGarden, PrimitiveShape};
use ow_sound::NoiseKind;
use ow_weather::Weather;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

/// At which local hour the day turns for what grows: nobody is up to see it.
const TURNS_AT_HOUR: f64 = 4.0;
const HOURS_A_DAY: f64 = 24.0;
/// How often a tile that has come is looked through for a place for seedlings, in ticks.
const SEEDS_EVERY_TICKS: u64 = 60;
/// How many seedlings there are in a tile when somebody first comes there, at most.
const SEEDLINGS: u32 = 5;
/// How many that came up by themselves a tile has at most, and the world.
const MOST_IN_TILE: usize = 8;
const MOST_IN_WORLD: usize = 1_500;
/// How likely one comes up in a tile in a day, and for how many days at most that is made up
/// for after a world has slept.
const SPROUTS_A_DAY: f64 = 0.04;
const MADE_UP_DAYS: i64 = 60;
/// How many trees are tried as the parent of a seedling.
const TRIES: u32 = 24;
/// How far from a player a parent may stand, in metres, and how near one no seedling comes up.
const PARENT_WITHIN_M: f64 = 260.0;
const UNSEEN_M: f64 = 12.0;
/// How far from the edge of its parent's crown one comes up, in metres, and how far from every
/// other tree.
const SEED_FLIES_M: f64 = 7.0;
const CLEAR_OF_TREES_M: f64 = 2.5;
/// The room a seedling needs on open ground to each side, in metres.
const ROOM_M: f64 = 1.2;
/// How old the tree is that the town plants, and what comes up from a stump or in the wild.
const PLANTED_YEARS: f32 = 1.4;
const SPROUT_YEARS: f32 = 0.3;
const WILD_YEARS: f32 = 0.1;
/// How many bytes of the list go to a player in one message, near enough.
const MESSAGE_BYTES: usize = 16_000;
const YOUNG_BYTES: usize = 48;
/// How often a gale may tear off a limb, in ticks, and how likely one that only just can does.
const GALE_EVERY_TICKS: u64 = 120;
const LEAST_LIKELY: f64 = 0.12;
/// How many metres per second more than it takes make it sure.
const SURE_ABOVE_M_S: f64 = 16.0;
/// How far from a player limbs come down, in metres, how near they do not, and how high a tree
/// has to be to lose one.
const LIMBS_WITHIN_M: f64 = 65.0;
const LIMBS_NOT_WITHIN_M: f64 = 4.0;
const LEAST_TALL_M: f64 = 4.0;
/// How many of its limbs a tree loses to gales at most.
const MOST_LOST: u32 = 3;
/// The share of the wind's pace a limb goes off with.
const WITH_THE_WIND: f64 = 0.2;
/// How heavy torn off leaves are for their size, in kilograms per cubic metre.
const LEAVES_KG_M3: f32 = 14.0;
const LEAVES: [f32; 4] = [0.09, 0.2, 0.05, 1.0];
const BARK: [f32; 4] = [0.2, 0.13, 0.08, 1.0];
/// How hard a limb hits the ground, in joules, to be heard.
const CRACK_J: f64 = 700.0;
/// Mixed into the session's number for what comes up where, and for what gales do.
const SEED_SALT: u64 = 0x7365_6564_6c69;
const GALE_SALT: u64 = 0x6761_6c65_7361;

/// What grows in a session, kept as a resource of the server's world for checks and tools to
/// read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GrowingWatch {
    /// The day for what grows, counted from 1970.
    pub day: i64,
    /// How many trees there are on the list now, without those that were taken away.
    pub trees: usize,
    /// How many of them came up by themselves.
    pub seedlings: usize,
    /// How many of them players planted.
    pub players_own: usize,
    /// How many the town has planted where one was felled.
    pub replanted: u32,
    /// How many limbs gales have torn off.
    pub limbs_torn: u32,
    /// How many messages have told players of it.
    pub told: u32,
}

/// The trees of a world that are not as the map has them.
pub(super) struct Growth {
    pub(super) rules: GrowthRules,
    pub(super) grove: Grove,
    /// Whose the trees are that players planted, by where they stand.
    pub(super) owners: Vec<(GeoPoint, u64)>,
    /// The tiles whose seedlings have been looked for.
    sown: BTreeSet<TileId>,
    /// The tiles in which the list is new and the trees are not yet; all of them on a new day.
    dirty: BTreeSet<TileId>,
    is_new_day: bool,
    /// How often the list has changed, and when each tile last did.
    revision: u64,
    changed: BTreeMap<TileId, u64>,
    told: BTreeMap<PeerId, u64>,
    /// How many days went by at the last turn.
    went_by: i64,
    seed: u64,
    gales: SeededRng,
    watch: GrowingWatch,
}

/// Where a place is on the map.
pub(super) fn on_map(at: Geodetic) -> GeoPoint {
    GeoPoint::new(at.longitude_deg(), at.latitude_deg())
}

/// How far apart two places of the map are over the ground, in metres.
pub(super) fn apart_m(a: GeoPoint, b: GeoPoint) -> f64 {
    let north = (a.latitude_deg - b.latitude_deg).to_radians();
    let east = (a.longitude_deg - b.longitude_deg).to_radians();
    north.hypot(east * a.latitude_deg.to_radians().cos()) * super::EARTH_RADIUS_M
}

impl Growth {
    pub(super) fn new(rules: GrowthRules, kept: &KeptGarden, seed: u64) -> Self {
        let mut grove = kept.grove.clone();
        grove.pace = rules.trees_pace.max(0.0);
        let changed: BTreeMap<TileId, u64> = (1..)
            .zip(grove.tiles())
            .map(|(at, (tile, _))| (tile, at))
            .collect();
        Self {
            rules,
            owners: kept.trees.clone(),
            sown: BTreeSet::new(),
            dirty: BTreeSet::new(),
            is_new_day: false,
            revision: changed.len() as u64,
            changed,
            told: BTreeMap::new(),
            went_by: 0,
            seed: seed ^ SEED_SALT,
            gales: SeededRng::new(seed ^ GALE_SALT),
            watch: GrowingWatch::default(),
            grove,
        }
    }

    /// Notes that the list of a tile is new.
    pub(super) fn note(&mut self, tile: TileId) {
        self.revision += 1;
        self.changed.insert(tile, self.revision);
        self.dirty.insert(tile);
    }

    /// Plants one on the day it is.
    pub(super) fn plant(&mut self, tile: TileId, young: Young) {
        self.grove.plant(tile, young);
        self.note(tile);
    }

    fn turn_to(&mut self, day: i64) {
        if self.grove.day == day {
            return;
        }
        self.went_by = match self.grove.day {
            0 => 0,
            before => day.saturating_sub(before).clamp(0, MADE_UP_DAYS),
        };
        self.grove.day = day;
        self.is_new_day = true;
        // Everybody is told of the day, if of nothing else.
        self.revision += 1;
        for tile in self.grove.let_grown_go() {
            self.note(tile);
        }
    }

    fn count_by(&self, by: PlantedBy) -> usize {
        let all = self.grove.tiles().flat_map(|(_, of)| of);
        all.filter(|young| young.by == by && !young.is_gone).count()
    }

    /// The next message for somebody who knows the list as it was at a revision, and as of
    /// which one they know it after that. None when there is nothing new.
    fn news_since(&self, known: u64) -> Option<(Growing, u64)> {
        if known >= self.revision {
            return None;
        }
        let mut new: Vec<(u64, TileId)> = (self.changed.iter())
            .filter(|(_, at)| **at > known)
            .map(|(tile, at)| (*at, *tile))
            .collect();
        new.sort_unstable();
        let (mut bytes, mut count) = (0, 0);
        for (_, tile) in &new {
            bytes += (self.grove.of(*tile).len() + 1) * YOUNG_BYTES;
            if count > 0 && bytes > MESSAGE_BYTES {
                break;
            }
            count += 1;
        }
        let until = match new.get(count) {
            Some((next, _)) => next - 1,
            None => self.revision,
        };
        let tiles = new.iter().take(count).map(|(_, tile)| *tile);
        Some((Growing(self.grove.change_of(tiles)), until))
    }
}

impl PlayServer {
    /// One tick of what grows: the day, seedlings, the trees of the tiles that are here, gales,
    /// and telling the players.
    pub(super) fn step_growing(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let tick = context.clock.tick().0;
        let day = ((self.local_hours(seconds) - TURNS_AT_HOUR) / HOURS_A_DAY).floor() as i64;
        self.growth.turn_to(day);
        if tick.is_multiple_of(SEEDS_EVERY_TICKS) {
            self.let_seeds_come_up();
        }
        if tick.is_multiple_of(GALE_EVERY_TICKS) {
            self.tear_limbs(context);
        }
        self.grow_trees(context);
        self.tell_of_growing(context);
        if tick.is_multiple_of(SEEDS_EVERY_TICKS) {
            let growth = &mut self.growth;
            growth.watch.day = growth.grove.day;
            let all = growth.grove.tiles().flat_map(|(_, of)| of);
            growth.watch.trees = all.filter(|young| !young.is_gone).count();
            growth.watch.seedlings = growth.count_by(PlantedBy::Itself);
            growth.watch.players_own = growth.count_by(PlantedBy::Player);
            context.world.insert_resource(growth.watch);
        }
    }

    /// Has the trees of the tiles that are here be as the list and the day say.
    pub(super) fn grow_trees(&mut self, context: &mut ServerContext<'_>) {
        let growth = &mut self.growth;
        let all = std::mem::take(&mut growth.is_new_day);
        let dirty = std::mem::take(&mut growth.dirty);
        let grown = self.ground.grow(&mut growth.grove, (&dirty, all));
        for (tile, numbers, is_settled) in grown {
            if is_settled {
                // The map was made anew since.
                self.growth.note(tile);
                self.growth.dirty.remove(&tile);
            }
            for number in numbers {
                let physics = context.ports.physics.as_mut();
                self.damage.forget_trunk((tile, number), physics);
            }
        }
        let wild = (self.thicket).grow(&self.growth.grove, (&dirty, all));
        for key in wild {
            let physics = context.ports.physics.as_mut();
            self.damage.forget_trunk(key, physics);
        }
    }

    fn tell_of_growing(&mut self, context: &mut ServerContext<'_>) {
        // A recording that is played back has nobody to tell.
        if self.playback.is_some() {
            return;
        }
        let here = &self.players;
        self.growth.told.retain(|peer, _| here.contains_key(peer));
        for peer in here.keys() {
            let known = self.growth.told.get(peer).copied().unwrap_or(0);
            let Some((news, until)) = self.growth.news_since(known) else {
                continue;
            };
            let ports = &mut *context.ports;
            let sent = (ports.net).send(*peer, Delivery::ReliableOrdered, news.encode());
            match sent {
                Ok(()) => {
                    self.growth.told.insert(*peer, until);
                    self.growth.watch.told += 1;
                }
                Err(error) => ports.telemetry.log(
                    Severity::Warning,
                    "play",
                    &format!("what grows was not sent to peer {}: {error}", peer.0),
                ),
            }
        }
    }

    /// The finest tile of the town that is here and has a place in it.
    pub(super) fn tile_at(&self, at: Geodetic) -> Option<&BuiltTile> {
        let tiles = self.ground.built_tiles();
        tiles
            .filter(|tile| (tile.id.bounds()).contains(at.latitude_rad, at.longitude_rad))
            .max_by_key(|tile| tile.id.level)
    }

    /// Whether something can take root at a place with so much room to each side, in metres: in
    /// earth, off the streets and what is paved, outside houses and not on a beach.
    pub(super) fn takes_root(&self, at: Geodetic, room_m: f64) -> bool {
        let frame = LocalFrame::at(at);
        let is_soft = [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
            .into_iter()
            .all(|(east, north)| {
                let out = DVec3::new(east * room_m, 0.0, -north * room_m);
                self.soft_ground_at(&frame, out, at.height_m).is_some()
            });
        let point = on_map(at);
        let here = (point.longitude_deg, point.latitude_deg);
        let paved = self.ground.built_tiles_near(at, 1.0);
        is_soft
            && !self.is_sand(at)
            && !paved.flat_map(|tile| &tile.areas).any(|area| {
                let corners: Vec<(f64, f64)> = (area.outline.iter())
                    .map(|corner| (corner.point.longitude_deg, corner.point.latitude_deg))
                    .collect();
                holds_point(&corners, here)
            })
    }

    /// Lets seeds come up in one of the tiles that are here: some when somebody is there for
    /// the first time, and now and then one as the days go by.
    fn let_seeds_come_up(&mut self) {
        let went_by = std::mem::take(&mut self.growth.went_by);
        if self.growth.rules.seeds < 0.5 || self.growth.rules.trees < 0.5 {
            return;
        }
        if went_by > 0 {
            let day = self.growth.grove.day;
            for tile in self.growth.sown.clone() {
                let mut rng = self.seeds_of(tile, day as u64);
                let share = 1.0 - (1.0 - SPROUTS_A_DAY).powi(went_by as i32);
                if rng.chance(share) {
                    self.come_up(tile, WILD_YEARS, &mut rng);
                }
            }
        }
        let watchers = self.watchers();
        let is_near = |tile: &&BuiltTile| {
            watchers.iter().any(|at| {
                let at = Geodetic::from_ecef(*at);
                (tile.id.bounds()).contains(at.latitude_rad, at.longitude_rad)
            })
        };
        let new = self.ground.built_tiles().filter(is_near).map(|it| it.id);
        let new = new.filter(|tile| !self.growth.sown.contains(tile)).min();
        let Some(tile) = new else {
            return;
        };
        self.growth.sown.insert(tile);
        let mut others = self.growth.grove.of(tile).iter();
        if others.any(|young| young.by == PlantedBy::Itself) {
            return;
        }
        let mut rng = self.seeds_of(tile, 0);
        for _ in 0..(rng.next_f64() * f64::from(SEEDLINGS + 1)) as u32 {
            let aged = rng.range(0.1, 2.2) as f32;
            self.come_up(tile, aged, &mut rng);
        }
    }

    fn seeds_of(&self, tile: TileId, day: u64) -> SeededRng {
        let place = u64::from(tile.x) << 32 | u64::from(tile.y);
        SeededRng::new(self.growth.seed ^ place ^ day.wrapping_mul(0x9e37_79b9_7f4a_7c15))
    }

    /// Lets a seed of one of a tile's trees come up near it, if there is one and it has room.
    fn come_up(&mut self, tile: TileId, aged: f32, rng: &mut SeededRng) {
        let is_wild = |young: &&Young| young.by == PlantedBy::Itself && !young.is_gone;
        if self.growth.grove.of(tile).iter().filter(is_wild).count() >= MOST_IN_TILE
            || self.growth.count_by(PlantedBy::Itself) >= MOST_IN_WORLD
        {
            return;
        }
        let Some(built) = self.ground.built_tile(tile) else {
            return;
        };
        let watchers = self.watchers();
        let nearest_m = |at: DVec3| {
            let apart = watchers.iter().map(|watcher| watcher.distance(at));
            apart.fold(f64::INFINITY, f64::min)
        };
        for _ in 0..TRIES {
            let index = (rng.next_f64() * built.trees.len() as f64) as usize;
            let (share, turn) = (rng.next_f64(), rng.next_f64() * TAU);
            let (high, wide) = (rng.next_f64(), rng.next_f64());
            let Some(parent) = built.trees.get(index) else {
                continue;
            };
            let (north, east) = (parent.point.latitude_deg, parent.point.longitude_deg);
            let foot = Geodetic::from_degrees(north, east, f64::from(parent.base_m));
            if !parent.species.seeds_itself()
                || !parent.is_of_age()
                || nearest_m(foot.to_ecef()) > PARENT_WITHIN_M
            {
                continue;
            }
            let out_m = f64::from(parent.crown_radius_m) * 0.8 + 1.0 + share * SEED_FLIES_M;
            let out = ow_character::heading_vector(turn) * out_m;
            let at = Geodetic::from_ecef(LocalFrame::at(foot).to_world(out));
            let Some(height_m) = self.ground.height_m(at.latitude_rad, at.longitude_rad) else {
                continue;
            };
            let at = Geodetic { height_m, ..at };
            let point = on_map(at);
            let crowded = |tree: &ow_built::Tree| apart_m(tree.point, point) < CLEAR_OF_TREES_M;
            if nearest_m(at.to_ecef()) < UNSEEN_M
                || !(tile.bounds()).contains(at.latitude_rad, at.longitude_rad)
                || built.trees.iter().any(crowded)
                || !self.takes_root(at, ROOM_M)
            {
                continue;
            }
            let young = Young {
                in_place_of: None,
                point,
                base_m: height_m as f32,
                species: parent.species,
                full_height_m: parent.species.height_m(high) as f32,
                full_crown_m: parent.species.crown_m(wide) as f32,
                since_day: self.growth.grove.day,
                aged,
                by: PlantedBy::Itself,
                is_gone: false,
            };
            self.growth.plant(tile, young);
            return;
        }
    }

    /// Has a young tree stand where one was felled or burnt: the town plants one of the same
    /// kind, what was young already comes up again from its stump, and in the wild a seed does.
    /// Returns what it is called, or `None` while its tile is not here.
    pub(super) fn replant(&mut self, tile: TileId, number: u32) -> Option<&'static str> {
        let since_day = self.growth.grove.day;
        let planted = if tile.level == CELL_LEVEL {
            let (point, base_m, height_m, crown_m) = self.thicket.tree(tile, number)?;
            Young {
                in_place_of: Some(number),
                point,
                base_m,
                species: TreeSpecies::LiveOak,
                full_height_m: height_m,
                full_crown_m: crown_m,
                since_day,
                aged: WILD_YEARS,
                by: PlantedBy::Itself,
                is_gone: false,
            }
        } else {
            let mapped = self.ground.built_tile(tile)?.mapped_trees();
            match mapped.get(number as usize) {
                Some(tree) => Young {
                    in_place_of: Some(number),
                    point: tree.point,
                    base_m: tree.base_m,
                    species: tree.species,
                    full_height_m: tree.height_m,
                    full_crown_m: tree.crown_radius_m,
                    since_day,
                    aged: PLANTED_YEARS,
                    by: PlantedBy::Town,
                    is_gone: false,
                },
                None => {
                    let grove = &mut self.growth.grove;
                    let young = grove.find_mut(tile, mapped.len(), number)?;
                    (young.since_day, young.aged) = (since_day, SPROUT_YEARS);
                    let name = young.species.name();
                    self.growth.note(tile);
                    return Some(name);
                }
            }
        };
        self.growth.plant(tile, planted);
        self.growth.watch.replanted += 1;
        Some(planted.species.name())
    }

    /// Has a gale tear a limb off a tree near somebody, now and then.
    fn tear_limbs(&mut self, context: &mut ServerContext<'_>) {
        let rules = self.growth.rules;
        // It blows round one of the players, whom the lot picks where there are several.
        let players = self.watchers();
        let drawn = match players.len() {
            0 | 1 => 0,
            many => (self.growth.gales.next_f64() * many as f64) as usize,
        };
        let Some(here) = players.get(drawn).copied() else {
            return;
        };
        let weather = self.weather_near(here);
        let over_m_s = weather.gust_m_s - rules.storms_from_m_s;
        if rules.storms < 0.5 || over_m_s < 0.0 {
            return;
        }
        let likely = (over_m_s / SURE_ABOVE_M_S).clamp(LEAST_LIKELY, 1.0);
        if !self.growth.gales.chance(likely) {
            return;
        }
        let reach = (LIMBS_WITHIN_M, LEAST_TALL_M);
        let can = |tree: &Upright| {
            let (tile, object) = tree.key();
            let condition = self.damage.book.condition(tile, object);
            let lost = condition.lost_walls.count_ones();
            lost < MOST_LOST
                && !condition.burning
                && players
                    .iter()
                    .all(|at| at.distance(tree.foot_ecef) > LIMBS_NOT_WITHIN_M + tree.crown_m)
        };
        let tiles = self.ground.built_tiles();
        let near: Vec<Upright> = (self.damage.upright(tiles, &[here], reach))
            .filter(can)
            .collect();
        let pick = (self.growth.gales.next_f64() * near.len() as f64) as usize;
        let first = (self.growth.gales.next_f64() * TREE_LIMBS as f64) as usize;
        if let Some(tree) = near.get(pick) {
            self.tear_limb(tree, first, &weather, context);
        }
    }

    /// Tears a limb off a tree: the first it still has from a number on.
    fn tear_limb(
        &mut self,
        tree: &Upright,
        first: usize,
        weather: &Weather,
        context: &mut ServerContext<'_>,
    ) {
        let (tile, object) = tree.key();
        let mut condition = self.damage.book.condition(tile, object);
        let limb = (0..TREE_LIMBS)
            .map(|more| (first + more) % TREE_LIMBS)
            .find(|limb| condition.lost_walls >> limb & 1 == 0);
        let trees = self.ground.built_tile(tile).map(|tile| &tile.trees);
        let of = trees.and_then(|trees| trees.get(object.index as usize));
        let (Some(limb), Some(of)) = (limb, of.copied()) else {
            return;
        };
        condition.lose_wall(limb as u32);
        self.damage.book.set(tile, object, condition);
        self.growth.watch.limbs_torn += 1;

        // It comes down on the side away from the wind.
        let wind = DVec3::new(weather.wind_east_m_s, 0.0, -weather.wind_north_m_s);
        let way = wind.normalize_or(DVec3::X);
        let (out, up) = limb_at(&of, limb);
        let frame = LocalFrame::at(tree.foot);
        let rotation = frame.orientation();
        let from = way * (out * tree.crown_m) + DVec3::Y * (up * tree.height_m);
        let velocity = way * (weather.gust_m_s * WITH_THE_WIND);
        let velocity = (rotation * velocity).as_vec3();
        let spin = (rotation * DVec3::Y.cross(way)).as_vec3() * 1.5;
        let leaves_m = (tree.crown_m * 0.36).clamp(0.3, 1.0) as f32;
        if of.kind() != TreeKind::Palm {
            let thick_m = (tree.radius_m * 0.5).clamp(0.06, 0.16) as f32;
            let size = Vec3::new(
                thick_m,
                (tree.crown_m * 0.8).clamp(0.7, 2.2) as f32,
                thick_m,
            );
            let lies = Quat::from_rotation_z(1.2);
            self.damage.throw(
                context,
                Transform::from_translation(frame.to_world(from))
                    .with_rotation(rotation.as_quat() * lies),
                Shape::Cuboid {
                    half_extents_m: size * 0.5,
                },
                (PrimitiveShape::Broken(Broken::Trunk), size, BARK),
                (Material::Wood, Material::Plant.density_kg_m3() as f32),
                velocity,
                spin,
            );
        }
        let beyond = from + way * f64::from(leaves_m) * 1.2;
        let broken = match of.kind() {
            TreeKind::Palm => Broken::Fronds,
            TreeKind::Broadleaf | TreeKind::Conifer => Broken::Leaves,
        };
        self.damage.throw(
            context,
            Transform::from_translation(frame.to_world(beyond)).with_rotation(rotation.as_quat()),
            Shape::Sphere { radius_m: leaves_m },
            (
                PrimitiveShape::Broken(broken),
                Vec3::splat(leaves_m * 2.0),
                LEAVES,
            ),
            (Material::Plant, LEAVES_KG_M3),
            velocity,
            Vec3::ZERO,
        );
        let at = frame.to_world(from);
        self.noise
            .make(NoiseKind::Broke(Material::Wood), at, CRACK_J);
        let told = format!("the wind tore a limb off a {}", of.species.name());
        context.ports.telemetry.log(Severity::Info, "play", &told);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(x: u32) -> TileId {
        TileId::new(15, x, 7).unwrap()
    }

    fn young(aged: f32) -> Young {
        Young {
            in_place_of: None,
            point: GeoPoint::new(-118.49, 34.01),
            base_m: 1.0,
            species: TreeSpecies::Lemon,
            full_height_m: 3.0,
            full_crown_m: 1.4,
            since_day: 20_000,
            aged,
            by: PlantedBy::Player,
            is_gone: false,
        }
    }

    #[test]
    fn whoever_comes_in_is_told_all_of_it_and_after_that_only_what_is_new() {
        let mut growth = Growth::new(GrowthRules::default(), &KeptGarden::default(), 1);
        assert!(growth.news_since(0).is_none());
        growth.turn_to(20_000);
        for x in 0..40 {
            for _ in 0..20 {
                growth.plant(tile(x), young(1.0));
            }
        }
        let mut theirs = Grove::default();
        let (mut known, mut messages) = (0, 0);
        while let Some((news, until)) = growth.news_since(known) {
            assert!(until > known && news.encode().len() < 2 * MESSAGE_BYTES);
            theirs.take_over(news.0);
            (known, messages) = (until, messages + 1);
        }
        assert!(messages > 1);
        assert_eq!(theirs, growth.grove);

        growth.turn_to(20_001);
        let (news, until) = growth.news_since(known).unwrap();
        assert!(news.0.tiles.is_empty() && news.0.day == 20_001);
        growth.grove.set(tile(3), Vec::new());
        growth.note(tile(3));
        let (more, _) = growth.news_since(until).unwrap();
        theirs.take_over(news.0);
        theirs.take_over(more.0);
        assert_eq!(theirs, growth.grove);
    }

    #[test]
    fn a_world_that_slept_goes_on_from_the_day_it_is() {
        let mut growth = Growth::new(GrowthRules::default(), &KeptGarden::default(), 1);
        growth.turn_to(20_000);
        assert_eq!(growth.went_by, 0);
        growth.turn_to(20_003);
        assert_eq!(growth.went_by, 3);
        growth.turn_to(30_000);
        assert_eq!(growth.went_by, MADE_UP_DAYS);
    }
}
