//! Trees that are not as the map has them, because they are still growing.
//!
//! Where a tree was felled the town plants a young one of its kind, seeds come up by themselves
//! round old trees, and people plant some of their own. A [`Grove`] is the list of those. How
//! large each is follows from when it began and from the day alone, so that a server sends the
//! list only when something in it is new, and everybody sees the same trees.
//!
//! A tree of the map keeps its place in its tile's list while it is small again. Those that the
//! map does not have come after all others of their tile, in the order they were planted, and
//! keep that place even when they are gone, for damage is written down by it.

use crate::species::TreeSpecies;
use crate::tile::{BuiltTile, GeoPoint, Tree};
use ow_geo::TileId;
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::collections::BTreeMap;

const DAYS_A_YEAR: f64 = 365.2425;
/// How steeply growth slows down: how many times as fast it is at first as it would be at one
/// pace for all of the time.
const SLOWS: f64 = 3.0;
/// In how many steps a tree grows, so that what is drawn of it is not made anew each day.
const STEPS: f64 = 40.0;
/// How high the least sapling is, in metres, and how wide its crown is at least.
const LEAST_M: (f64, f64) = (0.45, 0.16);
/// How wide the crown of the youngest is for its height, as a share of what it comes to.
const YOUNG_WIDTH: f64 = 0.62;
/// How far the tree of the map may be from where it was and still be the same, in metres.
const SAME_WITHIN_M: f64 = 0.75;
const METRES_A_DEGREE: f64 = 111_195.0;
/// The most young trees a list may hold for one tile, and the most tiles.
const MOST_IN_TILE: usize = 4_096;
const MOST_TILES: usize = 65_536;

/// Who or what planted a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlantedBy {
    /// The town, where one was felled or burnt.
    #[default]
    Town,
    /// Nobody: its seed came up.
    Itself,
    /// A player.
    Player,
}

impl PlantedBy {
    const ALL: [Self; 3] = [Self::Town, Self::Itself, Self::Player];
}

/// A tree that is still growing, or one that the map does not have.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Young {
    /// Which tree of its tile's list it stands in place of; `None` for one the map does not have.
    pub in_place_of: Option<u32>,
    /// Where it stands.
    pub point: GeoPoint,
    /// The height of the ground there, in metres above the ellipsoid.
    pub base_m: f32,
    /// What it is.
    pub species: TreeSpecies,
    /// How high it is when it is grown, in metres.
    pub full_height_m: f32,
    /// The radius of its crown then, in metres.
    pub full_crown_m: f32,
    /// The day it was last seen to, counted from the start of 1970.
    pub since_day: i64,
    /// How old it was then, in years.
    pub aged: f32,
    /// Who planted it.
    pub by: PlantedBy,
    /// Whether it was taken away for good. It keeps its place in the list.
    pub is_gone: bool,
}

impl Young {
    /// How old it is on a day, in years, where growth is `pace` times as fast as in life.
    pub fn years(&self, day: i64, pace: f64) -> f64 {
        let days = day.saturating_sub(self.since_day).max(0) as f64;
        f64::from(self.aged) + days * pace / DAYS_A_YEAR
    }

    /// How much of its full height it has on a day, 0 to 1.
    pub fn share(&self, day: i64, pace: f64) -> f64 {
        grown_share(self.species, self.years(day, pace))
    }

    /// Whether it is as large as it gets.
    pub fn is_grown(&self, day: i64, pace: f64) -> bool {
        self.share(day, pace) >= 1.0
    }

    /// The tree as it is on a day.
    pub fn tree(&self, day: i64, pace: f64) -> Tree {
        let share = self.share(day, pace);
        let (height_m, crown_radius_m) = if self.is_gone {
            (0.0, 0.0)
        } else if share >= 1.0 {
            (self.full_height_m, self.full_crown_m)
        } else {
            let wide = share * (YOUNG_WIDTH + (1.0 - YOUNG_WIDTH) * share);
            let of = |full: f32, share: f64, least: f64| {
                (f64::from(full) * share).max(least.min(f64::from(full))) as f32
            };
            (
                of(self.full_height_m, share, LEAST_M.0),
                of(self.full_crown_m, wide, LEAST_M.1),
            )
        };
        Tree {
            point: self.point,
            base_m: self.base_m,
            height_m,
            crown_radius_m,
            species: self.species,
        }
    }

