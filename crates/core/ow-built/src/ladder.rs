//! Ladders down the sides of piers, for whoever is in the water.
//!
//! The map has the outline of a pier's deck and how far its piles go down. Where
//! the ladders are it does not say, so one is put in the middle of every long
//! stretch of its edge that has water under it, and more along the longest.

use crate::mesh::{BuiltMesh, Site, linear, local_corners};
use crate::sun_roof::is_sun_roof;
use crate::tile::{Building, BuiltTile, Roof};
use ow_math::polygon::{holds_point, signed_area_m2};
use ow_math::{DVec3, length_2d};

/// The shortest edge of a deck that has a ladder, in metres, and how far apart
/// they are along a longer one.
const EDGE_M: f64 = 9.0;
const APART_M: f64 = 45.0;
/// The smallest deck that is a pier and not a float or a roof, in square metres.
const PIER_M2: f64 = 120.0;
/// Its piles go down at least as low as this, in metres above the ellipsoid: into
/// the sea.
const PILES_TO_M: f64 = -0.5;
/// How far down a ladder goes, in metres above the ellipsoid: under the lowest
/// water there is.
const DOWN_TO_M: f64 = -1.6;
/// The least a deck stands over that, in metres, to be worth a ladder.
const TALL_M: f64 = 2.5;
/// How far outside an edge it is looked whether another deck goes on there, in
/// metres.
const BESIDE_M: f64 = 1.2;
/// How far the ladder stands off the deck, in metres.
const OFF_M: f64 = 0.16;
/// Half the distance between its rails, how far its rungs are apart, how thick
/// either is and how far the rails go on over the deck, in metres.
const HALF_WIDE_M: f64 = 0.23;
const RUNGS_M: f64 = 0.3;
const THICK_M: f64 = 0.045;
const OVER_DECK_M: f64 = 1.05;
/// Galvanised steel, as sRGB.
const STEEL: [u8; 3] = [142, 146, 146];

/// A ladder down the side of a pier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ladder {
    /// Where it meets the edge of the deck, at the height of the deck, in
    /// Earth-centred metres.
    pub top: DVec3,
    /// The level unit direction from the ladder on to the deck.
    pub inward: DVec3,
    /// Up there, as a unit direction.
    pub up: DVec3,
    /// How far down from the deck it goes, in metres.
    pub tall_m: f64,
}

/// Whether a building is the deck of a pier.
pub(crate) fn is_pier(building: &Building) -> bool {
    building.roof == Roof::Deck
        && !is_sun_roof(building)
        && f64::from(building.base_m - building.roof_height_m) <= PILES_TO_M
        && f64::from(building.base_m + building.height_m) - DOWN_TO_M >= TALL_M
}

/// The ladders of a tile.
pub fn ladders(tile: &BuiltTile) -> Vec<Ladder> {
    let decks: Vec<&Building> = tile
        .buildings
        .iter()
        .filter(|building| is_pier(building))
        .collect();
    let mut found = Vec::new();
    for deck in &decks {
        let Some(first) = deck.footprint.first() else {
            continue;
        };
        let deck_m = f64::from(deck.base_m + deck.height_m);
        let site = Site::at(*first, deck_m);
        let corners = local_corners(deck, &site);
        let area_m2 = signed_area_m2(&corners);
        if area_m2.abs() < PIER_M2 {
            continue;
        }
        // The other decks as this one's site has them.
        let others: Vec<Vec<(f64, f64)>> = decks
            .iter()
            .filter(|other| !std::ptr::eq(**other, *deck))
            .map(|other| local_corners(other, &site))
            .collect();
        for (index, from) in corners.iter().enumerate() {
            let Some(to) = corners.get((index + 1) % corners.len()) else {
                continue;
            };
            let (east, north) = (to.0 - from.0, to.1 - from.1);
            let length = length_2d(east, north);
            if length < EDGE_M {
                continue;
            }
            let along = (east / length, north / length);
            // The deck is to the left of an edge that runs counter-clockwise.
            let side = area_m2.signum();
            let inward = (-along.1 * side, along.0 * side);
            let count = (length / APART_M).ceil().max(1.0);
            for number in 0..count as u32 {
                let at_m = length * (f64::from(number) + 0.5) / count;
                let (x, y) = (from.0 + along.0 * at_m, from.1 + along.1 * at_m);
                let outside = (x - inward.0 * BESIDE_M, y - inward.1 * BESIDE_M);
                if others.iter().any(|other| holds_point(other, outside)) {
                    continue;
                }
                let top = site.world(x, y, 0.0);
                let up = site.world(x, y, 1.0) - top;
                found.push(Ladder {
                    top,
                    inward: site.world(x + inward.0, y + inward.1, 0.0) - top,
                    up,
                    tall_m: deck_m - DOWN_TO_M,
                });
            }
        }
    }
    found
}

