//! Buildings that come down.
//!
//! When sections of a wall are gone, those beside them have to bear more, and give way a moment
//! later when it is too much, and so on round a small building until it falls. A large building
//! has a frame, and comes down a wing at a time: one that has lost most of its walls creaks for
//! a while and falls, and pulls at those beside it. Which wings are down its lost walls alone
//! say. What is left of one that has fallen is a heap that is as solid as it looks, whoever was in it or before it
//! is thrown clear, and once nobody has been near for long it is built again.
//!
//! The house of a player holds, whatever its walls have lost: it is where they keep their
//! things.

use super::PlayServer;
use super::breach::{BuildingKey, HOLED_KEEPS, wall_of};
use super::damage::struck;
use super::scenes::{ReportScene, SceneKind};
use super::struck::Oncoming;
use crate::ServerContext;
use ow_built::{
    Building, FALLEN, GeoPoint, Roof, WALL_SECTIONS, Wings, clear_of, footprint_m2, has_wings_down,
    is_down_at, is_large, is_on_roof_of, sections_in_bays, wings_of,
};
use ow_destruction::{
    Condition, Material, ObjectKey, ObjectKind, StructureRules, blast_kpa, overborne,
};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};

/// The walls of a building, one bit each, in its record.
const WALLS: u64 = (1 << WALL_SECTIONS) - 1;
/// How often a large building that is about to give way groans anew, in ticks.
const GROANS_EVERY_TICKS: u64 = 150;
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
/// How much farther that is for each metre of a building over so high, and at the most.
const THROWN_MORE: f64 = 0.05;
const THROWN_MORE_OVER_M: f64 = 12.0;
const THROWN_MORE_M: f64 = 2.0;
/// How near people run away, in metres, and how much nearer it is than so many times the
/// height of what falls.
const FRIGHTENS_M: f64 = 60.0;
const FRIGHTENS_HEIGHTS: f64 = 2.0;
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
/// How far a building strikes those beside it as it falls at most, in metres, and how many
/// sections of their walls it breaks at most.
const STRIKES_WITHIN_M: f64 = 30.0;
const MOST_STRUCK: usize = 10;
/// How far off a blast is felt by walls at most, in metres.
const BLASTS_WITHIN_M: f64 = 80.0;

/// How high over its foot the noise of a fall comes from at most, in metres, and the dust with it.
const HEARD_UP_TO_M: f64 = 2.5;

/// What has become of buildings in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CollapseWatch {
    /// How many wall sections gave way under what those beside them had borne.
    pub gave_way: u32,
    /// How many wall sections blasts have broken.
    pub blasted: u32,
    /// How many wall sections were broken by a building that fell beside them.
    pub struck: u32,
    /// How many buildings have fallen.
    pub fallen: u32,
    /// How many wings of large buildings have come down.
    pub wings: u32,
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
    /// The damaged buildings that have been looked at since their tiles were here.
    known: BTreeSet<BuildingKey>,
    /// Those that lie in a heap, and when somebody was last near.
    minded_s: BTreeMap<BuildingKey, f64>,
    /// What the damaged ones that stand had open when that was last worked out.
    pub(super) opened: BTreeMap<BuildingKey, Opening>,
    /// Whether one has fallen that the ground has not been told of.
    is_new: bool,
    watch: CollapseWatch,
}

/// What lost walls have opened in a building that stands, which takes a while to work out.
#[derive(Debug, Clone, Copy)]
pub(super) struct Opening {
    /// The record of the building that it goes with.
    pub(super) record: u64,
    /// The sections with nothing left over them, one bit each.
    pub(super) bays: u64,
    /// Whether a wing of it is down.
    pub(super) is_torn: bool,
}

impl Opening {
    pub(super) fn of(building: Option<&Building>, record: u64) -> Self {
        Self {
            record,
            bays: building.map_or(0, |of| sections_in_bays(of, record)),
            is_torn: building.is_some_and(|of| has_wings_down(of, record)),
        }
    }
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

    /// How many wings of large buildings have come down in this session.
    pub(super) fn wings_fallen(&self) -> u32 {
        self.watch.wings
    }

    pub(super) fn rules(&self) -> &StructureRules {
        &self.rules
    }
}

/// Whether a building of the map falls whole, when it does.
pub(super) fn falls_whole(building: &Building, rules: &StructureRules) -> bool {
    building.roof != Roof::Deck
        && rules.falls_whole(f64::from(building.height_m), footprint_m2(building))
}