    fn write(&self, w: &mut ByteWriter) {
        let by = PlantedBy::ALL.iter().position(|by| *by == self.by);
        let place = u8::from(self.in_place_of.is_some()) | u8::from(self.is_gone) << 1;
        w.u8(place | (by.unwrap_or(0) as u8) << 2);
        if let Some(index) = self.in_place_of {
            w.varint(u64::from(index));
        }
        w.u8(self.species.code());
        w.f64(self.point.longitude_deg);
        w.f64(self.point.latitude_deg);
        for value in [self.base_m, self.full_height_m, self.full_crown_m] {
            w.f32(value);
        }
        w.signed_varint(self.since_day);
        w.f32(self.aged);
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let tag = r.u8()?;
        let by = PlantedBy::ALL.get(usize::from(tag >> 2));
        let by = *by.ok_or(WireError::UnknownTag(tag))?;
        let in_place_of = (tag & 1 == 1)
            .then(|| r.varint())
            .transpose()?
            .map(|index| index.min(u64::from(u32::MAX)) as u32);
        let code = r.u8()?;
        let species = TreeSpecies::from_code(code).map_err(|_| WireError::UnknownTag(code))?;
        let point = GeoPoint::new(r.f64()?, r.f64()?);
        let young = Self {
            in_place_of,
            point,
            base_m: r.f32()?,
            species,
            full_height_m: r.f32()?,
            full_crown_m: r.f32()?,
            since_day: r.signed_varint()?,
            aged: r.f32()?,
            by,
            is_gone: tag & 2 == 2,
        };
        let sizes = [young.full_height_m, young.full_crown_m];
        let is_sound = point.longitude_deg.abs() <= 360.0
            && point.latitude_deg.abs() <= 90.0
            && young.base_m.is_finite()
            && sizes.iter().all(|size| (0.0..=200.0).contains(size))
            && (0.0..=10_000.0).contains(&young.aged);
        is_sound.then_some(young).ok_or(WireError::UnknownTag(tag))
    }
}

/// How much of its height a tree of a species has after so many years, 0 to 1. It grows fast at
/// first and slower later.
pub fn grown_share(species: TreeSpecies, years: f64) -> f64 {
    let of_all = (years / species.grows_years().max(0.1)).max(0.0);
    if of_all >= 1.0 {
        return 1.0;
    }
    let share = (1.0 - (-SLOWS * of_all).exp()) / (1.0 - (-SLOWS).exp());
    (share * STEPS).floor() / STEPS
}

/// The trees of the world that are still growing, and those the map does not have.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Grove {
    /// The day it is, counted from the start of 1970.
    pub day: i64,
    /// How many times as fast trees grow as in life.
    pub pace: f64,
    /// Those of each tile, in the order they came. Wild trees are under their own cell.
    tiles: BTreeMap<TileId, Vec<Young>>,
}

impl Grove {
    /// Those of a tile.
    pub fn of(&self, tile: TileId) -> &[Young] {
        self.tiles.get(&tile).map_or(&[], Vec::as_slice)
    }

    /// Those of every tile that has any.
    pub fn tiles(&self) -> impl Iterator<Item = (TileId, &[Young])> {
        self.tiles.iter().map(|(tile, of)| (*tile, of.as_slice()))
    }

    /// Sets those of a tile.
    pub fn set(&mut self, tile: TileId, young: Vec<Young>) {
        if young.is_empty() {
            self.tiles.remove(&tile);
        } else {
            self.tiles.insert(tile, young);
        }
    }

    /// Adds one, in the place of any that stood in place of the same tree.
    pub fn plant(&mut self, tile: TileId, young: Young) {
        let of = self.tiles.entry(tile).or_default();
        let same = young.in_place_of.and_then(|index| {
            let mut all = of.iter_mut();
            all.find(|other| other.in_place_of == Some(index))
        });
        match same {
            Some(other) => *other = young,
            None => of.push(young),
        }
    }

    /// One of a tile's, to be changed: the one that stands in place of a tree of the map, or the
    /// one that comes at so many after those of the map.
    pub fn find_mut(&mut self, tile: TileId, mapped: usize, index: u32) -> Option<&mut Young> {
        let mut of = self.tiles.get_mut(&tile)?.iter_mut();
        match (index as usize).checked_sub(mapped) {
            Some(after) => of.filter(|it| it.in_place_of.is_none()).nth(after),
            None => of.find(|it| it.in_place_of == Some(index)),
        }
    }

