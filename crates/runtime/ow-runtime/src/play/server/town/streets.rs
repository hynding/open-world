//! The streets of every tile there is, with a circle round those of each tile: players far
//! apart have hundreds of tiles between them, and what is asked about one place is looked for
//! near it only.

use super::Stretch;
use ow_geo::{GeoRect, Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, hypot};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;

/// The level of the squares on the ground that streets are sorted into: 150 metres.
const SQUARES_LEVEL: u8 = 17;
/// How far from the middle of a street is still in a square it is listed in, in metres.
pub(super) const LISTED_WITHIN_M: f64 = 80.0;

/// What is left of a circle for how much the ground curves and for heights, in metres.
const ROOM_M: f64 = 20.0;
/// How far from the edge of a street people on the pavement beside it are at most, in metres.
const BESIDE_M: f64 = 10.0;

/// A circle on the ground.
#[derive(Debug, Clone, Copy)]
struct Circle {
    frame: LocalFrame,
    reach_m: f64,
}

impl Circle {
    /// The circle round all of these streets. None for none of them.
    fn around(list: &[Stretch]) -> Option<Self> {
        let frame = LocalFrame::at(list.first()?.middle());
        let reach_m = list
            .iter()
            .map(|stretch| {
                let local = frame.to_local(stretch.middle().to_ecef());
                hypot(local.x, local.z) + stretch.reach_m()
            })
            .fold(0.0, f64::max);
        Some(Self { frame, reach_m })
    }

    fn may_reach(&self, place: DVec3, within_m: f64) -> bool {
        let local = self.frame.to_local(place);
        hypot(local.x, local.z) < self.reach_m + within_m + ROOM_M
    }
}

/// The squares that somebody within [`LISTED_WITHIN_M`] of the middle of a street may be in.
fn squares_of(stretch: &Stretch) -> BTreeSet<TileId> {
    let mut found = BTreeSet::new();
    let places = stretch.line.iter().map(|(east, north)| {
        let at = stretch.frame.to_world(DVec3::new(*east, 0.0, -north));
        Geodetic::from_ecef(at)
    });
    let places: Vec<Geodetic> = places.collect();
    for pair in places.windows(2) {
        let [from, to] = pair else { continue };
        let (a, b) = (
            GeoRect::around(*from, LISTED_WITHIN_M + ROOM_M),
            GeoRect::around(*to, LISTED_WITHIN_M + ROOM_M),
        );
        let first = TileId::containing(
            SQUARES_LEVEL,
            a.south_rad.min(b.south_rad),
            a.west_rad.min(b.west_rad),
        );
        let last = TileId::containing(
            SQUARES_LEVEL,
            a.north_rad.max(b.north_rad),
            a.east_rad.max(b.east_rad),
        );
        for x in first.x..=last.x {
            let squares = (first.y..=last.y).map(|y| TileId { x, y, ..first });
            found.extend(squares);
        }
    }
    found
}

/// The streets by tile, in the order of their addresses.
#[derive(Default)]
pub(super) struct StreetMap {
    tiles: BTreeMap<TileId, Vec<Stretch>>,
    circles: BTreeMap<TileId, Option<Circle>>,
    /// The streets that pass each square or near it, by tile and number, in that order.
    squares: BTreeMap<TileId, Vec<(TileId, u32)>>,
    /// How far from the middle of its road the edge of the widest there has been is, in metres.
    widest_m: f64,
}

impl Deref for StreetMap {
    type Target = BTreeMap<TileId, Vec<Stretch>>;

    fn deref(&self) -> &Self::Target {
        &self.tiles
    }
}

impl StreetMap {
    /// Takes the streets of a tile that has arrived.
    pub(super) fn insert(&mut self, tile: TileId, list: Vec<Stretch>) {
        self.remove(&tile);
        self.circles.insert(tile, Circle::around(&list));
        for (number, stretch) in (0_u32..).zip(&list) {
            self.widest_m = self.widest_m.max(stretch.side_m);
            for square in squares_of(stretch) {
                let listed = self.squares.entry(square).or_default();
                let at = listed.partition_point(|known| *known < (tile, number));
                listed.insert(at, (tile, number));
            }
        }
        self.tiles.insert(tile, list);
    }

    /// None has its edge farther from the middle of its road than this, in metres.
    pub(super) fn widest_m(&self) -> f64 {
        self.widest_m
    }

    /// Forgets those of a tile that has gone.
    pub(super) fn remove(&mut self, tile: &TileId) {
        self.circles.remove(tile);
        let Some(list) = self.tiles.remove(tile) else {
            return;
        };
        for square in list.iter().flat_map(squares_of) {
            if let Some(listed) = self.squares.get_mut(&square) {
                listed.retain(|(of, _)| of != tile);
                if listed.is_empty() {
                    self.squares.remove(&square);
                }
            }
        }
    }

    pub(super) fn get_mut(&mut self, tile: &TileId) -> Option<&mut Vec<Stretch>> {
        self.tiles.get_mut(tile)
    }

    /// The streets of each tile, for what changes on them. Where they are never does.
    pub(super) fn tiles_mut(&mut self) -> impl Iterator<Item = (&TileId, &mut Vec<Stretch>)> {
        self.tiles.iter_mut()
    }

    /// The tiles with a street whose middle may be within so many metres of a place, which is in
    /// Earth-centred metres.
    pub(super) fn tiles_near(
        &self,
        place: DVec3,
        within_m: f64,
    ) -> impl Iterator<Item = (&TileId, &Vec<Stretch>)> {
        let near = self.circles.iter().filter(move |(_, circle)| {
            circle.is_some_and(|circle| circle.may_reach(place, within_m))
        });
        near.filter_map(|(tile, _)| self.tiles.get_key_value(tile))
    }

    /// The streets of each tile as [`Self::tiles_mut`] gives them, with those of `places` that may
    /// be within so many metres of something on or beside one of them. Tiles by which none is are
    /// left out. Places are in Earth-centred metres.
    pub(super) fn tiles_mut_by<'a>(
        &'a mut self,
        places: &'a [DVec3],
        within_m: f64,
    ) -> impl Iterator<Item = (&'a TileId, &'a mut Vec<Stretch>, Vec<DVec3>)> {
        let within_m = within_m + self.widest_m + BESIDE_M;
        let circles = &self.circles;
        self.tiles.iter_mut().filter_map(move |(tile, list)| {
            let circle = circles.get(tile).copied().flatten()?;
            let by = places.iter().copied();
            let by: Vec<DVec3> = by.filter(|at| circle.may_reach(*at, within_m)).collect();
            (!by.is_empty()).then_some((tile, list, by))
        })
    }

    /// The streets whose middle may be within [`LISTED_WITHIN_M`] of a place, each with its tile
    /// and its number there, in the order of those.
    pub(super) fn by(&self, at: Geodetic) -> impl Iterator<Item = (TileId, usize, &Stretch)> {
        let square = TileId::containing(SQUARES_LEVEL, at.latitude_rad, at.longitude_rad);
        let listed = self.squares.get(&square).into_iter().flatten();
        // Those of one tile come one after the other.
        let mut last: Option<(TileId, &Vec<Stretch>)> = None;
        listed.filter_map(move |(tile, number)| {
            let known = last.filter(|(of, _)| of == tile);
            let list = known
                .map(|(_, list)| list)
                .or_else(|| self.tiles.get(tile))?;
            last = Some((*tile, list));
            let number = *number as usize;
            Some((*tile, number, list.get(number)?))
        })
    }
}
