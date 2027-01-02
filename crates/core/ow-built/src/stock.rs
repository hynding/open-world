//! What stands along the walls of shops inside, for whoever comes in.
//!
//! The goods are of the kind in the shop's windows, on stands of the same make, with a
//! cupboard under each. They only show: nobody runs into them.

use crate::display::{Block, FRAME_OUT_M, Sells, WOOD, add_frame, add_goods, side_by_side};
use crate::goods::{Island, Left, ShopStand, goods_of, goods_on};
use crate::islands::islands;
use crate::machines::Machine;
use crate::mesh::{BuiltMesh, SHOP_GLASS, Site, WALL_THICKNESS_M, linear, local_corners};
use crate::paint::PAINT_FROM_LEVEL;
use crate::room::{ASIDE_M, Behind, DEEP_M};
use crate::ruin::is_fallen;
use crate::shopfront::{FRAME_M, Front, HEIGHT_M, Layout, each_front_over, layouts};
use crate::tile::{Building, BuiltTile, Place};
use crate::wares::{Counter, Stand, Wares};
use ow_math::polygon::signed_area_m2;
use ow_math::{SeededRng, hypot};
use ow_props::Prop;

/// A building lower than this above its floor has no room for a stand, in metres. Those too low
/// for a window to the street have goods inside all the same.
pub(crate) const LEAST_HIGH_M: f64 = 2.5;
/// How wide a stand is with the room beside it, and how much of that is room, in metres.
const STAND_M: f64 = 2.6;
const BETWEEN_M: f64 = 0.3;
/// How far the stands keep from the corners of the room, in metres.
const FROM_CORNER_M: f64 = 0.4;
/// How far the middle of a stand is from the middle of the door, in metres.
const FROM_DOOR_M: f64 = 2.6;
/// The most stands in a shop. Those farthest in come first: they are seen through the
/// door, behind whoever keeps the shop.
const MOST: usize = 7;
/// How dark the back of a stand is, as a share of its wood.
const BACK_SHADE: f32 = 0.55;

/// Sets the goods inside apart from those in the windows, which have the shop's own seed.
const STOCK_SEED: u64 = 0x0570_CC5E;

/// A place, or a way, in metres east and north.
type Plan = (f64, f64);

fn apart(a: Plan, b: Plan) -> f64 {
    hypot(a.0 - b.0, a.1 - b.1)
}

/// Where stands have room in a room with these corners, counter-clockwise from above: the
/// middle of each at the wall, the way along the wall and how wide it may be, in metres.
fn stands(room: &[Plan], behind: Behind) -> Vec<(Plan, Plan, f64)> {
    let mut found = Vec::new();
    for (from, to) in room.iter().zip(room.iter().cycle().skip(1)) {
        let length_m = apart(*from, *to);
        let stretch = (FROM_CORNER_M, length_m - FROM_CORNER_M);
        if stretch.1 - stretch.0 < STAND_M {
            continue;
        }
        let along = ((to.0 - from.0) / length_m, (to.1 - from.1) / length_m);
        // The wall with the door in it is for the windows.
        let to_door = (behind.door.0 - from.0, behind.door.1 - from.1);
        if (to_door.0 * along.1 - to_door.1 * along.0).abs() < FROM_CORNER_M {
            continue;
        }
        for (at, wide) in side_by_side(stretch, STAND_M) {
            let middle = (from.0 + along.0 * at, from.1 + along.1 * at);
            if apart(middle, behind.door) >= FROM_DOOR_M {
                found.push((middle, along, wide - BETWEEN_M));
            }
        }
    }
    let far = |at: &Plan| {
        (at.0 - behind.door.0) * behind.inward.0 + (at.1 - behind.door.1) * behind.inward.1
    };
    found.sort_by(|a, b| far(&b.0).total_cmp(&far(&a.0)));
    found.truncate(MOST);
    found
}

/// The shop window a room lies behind, the corners of that room, and where stands have room in it,
/// as from [`stands`].
pub(crate) fn stands_in<'a>(
    building: &Building,
    site: &'a Site,
    layout: &Layout,
) -> (Front<'a>, Vec<Plan>, Vec<(Plan, Plan, f64)>) {
    let mut corners = local_corners(building, site);
    if signed_area_m2(&corners) < 0.0 {
        corners.reverse();
    }
    let street = layout.front(site);
    let behind = Behind {
        door: street.middle,
        inward: (-street.out.0, -street.out.1),
        deep_m: DEEP_M,
        aside_m: ASIDE_M,
    };
    let room = behind.outline(&corners);
    let found = stands(&room, behind);
    (street, room, found)
}

