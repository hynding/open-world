//! Window cleaners: on working days two of them hang before a wall of some tall building on a
//! platform, and go down it storey by storey and up again.
//!
//! How high they are follows from the time alone.

use super::PlayServer;
use crate::cleaners_mesh::{HANGS_OUT_M, PLATFORM_M, platform_floor, ropes_high_m};
use crate::{ServerContext, spawn_replicated};
use ow_built::{TallWall, tall_walls};
use ow_destruction::{ObjectKey, ObjectKind};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use std::collections::{BTreeMap, BTreeSet};

/// How near a player they are put out, and beyond which they are taken in, in metres. They are
/// seen from afar, high up as they are.
const OUT_WITHIN_M: f64 = 450.0;
const IN_BEYOND_M: f64 = 520.0;
/// How far off a player has to be not to see them come or go, in metres, once the player has
/// been there for a while.
const UNSEEN_BEYOND_M: f64 = 300.0;
/// Where the two stand along the platform from its middle, and how far nearer the wall, in
/// metres.
const STAND_AT_M: [f64; 2] = [-1.4, 1.3];
/// Mixed into the number of a building for whether it is its day, and for how far they are.
const CLEANERS_SALT: u64 = 0x7769_6e64_6f77;
/// The colours of the platform and of what the two wear.
const PLATFORM_COLOR: [f32; 4] = [0.75, 0.6, 0.06, 1.0];
const OVERALLS: [[f32; 4]; 2] = [[0.62, 0.25, 0.02, 1.0], [0.05, 0.14, 0.32, 1.0]];

/// A platform before a wall.
struct Platform {
    wall: TallWall,
    /// The number their round starts from.
    seed: u64,
    ropes: Entity,
    platform: Entity,
    people: [Entity; 2],
    solid: Option<BodyId>,
}

/// The walls near players that are cleaned from a platform, and those that are being cleaned.
#[derive(Default)]
pub(super) struct WindowCleaners {
    walls: BTreeMap<TileId, Vec<TallWall>>,
    out: BTreeMap<(TileId, u32), Platform>,
    /// The tiles that have been looked over since a player came near.
    seen: BTreeSet<TileId>,
}

impl WindowCleaners {
    /// Has the walls of a tile be looked for again.
    pub(super) fn forget(&mut self, tile: TileId) {
        self.walls.remove(&tile);
    }
}

/// What is known of the window cleaners, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WindowCleanerWatch {
    /// Where each of the platforms hangs.
    pub platforms: Vec<Geodetic>,
}

/// The number of a building.
fn number_of(tile: TileId, building: u32) -> u64 {
    let of_tile = (u64::from(tile.x) << 32) ^ u64::from(tile.y) ^ CLEANERS_SALT;
    SeededRng::new(of_tile).fork(u64::from(building)).next_u64()
}

/// A place `out_m` metres out from the middle of a wall, `along_m` metres to the left as one
/// looks at it from the wall, and `up_m` metres over its foot.
fn before(wall: &TallWall, out_m: f64, along_m: f64, up_m: f64) -> Geodetic {
    let foot = Geodetic::from_degrees(wall.foot.latitude_deg, wall.foot.longitude_deg, wall.base_m);
    let (sin, cos) = wall.faces_rad.sin_cos();
    let east = sin * out_m - cos * along_m;
    let north = cos * out_m + sin * along_m;
    let at = Geodetic::from_ecef(LocalFrame::at(foot).to_world(DVec3::new(east, 0.0, -north)));
    Geodetic::new(at.latitude_rad, at.longitude_rad, wall.base_m + up_m)
}

impl Platform {
    fn vanish(self, world: &mut World, physics: &mut dyn PhysicsPort) {
        for entity in [self.ropes, self.platform].into_iter().chain(self.people) {
            world.despawn(entity);
        }
        if let Some(body) = self.solid {
            let _ = physics.remove_body(body);
        }
    }
}

/// The solid of a platform at `at`, moved by hand. Nothing where nothing is solid.
fn solid(physics: &mut dyn PhysicsPort, at: ow_math::Transform) -> Option<BodyId> {
    if !physics.capabilities().collisions {
        return None;
    }
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Kinematic, at))
        .ok()?;
    let (offset_m, size) = platform_floor();
    let shape = Shape::Cuboid {
        half_extents_m: size * 0.5,
    };
    let collider = ColliderDesc {
        offset_m,
        ..ColliderDesc::new(shape)
    };
    let _ = physics.add_collider(body, collider);
    Some(body)
}

