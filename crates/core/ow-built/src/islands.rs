//! What stands on the floors of shops, with a way round it: a table of jeans, an island of
//! fruit, a pyramid of paint.
//!
//! It follows from the number of the shop and from what it sells, so that everybody who holds the
//! tile sees the same and is stopped by the same. It keeps clear of the way from the door to
//! whoever keeps the shop, of where those stand who come in, and of the stands at the walls.

use crate::goods::Left;
use crate::mesh::{BuiltMesh, SHOP_GLASS, Site};
use crate::paint::PAINT_FROM_LEVEL;
use crate::put_down::{Look, Put};
use crate::ruin::is_fallen;
use crate::shopfront::{Front, each_front_over};
use crate::stock::{LEAST_HIGH_M, stands_in};
use crate::tile::{BuiltTile, Place};
use crate::wares::Wares;
use ow_math::SeededRng;
use ow_props::Prop;

/// A place, or a way, in metres east and north.
type Plan = (f64, f64);

/// How far to either side of the middle of the door the middle of one is, where the room is wide
/// and where it is less so, in metres.
const ASIDE_M: [f64; 2] = [2.9, 2.6];
/// How far in from the door the middle of each row of them is, in metres.
const ROWS_M: [f64; 3] = [2.3, 4.2, 6.1];
/// How far they keep from the walls, where the stands are and people walk, in metres.
const FROM_WALLS_M: f64 = 1.2;
/// The share of the places that have one.
const SHARE: f64 = 0.85;
/// Sets them apart from the other goods, which have the shop's own seed.
const ISLAND_SEED: u64 = 0x0150_1A4D;

/// What stands on the floor of a shop for clothes.
const CLOTHES: &[Look] = &[
    (Prop::TableOfJeans, [89, 111, 153]),
    (Prop::TableOfSweaters, [188, 97, 89]),
    (Prop::RingOfDresses, [206, 89, 149]),
    (Prop::ThreeOnAStep, [89, 144, 149]),
    (Prop::HatsOnATree, [197, 170, 124]),
    (Prop::ShoesOnSteps, [221, 188, 144]),
    (Prop::BagsOnBlocks, [188, 124, 89]),
    (Prop::JewelleryIsland, [144, 105, 75]),
    (Prop::BinsOfSocks, [108, 170, 173]),
];
/// The same of a grocer, whose shop has the finer things too.
const GROCERIES: &[Look] = &[
    (Prop::IslandOfFruit, [149, 188, 105]),
    (Prop::IslandOfVegetables, [177, 139, 97]),
    (Prop::AisleOfCrisps, [215, 89, 69]),
    (Prop::AisleOfTins, [89, 144, 170]),
    (Prop::AisleOfCereal, [229, 177, 69]),
    (Prop::DrinksOnAPallet, [188, 56, 48]),
    (Prop::IslandOfCheese, [206, 188, 158]),
    (Prop::IslandFreezer, [236, 239, 241]),
    (Prop::WineInOpenCrates, [173, 134, 89]),
    (Prop::TableOfWarmBread, [188, 153, 118]),
    (Prop::HairAndSkinCare, [234, 188, 197]),
];
/// The same of a shop for sport.
const SPORT: &[Look] = &[
    (Prop::CageOfBalls, [89, 124, 173]),
    (Prop::RacketIsland, [223, 188, 63]),
    (Prop::WeightsOnAStand, [188, 69, 63]),
    (Prop::BicycleOnAStep, [80, 170, 149]),
    (Prop::SurfIsland, [89, 173, 181]),
    (Prop::TentOnShow, [221, 149, 63]),
    (Prop::TrainersOnAnIsland, [239, 236, 231]),
    (Prop::MatsAndRollers, [149, 111, 173]),
];
/// The same of a shop for tools.
const TOOLS: &[Look] = &[
    (Prop::PyramidOfPaint, [226, 89, 69]),
    (Prop::AisleOfScrews, [221, 149, 56]),
    (Prop::PowerToolsOnShow, [231, 188, 39]),
    (Prop::ToolsForTheGarden, [105, 162, 97]),
    (Prop::AisleOfLamps, [97, 97, 105]),
    (Prop::AisleOfPipes, [149, 153, 162]),
    (Prop::RopesAndChains, [215, 162, 69]),
    (Prop::GrillOnShow, [188, 63, 48]),
    (Prop::SeedsAndPots, [197, 134, 97]),
];
/// The same of a shop that sells whatever else there is.
const GENERAL: &[Look] = &[
    (Prop::IslandOfToys, [226, 105, 89]),
    (Prop::TableOfNewBooks, [134, 97, 69]),
    (Prop::PhonesToTry, [231, 231, 234]),
    (Prop::CandlesAndScents, [218, 200, 177]),
    (Prop::PotsAndPansIsland, [200, 80, 63]),
    (Prop::AisleOfPaper, [105, 158, 184]),
    (Prop::SouvenirsOnAnIsland, [243, 206, 149]),
    (Prop::PlantsOnATable, [188, 139, 111]),
    (Prop::RecordsInBins, [149, 108, 75]),
];

/// What stands on the floor of a shop that sells this. Bars, bakers and restaurants have tables.
fn kinds(wares: Wares) -> &'static [Look] {
    match wares {
        Wares::Clothes => CLOTHES,
        Wares::Groceries => GROCERIES,
        Wares::Sport => SPORT,
        Wares::Tools => TOOLS,
        Wares::General => GENERAL,
        Wares::Bakery | Wares::Kitchen | Wares::Drinks => &[],
    }
}