/// Whether a section is the last that a wing of a large building stands on, when it has lost
/// the sections `lost`, one bit each.
pub(super) fn holds_a_wing(building: &Building, lost: u32, section: u32) -> bool {
    // Every wing has more than one.
    if lost == 0 || !is_large(building) {
        return false;
    }
    wings_of(building).is_some_and(|wings| {
        let mut all = wings.all().iter();
        all.any(|wing| wing.sections & !lost == 1 << section)
    })
}

/// What the rules want to know of the wings of a building.
fn stands_of(wings: &Wings) -> Vec<(u32, u32)> {
    let all = wings.all().iter();
    all.map(|wing| (wing.sections, wings.beside(wing)))
        .collect()
}

/// What of a large building can no longer stand.
enum Gives {
    /// One of its wings, by its place among them.
    Wing(Wings, usize),
    /// All of it, for it has no wings.
    All,
}

/// What of a large building comes down next without the sections `lost`, one bit each.
fn frame_gives(building: &Building, rules: &StructureRules, lost: u32) -> Option<Gives> {
    if let Some(wings) = wings_of(building) {
        let next = rules.next_wing(&stands_of(&wings), lost)?;
        return Some(Gives::Wing(wings, next));
    }
    // A slender tower stands on its whole outline as a wing does on its own.
    let next = rules.next_wing(&[(u32::MAX, 0)], lost);
    next.map(|_| Gives::All)
}

/// What comes down at once: a building, or a wing of one.
struct Coming<'a> {
    /// The middle of its floor.
    middle: GeoPoint,
    floor_m2: f64,
    /// Whether a place is in it or within so many metres of it.
    holds: &'a dyn Fn(GeoPoint, f64) -> bool,
    /// The sections of wall it stood on, one bit each.
    sections: u32,
}

/// A place as the map has it.
fn on_map(place: Geodetic) -> GeoPoint {
    GeoPoint::new(place.longitude_deg(), place.latitude_deg())
}

impl PlayServer {
    /// A building of a tile that is here.
    pub(super) fn building(&self, key: BuildingKey) -> Option<&Building> {
        let tile = self.ground.built_tile(key.0)?;
        tile.buildings.get(key.1 as usize)
    }

    /// Notes that a building has lost some of its wall, so that the rest is looked at soon.
    pub(super) fn strain(&mut self, key: BuildingKey, now_s: f64) {
        let rules = self.collapses.rules;
        let is_framed = self
            .building(key)
            .is_some_and(|building| !falls_whole(building, &rules) && is_large(building));
        let after_s = if is_framed {
            rules.wing_gives_way_after_s.max(0.0)
        } else {
            rules.gives_way_after_s.max(0.0)
        };
        let straining = &mut self.collapses.straining;
        straining.entry(key).or_insert(now_s + after_s);
    }

