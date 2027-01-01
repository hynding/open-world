//! What stands on flat roofs: air conditioners, ducts and skylights over shops and offices, and
//! gardens, washing lines and water tanks over flats and houses.
//!
//! The map knows nothing of it. What stands where follows from the building, so that everybody
//! who holds the tile sees the same, and nothing of it is in a tile's file. It keeps clear of the
//! plain machines, of the house over the stair, of where helicopters land and of the edge. A roof
//! with solar panels or a billboard has none of it.

use crate::billboard::with_billboards;
use crate::entrance::{corners_of, pads_on, roof_machines};
use crate::facade::is_house;
use crate::fittings::{Fitting, FittingKind};
use crate::mesh::{Site, variation};
use crate::outdoors::OutdoorKind;
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::solar_tables::has_tables;
use crate::tile::{Building, BuiltTile, Purpose, Roof};
use ow_geo::Geodetic;
use ow_math::polygon::{holds_point, signed_area_m2};
use ow_math::{SeededRng, hypot};
use std::f64::consts::{FRAC_PI_2, PI};

/// The number of the first thing on a roof of a tile, past those of the piles of its piers, and
/// how many numbers each building has.
const FIRST_NUMBER: u32 = 1 << 26;
const TO_A_BUILDING: u32 = 8;
/// The smallest roof that has anything, in square metres, one thing to so much of it, and the
/// most of them on one.
const LEAST_M2: f64 = 90.0;
const TO_A_THING_M2: f64 = 190.0;
const MOST: usize = 5;
/// How low and how high a roof may be, in metres.
const ROOFS_M: (f32, f32) = (2.8, 120.0);
/// The share of houses and of other buildings that have something on their roof.
const SHARE: (f64, f64) = (0.45, 0.85);
/// How many places are tried for each thing.
const TRIES: usize = 7;
/// How far a thing keeps from the edge of the roof, from a machine or the door of a stair there,
/// and from another thing, in metres.
const OFF_EDGE_M: f64 = 1.0;
const OFF_MACHINES_M: f64 = 1.3;
const APART_M: f64 = 0.9;
/// A draw that the other things of a roof do not make.
const SALT: u64 = 0x726f_6f66_0000_0008;

/// A kind, how often it is drawn against the others, and how high a roof has to be for it, in
/// metres.
type Likely = (OutdoorKind, f64, f32);

/// What is over shops, offices, workshops and schools.
const AT_WORK: &[Likely] = &[
    (OutdoorKind::RoofAirUnit, 2.0, 0.0),
    (OutdoorKind::RoofDuctRun, 1.3, 0.0),
    (OutdoorKind::RowOfRoofVents, 1.5, 0.0),
    (OutdoorKind::KitchenExhaustFan, 1.1, 0.0),
    (OutdoorKind::RoofPipes, 1.1, 0.0),
    (OutdoorKind::RoofHatchAndLadder, 0.9, 0.0),
    (OutdoorKind::LongSkylight, 0.9, 0.0),
    (OutdoorKind::PyramidSkylight, 0.7, 0.0),
    (OutdoorKind::SmokeVentDome, 0.7, 0.0),
    (OutdoorKind::RoofDishCluster, 0.4, 0.0),
    (OutdoorKind::HeatPumpRow, 0.6, 0.0),
    (OutdoorKind::RoofCoolingTower, 0.7, 8.0),
    (OutdoorKind::LiftMotorHouse, 0.5, 12.0),
    (OutdoorKind::RoofAntennaMast, 0.35, 12.0),
    (OutdoorKind::WindowCleanersArm, 0.5, 20.0),
    (OutdoorKind::RoofBeehives, 0.1, 0.0),
];