    /// The same, to look at.
    pub fn find(&self, tile: TileId, mapped: usize, index: u32) -> Option<&Young> {
        let mut of = self.of(tile).iter();
        match (index as usize).checked_sub(mapped) {
            Some(after) => of.filter(|it| it.in_place_of.is_none()).nth(after),
            None => of.find(|it| it.in_place_of == Some(index)),
        }
    }

    /// Lets go of the trees of the map that are grown again. Returns the tiles that had some.
    pub fn let_grown_go(&mut self) -> Vec<TileId> {
        let (day, pace) = (self.day, self.pace);
        let mut with = Vec::new();
        for (tile, of) in &mut self.tiles {
            let count = of.len();
            of.retain(|it| it.in_place_of.is_none() || !it.is_grown(day, pace));
            if of.len() != count {
                with.push(*tile);
            }
        }
        self.tiles.retain(|_, of| !of.is_empty());
        with
    }

    /// Writes it down.
    pub fn write(&self, w: &mut ByteWriter) {
        w.signed_varint(self.day);
        w.f64(self.pace);
        w.varint(self.tiles.len() as u64);
        for (tile, of) in &self.tiles {
            write_part(w, *tile, of);
        }
    }

    /// Reads one that was written down.
    pub fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let day = r.signed_varint()?;
        let pace = r.f64()?;
        if !(0.0..=1.0e6).contains(&pace) {
            return Err(WireError::UnknownTag(0));
        }
        let count = r.count(8)?;
        if count > MOST_TILES {
            return Err(WireError::BlockTooLarge(count as u64));
        }
        let mut grove = Self {
            day,
            pace,
            tiles: BTreeMap::new(),
        };
        for _ in 0..count {
            let (tile, of) = read_part(r)?;
            grove.set(tile, of);
        }
        Ok(grove)
    }

    /// Takes over what a part of another says: its day, its pace, and all of each tile that is
    /// in it. A tile with none in it has none any more, which [`Grove::write`] leaves out and
    /// [`write_changed`](Self::write_changed) does not.
    pub fn take_over(&mut self, changed: GroveChange) {
        (self.day, self.pace) = (changed.day, changed.pace);
        for (tile, of) in changed.tiles {
            self.set(tile, of);
        }
    }

    /// What has become of some tiles, for somebody who knows the others.
    pub fn change_of(&self, tiles: impl Iterator<Item = TileId>) -> GroveChange {
        GroveChange {
            day: self.day,
            pace: self.pace,
            tiles: tiles.map(|tile| (tile, self.of(tile).to_vec())).collect(),
        }
    }
}

/// What is new in a [`Grove`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GroveChange {
    /// The day it is, counted from the start of 1970.
    pub day: i64,
    /// How many times as fast trees grow as in life.
    pub pace: f64,
    /// All of each tile in which something is new; none where there are none any more.
    pub tiles: Vec<(TileId, Vec<Young>)>,
}

impl GroveChange {
    /// Writes it down.
    pub fn write(&self, w: &mut ByteWriter) {
        w.signed_varint(self.day);
        w.f64(self.pace);
        w.varint(self.tiles.len() as u64);
        for (tile, of) in &self.tiles {
            write_part(w, *tile, of);
        }
    }

    /// Reads one that was written down.
    pub fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let day = r.signed_varint()?;
        let pace = r.f64()?;
        if !(0.0..=1.0e6).contains(&pace) {
            return Err(WireError::UnknownTag(0));
        }
        let count = r.count(4)?;
        if count > MOST_TILES {
            return Err(WireError::BlockTooLarge(count as u64));
        }
        let tiles = (0..count).map(|_| read_part(r)).collect::<Result<_, _>>()?;
        Ok(Self { day, pace, tiles })
    }
}

fn write_part(w: &mut ByteWriter, tile: TileId, of: &[Young]) {
    w.u8(tile.level);
    w.varint(u64::from(tile.x));
    w.varint(u64::from(tile.y));
    w.varint(of.len() as u64);
    for young in of {
        young.write(w);
    }
}

