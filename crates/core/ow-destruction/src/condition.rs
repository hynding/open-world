//! The state things are in, and the record of it.

use crate::changes::{DamageChanges, read_tile};
use ow_geo::TileId;
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::collections::{BTreeMap, VecDeque};
use std::fmt;

/// The version of the damage record's bytes.
pub const DAMAGE_FORMAT_VERSION: u32 = 1;

/// The four bytes a damage record starts with.
pub const DAMAGE_MAGIC: [u8; 4] = *b"OWDM";
use DAMAGE_MAGIC as MAGIC;
/// The section of a building's record that says its front door stands open: the
/// one after its thirty-two sections of wall.
pub const FRONT_DOOR: u32 = 32;
/// The most steps up to a front door that a building's record can name.
pub const MOST_DOOR_STEPS: u32 = 15;
/// How many of those steps the three bits after its front door count: a bit of its own at the end
/// of the record says that there are eight more.
const STEPS_IN_THREE: u32 = 7;
/// The first of two sections of a building's record that say the windows of
/// its shop are broken: after the steps up to its front door.
pub const SHOP_GLASS: u32 = FRONT_DOOR + 1 + STEPS_IN_THREE.count_ones();
/// The bit of a building's [`record`](Condition::record) that says it lies in a heap. It is never
/// among its lost walls, and so not in the bytes: a building with no strength left is one.
pub const FALLEN: u32 = 63;
/// The section of a street light's record that says its lamp is broken.
pub const LAMP_GLASS: u32 = 0;
/// The most sections a thing's record can name as lost.
const MOST_WALLS: u32 = FRONT_DOOR + 1;
/// The first of the bits of a building's record that say how many metres less deep than others the
/// rooms behind its open front door are: after the windows of its shop.
const LESS_DEEP: u32 = SHOP_GLASS + 2;
/// The most metres less deep that a building's record can name.
pub const MOST_LESS_DEEP: u32 = 7;
/// The bit of a building's record that says there are eight more steps up to its front door.
const EIGHT_MORE_STEPS: u32 = LESS_DEEP + MOST_LESS_DEEP.count_ones();
/// The bit of a building's record that says its garage is a room to drive into, before three that
/// say how much higher the floor of that is than its painted door.
const GARAGE: u32 = EIGHT_MORE_STEPS + 1;
/// The most those three can say.
pub const MOST_GARAGE_UP: u32 = 7;
/// The first of the bits of a building's record that number the flats of it that stand open: after
/// its garage. A number is that of a flat, or 0 for none.
const OPEN_FLATS: u32 = GARAGE + 1 + MOST_GARAGE_UP.count_ones();
/// The largest number a flat of a building has in its record.
pub const MOST_FLAT: u8 = 63;
/// How many flats of one building stand open at once at most.
pub const MOST_OPEN_FLATS: usize = 2;
const FLAT_BITS: u32 = MOST_FLAT.count_ones();
/// The bit of a building's record that says its open front door leads into a hall with flats off
/// it, and not into a flat.
const HALL: u32 = OPEN_FLATS + FLAT_BITS * MOST_OPEN_FLATS as u32;
/// How many bits a building's record has with all of that.
const RECORD_BITS: u32 = HALL + 1;
/// How many bits of the number of a window say which of its building's windows it is. The rest
/// say which building.
const WINDOW_BITS: u32 = 13;
/// A thing with less strength left than this is destroyed, 0 to 1.
const DESTROYED_BELOW: f32 = 0.01;
/// The least bytes one thing's record takes.
const LEAST_OBJECT_BYTES: usize = 2;
/// The least bytes one tile's record takes.
const LEAST_TILE_BYTES: usize = 4;
/// How many changes a book keeps in mind, for those who hold the rest of it.
const LATE_CHANGES: usize = 4_096;

/// What sort of thing in a tile a record is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ObjectKind {
    /// A building.
    Building,
    /// A tree.
    Tree,
    /// A street light, sign, bench or other small fixed thing.
    Prop,
    /// A window of a building other than those of its shop. It is whole or
    /// it is broken, so its record says nothing more.
    Window,
}

