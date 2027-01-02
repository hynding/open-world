//! The town mends what was broken in it, and what was broken stays with the right thing.
//!
//! The record of damage names a thing by its tile and its place in the tile's list. Beside it
//! this keeps when something was last done to each thing, and where the thing stands. After
//! some days of the world's clock, with nobody near, it is as built again. When a save is
//! carried on from on tiles that have been made anew, where the same tree may have another
//! number, each record goes to whatever stands in the same place now.

use super::PlayServer;
use crate::ServerContext;
use crate::play::ground::BuiltWork;
use ow_built::{BuiltTile, room_thing};
use ow_destruction::{Condition, DamageBook, MendingRules, ObjectKey, ObjectKind};
use ow_geo::{Geodetic, TileId};
use ow_port_telemetry::Severity;
use ow_session::KeptMark;
use std::collections::{BTreeMap, BTreeSet};

/// How often it is looked what was broken and what is to be mended, in ticks.
const LOOK_EVERY_TICKS: u64 = 60;
/// How far a small thing may be from where it stood and still be the same, in metres.
const SAME_WITHIN_M: f64 = 0.75;
/// The same for the middle of a building.
const SAME_BUILDING_WITHIN_M: f64 = 3.0;

/// What the town has mended, kept as a resource of the server's world for checks and tools to
/// read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MendingWatch {
    /// How many things have been mended.
    pub mended: u32,
    /// How many records of a save went to a thing with another number.
    pub renumbered: u32,
    /// How many records of a save were let go, as nothing stands there any more.
    pub let_go: u32,
}

const DAY_S: f64 = 86_400.0;

/// A thing of a tile. The windows of a building go by the building.
type Thing = (TileId, ObjectKey);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Mark {
    /// The moment of the world's clock when something was last done to it, in seconds.
    since_s: f64,
    /// Where it stands, in radians, once that is known.
    stands: Option<(f64, f64)>,
    /// Whether its tile has been looked through for that.
    is_sought: bool,
}

/// Since when things are broken, and where they stand.
pub(super) struct Mending {
    rules: MendingRules,
    marks: BTreeMap<Thing, Mark>,
    /// The record as it was when it was last looked at.
    before: DamageBook,
    /// How often it had changed by then, once it has been looked at.
    looked_at: Option<u64>,
    /// The tiles whose records come from a save and have not been held against the tile yet.
    unsettled: BTreeSet<TileId>,
    watch: MendingWatch,
}

/// The thing whose mark stands for a record.
fn thing_of(key: ObjectKey) -> ObjectKey {
    key.as_window().map_or(key, |(building, _)| {
        ObjectKey::new(ObjectKind::Building, building)
    })
}

/// The thing that says where one stands: for what is in a room, its building.
fn stands_with(key: ObjectKey) -> ObjectKey {
    let room = (key.kind == ObjectKind::Prop).then(|| room_thing(key.index));
    room.flatten().map_or(key, |(building, _)| {
        ObjectKey::new(ObjectKind::Building, building)
    })
}

/// Where the things of a tile stand, by their kind and number, in radians.
fn places_in(tile: &BuiltTile, worked: &BuiltWork) -> Places {
    let trees = (0_u32..).zip(&tile.trees).map(|(number, tree)| {
        let key = ObjectKey::new(ObjectKind::Tree, number);
        (key, (tree.point.latitude_deg, tree.point.longitude_deg))
    });
    let afloat = worked.afloat.iter().map(|(post, _)| post);
    let posts = worked
        .posts
        .iter()
        .chain(afloat)
        .map(|(key, (point, _), ..)| {
            let at = (point.latitude_deg, point.longitude_deg);
            (*key, at)
        });
    let buildings = (0_u32..).zip(&tile.buildings).filter_map(|(number, it)| {
        let corners = it.footprint.len();
        let share = 1.0 / corners as f64;
        let middle = it.footprint.iter().fold((0.0, 0.0), |sum, corner| {
            (
                sum.0 + corner.latitude_deg * share,
                sum.1 + corner.longitude_deg * share,
            )
        });
        (corners > 0).then_some((ObjectKey::new(ObjectKind::Building, number), middle))
    });
    trees
        .chain(posts)
        .chain(buildings)
        .map(|(key, (latitude, longitude))| (key, (latitude.to_radians(), longitude.to_radians())))
        .collect()
}