fn read_part(r: &mut ByteReader<'_>) -> Result<(TileId, Vec<Young>), WireError> {
    let level = r.u8()?;
    let (x, y) = (r.varint()?, r.varint()?);
    let number = |v: u64| u32::try_from(v).map_err(|_| WireError::BlockTooLarge(v));
    let tile = TileId::new(level, number(x)?, number(y)?).ok_or(WireError::UnknownTag(level))?;
    let count = r.count(35)?;
    if count > MOST_IN_TILE {
        return Err(WireError::BlockTooLarge(count as u64));
    }
    let of = (0..count)
        .map(|_| Young::read(r))
        .collect::<Result<_, _>>()?;
    Ok((tile, of))
}

fn apart_m(a: GeoPoint, b: GeoPoint) -> f64 {
    let north = a.latitude_deg - b.latitude_deg;
    let east = (a.longitude_deg - b.longitude_deg) * a.latitude_deg.to_radians().cos();
    north.hypot(east) * METRES_A_DEGREE
}

/// Has each that stands in place of a tree of the map go by the place where that stands, for a
/// map that was made anew may have it at another number. Those whose tree is no more are let go.
/// Returns whether anything was changed.
pub fn settle(young: &mut Vec<Young>, mapped: &[Tree]) -> bool {
    let before = young.clone();
    young.retain_mut(|it| {
        let Some(index) = it.in_place_of else {
            return true;
        };
        let is_it = |tree: &Tree| apart_m(tree.point, it.point) <= SAME_WITHIN_M;
        if mapped.get(index as usize).is_some_and(is_it) {
            return true;
        }
        it.in_place_of = mapped.iter().position(is_it).map(|index| index as u32);
        it.in_place_of.is_some()
    });
    *young != before
}

impl BuiltTile {
    /// The trees that the map has here, with what was added to and taken from it, as large as
    /// they are there.
    pub fn mapped_trees(&self) -> &[Tree] {
        match &self.changed.mapped_trees {
            Some(trees) => trees,
            None => &self.trees,
        }
    }

    /// Whether its trees were last made as a [`Grove`] says and not only as the map does.
    pub fn is_growing(&self) -> bool {
        self.changed.mapped_trees.is_some()
    }

    /// Has the trees be as a grove says. Returns the numbers of those that are otherwise now, of
    /// those there were.
    pub fn grow(&mut self, grove: &Grove) -> Vec<u32> {
        let of = grove.of(self.id);
        if of.is_empty() && self.changed.mapped_trees.is_none() {
            return Vec::new();
        }
        let mapped = match self.changed.mapped_trees.take() {
            Some(trees) => trees,
            None => self.trees.clone(),
        };
        let now = trees_with(&mapped, grove, self.id);
        let changed = (0..self.trees.len().max(now.len()))
            .filter(|index| self.trees.get(*index) != now.get(*index))
            .map(|index| index as u32)
            .collect();
        self.trees = now;
        self.changed.mapped_trees = (!of.is_empty()).then_some(mapped);
        changed
    }
}