/// What stands on the floor of the shop behind `street`, whose room has these corners.
pub(crate) fn islands(street: &Front<'_>, room: &[Plan], wares: Wares, seed: u32) -> Vec<Put> {
    let kinds = kinds(wares);
    let mut rng = SeededRng::new(u64::from(seed) ^ ISLAND_SEED);
    let mut next = rng.index(kinds.len().max(1));
    let inward = (-street.out.0, -street.out.1);
    let mut found = Vec::new();
    for in_m in ROWS_M {
        for side in [1.0, -1.0] {
            let (is_wanted, look) = (rng.chance(SHARE), kinds.get(next % kinds.len().max(1)));
            let Some(look) = look.filter(|_| is_wanted) else {
                continue;
            };
            let put = ASIDE_M.into_iter().find_map(|aside_m| {
                let right_m = side * aside_m;
                let put = Put {
                    look: *look,
                    at: (
                        street.middle.0 + inward.1 * right_m + inward.0 * in_m,
                        street.middle.1 - inward.0 * right_m + inward.1 * in_m,
                    ),
                    front: street.out,
                    foot_m: street.floor_m,
                };
                put.fits(room, &[], FROM_WALLS_M).then_some(put)
            });
            if let Some(put) = put {
                found.push(put);
                next += 1;
            }
        }
    }
    found
}

/// Adds what stops people on the floors of the shops of a tile: a box for each thing there that
/// has not been knocked over. A shop with a wall knocked in has nothing left.
pub fn add_solid_islands(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    sells: &dyn Fn(&Place) -> Wares,
) {
    each_island(tile, lost_walls, sells, |site, put| {
        put.add_boxed(mesh, site)
    });
}

/// Gives what stands on the floors of the shops of a tile one after the other.
fn each_island(
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    sells: &dyn Fn(&Place) -> Wares,
    mut take: impl FnMut(&Site, &Put),
) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    each_front_over(
        LEAST_HIGH_M,
        tile,
        lost_walls,
        |number, site, places, fronts| {
            let ([place], [(_, layout)]) = (places, fronts) else {
                return;
            };
            let lost = lost_walls(number);
            let is_shut = lost & ((1 << SHOP_GLASS) - 1) != 0 || is_fallen(lost);
            let building = tile.buildings.get(number as usize);
            let Some(building) = building.filter(|_| !is_shut && place.letting.stage.trades())
            else {
                return;
            };
            let (street, room, stands) = stands_in(building, site, layout);
            let first = stands.len() as u32;
            let puts = islands(&street, &room, sells(place), place.seed);
            for (stand, put) in (first..).zip(puts) {
                if !Left::of(lost_walls, number, stand).is_down {
                    take(site, &put);
                }
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interior::touch;
    use ow_math::polygon::holds_point;

    /// A shop whose door is at the middle and looks north, with its room this wide and deep.
    fn shop(wide_m: f64, deep_m: f64, wares: Wares, seed: u32) -> (Vec<Plan>, Vec<Put>) {
        let site = Site::at(crate::tile::GeoPoint::new(-118.4986, 34.0086), 12.0);
        let half = wide_m * 0.5;
        let room = vec![(-half, 0.0), (half, 0.0), (half, deep_m), (-half, deep_m)];
        let street = Front::within(&site, (0.0, 0.0), ((1.0, 0.0), (0.0, -1.0)), 0.2);
        let found = islands(&street, &room, wares, seed);
        (room, found)
    }

    #[test]
    fn the_way_to_the_keeper_and_round_everything_is_clear() {
        let way = [(-1.75, 0.0), (1.75, 0.0), (1.75, 8.0), (-1.75, 8.0)];
        for wares in Wares::ALL {
            let mut kinds_seen = Vec::new();
            for seed in 0..60 {
                let (room, found) = shop(12.0, 8.0, wares, seed);
                for (index, put) in found.iter().enumerate() {
                    let ring = put.ring(0.0);
                    assert!(!touch(&ring, &way), "{put:?}");
                    assert!(
                        put.ring(1.0)
                            .iter()
                            .all(|corner| holds_point(&room, *corner)),
                        "{put:?}"
                    );
                    for other in &found[..index] {
                        assert!(!touch(&put.ring(0.9), &other.ring(0.0)), "{put:?}");
                        assert_ne!(put.look.0, other.look.0);
                    }
                    kinds_seen.push(put.look.0);
                }
            }
            let all = kinds(wares);
            assert!(all.iter().all(|(prop, _)| kinds_seen.contains(prop)));
            let (wide, low) = (shop(12.0, 8.0, wares, 1).1, shop(6.0, 5.0, wares, 1).1);
            assert_eq!(wide.len() > 3, !all.is_empty(), "{wares:?}");
            assert!(low.is_empty());
        }
    }

    #[test]
    fn a_shop_stops_people_where_its_goods_stand_until_a_wall_is_knocked_in() {
        let mut tile = crate::tile::tests::sample();
        tile.id.level = PAINT_FROM_LEVEL;
        let count = |lost: u64, wares: Wares| {
            let (mut mesh, mut puts) = (BuiltMesh::new(&tile), 0);
            add_solid_islands(&mut mesh, &tile, &|_| lost, &|_| wares);
            each_island(&tile, &|_| lost, &|_| wares, |_, _| puts += 1);
            assert_eq!(mesh.triangle_count(), puts * 12);
            puts
        };
        assert!(count(0, Wares::Tools) > 1);
        assert_eq!(count(0, Wares::Kitchen), 0);
        assert_eq!(count(1, Wares::Tools), 0);
    }
}