/// What is over flats.
const AT_FLATS: &[Likely] = &[
    (OutdoorKind::HeatPumpRow, 1.3, 0.0),
    (OutdoorKind::RowOfRoofVents, 1.2, 0.0),
    (OutdoorKind::SunTubeHeater, 0.9, 0.0),
    (OutdoorKind::RoofGardenBeds, 0.9, 0.0),
    (OutdoorKind::RoofLounge, 0.9, 0.0),
    (OutdoorKind::RoofWashing, 0.6, 0.0),
    (OutdoorKind::RoofHatchAndLadder, 0.6, 0.0),
    (OutdoorKind::PyramidSkylight, 0.5, 0.0),
    (OutdoorKind::RoofSunSail, 0.5, 0.0),
    (OutdoorKind::RoofDishCluster, 0.35, 0.0),
    (OutdoorKind::RoofYogaDeck, 0.35, 0.0),
    (OutdoorKind::RoofBarHut, 0.3, 0.0),
    (OutdoorKind::RoofWaterDrum, 0.3, 0.0),
    (OutdoorKind::RoofBeehives, 0.2, 0.0),
    (OutdoorKind::PigeonLoft, 0.15, 0.0),
    (OutdoorKind::LiftMotorHouse, 0.5, 10.0),
    (OutdoorKind::RoofAntennaMast, 0.15, 12.0),
];

/// What is over the home of one household.
const AT_HOUSES: &[Likely] = &[
    (OutdoorKind::RowOfRoofVents, 1.3, 0.0),
    (OutdoorKind::LongSkylight, 1.0, 0.0),
    (OutdoorKind::SunTubeHeater, 0.9, 0.0),
    (OutdoorKind::PyramidSkylight, 0.5, 0.0),
    (OutdoorKind::HeatPumpRow, 0.4, 0.0),
    (OutdoorKind::RoofLounge, 0.5, 4.5),
    (OutdoorKind::RoofGardenBeds, 0.4, 4.5),
];

/// What stands on the flat roofs of a tile. One too coarse for its streets to be painted has
/// none.
pub fn roof_things(tile: &BuiltTile) -> Vec<Fitting> {
    if tile.id.level < PAINT_FROM_LEVEL {
        return Vec::new();
    }
    let boards = with_billboards(tile);
    let mut trades = vec![false; tile.buildings.len()];
    for place in &tile.places {
        if let Some(trades) = trades.get_mut(place.building as usize) {
            *trades = true;
        }
    }
    let mut found = Vec::new();
    for ((number, building), trades) in (0_u32..).zip(&tile.buildings).zip(trades) {
        if building.roof == Roof::Flat
            && (ROOFS_M.0..ROOFS_M.1).contains(&building.height_m)
            && !boards.contains(&(number as usize))
        {
            furnish(tile, (number, building, trades), &mut found);
        }
    }
    found
}

/// Whether the thing with this number in a tile is one on a roof.
pub(crate) fn is_on_a_roof(thing: u32) -> bool {
    (FIRST_NUMBER..FIRST_NUMBER << 1).contains(&thing)
}

/// Whether the thing with the number `thing` in a tile is one on the roof of its building
/// `building`.
pub fn is_on_roof_of(building: u32, thing: u32) -> bool {
    let first = FIRST_NUMBER + building.saturating_mul(TO_A_BUILDING);
    (first..first.saturating_add(TO_A_BUILDING)).contains(&thing)
}