    /// Has a building be heard whose walls bear more than they can for long.
    pub(super) fn creak(&mut self, key: BuildingKey) {
        let rules = self.collapses.rules;
        let Some(building) = self.building(key) else {
            return;
        };
        let object = ObjectKey::new(ObjectKind::Building, key.1);
        let condition = self.damage.book.condition(key.0, object);
        let lost = (condition.lost_walls & WALLS) as u32;
        let gives = if falls_whole(building, &rules) {
            rules.is_down(lost) || overborne(lost, rules.bears(wall_of(building).0)) != 0
        } else {
            is_large(building) && frame_gives(building, &rules, lost).is_some()
        };
        if condition.is_destroyed() || condition.door_steps().is_some() || !gives {
            return;
        }
        let Some(corner) = building.footprint.first() else {
            return;
        };
        let height_m = f64::from(building.base_m + building.height_m * 0.5);
        let at = Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, height_m);
        // What stands on a frame groans, if there is enough of it.
        let energy_j = if falls_whole(building, &rules) {
            0.0
        } else {
            self.falls_with_j(building, footprint_m2(building))
        };
        self.noise.make(NoiseKind::Creak, at.to_ecef(), energy_j);
    }

    /// How much a building comes down with, or a part of it that covers so many square metres,
    /// in joules.
    fn falls_with_j(&self, building: &Building, floor_m2: f64) -> f64 {
        let weighs = match wall_of(building).0 {
            Material::Wood => WEIGHS_KG_M3.0,
            _ => WEIGHS_KG_M3.1,
        };
        let height_m = f64::from(building.height_m);
        weighs * floor_m2 * height_m * self.nature().gravity_m_s2 * height_m * 0.5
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
        if context.clock.tick().0.is_multiple_of(GROANS_EVERY_TICKS) {
            // A frame gives slowly, and is heard all the while.
            let framed: Vec<BuildingKey> = {
                let rules = self.collapses.rules;
                let keys = self.collapses.straining.keys().copied();
                let is_framed = |key: &BuildingKey| {
                    let building = self.building(*key);
                    building.is_some_and(|building| !falls_whole(building, &rules))
                };
                keys.filter(is_framed).collect()
            };
            for key in framed {
                self.creak(key);
            }
        }
        if std::mem::take(&mut self.collapses.is_new) {
            // Their solid shapes are made over soon, and once for all of a tick.
            self.let_through_broken_windows();
        }
        if context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            self.strain_the_unknown(now_s);
            self.build_again(now_s, context);
        }
        context.world.insert_resource(self.collapses.watch);
    }

    /// Has the damaged buildings looked at that nobody has yet: those of a save, which may
    /// have been left as something was about to give way.
    fn strain_the_unknown(&mut self, now_s: f64) {
        let mut found: Vec<BuildingKey> = Vec::new();
        for (tile, damage) in self.damage.book.tiles() {
            if !self.ground.built_tiles().any(|held| held.id == tile) {
                continue;
            }
            let broken = damage.iter().filter(|(key, condition)| {
                key.kind == ObjectKind::Building
                    && condition.lost_walls & WALLS != 0
                    && !condition.is_destroyed()
                    && !self.collapses.known.contains(&(tile, key.index))
            });
            found.extend(broken.map(|(key, _)| (tile, key.index)));
        }
        for key in found {
            self.collapses.known.insert(key);
            self.strain(key, now_s);
            self.creak(key);
        }
    }

    /// Has what a building can no longer bear give way.
    fn give_way(&mut self, key: BuildingKey, now_s: f64, context: &mut ServerContext<'_>) {
        let rules = self.collapses.rules;
        let Some(building) = self.building(key).cloned() else {
            // Its tile has gone. It is looked at again when that is back.
            self.collapses.known.remove(&key);
            return;
        };
        let object = ObjectKey::new(ObjectKind::Building, key.1);
        let condition = self.damage.book.condition(key.0, object);
        // Whoever lives there has put in a frame.
        let is_kept = condition.door_steps().is_some();
        if condition.is_destroyed() || is_kept {
            return;
        }
        if !falls_whole(&building, &rules) {
            if is_large(&building) {
                self.frame_gives_way(key, &building, condition, now_s, context);
            }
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

    /// Has the wing of a large building come down that can no longer stand, if there is one, or
    /// all of a building that has no wings.
    fn frame_gives_way(
        &mut self,
        key: BuildingKey,
        building: &Building,
        condition: Condition,
        now_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        // What it lost has opened its rooms, which its solid shape is to have.
        self.collapses.is_new = true;
        let lost = (condition.lost_walls & WALLS) as u32;
        let line = match frame_gives(building, &self.collapses.rules, lost) {
            Some(Gives::Wing(wings, number)) => {
                self.strain(key, now_s);
                self.fall_wing(key, building, (&wings, number), context)
            }
            Some(Gives::All) => self.fall(key, building, context),
            None => return,
        };
        context.ports.telemetry.log(Severity::Info, "play", &line);
    }

    /// Brings one wing of a large building down, whichever `rng` says, or all of one that has no
    /// wings. Returns what the log is to say of it.
    pub(super) fn fall_of_one(
        &mut self,
        key: BuildingKey,
        building: &Building,
        rng: &mut SeededRng,
        context: &mut ServerContext<'_>,
    ) -> String {
        let Some(wings) = wings_of(building) else {
            return self.fall(key, building, context);
        };
        let number = rng.index(wings.all().len());
        self.strain(key, context.clock.simulated_seconds());
        self.fall_wing(key, building, (&wings, number), context)
    }

    /// Brings a wing of a large building down, unless it is down already or is one that holds.
    /// The last one leaves nothing but a heap. Returns what the log is to say of it.
    fn fall_wing(
        &mut self,
        key: BuildingKey,
        building: &Building,
        (wings, number): (&Wings, usize),
        context: &mut ServerContext<'_>,
    ) -> String {
        let object = ObjectKey::new(ObjectKind::Building, key.1);
        let mut condition = self.damage.book.condition(key.0, object);
        let down = wings.down(condition.lost_walls);
        let wing = wings.all().get(number);
        let Some(wing) = wing.filter(|_| down & 1 << number == 0 && !condition.is_destroyed())
        else {
            return "a wing is down already".to_owned();
        };
        if condition.door_steps().is_some() {
            return "the building of a player holds".to_owned();
        }
        let lost = condition.lost_walls as u32 & wing.sections;
        for section in (0..WALL_SECTIONS).filter(|section| wing.sections & 1 << section != 0) {
            condition.lose_wall(section);
        }
        let more = (wing.sections & !lost).count_ones();
        condition.hit(f64::from(more) / f64::from(WALL_SECTIONS));
        let left = wings.all().len() as u32 - wings.down(condition.lost_walls).count_ones();
        if left == 0 {
            condition.hit(1.0);
            self.collapses.watch.fallen += 1;
            self.collapses.straining.remove(&key);
        } else {
            // It is no heap while anything stands.
            condition.integrity = condition.integrity.max(HOLED_KEEPS);
        }
        self.damage.book.set(key.0, object, condition);
        self.collapses.watch.wings += 1;
        self.collapses.is_new = true;
        self.empty_roof(key, building, condition.lost_walls, context);
        let coming = Coming {
            middle: wings.middle(wing),
            floor_m2: wings.floor_m2(wing),
            holds: &|at, by_m| wings.near(at, by_m) & 1 << number != 0,
            sections: wing.sections,
        };
        let ran = self.come_down(key, building, &coming, context);
        format!(
            "a wing of {:.0} m2 of a building {:.0} m high came down, {left} of its {} stand, \
             and {ran} people ran",
            coming.floor_m2,
            building.height_m,
            wings.all().len()
        )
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
        self.empty_roof(key, building, 1 << FALLEN, context);

        let corners = building.footprint.len().max(1) as f64;
        let (east, north) = building.footprint.iter().fold((0.0, 0.0), |sum, corner| {
            (
                sum.0 + (corner.longitude_deg - first.longitude_deg) / corners,
                sum.1 + (corner.latitude_deg - first.latitude_deg) / corners,
            )
        });
        let floor_m2 = footprint_m2(building);
        let coming = Coming {
            middle: GeoPoint::new(first.longitude_deg + east, first.latitude_deg + north),
            floor_m2,
            holds: &|_, _| true,
            sections: u32::MAX,
        };
        let ran = self.come_down(key, building, &coming, context);
        format!(
            "a building {:.0} m high over {floor_m2:.0} m2 fell; {} have in this \
             session, and {ran} people ran",
            building.height_m, self.collapses.watch.fallen
        )
    }

    /// Has what stood on the roof of a building come down with it, where that is gone with the
    /// walls that `lost_walls` names.
    fn empty_roof(
        &mut self,
        key: BuildingKey,
        building: &Building,
        lost_walls: u64,
        context: &mut ServerContext<'_>,
    ) {
        let mut down: Vec<ObjectKey> = Vec::new();
        for (tile, worked) in self.ground.built_worked() {
            if tile.id != key.0 {
                continue;
            }
            let on_it = worked.posts.iter().filter(|(object, (point, _), ..)| {
                object.kind == ObjectKind::Prop
                    && is_on_roof_of(key.1, object.index)
                    && is_down_at(building, lost_walls, *point, 0.0)
            });
            down.extend(on_it.map(|(object, ..)| *object));
        }
        for object in down {
            self.damage.let_fall(key.0, object, context);
        }
    }

    /// What a building, or a wing of it, does to what is by it as it comes down. Returns how
    /// many people ran.
    fn come_down(
        &mut self,
        key: BuildingKey,
        building: &Building,
        coming: &Coming<'_>,
        context: &mut ServerContext<'_>,
    ) -> usize {
        let (material, _) = wall_of(building);
        let height_m = f64::from(building.height_m);
        let middle = Geodetic::from_degrees(
            coming.middle.latitude_deg,
            coming.middle.longitude_deg,
            f64::from(building.base_m) + (height_m * 0.3).min(HEARD_UP_TO_M),
        );
        let energy_j = self.falls_with_j(building, coming.floor_m2);
        self.noise
            .make(NoiseKind::Broke(material), middle.to_ecef(), energy_j);
        if self.is_seen(building) {
            let sections: Vec<u32> = (0..WALL_SECTIONS)
                .filter(|section| coming.sections & 1 << section != 0)
                .collect();
            let count = sections.len().min(THROWING_SECTIONS as usize);
            for number in 0..count {
                if let Some(section) = sections.get(number * sections.len() / count) {
                    let from = (RUBBLE_OUT_M, PIECES_EACH);
                    self.throw_rubble(context, key, building, *section, from);
                }
            }
        }
        self.throw_clear(building, coming);
        self.hit_cars_by(building, coming);
        self.strike_beside(key, building, coming, context);
        let asked = ReportScene {
            place: middle,
            reaches_m: (coming.floor_m2 * 0.5).sqrt(),
            kind: SceneKind::Building,
        };
        self.report_scene(asked, context);
        let frightens_m = FRIGHTENS_M.max(height_m * FRIGHTENS_HEIGHTS);
        self.town.frighten(middle, frightens_m)
    }

    /// Has whoever is by a building that falls be knocked over, and players on foot be out of
    /// where its heap is.
    fn throw_clear(&mut self, building: &Building, coming: &Coming<'_>) {
        let more_m = (f64::from(building.height_m) - THROWN_MORE_OVER_M).max(0.0) * THROWN_MORE;
        let clear_m = THROWN_CLEAR_M + more_m.min(THROWN_MORE_M);
        let roof_m = f64::from(building.base_m + building.height_m * 0.7);
        let low_m = f64::from(building.base_m) - THROWN_CLEAR_M * 2.0;
        // Where somebody is thrown clear to, and which way that is.
        let clear = |place: Geodetic| {
            let at = on_map(place);
            let to = clear_of(building, at, clear_m)?;
            if !(coming.holds)(at, clear_m) {
                return None;
            }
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
    fn hit_cars_by(&mut self, building: &Building, coming: &Coming<'_>) {
        let top_m = f64::from(building.base_m + building.height_m);
        for unit in self.cars.iter_mut().filter(|unit| !unit.gone) {
            let place = unit.place;
            let at = on_map(place);
            let is_by = place.height_m < top_m
                && clear_of(building, at, CAR_WITHIN_M).is_some()
                && (coming.holds)(at, CAR_WITHIN_M);
            if is_by {
                unit.health = (unit.health - CAR_LOSES).max(0.0);
                unit.mending = false;
                struck(&mut unit.blows, -Vec3::Z, CAR_LOSES);
            }
        }
    }

    /// Breaks the walls of the buildings beside one that falls, the nearest first, where they
    /// look its way and what comes down reaches them. They may fall for it in their turn.
    fn strike_beside(
        &mut self,
        key: BuildingKey,
        building: &Building,
        coming: &Coming<'_>,
        context: &mut ServerContext<'_>,
    ) {
        let share = self.collapses.rules.strikes_share.max(0.0);
        let strikes_m = (f64::from(building.height_m) * share).min(STRIKES_WITHIN_M);
        let middle = Geodetic::from_degrees(
            coming.middle.latitude_deg,
            coming.middle.longitude_deg,
            f64::from(building.base_m),
        );
        let to = middle.to_ecef();
        let reach = |at: GeoPoint, by_m: f64| {
            clear_of(building, at, by_m).is_some() && (coming.holds)(at, by_m)
        };
        // How far the farthest corner of what falls is from its middle.
        let out_m = building
            .footprint
            .iter()
            .map(|corner| {
                let height_m = f64::from(building.base_m);
                Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, height_m)
                    .to_ecef()
                    .distance(to)
            })
            .fold(0.0, f64::max);
        let mut struck: Vec<(f64, BuildingKey, u32)> = Vec::new();
        for (tile, worked) in self.ground.built_worked() {
            let buildings = (0_u32..).zip(&tile.buildings).zip(&worked.reaches);
            for ((index, other), about) in buildings {
                let is_near = about
                    .is_some_and(|(at, reach_m)| at.distance(to) <= reach_m + out_m + strikes_m);
                let other_key = (tile.id, index);
                if !is_near || other_key == key || other.roof == Roof::Deck {
                    continue;
                }
                for section in 0..WALL_SECTIONS {
                    let Some(hole) = ow_built::breach_of(other, section) else {
                        continue;
                    };
                    let at = Geodetic::from_degrees(
                        hole.point.latitude_deg,
                        hole.point.longitude_deg,
                        f64::from(hole.base_m),
                    );
                    let away = LocalFrame::at(at).to_local(to);
                    let (sin, cos) = hole.inward_rad.sin_cos();
                    let faces = away.z * cos - away.x * sin > 0.0;
                    if faces && reach(hole.point, strikes_m) {
                        struck.push((away.length(), other_key, section));
                    }
                }
            }
        }
        struck.sort_by(|a, b| a.0.total_cmp(&b.0));
        struck.truncate(MOST_STRUCK);
        for (_, other_key, section) in struck {
            let Some(other) = self.building(other_key).cloned() else {
                continue;
            };
            let is_seen = self.is_seen(&other);
            if self.bring_down(context, other_key, &other, section, is_seen) {
                self.collapses.watch.struck += 1;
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