impl ObjectKind {
    /// The number that stands for the kind in bytes.
    pub fn number(self) -> u8 {
        match self {
            ObjectKind::Building => 0,
            ObjectKind::Tree => 1,
            ObjectKind::Prop => 2,
            ObjectKind::Window => 3,
        }
    }

    /// The kind a number stands for.
    pub fn from_number(number: u8) -> Option<Self> {
        match number {
            0 => Some(ObjectKind::Building),
            1 => Some(ObjectKind::Tree),
            2 => Some(ObjectKind::Prop),
            3 => Some(ObjectKind::Window),
            _ => None,
        }
    }

    /// The word for it in a log line.
    pub fn words(self) -> &'static str {
        match self {
            ObjectKind::Building => "building",
            ObjectKind::Tree => "tree",
            ObjectKind::Prop => "street fitting",
            ObjectKind::Window => "window",
        }
    }
}

/// Which thing in a tile: its kind and its place in the tile's list of
/// that kind, which is the same every time the tile is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectKey {
    /// What sort of thing it is.
    pub kind: ObjectKind,
    /// Its place in the tile's list of that kind, from 0.
    pub index: u32,
}

impl ObjectKey {
    /// The first and the last there can be in a tile, in their order.
    pub const FIRST: Self = Self {
        kind: ObjectKind::Building,
        index: 0,
    };
    /// See [`Self::FIRST`].
    pub const LAST: Self = Self {
        kind: ObjectKind::Window,
        index: u32::MAX,
    };

    /// The key of the `index`th thing of `kind` in a tile.
    pub fn new(kind: ObjectKind, index: u32) -> Self {
        Self { kind, index }
    }

    /// The key of a window of a building, by the building's place in the
    /// tile's list and the window's number among the building's. `None` for
    /// numbers too large to be told.
    pub fn window(building: u32, number: u32) -> Option<Self> {
        let fits = number >> WINDOW_BITS == 0 && building >> (u32::BITS - WINDOW_BITS) == 0;
        fits.then(|| Self::new(ObjectKind::Window, building << WINDOW_BITS | number))
    }

    /// The building's place in the tile's list and the window's number among
    /// the building's, if this is a window.
    pub fn as_window(self) -> Option<(u32, u32)> {
        let number = self.index & ((1 << WINDOW_BITS) - 1);
        (self.kind == ObjectKind::Window).then_some((self.index >> WINDOW_BITS, number))
    }
}

/// The state a thing is in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Condition {
    /// The share of its strength it still has, 0 to 1.
    pub integrity: f32,
    /// The share of it that fire has consumed, 0 to 1.
    pub burnt: f32,
    /// True while it is on fire.
    pub burning: bool,
    /// The wall sections that have been knocked out, one bit each,
    /// counted round the outline from its first corner; then
    /// [`FRONT_DOOR`], and in the three bits after it how many steps lead up
    /// to that; two from [`SHOP_GLASS`]; and last three that say how many
    /// metres less deep the rooms behind the front door are. A street light has only
    /// [`LAMP_GLASS`].
    pub lost_walls: u64,
}

/// Whether a thing's record has a section of this number.
fn is_section(section: u32) -> bool {
    section < MOST_WALLS || (SHOP_GLASS..LESS_DEEP).contains(&section)
}

impl Default for Condition {
    fn default() -> Self {
        Self::AS_BUILT
    }
}

impl Condition {
    /// A thing nothing has happened to.
    pub const AS_BUILT: Self = Self {
        integrity: 1.0,
        burnt: 0.0,
        burning: false,
        lost_walls: 0,
    };

    /// A thing that is in pieces.
    pub const IN_PIECES: Self = Self {
        integrity: 0.0,
        ..Self::AS_BUILT
    };

    /// True when nothing has happened to the thing.
    pub fn is_as_built(&self) -> bool {
        *self == Self::AS_BUILT
    }

    /// True when the thing has no strength left: it is down or in pieces.
    pub fn is_destroyed(&self) -> bool {
        self.integrity < DESTROYED_BELOW
    }

    /// What a building's record says to those who draw it or make it solid: its lost walls and
    /// the rest of them, and with [`FALLEN`] whether it lies in a heap.
    pub fn record(&self) -> u64 {
        self.lost_walls | u64::from(self.is_destroyed()) << FALLEN
    }