fn furnish(
    tile: &BuiltTile,
    (number, building, trades): (u32, &Building, bool),
    found: &mut Vec<Fitting>,
) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let site = Site::at(first, f64::from(building.base_m));
    let corners = corners_of(building, &site);
    let area_m2 = signed_area_m2(&corners);
    if area_m2.is_nan() || area_m2 < LEAST_M2 || has_tables(tile, building, &site) {
        return;
    }
    let height_m = f64::from(building.height_m);
    let is_home = !trades && is_house(building.purpose, height_m, area_m2);
    let kinds = match (is_home, trades, building.purpose) {
        (true, ..) => AT_HOUSES,
        (_, false, Purpose::Flats) => AT_FLATS,
        // A church has a bell up there at most, and a glasshouse nothing.
        (_, _, Purpose::Church | Purpose::Glasshouse) => return,
        _ => AT_WORK,
    };
    let draw = variation(first);
    let mut rng = SeededRng::new(u64::from(draw.to_bits()) ^ SALT);
    if !rng.chance(if is_home { SHARE.0 } else { SHARE.1 }) {
        return;
    }
    let pads = pads_on(tile, &site, f64::from(building.base_m));
    if pads.iter().any(|pad| holds_point(&corners, *pad)) {
        return;
    }
    let mut taken: Vec<(Plan, f64)> = roof_machines(&corners, &pads, (height_m, f64::from(draw)))
        .into_iter()
        .map(|(at, reach_m)| (at, reach_m + OFF_MACHINES_M - APART_M))
        .collect();
    let wanted = ((area_m2 / TO_A_THING_M2).ceil() as usize).min(if is_home { 1 } else { MOST });
    let Some(turned_rad) = longest_wall_rad(&corners) else {
        return;
    };
    let (least, most) = bounds(&corners);
    let mut has: Vec<OutdoorKind> = Vec::new();
    for nth in 0..wanted as u32 {
        let Some(kind) = pick(kinds, building.height_m, &mut rng).filter(|it| !has.contains(it))
        else {
            continue;
        };
        let (long, deep, _) = kind.size_m();
        // Along the walls, or across them.
        let heading_rad = turned_rad + FRAC_PI_2 * rng.index(4) as f64;
        let (sin, cos) = heading_rad.sin_cos();
        let half_m = (long * 0.5 + OFF_EDGE_M, deep * 0.5 + OFF_EDGE_M);
        let reach_m = hypot(long, deep) * 0.5;
        let spot = (0..TRIES)
            .map(|_| (rng.range(least.0, most.0), rng.range(least.1, most.1)))
            .find(|at| {
                let is_apart = (taken.iter()).all(|(other, other_m)| {
                    hypot(other.0 - at.0, other.1 - at.1) > reach_m + other_m + APART_M
                });
                let corner = |right: f64, ahead: f64| {
                    let (right, ahead) = (right * half_m.0, ahead * half_m.1);
                    (
                        at.0 + cos * right + sin * ahead,
                        at.1 - sin * right + cos * ahead,
                    )
                };
                let round = [-1.0, 0.0, 1.0];
                is_apart
                    && (round.iter())
                        .flat_map(|right| round.iter().map(|ahead| corner(*right, *ahead)))
                        .all(|place| holds_point(&corners, place))
            });
        let Some(at) = spot else { continue };
        has.push(kind);
        taken.push((at, reach_m));
        let point = Geodetic::from_ecef(site.world(at.0, at.1, height_m));
        found.push(Fitting {
            number: FIRST_NUMBER + number * TO_A_BUILDING + nth,
            kind: FittingKind::Outdoor(kind),
            point: crate::tile::GeoPoint::new(
                point.longitude_rad.to_degrees(),
                point.latitude_rad.to_degrees(),
            ),
            base_m: building.base_m + building.height_m,
            heading_rad: heading_rad.rem_euclid(2.0 * PI),
        });
    }
}

/// The compass direction of the longest wall, in radians.
fn longest_wall_rad(corners: &[Plan]) -> Option<f64> {
    (corners.iter().zip(corners.iter().cycle().skip(1)))
        .map(|(a, b)| (b.0 - a.0, b.1 - a.1))
        .max_by(|a, b| hypot(a.0, a.1).total_cmp(&hypot(b.0, b.1)))
        .map(|way| way.0.atan2(way.1))
}

/// The least and the most of some places to the east and to the north.
fn bounds(corners: &[Plan]) -> (Plan, Plan) {
    corners.iter().fold(
        ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN)),
        |(least, most), at| {
            (
                (least.0.min(at.0), least.1.min(at.1)),
                (most.0.max(at.0), most.1.max(at.1)),
            )
        },
    )
}

