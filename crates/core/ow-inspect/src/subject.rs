//! Which thing of a world is meant.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// A tile of the map, by its level, its column and its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TileAt {
    /// The level, where 0 is the coarsest.
    pub level: u8,
    /// The column, counted from the west.
    pub x: u32,
    /// The row, counted from the south.
    pub y: u32,
}

/// One thing of a world, by what the server knows it by. The same session played again gives
/// everything the same numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Subject {
    /// Somebody of the town, by their number.
    Person(u64),
    /// A player, by their number.
    Player(u64),
    /// A car that stands there to be driven, by its number on the network.
    Car(u64),
    /// A vehicle in traffic, by its number there.
    Traffic(u64),
    /// An aircraft, a boat or a cycle, by its number on the network.
    Craft(u64),
    /// A wild animal, by its number on the network.
    Animal(u64),
    /// A pet, by its number among the pets.
    Pet(u32),
    /// A loose thing, by its number on the network.
    Loose(u64),
    /// A building of the map, by its tile and its place in it.
    Building(TileAt, u32),
    /// A tree of the map, in the same way.
    Tree(TileAt, u32),
    /// Something that stands on a street, by its tile and its place among such things.
    Fixed(TileAt, u32),
    /// The ground, by latitude and longitude in degrees and height in metres.
    Ground(f64, f64, f64),
}

fn write_tile(w: &mut ByteWriter, tile: TileAt) {
    w.u8(tile.level);
    w.u32(tile.x);
    w.u32(tile.y);
}

fn read_tile(r: &mut ByteReader<'_>) -> Result<TileAt, WireError> {
    Ok(TileAt {
        level: r.u8()?,
        x: r.u32()?,
        y: r.u32()?,
    })
}

impl Subject {
    /// Writes it down.
    pub fn write(&self, w: &mut ByteWriter) {
        let mut number = |tag: u8, number: u64| {
            w.u8(tag);
            w.u64(number);
        };
        match *self {
            Self::Person(id) => number(0, id),
            Self::Player(id) => number(1, id),
            Self::Car(id) => number(2, id),
            Self::Traffic(id) => number(3, id),
            Self::Craft(id) => number(4, id),
            Self::Animal(id) => number(5, id),
            Self::Pet(id) => number(6, u64::from(id)),
            Self::Loose(id) => number(7, id),
            Self::Building(tile, index) => {
                number(8, u64::from(index));
                write_tile(w, tile);
            }
            Self::Tree(tile, index) => {
                number(9, u64::from(index));
                write_tile(w, tile);
            }
            Self::Fixed(tile, index) => {
                number(10, u64::from(index));
                write_tile(w, tile);
            }
            Self::Ground(latitude_deg, longitude_deg, height_m) => {
                w.u8(11);
                w.f64(latitude_deg);
                w.f64(longitude_deg);
                w.f64(height_m);
            }
        }
    }

    /// Reads what [`Self::write`] wrote.
    pub fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let tag = r.u8()?;
        if tag == 11 {
            return Ok(Self::Ground(r.f64()?, r.f64()?, r.f64()?));
        }
        if tag > 11 {
            return Err(WireError::UnknownTag(tag));
        }
        let number = r.u64()?;
        let small = u32::try_from(number).map_err(|_| WireError::BlockTooLarge(number));
        Ok(match tag {
            0 => Self::Person(number),
            1 => Self::Player(number),
            2 => Self::Car(number),
            3 => Self::Traffic(number),
            4 => Self::Craft(number),
            5 => Self::Animal(number),
            6 => Self::Pet(small?),
            7 => Self::Loose(number),
            8 => Self::Building(read_tile(r)?, small?),
            9 => Self::Tree(read_tile(r)?, small?),
            _ => Self::Fixed(read_tile(r)?, small?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_thing_comes_back() {
        let tile = TileAt {
            level: 16,
            x: 12,
            y: u32::MAX,
        };
        for subject in [
            Subject::Person(u64::MAX),
            Subject::Player(3),
            Subject::Car(4),
            Subject::Traffic(5),
            Subject::Craft(6),
            Subject::Animal(7),
            Subject::Pet(8),
            Subject::Loose(9),
            Subject::Building(tile, 10),
            Subject::Tree(tile, 11),
            Subject::Fixed(tile, 12),
            Subject::Ground(1.5, -2.5, 30.25),
        ] {
            let mut w = ByteWriter::new();
            subject.write(&mut w);
            let bytes = w.into_bytes();
            let mut r = ByteReader::new(&bytes);
            assert_eq!(Subject::read(&mut r), Ok(subject));
            assert!(r.is_finished());
            for end in 0..bytes.len() {
                assert!(Subject::read(&mut ByteReader::new(&bytes[..end])).is_err());
            }
        }
        assert!(Subject::read(&mut ByteReader::new(&[12])).is_err());
    }
}