    /// Takes a share of the thing's whole strength, 0 to 1, and returns
    /// true when that was the blow that destroyed it.
    pub fn hit(&mut self, share: f64) -> bool {
        let was = self.is_destroyed();
        let share = if share.is_finite() {
            share.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.integrity = (f64::from(self.integrity) - share).clamp(0.0, 1.0) as f32;
        if self.is_destroyed() {
            self.integrity = 0.0;
            self.burning = self.burning && self.burnt < 1.0;
        }
        !was && self.is_destroyed()
    }

    /// Gives back a share of the thing's whole strength, 0 to 1, and
    /// returns true when it is as built again. Mending puts a fire out
    /// only by finishing: a burning thing cannot be mended.
    pub fn mend(&mut self, share: f64) -> bool {
        if self.burning {
            return false;
        }
        let share = if share.is_finite() {
            share.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.integrity = (f64::from(self.integrity) + share).clamp(0.0, 1.0) as f32;
        self.burnt = (f64::from(self.burnt) - share).clamp(0.0, 1.0) as f32;
        if self.integrity >= 1.0 {
            *self = Self::AS_BUILT;
        }
        self.is_as_built()
    }

    /// Marks wall section `section` as knocked out, or a front door or a shop
    /// window as open or broken. A number that is none of these is not
    /// recorded.
    pub fn lose_wall(&mut self, section: u32) {
        if is_section(section) {
            self.lost_walls |= 1 << section;
        }
    }

    /// Undoes [`Condition::lose_wall`] for a section of a wall, or of a stand of goods.
    pub fn give_back(&mut self, section: u32) {
        if section < FRONT_DOOR {
            self.lost_walls &= !(1 << section);
        }
    }

    /// Has the front door of a building stand open, with this many steps up
    /// to it from where it was, at most [`MOST_DOOR_STEPS`], and the rooms
    /// behind it this many metres less deep than others, at most
    /// [`MOST_LESS_DEEP`].
    pub fn open_door(&mut self, steps: u32, less_deep_m: u32) {
        self.shut_door();
        self.lost_walls |= u64::from(less_deep_m.min(MOST_LESS_DEEP)) << LESS_DEEP;
        self.lose_wall(FRONT_DOOR);
        let steps = steps.min(MOST_DOOR_STEPS);
        self.lost_walls |= u64::from(steps & STEPS_IN_THREE) << MOST_WALLS;
        self.lost_walls |= u64::from(steps > STEPS_IN_THREE) << EIGHT_MORE_STEPS;
    }

    /// Has the front door of a building, that stands open, lead into a hall with flats off it, of
    /// which those of these numbers stand open, 0 for none. Without a front door that stands open
    /// it does nothing.
    pub fn open_hall(&mut self, flats: [u8; MOST_OPEN_FLATS]) {
        if !self.wall_is_lost(FRONT_DOOR) {
            return;
        }
        self.shut_hall();
        self.lost_walls |= 1 << HALL;
        for (slot, flat) in (0_u32..).zip(flats) {
            self.lost_walls |= u64::from(flat.min(MOST_FLAT)) << (OPEN_FLATS + slot * FLAT_BITS);
        }
    }

    fn shut_hall(&mut self) {
        self.lost_walls &= !(((1 << (HALL + 1 - OPEN_FLATS)) - 1) << OPEN_FLATS);
    }

    /// The numbers of the flats of a building that stand open, 0 for none, if its front door
    /// leads into a hall.
    pub fn hall_flats(&self) -> Option<[u8; MOST_OPEN_FLATS]> {
        (self.lost_walls >> HALL & 1 == 1).then(|| {
            std::array::from_fn(|slot| {
                let from = OPEN_FLATS + slot as u32 * FLAT_BITS;
                (self.lost_walls >> from) as u8 & MOST_FLAT
            })
        })
    }

    /// Undoes [`Condition::open_door`], and with it [`Condition::open_hall`].
    pub fn shut_door(&mut self) {
        self.shut_hall();
        let door = 1 | u64::from(STEPS_IN_THREE) << 1;
        let depth = u64::from(MOST_LESS_DEEP) << LESS_DEEP;
        self.lost_walls &= !(door << FRONT_DOOR | depth | 1 << EIGHT_MORE_STEPS);
    }

    /// Has the garage of a building be a room to drive into, with its floor so many times 0.1 m
    /// higher than its painted door, at most [`MOST_GARAGE_UP`], or not.
    pub fn set_garage(&mut self, up: Option<u32>) {
        self.lost_walls &= !((1 | u64::from(MOST_GARAGE_UP) << 1) << GARAGE);
        if let Some(up) = up {
            self.lost_walls |= (1 | u64::from(up.min(MOST_GARAGE_UP)) << 1) << GARAGE;
        }
    }

    /// How much higher than its painted door the floor of a building's garage is, in the same
    /// way, if that is a room.
    pub fn garage_up(&self) -> Option<u32> {
        (self.lost_walls >> GARAGE & 1 == 1)
            .then_some((self.lost_walls >> (GARAGE + 1)) as u32 & MOST_GARAGE_UP)
    }

    /// How many metres less deep than others the rooms behind the front door
    /// of a building are, if that stands open.
    pub fn less_deep_m(&self) -> Option<u32> {
        self.wall_is_lost(FRONT_DOOR)
            .then_some((self.lost_walls >> LESS_DEEP) as u32 & MOST_LESS_DEEP)
    }

    /// How many steps lead up to the front door of a building, if that
    /// stands open.
    pub fn door_steps(&self) -> Option<u32> {
        self.wall_is_lost(FRONT_DOOR).then(|| {
            let few = (self.lost_walls >> MOST_WALLS) as u32 & STEPS_IN_THREE;
            let more = (self.lost_walls >> EIGHT_MORE_STEPS) as u32 & 1;
            few + more * (STEPS_IN_THREE + 1)
        })
    }

    /// True when wall section `section` has been knocked out.
    pub fn wall_is_lost(&self, section: u32) -> bool {
        is_section(section) && self.lost_walls & (1 << section) != 0
    }

    pub(crate) fn write(&self, to: &mut ByteWriter) {
        to.f32(self.integrity);
        to.f32(self.burnt);
        to.bool(self.burning);
        to.varint(self.lost_walls);
    }

    pub(crate) fn read(from: &mut ByteReader<'_>) -> Result<Self, DamageError> {
        let integrity = from.f32()?;
        let burnt = from.f32()?;
        let burning = from.bool()?;
        let lost_walls = from.varint()?;
        if lost_walls >> RECORD_BITS != 0 {
            return Err(DamageError::BadValue(
                "a wall record wider than thirty-two sections and a door",
            ));
        }
        if !(0.0..=1.0).contains(&integrity) || !(0.0..=1.0).contains(&burnt) {
            return Err(DamageError::BadValue("a share outside 0 to 1"));
        }
        Ok(Self {
            integrity,
            burnt,
            burning,
            lost_walls,
        })
    }
}

/// Why a damage record could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DamageError {
    /// The bytes were cut short or malformed.
    Wire(WireError),
    /// The bytes read, but a value in them cannot be true.
    BadValue(&'static str),
}

impl fmt::Display for DamageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wire(error) => write!(f, "the damage record could not be read: {error}"),
            Self::BadValue(what) => write!(f, "the damage record holds {what}"),
        }
    }
}