/// The coolers along the walls of the shops of a tile.
pub(crate) fn coolers(
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    sells: &dyn Fn(&Place) -> Wares,
) -> Vec<Machine> {
    let mut found = Vec::new();
    if tile.id.level < PAINT_FROM_LEVEL {
        return found;
    }
    each_front_over(
        LEAST_HIGH_M,
        tile,
        lost_walls,
        |number, site, places, fronts| {
            let ([place], [(_, layout)]) = (places, fronts) else {
                return;
            };
            if !place.letting.stage.trades() {
                return;
            }
            let walls_lost = lost_walls(number) & ((1 << SHOP_GLASS) - 1);
            let is_shut = walls_lost != 0 || is_fallen(lost_walls(number));
            let wares = sells(place);
            let building = tile.buildings.get(number as usize);
            let Some(building) = building.filter(|_| !is_shut && wares == Wares::Groceries) else {
                return;
            };
            let (street, _, stands) = stands_in(building, site, layout);
            for (number, (at, along, _)) in stands.into_iter().enumerate() {
                let stand = wares.stand(number, place.seed);
                if !stand.is_some_and(Stand::has_coolers) {
                    continue;
                }
                let size = Prop::DrinksCooler.size_m();
                let out_m = WALL_THICKNESS_M + f64::from(size.z) * 0.5;
                let (east, north) = (at.0 - along.1 * out_m, at.1 + along.0 * out_m);
                let up_m = street.floor_m + f64::from(size.y) * 0.5;
                found.push(Machine {
                    prop: Prop::DrinksCooler,
                    at: site.world(east, north, up_m),
                });
            }
        },
    );
    found
}

/// The wall behind a stand as from [`stands`], and the stretch of it that the stand takes.
fn wall_of<'a>(
    site: &'a Site,
    street: &Front<'_>,
    (at, along, wide): &(Plan, Plan, f64),
) -> (Front<'a>, Plan) {
    let inward = (-along.1, along.0);
    let middle = (
        at.0 + inward.0 * WALL_THICKNESS_M,
        at.1 + inward.1 * WALL_THICKNESS_M,
    );
    // Seen from the room, right is against the way the corners run.
    let ways = ((-along.0, -along.1), inward);
    let wall = Front::within(site, middle, ways, street.floor_m);
    (wall, (-wide * 0.5, wide * 0.5))
}

/// The stretch of a stand that its shelves take, between the sides of its frame.
fn on_shelves(across: Plan) -> Plan {
    (across.0 + FRAME_M * 0.5, across.1 - FRAME_M * 0.5)
}

/// The next stand of the shop in a building, see [`crate::next_shop_stand`].
pub(crate) fn in_shop(
    tile: &BuiltTile,
    building: u32,
    lost_walls: &dyn Fn(u32) -> u64,
    wares: Wares,
    so_far: &mut Stocking,
) -> Option<ShopStand> {
    let own = tile.buildings.get(building as usize)?;
    let places: Vec<&Place> = tile
        .places
        .iter()
        .filter(|place| place.building == building && place.is_shop())
        .collect();
    let lost = lost_walls(building);
    let is_shut = lost & ((1 << SHOP_GLASS) - 1) != 0 || is_fallen(lost);
    let [place] = places[..] else {
        return None;
    };
    if is_shut || !place.letting.stage.trades() {
        return None;
    }
    let site = Site::at(own.footprint.first().copied()?, f64::from(own.base_m));
    let fronts = layouts(own, &places, lost, LEAST_HIGH_M);
    let [(_, layout)] = &fronts[..] else {
        return None;
    };
    let (street, room, stands) = stands_in(own, &site, layout);
    let mut rng =
        (so_far.rng.take()).unwrap_or_else(|| SeededRng::new(u64::from(place.seed) ^ STOCK_SEED));
    let number = so_far.next;
    so_far.next += 1;
    let found = if let Some(at) = stands.get(number) {
        let (wall, across) = wall_of(&site, &street, at);
        let stand = wares.stand(number, place.seed)?;
        let across = match stand {
            Stand::Pieces(..) => across,
            Stand::Shelves(..) => on_shelves(across),
        };
        let wall = &wall;
        let stood = Counter { wall, across }.stood(stand, &mut rng);
        ShopStand {
            stand: number as u32,
            goods: goods_of(&stood, &|[right, up, out]| wall.at(right, up, out)),
            island: None,
        }
    } else {
        let islands = islands(&street, &room, wares, place.seed);
        let put = islands.get(number - stands.len())?;
        ShopStand {
            stand: number as u32,
            goods: goods_on(put, &site),
            island: Some(Island {
                prop: put.look.0,
                color: put.look.1,
                foot: put.world(&site, [0.0; 3]),
                heading_rad: put.front.0.atan2(put.front.1),
            }),
        }
    };
    so_far.rng = Some(rng);
    Some(found)
}

