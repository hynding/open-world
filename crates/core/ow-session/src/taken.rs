//! What has been taken from places that have more another day.
//!
//! A plant has so many flowers in reach in a day, a tree so many oranges, and a drawer is looked
//! through once. What was taken is kept with the world, or it would all be there again for
//! whoever starts it anew.

use ow_geo::TileId;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The most such places a save may hold.
pub const MAX_KEPT_TAKEN: usize = 16_384;
/// The least bytes one of them takes: what it is, which one and whose, the day and how many.
const LEAST_BYTES: usize = 5;

/// What something was taken from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TakenFrom {
    /// A plant in flower, in a garden or in the wild.
    Plant,
    /// A tree with fruit.
    Tree,
    /// A drawer in somebody's home.
    Drawer,
    /// A chamber of the storm drains.
    Drain,
}

impl TakenFrom {
    /// Every one of them, in the order of their numbers.
    const ALL: [Self; 4] = [Self::Plant, Self::Tree, Self::Drawer, Self::Drain];
}

/// One place that something was taken from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TakenPlace {
    /// What it is.
    pub from: TakenFrom,
    /// What it is in: the number of a home, or of a tile as [`TakenPlace::in_tile`] has it.
    pub within: u64,
    /// Which one it is there.
    pub number: u64,
}

impl TakenPlace {
    /// A place in a tile of the map.
    pub fn in_tile(from: TakenFrom, tile: TileId, number: u64) -> Self {
        // A level takes 5 bits, a column 24 and a row 23.
        let within = u64::from(tile.level) << 56 | u64::from(tile.x) << 28 | u64::from(tile.y);
        Self {
            from,
            within,
            number,
        }
    }
}

/// How much was taken from a place on a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeptTaken {
    /// The place.
    pub place: TakenPlace,
    /// The last day something was, counted from 1970.
    pub day: i64,
    /// How many were on that day.
    pub count: u32,
}

/// Writes what was taken.
pub(crate) fn write_taken(to: &mut ByteWriter, taken: &[KeptTaken]) {
    let taken = &taken[..taken.len().min(MAX_KEPT_TAKEN)];
    to.varint(taken.len() as u64);
    for KeptTaken { place, day, count } in taken {
        to.u8(place.from as u8);
        to.varint(place.within);
        to.varint(place.number);
        to.signed_varint(*day);
        to.varint(u64::from(*count));
    }
}

/// Reads what was taken: `None` inside when one of the places cannot be.
pub(crate) fn read_taken(from: &mut ByteReader<'_>) -> Result<Option<Vec<KeptTaken>>, WireError> {
    let many = from.count(LEAST_BYTES)?;
    if many > MAX_KEPT_TAKEN {
        return Ok(None);
    }
    (0..many)
        .map(|_| {
            let what = TakenFrom::ALL.get(usize::from(from.u8()?)).copied();
            let (within, number) = (from.varint()?, from.varint()?);
            let day = from.signed_varint()?;
            let count = u32::try_from(from.varint()?).ok();
            Ok(what.zip(count).map(|(what, count)| KeptTaken {
                place: TakenPlace {
                    from: what,
                    within,
                    number,
                },
                day,
                count,
            }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(bytes: &[u8]) -> Result<Option<Vec<KeptTaken>>, WireError> {
        read_taken(&mut ByteReader::new(bytes))
    }

    #[test]
    fn what_was_taken_reads_back_the_same() {
        let tile = TileId::new(23, 8_000_000, 4_000_000).unwrap();
        let taken: Vec<KeptTaken> = (TakenFrom::ALL.into_iter().enumerate())
            .map(|(number, from)| KeptTaken {
                place: TakenPlace::in_tile(from, tile, number as u64),
                day: 20_819 - number as i64,
                count: number as u32 + 1,
            })
            .collect();
        let mut to = ByteWriter::new();
        write_taken(&mut to, &taken);
        let mut bytes = to.into_bytes();
        assert_eq!(read(&bytes), Ok(Some(taken)));
        // Nothing is taken from what there is not.
        bytes[1] = TakenFrom::ALL.len() as u8;
        assert_eq!(read(&bytes), Ok(None));
        bytes.pop();
        assert!(!matches!(read(&bytes), Ok(Some(_))));
    }

    #[test]
    fn no_two_tiles_are_one_place() {
        let tiles = [(3, 5, 1), (3, 1, 5), (4, 5, 1), (4, 1, 5)];
        let places = tiles.map(|(level, x, y)| {
            let tile = TileId::new(level, x, y).unwrap();
            TakenPlace::in_tile(TakenFrom::Plant, tile, 0).within
        });
        let different: std::collections::BTreeSet<u64> = places.into_iter().collect();
        assert_eq!(different.len(), places.len());
    }
}