impl PlayServer {
    /// Has the window cleaners near players at work, as high as they are after so many
    /// seconds of play.
    pub(super) fn step_window_cleaners(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        let is_round = context.clock.tick().0.is_multiple_of(LOOKS_EVERY_TICKS);
        if is_round {
            self.look_for_window_cleaners(seconds, context);
        }
        let street = &self.town.street;
        let mut watch = WindowCleanerWatch::default();
        for platform in self.window_cleaners.out.values() {
            let wall = &platform.wall;
            let share = street.cleaners_storey(seconds, platform.seed, wall.storeys);
            let (low, part) = (share.floor(), share.fract());
            let from_m = wall.stands_m(low as u32);
            let up_m = from_m + (wall.stands_m(low as u32 + 1) - from_m) * part;
            let at = before(wall, f64::from(HANGS_OUT_M), 0.0, up_m);
            let to_wall_rad = wall.faces_rad + std::f64::consts::PI;
            let transform = Self::person_transform(at, to_wall_rad);
            let _ = context.world.insert(platform.platform, transform);
            if let Some(body) = platform.solid {
                let _ = context.ports.physics.set_body_transform(body, transform);
            }
            let floor_m = up_m + f64::from(platform_floor().1.y);
            for (person, along_m) in platform.people.iter().zip(STAND_AT_M) {
                let stands = before(wall, f64::from(HANGS_OUT_M), along_m, floor_m);
                let stands = Self::person_transform(stands, to_wall_rad);
                let _ = context.world.insert(*person, stands);
            }
            watch.platforms.push(at);
        }
        context.world.insert_resource(watch);
    }

    /// Puts out those who are to be there and takes in the others.
    fn look_for_window_cleaners(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        let local_hours = self.local_hours(seconds);
        let skies = self.skies();
        let day = (local_hours / 24.0).floor() as i64 as u64;
        let watchers = self.watchers();
        let away_m = |at: &TallWall| {
            let at = before(at, 0.0, 0.0, 0.0).to_ecef();
            let away = watchers.iter().map(|watcher| watcher.distance(at));
            away.fold(f64::MAX, f64::min)
        };
        let street = &self.town.street;
        let is_day = |wall: &TallWall, seed: u64| {
            let at = before(wall, 0.0, 0.0, 0.0).to_ecef();
            street.windows_are_cleaned(local_hours, skies.at(at).outdoor_share())
                && street.cleans(seed, day)
        };
        let person_m = self.person_size();
        let cleaners = &mut self.window_cleaners;
        let tiles: BTreeSet<TileId> = self.ground.built_tiles().map(|tile| tile.id).collect();
        cleaners.walls.retain(|tile, _| tiles.contains(tile));
        cleaners.seen.retain(|tile| tiles.contains(tile));
        for tile in self.ground.built_tiles() {
            cleaners
                .walls
                .entry(tile.id)
                .or_insert_with(|| tall_walls(tile));
        }
        let book = &self.damage.book;
        let is_whole = |(tile, building): (TileId, u32)| {
            let key = ObjectKey {
                kind: ObjectKind::Building,
                index: building,
            };
            book.condition(tile, key).lost_walls == 0
        };
        let physics = context.ports.physics.as_mut();
        let gone: Vec<(TileId, u32)> = cleaners
            .out
            .iter()
            .filter(|(key, platform)| {
                let away_m = away_m(&platform.wall);
                away_m > IN_BEYOND_M
                    || !tiles.contains(&key.0)
                    || !is_whole(**key)
                    || (away_m > UNSEEN_BEYOND_M && !is_day(&platform.wall, platform.seed))
            })
            .map(|(key, _)| *key)
            .collect();
        for key in gone {
            if let Some(platform) = cleaners.out.remove(&key) {
                platform.vanish(context.world, physics);
            }
        }
        for (tile, walls) in &cleaners.walls {
            let is_new = !cleaners.seen.contains(tile);
            for wall in walls {
                let key = (*tile, wall.building);
                let seed = number_of(*tile, wall.building);
                let away_m = away_m(wall);
                if away_m > OUT_WITHIN_M
                    || !is_day(wall, seed)
                    || cleaners.out.contains_key(&key)
                    || !(is_new || away_m > UNSEEN_BEYOND_M)
                    || !is_whole(key)
                    || Self::is_ceded(&self.ceded, before(wall, 0.0, 0.0, 0.0).to_ecef())
                {
                    continue;
                }
                let lowest_m = wall.stands_m(0);
                let foot = before(wall, f64::from(HANGS_OUT_M), 0.0, lowest_m);
                let to_wall_rad = wall.faces_rad + std::f64::consts::PI;
                let hangs = Self::person_transform(foot, to_wall_rad);
                let ropes_m = Vec3::new(
                    PLATFORM_M.x,
                    ropes_high_m(lowest_m, wall.roof_m),
                    PLATFORM_M.z,
                );
                let mut put = |look| spawn_replicated(context.world, hangs, look).0;
                let platform = Platform {
                    wall: *wall,
                    seed,
                    ropes: put(Appearance::figure(
                        StandIn::CleaningRopes,
                        ropes_m,
                        [1.0; 4],
                    )),
                    platform: put(Appearance::figure(
                        StandIn::CleaningPlatform,
                        PLATFORM_M,
                        PLATFORM_COLOR,
                    )),
                    people: OVERALLS
                        .map(|color| put(Appearance::figure(StandIn::Person, person_m, color))),
                    solid: solid(physics, hangs),
                };
                cleaners.out.insert(key, platform);
                let line = format!(
                    "window cleaners are at work at {:.6}, {:.6}",
                    wall.foot.latitude_deg, wall.foot.longitude_deg
                );
                context.ports.telemetry.log(Severity::Info, "play", &line);
            }
        }
        cleaners.seen = tiles;
    }
}

/// How many ticks pass between two looks for who is to be out: half a second.
const LOOKS_EVERY_TICKS: u64 = 30;
