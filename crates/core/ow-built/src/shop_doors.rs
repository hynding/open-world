//! What shops and bars put out beside their doors: a rail of cheap clothes, crates of
//! vegetables, a barrel to stand round, a flag that says there is a sale.
//!
//! The map knows nothing of it. It follows from the number of the shop and from what it sells, so
//! that everybody who holds the tile sees the same, and nothing of it is in a tile's file. A shop
//! that does not trade has put nothing out.

use crate::fittings::{Fitting, FittingKind};
use crate::lights::street_lights_in;
use crate::outdoors::OutdoorKind;
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::roof_things::is_on_a_roof;
use crate::shopfront::each_front;
use crate::street_room::StreetRoom;
use crate::terrace::{LEVEL_WITHIN_M, TilePlan, at_the_wall_m, door_places};
use crate::tile::{BuiltTile, GeoPoint};
use crate::wares::Wares;
use ow_geo::Geodetic;
use ow_math::{SeededRng, hypot};

/// The number of the first of these in a tile, past those of what is on its roofs, and how many
/// numbers each building has: one for each side of the door of each of its shops.
const FIRST_NUMBER: u32 = 1 << 27;
const TO_A_BUILDING: u32 = 16;
/// The share of shops with something on the one side of the door and on the other.
const SHARES: [f64; 2] = [0.75, 0.4];
/// How far from the middle of the door a thing begins, and that before a bar, where people stand
/// in the evening, in metres.
const FROM_DOOR_M: f64 = 1.75;
const FROM_BAR_DOOR_M: f64 = 2.05;
/// How far from the wall a thing is, and a sign for those who walk past, in metres.
const OFF_WALL_M: f64 = 0.15;
const SIGN_OFF_WALL_M: f64 = 0.7;
/// How far past the end of the shop's front one may reach, in metres.
const PAST_FRONT_M: f64 = 0.3;
/// How far a thing keeps from the edge of a road, from a tree, from another thing and from the
/// way to a door, in metres.
const FROM_ROADS_M: f64 = 1.5;
const FROM_TREES_M: f64 = 0.5;
const APART_M: f64 = 0.3;
const FROM_DOORS_M: f64 = 1.2;
/// How many kinds are tried beside one door.
const TRIES: usize = 3;
/// A draw that nothing else of a shop makes.
const SALT: u64 = 0x646f_6f72_0000_0008;

/// Before a bar.
const DRINKS: &[OutdoorKind] = &[
    OutdoorKind::BarrelTable,
    OutdoorKind::FlameHeater,
    OutdoorKind::BarChalkboard,
    OutdoorKind::HighBarTable,
    OutdoorKind::DoorRopeAndStand,
    OutdoorKind::KegSeats,
    OutdoorKind::BulbArrowSign,
    OutdoorKind::StandingAshtrayBarrel,
    OutdoorKind::BarrelPlanterPair,
];
/// Before a restaurant.
const KITCHEN: &[OutdoorKind] = &[
    OutdoorKind::BarChalkboard,
    OutdoorKind::BarrelPlanterPair,
    OutdoorKind::FlameHeater,
    OutdoorKind::ShopBenchAndPots,
    OutdoorKind::DogWaterBowl,
];
/// Before a cafe or a baker's.
const BAKERY: &[OutdoorKind] = &[
    OutdoorKind::BasketOfLoaves,
    OutdoorKind::SaleChalkboard,
    OutdoorKind::ShopBenchAndPots,
    OutdoorKind::DogWaterBowl,
    OutdoorKind::BucketsOfBouquets,
];
/// Before a shop for food.
const GROCERIES: &[OutdoorKind] = &[
    OutdoorKind::StackOfVegetableCrates,
    OutdoorKind::BucketsOfBouquets,
    OutdoorKind::PlantsForSale,
    OutdoorKind::CratesOfFlowers,
    OutdoorKind::WaterJugRack,
    OutdoorKind::SaleChalkboard,
    OutdoorKind::FeatherFlag,
];
/// Before a shop for clothes.
const CLOTHES: &[OutdoorKind] = &[
    OutdoorKind::SaleRail,
    OutdoorKind::BargainBin,
    OutdoorKind::SaleChalkboard,
    OutdoorKind::ShopBenchAndPots,
    OutdoorKind::FeatherFlag,
];
/// Before a shop for sports.
const SPORT: &[OutdoorKind] = &[
    OutdoorKind::FeatherFlag,
    OutdoorKind::SaleRail,
    OutdoorKind::BargainBin,
    OutdoorKind::SaleChalkboard,
];
/// Before a shop for tools.
const TOOLS: &[OutdoorKind] = &[
    OutdoorKind::PlantsForSale,
    OutdoorKind::BargainBin,
    OutdoorKind::WaterJugRack,
    OutdoorKind::StackOfSacks,
    OutdoorKind::SaleChalkboard,
];
/// Before any other shop.
const GENERAL: &[OutdoorKind] = &[
    OutdoorKind::BargainBin,
    OutdoorKind::BucketsOfBouquets,
    OutdoorKind::SaleChalkboard,
    OutdoorKind::PlantsForSale,
    OutdoorKind::FeatherFlag,
    OutdoorKind::ShopBenchAndPots,
    OutdoorKind::DogWaterBowl,
];

