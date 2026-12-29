//! The piles that piers stand on, which can be broken.
//!
//! The map has the outline of a pier's deck and how far down its piles go;
//! where each stands is worked out from that, the same on every computer.

use crate::car_park::point_at;
use crate::docks::PAST_BOATS;
use crate::ladder::is_pier;
use crate::mesh::{Site, local_corners, piles_under};
use crate::tile::{BuiltTile, GeoPoint};
use ow_geo::LocalFrame;

/// The numbers of piles among what stands in a tile start here, past those of
/// the pieces of landmarks, and each building has so many.
const FIRST_PILE: u32 = 1 << 25;
const PILES_A_BUILDING: u32 = 1 << 11;
/// Broken piles are told of beside knocked-in walls: a building with this bit
/// in its number stands for some of the piles of another, one bit each.
const PILES_OF: u32 = 1 << 31;
const PILES_A_RECORD: u32 = u64::BITS;
const RECORDS_A_BUILDING: u32 = PILES_A_BUILDING / PILES_A_RECORD;

/// A pile under a pier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pile {
    /// Its number among what stands in its tile.
    pub number: u32,
    /// Where its middle is.
    pub point: GeoPoint,
    /// How high its foot is, in metres above the ellipsoid.
    pub foot_m: f32,
    /// How long it is from there to the deck, in metres.
    pub long_m: f64,
    /// How thick it is, in metres.
    pub thick_m: f64,
    /// How its sides are turned, in radians from east towards north.
    pub turned_rad: f64,
}

/// Whether a number among what stands in a tile is that of a pile.
pub fn is_a_pile(number: u32) -> bool {
    (FIRST_PILE..PILES_OF).contains(&number)
}

/// The piles of the piers of a tile, whether or not they are broken.
pub fn pier_piles(tile: &BuiltTile) -> Vec<Pile> {
    const { assert!(PAST_BOATS < FIRST_PILE) };
    let mut found = Vec::new();
    for (index, building) in (0..).zip(&tile.buildings) {
        let Some(first) = building.footprint.first().filter(|_| is_pier(building)) else {
            continue;
        };
        let site = Site::at(*first, f64::from(building.base_m));
        let corners = local_corners(building, &site);
        let frame = LocalFrame::at_ecef(site.world(0.0, 0.0, 0.0));
        let deep_m = f64::from(building.roof_height_m);
        let Some(piles) = piles_under(&corners, deep_m) else {
            continue;
        };
        let first_number = FIRST_PILE + index * PILES_A_BUILDING;
        let numbers = first_number..first_number + PILES_A_BUILDING;
        found.extend(numbers.zip(&piles.at).map(|(number, (east, north))| Pile {
            number,
            point: point_at(&frame, (*east, *north)),
            foot_m: building.base_m - building.roof_height_m,
            long_m: deep_m,
            thick_m: piles.half_m * 2.0,
            turned_rad: piles.turned_rad(),
        }));
    }
    found
}

/// The piles that are gone, given by their numbers in order, as what
/// `buildings_mesh_as` and the like take for knocked-in walls: numbers past
/// those of all buildings, in order, each with its bits.
pub fn lost_piles(numbers: impl IntoIterator<Item = u32>) -> Vec<(u32, u64)> {
    let mut records: Vec<(u32, u64)> = Vec::new();
    for number in numbers.into_iter().filter(|number| is_a_pile(*number)) {
        let place = number - FIRST_PILE;
        let (record, bit) = (PILES_OF + place / PILES_A_RECORD, place % PILES_A_RECORD);
        match records.last_mut() {
            Some((last, bits)) if *last == record => *bits |= 1 << bit,
            _ => records.push((record, 1 << bit)),
        }
    }
    records
}

/// Whether a pile of a building is gone, going by such records.
pub(crate) fn pile_is_lost(building: usize, pile: usize, lost_walls: &dyn Fn(u32) -> u64) -> bool {
    let (building, pile) = (building as u32, pile as u32);
    let record = PILES_OF + building * RECORDS_A_BUILDING + pile / PILES_A_RECORD;
    pile < PILES_A_BUILDING && lost_walls(record) & (1 << (pile % PILES_A_RECORD)) != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{buildings_mesh, buildings_mesh_as, buildings_solid};
    use crate::tile::{Building, Roof, tests::sample};

    fn pier() -> BuiltTile {
        let mut tile = sample();
        tile.places.clear();
        tile.buildings.truncate(1);
        let start = tile.buildings[0].footprint[0];
        let corner = |east: f64, north: f64| {
            GeoPoint::new(
                start.longitude_deg + east / 92_300.0,
                start.latitude_deg + north / 110_900.0,
            )
        };
        let deck = Building {
            footprint: vec![
                corner(0.0, 0.0),
                corner(60.0, 0.0),
                corner(60.0, 20.0),
                corner(0.0, 20.0),
            ],
            base_m: 6.0,
            height_m: 1.0,
            roof: Roof::Deck,
            roof_height_m: 9.0,
            ..tile.buildings[0].clone()
        };
        tile.buildings.push(deck);
        tile
    }

    #[test]
    fn broken_piles_are_left_out_of_what_is_drawn() {
        let tile = pier();
        let piles = pier_piles(&tile);
        assert_eq!(piles.len(), 40);
        assert!(piles.iter().all(|pile| is_a_pile(pile.number)));
        assert!((f64::from(piles[0].foot_m) + piles[0].long_m - 6.0).abs() < 1e-4);
        let gone = [piles[3].number, piles[5].number];
        let lost = lost_piles([7, gone[0], gone[1]]);
        assert_eq!(lost.len(), 1);
        let record = |index: u32| {
            let found = lost.iter().find(|(record, _)| *record == index);
            found.map_or(0, |(_, bits)| *bits)
        };
        let whole = buildings_mesh_as(&tile, &|_| 0).triangle_count();
        assert_eq!(
            buildings_mesh_as(&tile, &record).triangle_count(),
            whole - 2 * 8
        );
    }

    #[test]
    fn piles_are_solid_by_themselves() {
        let tile = pier();
        let solid = buildings_solid(&tile, &|_| 0).triangle_count();
        assert_eq!(buildings_mesh(&tile).triangle_count(), solid + 40 * 8);
    }
}