/// How far apart two places are over the ground, in metres. Both are in one tile.
fn apart_m(one: (f64, f64), other: (f64, f64)) -> f64 {
    let north = one.0 - other.0;
    let east = (one.1 - other.1) * one.0.cos();
    north.hypot(east) * super::EARTH_RADIUS_M
}

/// The thing of a kind that stands where one with this number stood.
fn found_again(key: ObjectKey, stood: (f64, f64), places: &Places) -> Option<ObjectKey> {
    let with = stands_with(key);
    if with != key {
        // The goods of a shop that has another number are on its shelves again.
        return (found_again(with, stood, places)? == with).then_some(key);
    }
    let within_m = if key.kind == ObjectKind::Building {
        SAME_BUILDING_WITHIN_M
    } else {
        SAME_WITHIN_M
    };
    if places
        .get(&key)
        .is_some_and(|at| apart_m(*at, stood) <= within_m)
    {
        return Some(key);
    }
    places
        .iter()
        .filter(|(other, _)| other.kind == key.kind)
        .map(|(other, at)| (*other, apart_m(*at, stood)))
        .filter(|(_, apart_m)| *apart_m <= within_m)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(other, _)| other)
}

/// How a thing is once it has been mended: as built, but that a door somebody lives behind
/// stays open.
pub(super) fn mended(condition: Condition) -> Condition {
    let mut whole = Condition::AS_BUILT;
    if let (Some(steps), Some(less_deep_m)) = (condition.door_steps(), condition.less_deep_m()) {
        whole.open_door(steps, less_deep_m);
    }
    if let Some(flats) = condition.hall_flats() {
        whole.open_hall(flats);
    }
    whole
}

impl Mending {
    /// What a session begins with: the record of damage of the save it is carried on from,
    /// and what that knew of the things in it.
    pub(super) fn new(rules: MendingRules, book: &DamageBook, kept: &[KeptMark]) -> Self {
        let known = |mark: &&KeptMark| {
            let damage = book.tile(mark.tile);
            damage.is_some_and(|damage| damage.iter().any(|(key, _)| thing_of(key) == mark.key))
        };
        let marks: BTreeMap<Thing, Mark> = kept
            .iter()
            .filter(known)
            .map(|mark| {
                let (since_s, stands) = (mark.since_s, mark.stands);
                let mark_of = Mark {
                    since_s,
                    stands,
                    is_sought: stands.is_some(),
                };
                ((mark.tile, mark.key), mark_of)
            })
            .collect();
        let placed = marks.iter().filter(|(_, mark)| mark.stands.is_some());
        Self {
            rules,
            unsettled: placed.map(|((tile, _), _)| *tile).collect(),
            marks,
            // Those a save knows nothing of count from now.
            before: DamageBook::new(),
            looked_at: None,
            watch: MendingWatch::default(),
        }
    }

    pub(super) fn rules(&self) -> &MendingRules {
        &self.rules
    }

    /// Has the records of a tile that has been read again be held against it: things have been
    /// taken out of it or put into it.
    pub(super) fn look_again(&mut self, tile: TileId) {
        self.unsettled.insert(tile);
    }

    /// What a save keeps of it.
    pub(super) fn marks(&self) -> Vec<KeptMark> {
        self.marks
            .iter()
            .map(|((tile, key), mark)| KeptMark {
                tile: *tile,
                key: *key,
                since_s: mark.since_s,
                stands: mark.stands,
            })
            .collect()
    }

    /// Notes what has been done to things since the last look.
    fn note(&mut self, book: &DamageBook, now_s: f64) {
        let is_first_look = self.looked_at.is_none();
        self.looked_at = Some(book.revision());
        for (tile, damage) in book.tiles() {
            if self.before.tile(tile) == Some(damage) {
                continue;
            }
            for (key, condition) in damage.iter() {
                if self.before.condition(tile, key) == condition {
                    continue;
                }
                let fresh = Mark {
                    since_s: now_s,
                    stands: None,
                    is_sought: false,
                };
                let mark = self.marks.entry((tile, thing_of(key))).or_insert(fresh);
                // At the first look all of it is new, and what the save knew stands.
                if !is_first_look {
                    mark.since_s = now_s;
                }
            }
        }
        // The marks of one tile come one after the other.
        let mut there: (Option<TileId>, BTreeSet<ObjectKey>) = (None, BTreeSet::new());
        self.marks.retain(|(tile, thing), _| {
            if there.0 != Some(*tile) {
                let damage = book
                    .tile(*tile)
                    .into_iter()
                    .flat_map(|damage| damage.iter());
                there = (Some(*tile), damage.map(|(key, _)| thing_of(key)).collect());
            }
            there.1.contains(thing)
        });
        self.before = book.clone();
    }
}