fn put_out(wares: Wares) -> &'static [OutdoorKind] {
    match wares {
        Wares::Drinks => DRINKS,
        Wares::Kitchen => KITCHEN,
        Wares::Bakery => BAKERY,
        Wares::Groceries => GROCERIES,
        Wares::Clothes => CLOTHES,
        Wares::Sport => SPORT,
        Wares::Tools => TOOLS,
        Wares::General => GENERAL,
    }
}

/// Whether it stands away from the wall, for those who walk past to read.
fn is_sign(kind: OutdoorKind) -> bool {
    matches!(
        kind,
        OutdoorKind::FeatherFlag | OutdoorKind::SaleChalkboard | OutdoorKind::BarChalkboard
    )
}

/// How far anything of a thing is from the middle of its foot at most, in metres.
fn reach_m(kind: FittingKind) -> f64 {
    let (long, deep, _) = kind.size_m();
    hypot(long, deep) * 0.5
}

/// What the shops of a tile have put out beside their doors, each by what it `sells`, given the
/// number tiles store for its kind. All of it keeps clear of the `others` that stand there, of
/// the doors and of whoever walks past. A tile coarser than level 15 has none.
pub fn shop_door_things(
    tile: &BuiltTile,
    others: &[Fitting],
    sells: &dyn Fn(u8) -> Wares,
    room: &StreetRoom,
) -> Vec<Fitting> {
    if tile.id.level < PAINT_FROM_LEVEL || !tile.places.iter().any(|place| place.is_shop()) {
        return Vec::new();
    }
    let plan = TilePlan::of(tile);
    let clear = room.clear(tile);
    let mut taken: Vec<(Plan, f64)> = (others.iter())
        .filter(|other| !is_on_a_roof(other.number))
        .map(|other| (plan.local(other.point), reach_m(other.kind)))
        .collect();
    let lights = street_lights_in(tile, room);
    taken.extend(lights.iter().map(|light| (plan.local(light.point), 0.2)));
    let doors: Vec<Plan> = door_places(tile, &plan);
    let mut found = Vec::new();
    each_front(tile, &|_| 0, |building, site, places, fronts| {
        for (index, layout) in fronts.iter().take(TO_A_BUILDING as usize / 2) {
            let Some(place) = places.get(*index) else {
                continue;
            };
            if !place.letting.stage.trades() {
                continue;
            }
            let Some(base_m) = at_the_wall_m(tile, place)
                .filter(|base_m| f64::from(place.floor_m - base_m).abs() <= LEVEL_WITHIN_M)
            else {
                continue;
            };
            let wares = sells(place.kind);
            let (kinds, front) = (put_out(wares), layout.front(site));
            let mut rng = SeededRng::new(u64::from(place.seed) ^ SALT);
            let near_side = rng.index(2);
            let first = rng.index(kinds.len());
            let from_m = if wares == Wares::Drinks {
                FROM_BAR_DOOR_M
            } else {
                FROM_DOOR_M
            };
            for (nth, share) in SHARES.into_iter().enumerate() {
                let side = near_side ^ nth;
                let is_wanted = rng.next_f64() < share;
                let those = kinds.iter().cycle().skip(first + nth * TRIES).take(TRIES);
                for kind in those.filter(|_| is_wanted) {
                    let (long, deep, _) = kind.size_m();
                    let along_m = from_m + long * 0.5;
                    if along_m + long * 0.5 > layout.reach_m()[side] + PAST_FRONT_M {
                        continue;
                    }
                    let off_m = if is_sign(*kind) {
                        SIGN_OFF_WALL_M
                    } else {
                        OFF_WALL_M
                    };
                    let way = if side == 0 { -1.0 } else { 1.0 };
                    let place_at = |aside: f64, ahead: f64| {
                        let right_m = way * along_m + aside * long * 0.5;
                        let out_m = off_m + deep * 0.5 * (1.0 + ahead);
                        let at = Geodetic::from_ecef(front.at(right_m, 0.0, out_m));
                        GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
                    };
                    let point = place_at(0.0, 0.0);
                    let (at, kind) = (plan.local(point), FittingKind::Outdoor(*kind));
                    let own_m = reach_m(kind);
                    let away_m = |other: &Plan| hypot(other.0 - at.0, other.1 - at.1);
                    let has_room = taken
                        .iter()
                        .all(|(other, reach_m)| away_m(other) > own_m + reach_m + APART_M)
                        && doors
                            .iter()
                            .all(|door| away_m(door) > FROM_DOORS_M + long * 0.5)
                        && [
                            (-1.0, -1.0),
                            (1.0, -1.0),
                            (1.0, 1.0),
                            (-1.0, 1.0),
                            (0.0, 0.0),
                        ]
                        .into_iter()
                        .all(|(aside, ahead)| {
                            let corner = plan.local(place_at(aside, ahead));
                            clear.with_room(corner, None, FROM_ROADS_M, FROM_TREES_M)
                        });
                    if has_room {
                        taken.push((at, own_m));
                        let number =
                            building.wrapping_mul(TO_A_BUILDING) + (*index * 2 + side) as u32;
                        found.push(Fitting {
                            number: FIRST_NUMBER + number % FIRST_NUMBER,
                            kind,
                            point,
                            base_m,
                            heading_rad: front.out.0.atan2(front.out.1),
                        });
                        break;
                    }
                }
            }
        }
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fittings::fittings;
    use crate::terrace::tests::before_a_cafe;

    const ALL: [Wares; 8] = Wares::ALL;

    fn of_seed(seed: u32, wares: Wares) -> (BuiltTile, Vec<Fitting>) {
        let mut tile = before_a_cafe(14.0);
        tile.buildings[0].ground_m = vec![0.0; 4];
        tile.places[0].seed = seed;
        let others = fittings(&tile, &[]);
        let found = shop_door_things(&tile, &others, &|_| wares, &StreetRoom::default());
        (tile, found)
    }

    #[test]
    fn most_shops_have_put_something_out_beside_the_door_and_never_before_it() {
        for wares in ALL {
            let mut has_any = 0;
            for seed in 0..40 {
                let (tile, found) = of_seed(seed, wares);
                has_any += u32::from(!found.is_empty());
                assert_eq!(found, of_seed(seed, wares).1);
                for thing in &found {
                    let north_m = (thing.point.latitude_deg - 34.0086) * 110_900.0;
                    let east_m = (thing.point.longitude_deg + 118.4986) * 92_300.0 - 108.0;
                    let FittingKind::Outdoor(kind) = thing.kind else {
                        panic!("{thing:?}");
                    };
                    assert!(put_out(wares).contains(&kind), "{thing:?}");
                    let (long, deep, _) = kind.size_m();
                    // With its back to the wall, clear of the door, and room to walk past.
                    assert!(north_m + deep * 0.5 < 14.0, "{thing:?}");
                    assert!(north_m - deep * 0.5 > 12.3, "{thing:?}");
                    assert!(east_m.abs() - long * 0.5 > 1.6, "{thing:?} {east_m}");
                    assert_eq!(thing.base_m, tile.buildings[0].base_m);
                }
            }
            assert!((20..=38).contains(&has_any), "{wares:?}: {has_any}");
        }
    }

    #[test]
    fn a_shop_that_does_not_trade_has_nothing_out() {
        let mut tile = before_a_cafe(14.0);
        tile.buildings[0].ground_m = vec![0.0; 4];
        tile.places[0].letting.stage = crate::Stage::Vacant;
        for seed in 0..10 {
            tile.places[0].seed = seed;
            let found = shop_door_things(&tile, &[], &|_| Wares::General, &StreetRoom::default());
            assert!(found.is_empty());
        }
    }
}