fn pick(kinds: &[Likely], height_m: f32, rng: &mut SeededRng) -> Option<OutdoorKind> {
    let fits = || kinds.iter().filter(|(.., from_m)| height_m >= *from_m);
    let mut left = rng.range(0.0, fits().map(|(_, share, _)| share).sum());
    fits().find_map(|(kind, share, _)| {
        left -= share;
        (left < 0.0).then_some(*kind)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrace::tests::before_a_cafe;
    use crate::tile::{GeoPoint, METRES_PER_DEGREE};

    /// A shop, flats or an office whose first corner is so many metres further east.
    fn of_purpose(purpose: Purpose, moved_m: f64) -> BuiltTile {
        let mut tile = before_a_cafe(14.0);
        tile.places.clear();
        let building = &mut tile.buildings[0];
        building.purpose = purpose;
        building.height_m = 9.0;
        let at = |east_m: f64, north_m: f64| {
            GeoPoint::new(
                -118.4986 + (100.0 + moved_m + east_m) / 92_300.0,
                34.0086 + (20.0 + north_m) / METRES_PER_DEGREE,
            )
        };
        building.footprint = vec![at(0.0, 0.0), at(30.0, 0.0), at(30.0, 24.0), at(0.0, 24.0)];
        tile
    }

    #[test]
    fn what_stands_on_a_roof_is_well_in_from_its_edge_and_apart() {
        let mut kinds = std::collections::BTreeSet::new();
        for purpose in [Purpose::Other, Purpose::Flats] {
            let mut count = 0;
            for nth in 0..30 {
                let tile = of_purpose(purpose, f64::from(nth) * 1.37);
                let found = roof_things(&tile);
                assert_eq!(found, roof_things(&tile));
                count += found.len();
                let building = &tile.buildings[0];
                let site = Site::at(building.footprint[0], f64::from(building.base_m));
                let places: Vec<(Plan, Plan)> = (found.iter())
                    .map(|thing| {
                        let (east, north, _) = site.local(thing.point, f64::from(building.base_m));
                        let (long, deep, _) = thing.kind.size_m();
                        ((east, north), (long, deep))
                    })
                    .collect();
                for (thing, ((east, north), (long, deep))) in found.iter().zip(&places) {
                    assert!(is_on_roof_of(0, thing.number) && !is_on_roof_of(1, thing.number));
                    assert!((thing.base_m - building.base_m - 9.0).abs() < 1e-3);
                    let least_m = long.min(*deep) * 0.5 + OFF_EDGE_M - 0.05;
                    assert!((least_m..30.0 - least_m).contains(east), "{thing:?}");
                    assert!((least_m..24.0 - least_m).contains(north), "{thing:?}");
                    kinds.insert(format!("{:?}", thing.kind));
                }
                for (nth, (a, one)) in places.iter().enumerate() {
                    for (b, other) in &places[nth + 1..] {
                        let reach_m = (hypot(one.0, one.1) + hypot(other.0, other.1)) * 0.5;
                        assert!(hypot(a.0 - b.0, a.1 - b.1) > reach_m);
                    }
                }
            }
            assert!(count > 40, "{purpose:?}: {count}");
        }
        assert!(kinds.len() > 15, "{kinds:?}");
    }

    #[test]
    fn churches_pitched_roofs_and_tiles_from_afar_have_nothing_on_their_roofs() {
        for nth in 0..10 {
            let moved_m = f64::from(nth) * 2.9;
            assert!(roof_things(&of_purpose(Purpose::Church, moved_m)).is_empty());
            let mut tile = of_purpose(Purpose::Other, moved_m);
            tile.buildings[0].roof = Roof::Gabled;
            assert!(roof_things(&tile).is_empty());
        }
    }
}