/// The latitude and longitude, in radians, at which the things of one tile stand.
type Places = BTreeMap<ObjectKey, (f64, f64)>;

impl PlayServer {
    /// Holds the records of a save against the tiles that have come: each goes to what stands
    /// where the thing stood.
    pub(super) fn settle_records(&mut self, context: &mut ServerContext<'_>) {
        if self.mending.unsettled.is_empty() {
            return;
        }
        let come: Vec<(TileId, Places)> = self
            .ground
            .built_worked()
            .filter(|(tile, _)| self.mending.unsettled.contains(&tile.id))
            .map(|(tile, worked)| (tile.id, places_in(tile, worked)))
            .collect();
        for (tile, places) in come {
            self.mending.unsettled.remove(&tile);
            let marks = &mut self.mending.marks;
            let things: Vec<(ObjectKey, Mark)> = marks
                .range((tile, ObjectKey::new(ObjectKind::Building, 0))..)
                .take_while(|((of, _), _)| *of == tile)
                .map(|((_, key), mark)| (*key, *mark))
                .collect();
            let now: BTreeMap<ObjectKey, Option<ObjectKey>> = things
                .iter()
                .filter_map(|(key, mark)| Some((*key, found_again(*key, mark.stands?, &places))))
                .filter(|(key, now)| *now != Some(*key))
                .collect();
            if now.is_empty() {
                continue;
            }
            let book = &mut self.damage.book;
            let records: Vec<(ObjectKey, Condition)> = book
                .tile(tile)
                .into_iter()
                .flat_map(|damage| damage.iter())
                .filter(|(key, _)| now.contains_key(&thing_of(*key)))
                .collect();
            for (key, _) in &records {
                book.set(tile, *key, Condition::AS_BUILT);
            }
            for (key, condition) in records {
                let Some(Some(thing)) = now.get(&thing_of(key)) else {
                    continue;
                };
                let key = match key.as_window() {
                    Some((_, number)) => ObjectKey::window(thing.index, number),
                    None => Some(*thing),
                };
                if let Some(key) = key {
                    book.set(tile, key, condition);
                }
            }
            for (key, _) in things.iter().filter(|(key, _)| now.contains_key(key)) {
                marks.remove(&(tile, *key));
            }
            for (key, mark) in &things {
                match now.get(key) {
                    Some(Some(thing)) => {
                        marks.insert((tile, *thing), *mark);
                        self.mending.watch.renumbered += 1;
                    }
                    Some(None) => self.mending.watch.let_go += 1,
                    None => {}
                }
            }
            // It is the same damage, and not done now.
            if self.mending.looked_at.is_some() {
                self.mending.before = book.clone();
            }
            self.damage.count_panes();
            let line = format!(
                "a tile of the map is not as it was when things in it were broken: of those {} \
                 have another number and {} are gone",
                now.values().flatten().count(),
                now.values().filter(|now| now.is_none()).count(),
            );
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
    }

    /// Looks what was broken of late, and has the town mend what has been broken for long
    /// enough with nobody near.
    pub(super) fn step_mending(&mut self, context: &mut ServerContext<'_>) {
        if !context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            return;
        }
        let now_s = self
            .world_time(context.clock.simulated_seconds())
            .unix_seconds;
        if self.mending.looked_at != Some(self.damage.book.revision()) {
            self.mending.note(&self.damage.book, now_s);
        }
        self.find_places();
        let watchers = self.watchers();
        let beyond_m = self.mending.rules.beyond_m.max(0.0);
        let is_minded = |(latitude_rad, longitude_rad): (f64, f64)| {
            watchers.iter().any(|watcher| {
                let here = Geodetic::from_ecef(*watcher);
                apart_m(
                    (here.latitude_rad, here.longitude_rad),
                    (latitude_rad, longitude_rad),
                ) < beyond_m
            })
        };
        let rules = &self.mending.rules;
        let limbs_days = self.growth.rules.limbs_days;
        let book = &self.damage.book;
        let lasts_s = |(tile, key): &Thing| {
            let condition = book.condition(*tile, *key);
            let has_lost_limbs = key.kind == ObjectKind::Tree && !condition.is_destroyed();
            let in_a_room = key.kind == ObjectKind::Prop && room_thing(key.index).is_some();
            let lasts_s = if in_a_room {
                rules.in_rooms_lasts_s()
            } else {
                rules.lasts_s(key.kind)
            }?;
            if has_lost_limbs && condition.lost_walls != 0 {
                return (limbs_days >= 0.0).then_some(limbs_days * DAY_S);
            }
            Some(lasts_s)
        };
        let due: Vec<Thing> = self
            .mending
            .marks
            .iter()
            .filter(|(thing, mark)| {
                lasts_s(thing).is_some_and(|lasts_s| now_s - mark.since_s >= lasts_s)
                    && mark.stands.is_some_and(|stands| !is_minded(stands))
            })
            .map(|(thing, _)| *thing)
            .collect();
        for thing in &due {
            self.mend(*thing, context);
        }
        if due.iter().any(|(_, key)| key.kind == ObjectKind::Tree) {
            self.grow_trees(context);
        }
        context.world.insert_resource(self.mending.watch);
    }