impl std::error::Error for DamageError {}

impl From<WireError> for DamageError {
    fn from(error: WireError) -> Self {
        Self::Wire(error)
    }
}

/// The things in one map tile that are not as built.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TileDamage {
    things: BTreeMap<ObjectKey, Condition>,
}

impl TileDamage {
    /// A tile with everything as built.
    pub fn new() -> Self {
        Self::default()
    }

    /// The state of one thing; as built when nothing is recorded.
    pub fn condition(&self, key: ObjectKey) -> Condition {
        self.things
            .get(&key)
            .copied()
            .unwrap_or(Condition::AS_BUILT)
    }

    /// Records the state of one thing. A thing that is as built again is
    /// dropped from the record. Of a window only that it is broken is kept.
    pub fn set(&mut self, key: ObjectKey, condition: Condition) {
        if condition.is_as_built() {
            self.things.remove(&key);
        } else if key.kind == ObjectKind::Window {
            self.things.insert(key, Condition::IN_PIECES);
        } else {
            self.things.insert(key, condition);
        }
    }

    /// True when everything in the tile is as built.
    pub fn is_empty(&self) -> bool {
        self.things.is_empty()
    }

    /// How many things in the tile are not as built.
    pub fn len(&self) -> usize {
        self.things.len()
    }

