//! Buildings that come down.
//!
//! When sections of a wall are gone, those beside them have to bear more, and give way a moment
//! later when it is too much, and so on round a small building until it falls. A building with a
//! frame loses only what stood on the walls it lost, which its record alone says. What is left
//! of one that has fallen is a heap that is as solid as it looks, whoever was in it or before it
//! is thrown clear, and once nobody has been near for long it is built again.
//!
//! The house of a player holds, whatever its walls have lost: it is where they keep their
//! things.

use super::PlayServer;
use super::breach::{BuildingKey, wall_of};
use super::damage::struck;
use super::struck::Oncoming;
use crate::ServerContext;
use ow_built::{Building, GeoPoint, Roof, WALL_SECTIONS, clear_of, footprint_m2};
use ow_destruction::{Material, ObjectKey, ObjectKind, StructureRules, blast_kpa, overborne};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, Vec3};
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};

/// The walls of a building, one bit each, in its record.
const WALLS: u64 = (1 << WALL_SECTIONS) - 1;
/// How heavy a building is for the room it takes, of timber and of masonry, in kilograms per
/// cubic metre.
const WEIGHS_KG_M3: (f64, f64) = (110.0, 260.0);
/// How many sections throw rubble out as it falls, and how many pieces each throws.
const THROWING_SECTIONS: u32 = 8;
const PIECES_EACH: usize = 3;
/// How far out of the walls that rubble starts, in metres, over the edge of the heap.
const RUBBLE_OUT_M: f64 = 1.4;
/// Farther than this from every player a building falls without loose pieces, in metres.
const RUBBLE_WITHIN_M: f64 = 150.0;
/// Whoever is nearer than this to a building that falls is thrown clear of it, in metres, and
/// how fast, in metres per second.
const THROWN_CLEAR_M: f64 = 2.6;
const THROWN_AT_M_S: f64 = 4.0;
/// How large who is knocked over is taken to be, in metres.
const PERSON_M: f32 = 0.5;
/// How near people run away, in metres.
const FRIGHTENS_M: f64 = 60.0;
/// A car nearer than this to the walls is hit, in metres, and what that takes of its health.
const CAR_WITHIN_M: f64 = 2.0;
const CAR_LOSES: f64 = 0.35;
/// How often it is looked which buildings are built again, in ticks.
const LOOK_EVERY_TICKS: u64 = 120;
/// Somebody nearer than this to its tile keeps a heap from being cleared, in metres.
const BUILT_BEYOND_M: f64 = 300.0;
/// How many sections of wall one blast breaks at most, and how many of them come down as
/// rubble.
const MOST_BLASTED: usize = 60;
const MOST_BLASTED_RUBBLE: usize = 8;
/// How far off a blast is felt by walls at most, in metres.
const BLASTS_WITHIN_M: f64 = 80.0;

/// What has become of buildings in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CollapseWatch {
    /// How many wall sections gave way under what those beside them had borne.
    pub gave_way: u32,
    /// How many wall sections blasts have broken.
    pub blasted: u32,
    /// How many buildings have fallen.
    pub fallen: u32,
    /// How many have been built again.
    pub rebuilt: u32,
}

/// The buildings that are coming down, and those that have.
#[derive(Default)]
pub(super) struct Collapses {
    rules: StructureRules,
    /// Those that have lost some wall, and the second of play at which it is next seen what
    /// else gives way.
    straining: BTreeMap<BuildingKey, f64>,
    /// Those that lie in a heap, and when somebody was last near.
    minded_s: BTreeMap<BuildingKey, f64>,
    /// Whether one has fallen that the ground has not been told of.
    is_new: bool,
    watch: CollapseWatch,
}

impl Collapses {
    pub(super) fn new(rules: StructureRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// How many buildings have fallen in this session.
    pub(super) fn fallen(&self) -> u32 {
        self.watch.fallen
    }

    pub(super) fn rules(&self) -> &StructureRules {
        &self.rules
    }
}

/// Whether a building of the map can fall whole.
pub(super) fn may_fall(building: &Building, rules: &StructureRules) -> bool {
    building.roof != Roof::Deck
        && rules.falls_whole(f64::from(building.height_m), footprint_m2(building))
}

/// A place as the map has it.
fn on_map(place: Geodetic) -> GeoPoint {
    GeoPoint::new(place.longitude_deg(), place.latitude_deg())
}

impl PlayServer {
    /// A building of a tile that is here.
    pub(super) fn building(&self, key: BuildingKey) -> Option<&Building> {
        let mut tiles = self.ground.built_tiles();
        let tile = tiles.find(|tile| tile.id == key.0)?;
        tile.buildings.get(key.1 as usize)
    }

