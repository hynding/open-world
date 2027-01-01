//! The quarters of a town: stretches of about a square kilometre, each of whole tiles.
//!
//! They follow from the numbers of the tiles alone, so that whoever asks gets the same answer
//! with nothing read or sent. They are made up, and are no place's real districts.

use crate::{Geodetic, TileId};

/// How many tiles there are along the side of a square with one seat in it.
const SIDE: u32 = 2;
/// How many squares away the seat of a tile's quarter may be.
const SEARCHED: i64 = 2;
/// How many tiles from its seat a tile of a quarter may be.
const REACHES: i64 = 5;
/// How many tiles are in a row round the globe, and in a column from pole to pole.
const COLUMNS: u32 = TileId::columns(Quarter::LEVEL);
const ROWS: u32 = TileId::rows(Quarter::LEVEL);

/// A quarter, by the tile it is laid out around.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Quarter {
    x: u32,
    y: u32,
}

/// Numbers mixed until nothing of their order is left.
fn mixed(a: u32, b: u32) -> u64 {
    let mut it = (u64::from(a) << 32 | u64::from(b)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for _ in 0..2 {
        it = (it ^ (it >> 31)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    }
    it ^ (it >> 32)
}

impl Quarter {
    /// The level of the tiles quarters are made of.
    pub const LEVEL: u8 = 15;

    /// The seat in a square of tiles.
    fn seat(column: u32, row: u32) -> Self {
        let drawn = mixed(column, row);
        let aside = |bits: u64| (bits % u64::from(SIDE)) as u32;
        Self {
            x: (column * SIDE + aside(drawn)).min(COLUMNS - 1),
            y: (row * SIDE + aside(drawn >> 20)).min(ROWS - 1),
        }
    }

    /// The quarter a tile of [`Quarter::LEVEL`] is in.
    fn of_tile(x: u32, y: u32) -> Self {
        let (column, row) = (i64::from(x / SIDE), i64::from(y / SIDE));
        let columns = i64::from(COLUMNS.div_ceil(SIDE));
        let rows = i64::from(ROWS.div_ceil(SIDE));
        let mut best: Option<(u64, u64, Self)> = None;
        for down in (row - SEARCHED).max(0)..=(row + SEARCHED).min(rows - 1) {
            for along in column - SEARCHED..=column + SEARCHED {
                let seat = Self::seat(along.rem_euclid(columns) as u32, down as u32);
                let off_x = i64::from(seat.x.abs_diff(x).min(COLUMNS - seat.x.abs_diff(x)));
                let off_y = i64::from(seat.y.abs_diff(y));
                let far = (off_x * off_x + off_y * off_y) as u64;
                let found = (far, mixed(seat.y, seat.x), seat);
                if best.is_none_or(|best| found < best) {
                    best = Some(found);
                }
            }
        }
        best.map_or(Self { x, y }, |(.., seat)| seat)
    }

    /// The quarter a tile is in. One that is coarser than quarters are made of is taken to be
    /// in that of its middle.
    pub fn of(tile: TileId) -> Self {
        let (mut x, mut y) = (tile.x, tile.y);
        if tile.level >= Self::LEVEL {
            let finer = tile.level - Self::LEVEL;
            (x, y) = (x >> finer, y >> finer);
        } else {
            let coarser = Self::LEVEL - tile.level;
            let half = 1 << (coarser - 1);
            (x, y) = ((x << coarser) + half, (y << coarser) + half);
        }
        Self::of_tile(x.min(COLUMNS - 1), y.min(ROWS - 1))
    }

    /// The quarter of a place.
    pub fn at(place: Geodetic) -> Self {
        Self::of(TileId::containing(
            Self::LEVEL,
            place.latitude_rad,
            place.longitude_rad,
        ))
    }

    /// Its tiles, from the one it is laid out around outwards.
    pub fn tiles(self) -> Vec<TileId> {
        let mut found: Vec<(i64, u64, TileId)> = Vec::new();
        for down in -REACHES..=REACHES {
            for along in -REACHES..=REACHES {
                let x = (i64::from(self.x) + along).rem_euclid(i64::from(COLUMNS)) as u32;
                let Ok(y) = u32::try_from(i64::from(self.y) + down) else {
                    continue;
                };
                let Some(id) = TileId::new(Self::LEVEL, x, y) else {
                    continue;
                };
                if Self::of_tile(x, y) == self {
                    found.push((along * along + down * down, mixed(x, y), id));
                }
            }
        }
        found.sort_unstable();
        found.into_iter().map(|(.., id)| id).collect()
    }

    /// A number of its own.
    pub fn number(self) -> u64 {
        u64::from(self.x) << 32 | u64::from(self.y)
    }

    /// The quarter with a number, if there is one.
    pub fn from_number(number: u64) -> Option<Self> {
        let (x, y) = ((number >> 32) as u32, number as u32);
        let is_one = x < COLUMNS && y < ROWS && Self::seat(x / SIDE, y / SIDE) == Self { x, y };
        is_one.then_some(Self { x, y })
    }

    /// The middle of the tile it is laid out around.
    pub fn middle(self) -> Geodetic {
        TileId::new(Self::LEVEL, self.x, self.y)
            .map_or(Geodetic::new(0.0, 0.0, 0.0), |id| id.bounds().center())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn a_town_falls_into_quarters_of_a_few_tiles() {
        let start =
            TileId::containing(Quarter::LEVEL, 34_f64.to_radians(), -118.5_f64.to_radians());
        let mut sizes: BTreeMap<Quarter, usize> = BTreeMap::new();
        for along in 0..40 {
            for down in 0..40 {
                let id = TileId::new(Quarter::LEVEL, start.x + along, start.y + down).unwrap();
                let quarter = Quarter::of(id);
                assert!(quarter.tiles().contains(&id));
                *sizes.entry(quarter).or_default() += 1;
            }
        }
        assert!((350..500).contains(&sizes.len()), "{}", sizes.len());
        for quarter in sizes.keys() {
            let tiles = quarter.tiles();
            assert!((1..=14).contains(&tiles.len()), "{quarter:?}: {tiles:?}");
            assert_eq!(Quarter::from_number(quarter.number()), Some(*quarter));
            assert_eq!(Quarter::of(tiles[0]), *quarter);
            assert_eq!(Quarter::at(quarter.middle()), *quarter);
        }
    }

    #[test]
    fn finer_and_coarser_tiles_are_in_one_too() {
        let id = TileId::containing(Quarter::LEVEL, 0.59, -2.06);
        for finer in id.children().unwrap() {
            assert_eq!(Quarter::of(finer), Quarter::of(id));
        }
        let _ = Quarter::of(TileId::ROOTS[1]);
        assert_eq!(Quarter::from_number(u64::MAX), None);
    }

    #[test]
    fn there_are_some_at_the_ends_of_the_map() {
        for (x, y) in [(0, 0), (COLUMNS - 1, ROWS - 1), (COLUMNS - 1, 0)] {
            let id = TileId::new(Quarter::LEVEL, x, y).unwrap();
            assert!(Quarter::of(id).tiles().contains(&id));
        }
    }
}