    /// Every thing that is not as built, in key order.
    pub fn iter(&self) -> impl Iterator<Item = (ObjectKey, Condition)> + '_ {
        self.things
            .iter()
            .map(|(key, condition)| (*key, *condition))
    }

    /// The keys of the things that are on fire, in key order.
    pub fn burning(&self) -> impl Iterator<Item = ObjectKey> + '_ {
        self.things
            .iter()
            .filter(|(_, condition)| condition.burning)
            .map(|(key, _)| *key)
    }

    fn write(&self, to: &mut ByteWriter) {
        to.varint(self.things.len() as u64);
        for (key, condition) in &self.things {
            to.u8(key.kind.number());
            to.varint(u64::from(key.index));
            if key.kind != ObjectKind::Window {
                condition.write(to);
            }
        }
    }

    fn read(from: &mut ByteReader<'_>) -> Result<Self, DamageError> {
        let count = from.count(LEAST_OBJECT_BYTES)?;
        let mut things = BTreeMap::new();
        for _ in 0..count {
            let tag = from.u8()?;
            let kind = ObjectKind::from_number(tag).ok_or(WireError::UnknownTag(tag))?;
            let index = u32::try_from(from.varint()?)
                .map_err(|_| DamageError::BadValue("a place in a tile's list past its end"))?;
            let condition = match kind {
                ObjectKind::Window => Condition::IN_PIECES,
                _ => Condition::read(from)?,
            };
            if !condition.is_as_built() {
                things.insert(ObjectKey { kind, index }, condition);
            }
        }
        Ok(Self { things })
    }
}

/// The damage to every tile, whether or not the tile is loaded.
///
/// It counts its own changes, so a holder can tell whether there is
/// anything new to send or save. Two books are equal when they record
/// the same damage, however many changes it took to get there.
#[derive(Debug, Clone, Default)]
pub struct DamageBook {
    tiles: BTreeMap<TileId, TileDamage>,
    revision: u64,
    /// What changed last, the newest at the end: one for each of the newest revisions.
    late: VecDeque<(TileId, ObjectKey)>,
}

impl PartialEq for DamageBook {
    fn eq(&self, other: &Self) -> bool {
        self.tiles == other.tiles
    }
}

impl DamageBook {
    /// A world with everything as built.
    pub fn new() -> Self {
        Self::default()
    }

    /// The damage to one tile, when it has any.
    pub fn tile(&self, tile: TileId) -> Option<&TileDamage> {
        self.tiles.get(&tile)
    }

    /// The state of one thing; as built when nothing is recorded.
    pub fn condition(&self, tile: TileId, key: ObjectKey) -> Condition {
        self.tiles
            .get(&tile)
            .map_or(Condition::AS_BUILT, |damage| damage.condition(key))
    }

    /// Records the state of one thing, and counts the change if it is one.
    pub fn set(&mut self, tile: TileId, key: ObjectKey, condition: Condition) {
        if self.condition(tile, key) == condition {
            return;
        }
        let damage = self.tiles.entry(tile).or_default();
        damage.set(key, condition);
        if damage.is_empty() {
            self.tiles.remove(&tile);
        }
        self.revision += 1;
        if self.late.len() >= LATE_CHANGES {
            self.late.pop_front();
        }
        self.late.push_back((tile, key));
    }

    /// What has changed since the book had changed `revision` times, each thing as it is now.
    /// `None` where that is so long ago that the book does not know any more, or where the whole
    /// book is shorter.
    pub fn changes_since(&self, revision: u64) -> Option<DamageChanges> {
        let since = usize::try_from(self.revision.checked_sub(revision)?).ok()?;
        let first = self.late.len().checked_sub(since)?;
        let changes = DamageChanges::of(self, self.late.iter().skip(first).copied());
        (changes.len() <= self.len().max(1)).then_some(changes)
    }