/// Adds the ladders of a tile to its mesh.
pub(crate) fn add_ladders(mesh: &mut BuiltMesh, tile: &BuiltTile) {
    let color = linear(STEEL, 1.0);
    for ladder in ladders(tile) {
        let aside = ladder.inward.cross(ladder.up);
        let middle = ladder.top - ladder.inward * OFF_M;
        let at = |across: f64, up: f64| middle + aside * across + ladder.up * up;
        let mut bar = |from: DVec3, to: DVec3, wide: DVec3| {
            let (a, b) = (wide * (THICK_M * 0.5), ladder.inward * (THICK_M * 0.5));
            let ring = [a + b, b - a, (a + b) * -1.0, a - b];
            for side in 0..ring.len() {
                let (one, next) = (ring[side], ring[(side + 1) % ring.len()]);
                mesh.quad([from + one, from + next, to + next, to + one], color);
            }
        };
        for across in [-HALF_WIDE_M, HALF_WIDE_M] {
            bar(at(across, -ladder.tall_m), at(across, OVER_DECK_M), aside);
        }
        let rungs = (ladder.tall_m / RUNGS_M) as u32;
        for rung in 0..=rungs {
            let up = -f64::from(rung) * RUNGS_M;
            bar(at(-HALF_WIDE_M, up), at(HALF_WIDE_M, up), ladder.up);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::GeoPoint;
    use ow_geo::TileId;

    /// A pier 60 m from west to east and 12 m wide, its deck 6 m up and its piles
    /// down to `piles_m`.
    fn pier(west_deg: f64, piles_m: f32) -> Building {
        let (long, wide) = (60.0 / 92_000.0, 12.0 / 111_000.0);
        let corner = |east, north| GeoPoint::new(west_deg + east, 34.0 + north);
        Building {
            footprint: vec![
                corner(0.0, 0.0),
                corner(long, 0.0),
                corner(long, wide),
                corner(0.0, wide),
            ],
            base_m: 5.5,
            height_m: 0.5,
            roof: Roof::Deck,
            roof_height_m: 5.5 - piles_m,
            wall_color: [120, 100, 80],
            roof_color: [120, 100, 80],
            purpose: crate::Purpose::Other,
            style: crate::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        }
    }

    fn tile(buildings: Vec<Building>) -> BuiltTile {
        let mut tile = BuiltTile::empty(TileId::containing(
            14,
            34.0_f64.to_radians(),
            -118.5_f64.to_radians(),
        ));
        tile.buildings = buildings;
        tile
    }

    #[test]
    fn a_pier_has_ladders_down_its_sides_that_lead_on_to_its_deck() {
        let tile = tile(vec![pier(-118.5, -3.0)]);
        let found = ladders(&tile);
        // Two along either long side, and one at either end.
        assert_eq!(found.len(), 6);
        let middle = found
            .iter()
            .fold(DVec3::ZERO, |sum, ladder| sum + ladder.top)
            / found.len() as f64;
        for ladder in &found {
            assert!((ladder.inward.length() - 1.0).abs() < 1e-6);
            assert!(ladder.inward.dot(ladder.up).abs() < 1e-6);
            assert!(ladder.inward.dot(middle - ladder.top) > 0.0);
            assert!((ladder.tall_m - 7.6).abs() < 1e-3);
        }
    }

    #[test]
    fn a_deck_on_dry_land_has_none_and_nor_has_the_joint_of_two() {
        assert_eq!(ladders(&tile(vec![pier(-118.5, 2.0)])), []);
        let next = -118.5 + 60.0 / 92_000.0;
        let two = tile(vec![pier(-118.5, -3.0), pier(next, -3.0)]);
        assert_eq!(ladders(&two).len(), 10);
    }
}
