//! What of a damage record has changed, for whoever holds the rest of it.
//!
//! After an earthquake a record has thousands of entries, and a door that opens changes one of
//! them. Those who hold the record already are sent that one.

use crate::{Condition, DamageBook, DamageError, ObjectKey, ObjectKind, TileDamage};
use ow_geo::TileId;
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::collections::BTreeMap;

/// The first four bytes of a message of changes.
pub const DAMAGE_CHANGES_MAGIC: [u8; 4] = *b"OWDC";
/// The version of the bytes of a message of changes.
pub const DAMAGE_CHANGES_VERSION: u32 = 1;
/// Added to the number of a thing's kind where the thing is as built again.
const AS_BUILT_AGAIN: u8 = 0x80;
/// The fewest bytes a tile and a thing take, to hold a count against what is there.
const LEAST_TILE_BYTES: usize = 4;
const LEAST_OBJECT_BYTES: usize = 2;

/// The things whose state is another than it was, each as it is now.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DamageChanges {
    tiles: BTreeMap<TileId, BTreeMap<ObjectKey, Condition>>,
}

impl DamageBook {
    /// The whole book as messages for somebody who holds nothing of it, in the order they are to
    /// be taken in: the book as it is or, where that has more than about `most_bytes`, an empty
    /// one and then changes of it, tile by tile.
    pub fn in_messages(&self, most_bytes: usize) -> Vec<Vec<u8>> {
        let whole = self.encode();
        if whole.len() <= most_bytes {
            return vec![whole];
        }
        let mut messages = vec![DamageBook::new().encode()];
        // Things of one tile take about as much room as those of another.
        let most_things = (self.len() * most_bytes / whole.len()).max(1);
        let things = |(tile, damage): (TileId, &TileDamage)| {
            let keys: Vec<ObjectKey> = damage.iter().map(|(key, _)| key).collect();
            keys.into_iter().map(move |key| (tile, key))
        };
        let things: Vec<(TileId, ObjectKey)> = self.tiles().flat_map(things).collect();
        let parts = things.chunks(most_things);
        messages.extend(parts.map(|part| DamageChanges::of(self, part.iter().copied()).encode()));
        messages
    }
}

impl DamageChanges {
    /// Changes of these things, each as `book` has it.
    pub(crate) fn of(book: &DamageBook, things: impl Iterator<Item = (TileId, ObjectKey)>) -> Self {
        let mut tiles: BTreeMap<TileId, BTreeMap<ObjectKey, Condition>> = BTreeMap::new();
        for (tile, key) in things {
            let there = tiles.entry(tile).or_default();
            there
                .entry(key)
                .or_insert_with(|| book.condition(tile, key));
        }
        Self { tiles }
    }

    /// How many things there are in it.
    pub fn len(&self) -> usize {
        self.tiles.values().map(BTreeMap::len).sum()
    }

    /// True when nothing is another than it was.
    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    /// Every thing with its tile and its state now, as built or not.
    pub fn iter(&self) -> impl Iterator<Item = (TileId, ObjectKey, Condition)> + '_ {
        self.tiles.iter().flat_map(|(tile, things)| {
            let things = things.iter();
            things.map(move |(key, condition)| (*tile, *key, *condition))
        })
    }

    /// The changes as a message.
    pub fn encode(&self) -> Vec<u8> {
        let mut to = ByteWriter::new();
        for byte in DAMAGE_CHANGES_MAGIC {
            to.u8(byte);
        }
        to.u32(DAMAGE_CHANGES_VERSION);
        to.varint(self.tiles.len() as u64);
        for (tile, things) in &self.tiles {
            to.u8(tile.level);
            to.varint(u64::from(tile.x));
            to.varint(u64::from(tile.y));
            to.varint(things.len() as u64);
            for (key, condition) in things {
                let is_mended = condition.is_as_built();
                let mended = if is_mended { AS_BUILT_AGAIN } else { 0 };
                to.u8(key.kind.number() | mended);
                to.varint(u64::from(key.index));
                if !is_mended && key.kind != ObjectKind::Window {
                    condition.write(&mut to);
                }
            }
        }
        to.into_bytes()
    }

    /// Reads back what [`DamageChanges::encode`] made.
    pub fn decode(bytes: &[u8]) -> Result<Self, DamageError> {
        let mut from = ByteReader::new(bytes);
        for byte in DAMAGE_CHANGES_MAGIC {
            if from.u8()? != byte {
                return Err(WireError::WrongMagic.into());
            }
        }
        let version = from.u32()?;
        if version != DAMAGE_CHANGES_VERSION {
            return Err(WireError::UnsupportedVersion(version).into());
        }
        let count = from.count(LEAST_TILE_BYTES)?;
        let mut tiles = BTreeMap::new();
        for _ in 0..count {
            let tile = read_tile(&mut from)?;
            let count = from.count(LEAST_OBJECT_BYTES)?;
            let mut things = BTreeMap::new();
            for _ in 0..count {
                let tag = from.u8()?;
                let kind = ObjectKind::from_number(tag & !AS_BUILT_AGAIN)
                    .ok_or(WireError::UnknownTag(tag))?;
                let index = u32::try_from(from.varint()?)
                    .map_err(|_| DamageError::BadValue("a place in a tile's list past its end"))?;
                let condition = if tag & AS_BUILT_AGAIN != 0 {
                    Condition::AS_BUILT
                } else if kind == ObjectKind::Window {
                    Condition::IN_PIECES
                } else {
                    Condition::read(&mut from)?
                };
                things.insert(ObjectKey { kind, index }, condition);
            }
            tiles.insert(tile, things);
        }
        if !from.is_finished() {
            return Err(DamageError::BadValue("bytes after its end"));
        }
        Ok(Self { tiles })
    }
}