/// Adds the stands with goods along the walls of the shops in a tile that have a room of
/// their own, and what stands on their floors. Whoever is near sees models of what is sold and the rest see boxes of the same
/// colours; a shop with a wall knocked in has none left.
pub fn add_stock(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    sells: Sells<'_>,
) {
    add_stands(mesh, tile, lost_walls, sells, None);
}

/// How far the stands of a shop have been added, see [`add_next_stand`].
#[derive(Default)]
pub struct Stocking {
    next: usize,
    /// The stands draw lots one after the other.
    rng: Option<SeededRng>,
}

/// The same for a tile with one shop, a stand at a time: one full of models takes a page some
/// milliseconds. Gives whether there are more.
pub fn add_next_stand(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    sells: Sells<'_>,
    so_far: &mut Stocking,
) -> bool {
    add_stands(mesh, tile, lost_walls, sells, Some(so_far))
}

/// Adds all stands, or the next one of a shop. Gives whether there are more.
fn add_stands(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    sells: Sells<'_>,
    mut so_far: Option<&mut Stocking>,
) -> bool {
    let mut has_more = false;
    if tile.id.level < PAINT_FROM_LEVEL {
        return has_more;
    }
    each_front_over(
        LEAST_HIGH_M,
        tile,
        lost_walls,
        |number, site, places, fronts| {
            let ([place], [(_, layout)]) = (places, fronts) else {
                return;
            };
            if !place.letting.stage.trades() {
                return;
            }
            let walls_lost = lost_walls(number) & ((1 << SHOP_GLASS) - 1);
            let Some(building) = tile
                .buildings
                .get(number as usize)
                .filter(|_| walls_lost == 0 && !is_fallen(lost_walls(number)))
            else {
                return;
            };
            let (street, room, stands) = stands_in(building, site, layout);
            let (wares, is_near) = sells(place);
            // What stands on the floor comes after what stands at the walls.
            let islands = islands(&street, &room, wares, place.seed);
            let mut rng = SeededRng::new(u64::from(place.seed) ^ STOCK_SEED);
            let count = stands.len();
            let mut now = 0..count + islands.len();
            if let Some(so_far) = &mut so_far {
                rng = so_far.rng.take().unwrap_or(rng);
                now = so_far.next..so_far.next + 1;
                has_more = now.end < count + islands.len();
            }
            let left = |stand: usize| Left::of(lost_walls, number, stand as u32);
            let stands = stands.iter().enumerate();
            for (number, at) in stands.filter(|(number, _)| now.contains(number)) {
                let (wall, across) = wall_of(site, &street, at);
                let left = left(number);
                let stand = wares.stand(number, place.seed).filter(|_| is_near);
                if let Some(large @ Stand::Pieces(..)) = stand {
                    let wall = &wall;
                    Counter { wall, across }.add_stand(mesh, large, left, &mut rng);
                    continue;
                }
                let wood = linear(WOOD, 1.0);
                let back = [
                    wood[0] * BACK_SHADE,
                    wood[1] * BACK_SHADE,
                    wood[2] * BACK_SHADE,
                    wood[3],
                ];
                // Partitions are thinner than walls: the back reaches to either.
                let deep = -WALL_THICKNESS_M;
                for (up, out, color) in [
                    ((0.0, HEIGHT_M.0), (deep, FRAME_OUT_M * 1.25), wood),
                    (HEIGHT_M, (deep, 0.02), back),
                ] {
                    Block { across, up, out }.add(mesh, &wall, 1.0, color);
                }
                add_frame(mesh, &wall, across);
                let inside = on_shelves(across);
                if let Some(stand) = stand {
                    let counter = Counter {
                        wall: &wall,
                        across: inside,
                    };
                    counter.add_stand(mesh, stand, left, &mut rng);
                } else {
                    add_goods(mesh, &wall, inside, wares.from_afar(), &mut rng);
                }
            }
            for (at, island) in (count..).zip(&islands).filter(|(at, _)| now.contains(at)) {
                let left = left(at);
                if left.is_down {
                    continue;
                }
                if is_near {
                    island.add_seen(mesh, site, left.off_display(0));
                } else {
                    island.add_boxed(mesh, site);
                }
            }
            if let Some(so_far) = &mut so_far {
                **so_far = Stocking {
                    next: now.end,
                    rng: Some(rng),
                };
            }
        },
    );
    mesh.bare_from_here();
    has_more
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOOR: Behind = Behind {
        door: (6.0, 0.0),
        inward: (0.0, 1.0),
        deep_m: DEEP_M,
        aside_m: ASIDE_M,
    };

    #[test]
    fn stands_keep_to_the_walls_and_the_way_in_is_clear() {
        let room = [(0.0, 0.0), (12.0, 0.0), (12.0, 8.0), (0.0, 8.0)];
        let found = stands(&room, DOOR);
        assert_eq!(found.len(), MOST, "{found:?}");
        for (at, along, wide) in &found {
            assert!(apart(*at, DOOR.door) >= FROM_DOOR_M, "{at:?}");
            assert!(at.1 > 0.5, "{at:?} is on the wall with the door");
            assert!(*wide > 1.5 && *wide < STAND_M);
            let half = wide * 0.5;
            for end in [-half, half] {
                let (x, y) = (at.0 + along.0 * end, at.1 + along.1 * end);
                assert!((0.0..=12.0).contains(&x) && (0.0..=8.0).contains(&y));
            }
        }
        // Behind the counter first.
        assert!((found[0].0.1 - 8.0).abs() < 1e-9);
        let cupboard = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        assert!(stands(&cupboard, DOOR).is_empty());
    }

    #[test]
    fn a_shop_stocked_a_stand_at_a_time_is_the_same() {
        let tile = crate::tile::tests::sample();
        for is_near in [false, true] {
            let sells = |_: &Place| (Wares::Groceries, is_near);
            let mut whole = BuiltMesh::new(&tile);
            add_stock(&mut whole, &tile, &|_| 0, &sells);
            let (mut mesh, mut so_far) = (BuiltMesh::new(&tile), Stocking::default());
            let mut steps = 1;
            while add_next_stand(&mut mesh, &tile, &|_| 0, &sells, &mut so_far) {
                steps += 1;
            }
            assert!(steps > 1 && !whole.is_empty());
            assert_eq!(mesh, whole);
        }
    }

    #[test]
    fn the_shop_of_a_tile_has_stock_until_a_wall_is_knocked_in() {
        use crate::tile::tests::sample;
        let mut tile = sample();
        tile.id.level = PAINT_FROM_LEVEL;
        let count_of = |tile: &BuiltTile, lost: u64, sold: (Wares, bool)| {
            let mut mesh = BuiltMesh::new(tile);
            add_stock(&mut mesh, tile, &|_| lost, &|_| sold);
            assert_eq!(mesh.uvs.len(), mesh.positions.len());
            mesh.triangle_count()
        };
        let count = |tile: &BuiltTile, lost: u64| count_of(tile, lost, (Wares::General, false));
        for wares in Wares::ALL {
            let near = count_of(&tile, 0, (wares, true));
            assert!((2_000..90_000).contains(&near), "{wares:?}: {near}");
        }
        let whole = count(&tile, 0);
        assert!((200..12_000).contains(&whole), "{whole}");
        assert_eq!(count(&tile, 1), 0);
        tile.id.level = PAINT_FROM_LEVEL - 1;
        assert_eq!(count(&tile, 0), 0);
    }
}