    /// Notes where the broken things stand in the tiles that are here.
    fn find_places(&mut self) {
        let unknown: BTreeSet<TileId> = self
            .mending
            .marks
            .iter()
            .filter(|(_, mark)| !mark.is_sought)
            .map(|((tile, _), _)| *tile)
            .collect();
        if unknown.is_empty() {
            return;
        }
        for cell in self.thicket.cells().filter(|cell| unknown.contains(cell)) {
            for ((of, key), mark) in &mut self.mending.marks {
                if *of == cell && !mark.is_sought {
                    mark.is_sought = true;
                    mark.stands = (self.thicket.tree(cell, key.index)).map(|(at, ..)| {
                        (at.latitude_deg.to_radians(), at.longitude_deg.to_radians())
                    });
                }
            }
        }
        for (tile, worked) in self.ground.built_worked() {
            if !unknown.contains(&tile.id) {
                continue;
            }
            let places = places_in(tile, worked);
            for ((of, key), mark) in &mut self.mending.marks {
                if *of == tile.id && !mark.is_sought {
                    mark.is_sought = true;
                    mark.stands = places.get(&stands_with(*key)).copied();
                }
            }
        }
    }

    /// Has a thing be as built again, a building with its windows.
    fn mend(&mut self, (tile, thing): Thing, context: &mut ServerContext<'_>) {
        let condition = self.damage.book.condition(tile, thing);
        let is_building = thing.kind == ObjectKind::Building;
        // A heap is built again by whoever builds, and what burns has to go out first.
        if condition.burning || is_building && condition.is_destroyed() {
            return;
        }
        let whole = mended(condition);
        let has_broken_windows = is_building
            && self.damage.book.tile(tile).is_some_and(|damage| {
                let mut windows = damage.iter().filter_map(|(key, _)| key.as_window());
                windows.any(|(building, _)| building == thing.index)
            });
        if condition == whole && !has_broken_windows {
            // Only a door that somebody lives behind and that stands open.
            return;
        }
        let mut planted = None;
        let is_felled = thing.kind == ObjectKind::Tree && condition.is_destroyed();
        if is_felled && self.growth.rules.trees >= 0.5 {
            planted = self.replant(tile, thing.index);
            if planted.is_none() {
                // Its tile is not here: it waits until somebody comes by.
                return;
            }
        }
        if is_building {
            self.damage.rebuild(tile, thing.index);
        }
        self.damage.book.set(tile, thing, whole);
        self.damage.sweep((tile, thing), context);
        self.mending.watch.mended += 1;
        let line = match planted {
            Some(name) => format!("a young {name} stands where one was felled"),
            None => format!("the town has mended a {}", thing.kind.words()),
        };
        context.ports.telemetry.log(Severity::Info, "play", &line);
    }
}