    /// Notes that a building has lost some of its wall, so that the rest is looked at soon.
    pub(super) fn strain(&mut self, key: BuildingKey, now_s: f64) {
        let after_s = self.collapses.rules.gives_way_after_s.max(0.0);
        let straining = &mut self.collapses.straining;
        straining.entry(key).or_insert(now_s + after_s);
    }

    /// Has a building be heard whose walls bear more than they can for long.
    pub(super) fn creak(&mut self, key: BuildingKey) {
        let rules = self.collapses.rules;
        let Some(building) = self.building(key).filter(|it| may_fall(it, &rules)) else {
            return;
        };
        let object = ObjectKey::new(ObjectKind::Building, key.1);
        let condition = self.damage.book.condition(key.0, object);
        let lost = (condition.lost_walls & WALLS) as u32;
        let gives = rules.is_down(lost) || overborne(lost, rules.bears(wall_of(building).0)) != 0;
        if condition.is_destroyed() || condition.door_steps().is_some() || !gives {
            return;
        }
        let Some(corner) = building.footprint.first() else {
            return;
        };
        let height_m = f64::from(building.base_m + building.height_m * 0.5);
        let at = Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, height_m);
        self.noise.make(NoiseKind::Creak, at.to_ecef(), 0.0);
    }

    /// One tick of buildings coming down.
    pub(super) fn step_collapses(&mut self, context: &mut ServerContext<'_>) {
        let now_s = context.clock.simulated_seconds();
        let due: Vec<BuildingKey> = {
            let straining = self.collapses.straining.iter();
            let due = straining.filter(|(_, at_s)| **at_s <= now_s);
            due.map(|(key, _)| *key).collect()
        };
        for key in due {
            self.collapses.straining.remove(&key);
            self.give_way(key, now_s, context);
        }
        if std::mem::take(&mut self.collapses.is_new) {
            // Their solid shapes are made over soon, and once for all of a tick.
            self.let_through_broken_windows();
        }
        if context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            self.build_again(now_s, context);
        }
        context.world.insert_resource(self.collapses.watch);
    }

    /// Has what a building can no longer bear give way.
    fn give_way(&mut self, key: BuildingKey, now_s: f64, context: &mut ServerContext<'_>) {
        let rules = self.collapses.rules;
        let Some(building) = self.building(key).cloned() else {
            return;
        };
        let object = ObjectKey::new(ObjectKind::Building, key.1);
        let condition = self.damage.book.condition(key.0, object);
        // Whoever lives there has put in a frame.
        let is_kept = condition.door_steps().is_some();
        if condition.is_destroyed() || is_kept || !may_fall(&building, &rules) {
            return;
        }
        let lost = (condition.lost_walls & WALLS) as u32;
        if rules.is_down(lost) {
            let line = self.fall(key, &building, context);
            context.ports.telemetry.log(Severity::Info, "play", &line);
            return;
        }
        let more = overborne(lost, rules.bears(wall_of(&building).0));
        for section in (0..WALL_SECTIONS).filter(|section| more & 1 << section != 0) {
            let is_seen = self.is_seen(&building);
            if self.lose_section(context, key, &building, section, is_seen) {
                self.collapses.watch.gave_way += 1;
            }
        }
        if more != 0 {
            self.strain(key, now_s);
        }
    }

    /// Whether a player is near enough to a building to see its rubble.
    fn is_seen(&self, building: &Building) -> bool {
        let Some(first) = building.footprint.first() else {
            return false;
        };
        let height_m = f64::from(building.base_m);
        let at = Geodetic::from_degrees(first.latitude_deg, first.longitude_deg, height_m);
        let at = at.to_ecef();
        let mut players = self.players.values();
        players.any(|player| player.place.to_ecef().distance(at) < RUBBLE_WITHIN_M)
    }

    /// Brings a whole building down, unless it is down already or is one that holds. Returns
    /// what the log is to say of it.
    pub(super) fn fall(
        &mut self,
        key: BuildingKey,
        building: &Building,
        context: &mut ServerContext<'_>,
    ) -> String {
        let object = ObjectKey::new(ObjectKind::Building, key.1);
        let mut condition = self.damage.book.condition(key.0, object);
        let first = building.footprint.first().copied();
        let Some(first) = first.filter(|_| !condition.is_destroyed()) else {
            return "a building is down already".to_owned();
        };
        if condition.door_steps().is_some() {
            return "the house of a player holds".to_owned();
        }
        condition.hit(1.0);
        self.damage.book.set(key.0, object, condition);
        self.collapses.straining.remove(&key);
        self.collapses.watch.fallen += 1;
        self.collapses.is_new = true;

        let (material, _) = wall_of(building);
        let weighs = match material {
            Material::Wood => WEIGHS_KG_M3.0,
            _ => WEIGHS_KG_M3.1,
        };
        let (height_m, floor_m2) = (f64::from(building.height_m), footprint_m2(building));
        let base_m = f64::from(building.base_m);
        let corners = building.footprint.len().max(1) as f64;
        let (east, north) = building.footprint.iter().fold((0.0, 0.0), |sum, corner| {
            (
                sum.0 + (corner.longitude_deg - first.longitude_deg) / corners,
                sum.1 + (corner.latitude_deg - first.latitude_deg) / corners,
            )
        });
        let middle = Geodetic::from_degrees(
            first.latitude_deg + north,
            first.longitude_deg + east,
            base_m + height_m * 0.3,
        );
        let energy_j = weighs * floor_m2 * height_m * self.nature().gravity_m_s2 * height_m * 0.5;
        self.noise
            .make(NoiseKind::Broke(material), middle.to_ecef(), energy_j);
        if self.is_seen(building) {
            for number in 0..THROWING_SECTIONS {
                let section = number * WALL_SECTIONS / THROWING_SECTIONS;
                let from = (RUBBLE_OUT_M, PIECES_EACH);
                self.throw_rubble(context, key, building, section, from);
            }
        }
        self.throw_clear(building);
        self.hit_cars_by(building);
        let ran = self.town.frighten(middle, FRIGHTENS_M);
        format!(
            "a building {height_m:.0} m high over {floor_m2:.0} m2 fell; {} have in this \
             session, and {ran} people ran",
            self.collapses.watch.fallen
        )
    }

    /// Has whoever is by a building that falls be knocked over, and players on foot be out of
    /// where its heap is.
    fn throw_clear(&mut self, building: &Building) {
        let roof_m = f64::from(building.base_m + building.height_m * 0.7);
        let low_m = f64::from(building.base_m) - THROWN_CLEAR_M * 2.0;
        // Where somebody is thrown clear to, and which way that is.
        let clear = |place: Geodetic| {
            let to = clear_of(building, on_map(place), THROWN_CLEAR_M)?;
            let to = Geodetic::from_degrees(to.latitude_deg, to.longitude_deg, place.height_m);
            let way = (to.to_ecef() - place.to_ecef()).normalize_or(DVec3::ZERO);
            (place.height_m > low_m).then_some((to, way))
        };
        let on_street = self.town.on_their_feet().into_iter();
        let mut thrown: Vec<(Geodetic, DVec3)> = on_street
            .filter_map(|place| Some((place, clear(place)?.1)))
            .collect();
        let ground = &self.ground;
        for player in self.players.values_mut() {
            let is_aboard =
                player.driving.is_some() || player.riding.is_some() || player.air.is_some();
            // Whoever is on the roof comes down with it.
            if is_aboard || player.place.height_m > roof_m {
                continue;
            }
            let Some((to, way)) = clear(player.place) else {
                continue;
            };
            let height_m = ground.surface_m(to.latitude_rad, to.longitude_rad, to.height_m);
            if let Some(height_m) = height_m {
                player.place = Geodetic { height_m, ..to };
            }
            thrown.push((player.place, way));
        }
        for (place, way) in thrown {
            self.blasts.push(Oncoming {
                by: None,
                name: "a falling building",
                in_traffic: false,
                middle: place.to_ecef(),
                rotation: LocalFrame::at(place).orientation().as_quat(),
                velocity: (way * THROWN_AT_M_S).as_vec3(),
                half_m: (PERSON_M, PERSON_M),
            });
        }
    }

    /// Has the cars by a building that falls be hit.
    fn hit_cars_by(&mut self, building: &Building) {
        let top_m = f64::from(building.base_m + building.height_m);
        for unit in self.cars.iter_mut().filter(|unit| !unit.gone) {
            let place = unit.place;
            let is_by =
                place.height_m < top_m && clear_of(building, on_map(place), CAR_WITHIN_M).is_some();
            if is_by {
                unit.health = (unit.health - CAR_LOSES).max(0.0);
                unit.mending = false;
                struck(&mut unit.blows, -Vec3::Z, CAR_LOSES);
            }
        }
    }

    /// Breaks the walls that a blast reaches, the nearest first.
    pub(super) fn blast_walls(
        &mut self,
        middle: DVec3,
        energy_j: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.collapses.rules;
        if rules.enabled < 0.5 {
            return;
        }
        let mut reached: Vec<(f64, BuildingKey, u32)> = Vec::new();
        for (tile, worked) in self.ground.built_worked() {
            let buildings = (0_u32..).zip(&tile.buildings).zip(&worked.reaches);
            for ((index, building), reach) in buildings {
                let is_near = reach
                    .is_some_and(|(at, reach_m)| at.distance(middle) <= reach_m + BLASTS_WITHIN_M);
                let least_kpa = rules.breaks_kpa(wall_of(building).0);
                if !is_near || building.roof == Roof::Deck || least_kpa <= 0.0 {
                    continue;
                }
                for section in 0..WALL_SECTIONS {
                    let Some(hole) = ow_built::breach_of(building, section) else {
                        continue;
                    };
                    let at = Geodetic::from_degrees(
                        hole.point.latitude_deg,
                        hole.point.longitude_deg,
                        f64::from(hole.base_m) + hole.height_m * 0.5,
                    );
                    let frame = LocalFrame::at(at);
                    let to = frame.to_local(middle);
                    // Only the walls that look its way are pushed in.
                    let faces = -(to.x * hole.inward_rad.sin() - to.z * hole.inward_rad.cos());
                    let away_m = to.length();
                    if faces > 0.0 && blast_kpa(energy_j, away_m) >= least_kpa {
                        reached.push((away_m, (tile.id, index), section));
                    }
                }
            }
        }
        reached.sort_by(|a, b| a.0.total_cmp(&b.0));
        reached.truncate(MOST_BLASTED);
        for (number, (_, key, section)) in reached.into_iter().enumerate() {
            let Some(building) = self.building(key).cloned() else {
                continue;
            };
            let rubble = number < MOST_BLASTED_RUBBLE;
            if self.bring_down(context, key, &building, section, rubble) {
                self.collapses.watch.blasted += 1;
            }
        }
    }

    /// Builds what has lain in a heap for long enough with nobody near again.
    fn build_again(&mut self, now_s: f64, context: &mut ServerContext<'_>) {
        let lasts_s = self.collapses.rules.rebuilt_s;
        let watchers: Vec<Geodetic> = self
            .watchers()
            .into_iter()
            .map(Geodetic::from_ecef)
            .collect();
        let is_minded = |tile: TileId| {
            watchers.iter().any(|at| {
                let reach_rad = BUILT_BEYOND_M / super::EARTH_RADIUS_M;
                let wide = reach_rad / at.latitude_rad.cos().max(0.01);
                let around = tile.bounds().expanded(wide);
                around.contains(at.latitude_rad, at.longitude_rad)
            })
        };
        let mut down: BTreeSet<BuildingKey> = BTreeSet::new();
        let mut ready: Vec<BuildingKey> = Vec::new();
        for (tile, damage) in self.damage.book.tiles() {
            let heaps = damage
                .iter()
                .filter(|(key, condition)| {
                    key.kind == ObjectKind::Building && condition.is_destroyed()
                })
                .map(|(key, _)| (tile, key.index));
            for key in heaps {
                down.insert(key);
                let minded_s = self.collapses.minded_s.entry(key).or_insert(now_s);
                if is_minded(tile) {
                    *minded_s = now_s;
                } else if lasts_s >= 0.0 && now_s - *minded_s >= lasts_s {
                    ready.push(key);
                }
            }
        }
        self.collapses.minded_s.retain(|key, _| down.contains(key));
        for (tile, building) in ready {
            self.damage.rebuild(tile, building);
            self.collapses.minded_s.remove(&(tile, building));
            self.collapses.watch.rebuilt += 1;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "a building that had fallen has been built again",
            );
        }
    }
}