    /// Takes in what has changed.
    pub fn take_in(&mut self, changes: &DamageChanges) {
        for (tile, key, condition) in changes.iter() {
            self.set(tile, key, condition);
        }
    }

    /// How many times the book has changed since it was made or read.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// True when everything everywhere is as built.
    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    /// How many things are not as built, over every tile.
    pub fn len(&self) -> usize {
        self.tiles.values().map(TileDamage::len).sum()
    }

    /// How many windows of houses and offices are broken, over every tile.
    pub fn windows(&self) -> usize {
        let keys = self.tiles.values().flat_map(TileDamage::iter);
        keys.filter(|(key, _)| key.kind == ObjectKind::Window)
            .count()
    }

    /// Every tile with damage, in tile order.
    pub fn tiles(&self) -> impl Iterator<Item = (TileId, &TileDamage)> + '_ {
        self.tiles.iter().map(|(tile, damage)| (*tile, damage))
    }

    /// Makes everything everywhere as built again.
    pub fn clear(&mut self) {
        if !self.tiles.is_empty() {
            self.tiles.clear();
            self.late.clear();
            self.revision += 1;
        }
    }

    /// The book as bytes, the same for the same damage on every machine.
    pub fn encode(&self) -> Vec<u8> {
        let mut to = ByteWriter::new();
        for byte in MAGIC {
            to.u8(byte);
        }
        to.u32(DAMAGE_FORMAT_VERSION);
        self.write(&mut to);
        to.into_bytes()
    }

    /// Writes the book, without marker or version, into a larger record.
    pub fn write(&self, to: &mut ByteWriter) {
        to.varint(self.tiles.len() as u64);
        for (tile, damage) in &self.tiles {
            to.u8(tile.level);
            to.varint(u64::from(tile.x));
            to.varint(u64::from(tile.y));
            damage.write(to);
        }
    }

    /// Reads a book back from the bytes [`DamageBook::encode`] made.
    pub fn decode(bytes: &[u8]) -> Result<Self, DamageError> {
        let mut from = ByteReader::new(bytes);
        for byte in MAGIC {
            if from.u8()? != byte {
                return Err(WireError::WrongMagic.into());
            }
        }
        let version = from.u32()?;
        if version != DAMAGE_FORMAT_VERSION {
            return Err(WireError::UnsupportedVersion(version).into());
        }
        let book = Self::read(&mut from)?;
        if !from.is_finished() {
            return Err(DamageError::BadValue("bytes after its end"));
        }
        Ok(book)
    }

    /// Reads a book, without marker or version, out of a larger record.
    pub fn read(from: &mut ByteReader<'_>) -> Result<Self, DamageError> {
        let count = from.count(LEAST_TILE_BYTES)?;
        let mut tiles = BTreeMap::new();
        for _ in 0..count {
            let tile = read_tile(from)?;
            let damage = TileDamage::read(from)?;
            if !damage.is_empty() {
                tiles.insert(tile, damage);
            }
        }
        Ok(Self {
            tiles,
            ..Self::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(x: u32) -> TileId {
        TileId {
            level: 15,
            x,
            y: 22_000,
        }
    }

    fn tree(index: u32) -> ObjectKey {
        ObjectKey::new(ObjectKind::Tree, index)
    }

    #[test]
    fn blows_add_up_and_the_last_one_destroys() {
        let mut state = Condition::AS_BUILT;
        assert!(!state.hit(0.4));
        assert!(!state.hit(0.4));
        assert!((state.integrity - 0.2).abs() < 1e-6 && !state.is_destroyed());
        assert!(state.hit(0.4));
        assert!(state.is_destroyed() && state.integrity == 0.0);
        // A thing already down is not destroyed a second time.
        assert!(!state.hit(1.0));
        assert!(!state.hit(f64::NAN));
    }

    #[test]
    fn mending_brings_a_thing_back_but_not_while_it_burns() {
        let mut state = Condition::AS_BUILT;
        state.hit(1.0);
        state.lose_wall(3);
        state.burnt = 0.5;
        state.burning = true;
        assert!(!state.mend(1.0) && state.is_destroyed());
        state.burning = false;
        assert!(!state.mend(0.5));
        assert!(state.mend(0.5));
        assert!(state.is_as_built() && !state.wall_is_lost(3));
    }

    #[test]
    fn walls_are_kept_one_bit_each() {
        let mut state = Condition::AS_BUILT;
        state.lose_wall(0);
        state.lose_wall(31);
        state.lose_wall(33);
        assert!(state.wall_is_lost(0) && state.wall_is_lost(31));
        assert!(!state.wall_is_lost(1) && !state.wall_is_lost(33));
    }

    #[test]
    fn a_building_with_no_strength_left_lies_in_a_heap() {
        let mut state = Condition::AS_BUILT;
        state.lose_wall(4);
        assert_eq!(state.record(), 1 << 4);
        state.hit(1.0);
        assert_eq!(state.record(), 1 << 4 | 1 << FALLEN);
        // The bytes hold no such bit, and it reads back all the same.
        let mut written = ByteWriter::new();
        state.write(&mut written);
        let bytes = written.into_bytes();
        let read = Condition::read(&mut ByteReader::new(&bytes));
        assert_eq!(read.map(|it| it.record()), Ok(state.record()));
    }

    #[test]
    fn a_front_door_stands_open_with_its_steps_until_it_is_shut() {
        let mut state = Condition::AS_BUILT;
        state.lose_wall(4);
        state.lose_wall(SHOP_GLASS + 1);
        assert_eq!(state.door_steps(), None);
        state.open_door(5, 6);
        assert_eq!(state.door_steps(), Some(5));
        assert_eq!(state.less_deep_m(), Some(6));
        state.open_door(2, 3);
        assert_eq!(state.door_steps(), Some(2));
        assert_eq!(state.less_deep_m(), Some(3));
        let mut written = ByteWriter::new();
        state.write(&mut written);
        let bytes = written.into_bytes();
        let read = Condition::read(&mut ByteReader::new(&bytes));
        assert_eq!(read, Ok(state));
        state.open_door(11, 1);
        assert_eq!(state.door_steps(), Some(11));
        state.open_door(99, 9);
        assert_eq!(state.door_steps(), Some(MOST_DOOR_STEPS));
        assert_eq!(state.less_deep_m(), Some(MOST_LESS_DEEP));
        state.shut_door();
        assert!(state.door_steps().is_none() && state.wall_is_lost(4));
        assert!(!state.wall_is_lost(SHOP_GLASS) && state.wall_is_lost(SHOP_GLASS + 1));
    }

    #[test]
    fn a_hall_with_two_open_flats_reads_back_and_shuts_with_the_front_door() {
        let mut state = Condition::AS_BUILT;
        state.set_garage(Some(MOST_GARAGE_UP));
        state.open_hall([3, 9]);
        assert_eq!(state.hall_flats(), None, "its door is shut");
        state.open_door(9, 2);
        assert_eq!(state.hall_flats(), None);
        state.open_hall([62, 61]);
        state.open_hall([3, 40]);
        assert_eq!(state.hall_flats(), Some([3, 40]));
        assert_eq!(state.garage_up(), Some(MOST_GARAGE_UP));
        assert_eq!(
            (state.door_steps(), state.less_deep_m()),
            (Some(9), Some(2))
        );
        let mut written = ByteWriter::new();
        state.write(&mut written);
        let bytes = written.into_bytes();
        let read = Condition::read(&mut ByteReader::new(&bytes));
        assert_eq!(read, Ok(state));
        state.shut_door();
        assert_eq!(state.hall_flats(), None);
        state.set_garage(None);
        assert!(state.is_as_built());
    }

    #[test]
    fn a_book_keeps_only_what_is_not_as_built_and_counts_its_changes() {
        let mut book = DamageBook::new();
        let mut felled = Condition::AS_BUILT;
        felled.hit(1.0);
        book.set(tile(1), tree(4), felled);
        book.set(tile(1), tree(4), felled);
        assert_eq!((book.len(), book.revision()), (1, 1));
        assert_eq!(book.condition(tile(1), tree(4)), felled);
        assert_eq!(book.condition(tile(1), tree(5)), Condition::AS_BUILT);
        assert_eq!(book.condition(tile(2), tree(4)), Condition::AS_BUILT);
        book.set(tile(1), tree(4), Condition::AS_BUILT);
        assert!(book.is_empty() && book.tile(tile(1)).is_none());
        assert_eq!(book.revision(), 2);
    }

    #[test]
    fn a_book_reads_back_the_same_from_its_bytes() {
        let mut book = DamageBook::new();
        let mut felled = Condition::AS_BUILT;
        felled.hit(1.0);
        let mut alight = Condition::AS_BUILT;
        alight.hit(0.3);
        alight.burnt = 0.25;
        alight.burning = true;
        alight.lose_wall(7);
        book.set(tile(9), tree(0), felled);
        book.set(
            tile(1),
            ObjectKey::new(ObjectKind::Building, 70_000),
            alight,
        );
        book.set(tile(1), ObjectKey::new(ObjectKind::Prop, 2), felled);
        let bytes = book.encode();
        let back = DamageBook::decode(&bytes);
        assert_eq!(back.as_ref().map(DamageBook::len), Ok(3));
        assert_eq!(back.as_ref().map(DamageBook::encode), Ok(bytes.clone()));
        assert_eq!(
            back.map(|b| b.tile(tile(1)).map(|t| t.burning().count())),
            Ok(Some(1))
        );
        // The order things were damaged in does not change the bytes.
        let mut other = DamageBook::new();
        other.set(tile(1), ObjectKey::new(ObjectKind::Prop, 2), felled);
        other.set(
            tile(1),
            ObjectKey::new(ObjectKind::Building, 70_000),
            alight,
        );
        other.set(tile(9), tree(0), felled);
        assert_eq!(other.encode(), bytes);
    }

    #[test]
    fn a_broken_window_takes_a_few_bytes_and_reads_back() {
        let key = ObjectKey::window(1_200, 77).expect("a window");
        assert_eq!(key.as_window(), Some((1_200, 77)));
        assert_eq!(tree(5).as_window(), None);
        assert_eq!(ObjectKey::window(1, 1 << WINDOW_BITS), None);
        assert_eq!(ObjectKey::window(u32::MAX, 0), None);
        let mut book = DamageBook::new();
        let mut hurt = Condition::AS_BUILT;
        hurt.hit(0.5);
        book.set(tile(1), key, hurt);
        assert!(book.condition(tile(1), key).is_destroyed());
        let one = book.encode().len();
        let next = ObjectKey::window(1_200, 78).expect("a window");
        book.set(tile(1), next, Condition::IN_PIECES);
        assert_eq!(book.windows(), 2);
        let bytes = book.encode();
        assert!(bytes.len() - one <= 5, "{} bytes", bytes.len() - one);
        assert_eq!(DamageBook::decode(&bytes), Ok(book));
    }

    #[test]
    fn bad_bytes_are_refused_and_never_panic() {
        let mut book = DamageBook::new();
        let mut hurt = Condition::AS_BUILT;
        hurt.hit(0.5);
        book.set(tile(1), tree(1), hurt);
        let bytes = book.encode();
        assert_eq!(
            DamageBook::decode(b"nope"),
            Err(DamageError::Wire(WireError::WrongMagic))
        );
        for cut in 0..bytes.len() {
            assert!(DamageBook::decode(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(DamageBook::decode(&longer).is_err());
        let mut newer = bytes.clone();
        newer[4] = 9;
        assert_eq!(
            DamageBook::decode(&newer),
            Err(DamageError::Wire(WireError::UnsupportedVersion(9)))
        );
        // An integrity of 2 cannot be true.
        let mut wrong = bytes;
        let at = wrong.len() - 10;
        wrong[at..at + 4].copy_from_slice(&2.0f32.to_le_bytes());
        assert!(matches!(
            DamageBook::decode(&wrong),
            Err(DamageError::BadValue(_))
        ));
    }
}