/// The trees of a tile as a grove says, from those that the map has there.
pub fn trees_with(mapped: &[Tree], grove: &Grove, tile: TileId) -> Vec<Tree> {
    let mut trees = mapped.to_vec();
    for young in grove.of(tile) {
        let tree = young.tree(grove.day, grove.pace);
        match young.in_place_of {
            // What was taken out of the map does not grow there.
            Some(index) => {
                if let Some(old) = trees.get_mut(index as usize).filter(|old| !old.is_gone()) {
                    (old.height_m, old.crown_radius_m) = (tree.height_m, tree.crown_radius_m);
                }
            }
            None => trees.push(tree),
        }
    }
    trees
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;

    fn young(tree: &Tree, in_place_of: Option<u32>) -> Young {
        Young {
            in_place_of,
            point: tree.point,
            base_m: tree.base_m,
            species: tree.species,
            full_height_m: tree.height_m,
            full_crown_m: tree.crown_radius_m,
            since_day: 20_000,
            aged: 1.0,
            by: PlantedBy::Town,
            is_gone: false,
        }
    }

    fn grove(day: i64) -> Grove {
        Grove {
            day,
            pace: 12.0,
            ..Grove::default()
        }
    }

    #[test]
    fn a_tree_grows_from_year_to_year_until_it_is_as_the_map_has_it() {
        for species in TreeSpecies::ALL {
            let shares: Vec<f64> = (0..=60)
                .map(|years| grown_share(species, f64::from(years)))
                .collect();
            assert!(shares.windows(2).all(|pair| pair[0] <= pair[1]));
            assert_eq!((shares[0], shares[60]), (0.0, 1.0));
        }
        let tile = sample();
        let one = young(&tile.trees[0], Some(0));
        let first = one.tree(20_000, 12.0);
        assert!(first.height_m > 0.3 && first.height_m < tile.trees[0].height_m * 0.4);
        assert!(first.crown_radius_m > 0.0);
        // A month is a year where growth is twelve times as fast.
        assert!((one.years(20_061, 12.0) - 3.0).abs() < 0.01);
        assert_eq!(one.tree(40_000, 12.0), tile.trees[0]);
        // A clock that was turned back does not make it younger than it was.
        assert_eq!(one.years(10, 12.0), 1.0);
    }

    #[test]
    fn young_trees_keep_the_numbers_of_all_others() {
        let mut tile = sample();
        let mapped = tile.trees.clone();
        let mut grove = grove(20_000);
        assert!(tile.grow(&grove).is_empty());
        let mut own = young(&mapped[0], None);
        own.by = PlantedBy::Player;
        grove.plant(tile.id, own);
        grove.plant(tile.id, young(&mapped[0], Some(0)));
        grove.plant(tile.id, own);
        let count = mapped.len() as u32;
        assert_eq!(tile.grow(&grove), vec![0, count, count + 1]);
        assert!(tile.trees[0].height_m < mapped[0].height_m);
        assert_eq!(&tile.trees[1..mapped.len()], &mapped[1..]);
        assert_eq!(tile.mapped_trees(), mapped);
        // One that is dug up leaves its place empty.
        let dug = grove.find_mut(tile.id, mapped.len(), count).unwrap();
        dug.is_gone = true;
        assert_eq!(tile.grow(&grove), vec![count]);
        assert!(tile.trees[mapped.len()].is_gone() && !tile.trees[mapped.len() + 1].is_gone());
        // Once all is let go of it is the tile of the map again.
        grove.set(tile.id, Vec::new());
        tile.grow(&grove);
        assert_eq!(tile.trees, mapped);
        assert_eq!(tile, sample());
    }

    #[test]
    fn grown_trees_of_the_map_are_let_go_and_planted_ones_stay() {
        let tile = sample();
        let mut grove = grove(20_000);
        grove.plant(tile.id, young(&tile.trees[0], Some(0)));
        grove.plant(tile.id, young(&tile.trees[0], None));
        assert!(grove.let_grown_go().is_empty());
        grove.day = 60_000;
        assert_eq!(grove.let_grown_go(), vec![tile.id]);
        assert_eq!(grove.of(tile.id).len(), 1);
    }

    #[test]
    fn they_go_by_where_they_stand_when_the_map_is_made_anew() {
        let tile = sample();
        let mut moved = tile.trees.clone();
        let mut other = moved[0];
        other.point.latitude_deg += 0.001;
        moved.insert(0, other);
        let mut of = vec![young(&tile.trees[0], Some(0)), young(&tile.trees[0], None)];
        assert!(!settle(&mut of.clone(), &tile.trees));
        assert!(settle(&mut of, &moved));
        assert_eq!(of[0].in_place_of, Some(1));
        assert!(settle(&mut of, &moved[..1]));
        assert_eq!(of.len(), 1);
    }

    #[test]
    fn it_comes_back_and_half_of_it_does_not() {
        let tile = sample();
        let mut grove = grove(20_000);
        grove.plant(tile.id, young(&tile.trees[0], Some(0)));
        let mut own = young(&tile.trees[0], None);
        (own.by, own.is_gone) = (PlantedBy::Itself, true);
        grove.plant(tile.id, own);
        let mut w = ByteWriter::new();
        grove.write(&mut w);
        let bytes = w.into_bytes();
        assert_eq!(Grove::read(&mut ByteReader::new(&bytes)), Ok(grove.clone()));
        for end in 0..bytes.len() {
            assert!(Grove::read(&mut ByteReader::new(&bytes[..end])).is_err());
        }
        let mut w = ByteWriter::new();
        grove.change_of([tile.id].into_iter()).write(&mut w);
        let bytes = w.into_bytes();
        let change = GroveChange::read(&mut ByteReader::new(&bytes)).unwrap();
        let mut known = Grove::default();
        known.take_over(change);
        assert_eq!(known, grove);
        known.take_over(Grove::default().change_of([tile.id].into_iter()));
        assert_eq!(known, Grove::default());
    }
}