/// Reads the address of a tile that is on the map.
pub(crate) fn read_tile(from: &mut ByteReader<'_>) -> Result<TileId, DamageError> {
    let level = from.u8()?;
    if level > TileId::MAX_LEVEL {
        return Err(DamageError::BadValue("a tile finer than the finest level"));
    }
    let x = u32::try_from(from.varint()?).ok();
    let y = u32::try_from(from.varint()?).ok();
    let (Some(x), Some(y)) = (x, y) else {
        return Err(DamageError::BadValue("a tile off the edge of the map"));
    };
    if x >= TileId::columns(level) || y >= TileId::rows(level) {
        return Err(DamageError::BadValue("a tile off the edge of the map"));
    }
    Ok(TileId { level, x, y })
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

    fn hurt(share: f64) -> Condition {
        let mut state = Condition::AS_BUILT;
        state.hit(share);
        state
    }

    /// A record of a town after an earthquake.
    fn shaken() -> DamageBook {
        let mut book = DamageBook::new();
        for index in 0..3_000 {
            let wall = ObjectKey::new(ObjectKind::Building, index);
            book.set(tile(index % 40), wall, hurt(0.3));
        }
        book
    }

    #[test]
    fn whoever_holds_the_rest_is_sent_what_changed_and_has_the_same_then() {
        let mut book = shaken();
        let mut held = DamageBook::decode(&book.encode()).unwrap();
        let before = book.revision();
        let house = ObjectKey::new(ObjectKind::Building, 7);
        let pane = ObjectKey::window(7, 3).unwrap();
        book.set(tile(7), house, hurt(0.6));
        book.set(tile(7), pane, Condition::IN_PIECES);
        book.set(tile(99), house, hurt(0.1));
        book.set(
            tile(8),
            ObjectKey::new(ObjectKind::Building, 8),
            Condition::AS_BUILT,
        );
        let changes = book.changes_since(before).unwrap();
        assert_eq!(changes.len(), 4);
        let bytes = changes.encode();
        assert!(bytes.len() < 100, "{} bytes", bytes.len());
        held.take_in(&DamageChanges::decode(&bytes).unwrap());
        assert_eq!(held, book);
        assert!(book.changes_since(book.revision()).unwrap().is_empty());
    }

    #[test]
    fn what_changes_often_is_sent_once_and_what_is_long_ago_whole() {
        let mut book = DamageBook::new();
        let house = ObjectKey::new(ObjectKind::Building, 1);
        for step in 1..=50 {
            book.set(tile(1), house, hurt(f64::from(step) * 0.01));
        }
        assert_eq!(book.changes_since(0).map(|changes| changes.len()), Some(1));
        // More has changed than is kept in mind.
        let long_ago = book.revision();
        let many = shaken();
        for (at, damage) in many.tiles() {
            for (key, condition) in damage.iter() {
                book.set(at, key, condition);
                book.set(at, key, Condition::AS_BUILT);
            }
        }
        assert_eq!(book.changes_since(long_ago), None);
        // And nobody can know what was there before all of it was cleared.
        book.set(tile(1), house, hurt(0.5));
        let before = book.revision();
        book.clear();
        assert_eq!(book.changes_since(before), None);
        assert_eq!(book.changes_since(book.revision() + 1), None);
    }

    #[test]
    fn a_book_too_long_for_one_message_comes_in_several() {
        let book = shaken();
        assert_eq!(book.in_messages(1 << 20), [book.encode()]);
        let most = book.encode().len() / 5;
        let messages = book.in_messages(most);
        assert!((6..=8).contains(&messages.len()));
        let mut held = DamageBook::decode(&messages[0]).unwrap();
        for message in &messages[1..] {
            assert!(message.len() < most * 5 / 4, "{} bytes", message.len());
            held.take_in(&DamageChanges::decode(message).unwrap());
        }
        assert_eq!(held, book);
    }

    #[test]
    fn damaged_bytes_are_refused() {
        let mut book = DamageBook::new();
        book.set(tile(1), ObjectKey::new(ObjectKind::Tree, 4), hurt(0.5));
        let bytes = book.changes_since(0).unwrap().encode();
        for length in 0..bytes.len() {
            assert!(DamageChanges::decode(&bytes[..length]).is_err());
        }
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(DamageChanges::decode(&longer).is_err());
        assert!(DamageBook::decode(&bytes).is_err());
    }
}
