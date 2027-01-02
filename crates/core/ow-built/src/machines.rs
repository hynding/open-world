//! The machines that hum in shops, homes and halls, for whoever listens.

use crate::entrance::OpenDoors;
use crate::flats::Block;
use crate::glass::Walls;
use crate::home::Home;
use crate::interior::standing;
use crate::mesh::{WALL_THICKNESS_M, is_reversed};
use crate::tile::{BuiltTile, Place};
use crate::wares::Wares;
use ow_math::DVec3;
use ow_props::Prop;

/// A machine that stands indoors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Machine {
    /// What it is.
    pub prop: Prop,
    /// The middle of it, in Earth-centred metres.
    pub at: DVec3,
}

/// Whether something is heard all day, or whenever it is at work.
pub(crate) fn runs(prop: Prop) -> bool {
    matches!(
        prop,
        Prop::DrinksCooler
            | Prop::Refrigerator
            | Prop::FreezerChest
            | Prop::WaterCooler
            | Prop::VendingMachine
            | Prop::ArcadeMachine
            | Prop::WallClock
            | Prop::FishTank
            | Prop::WashingMachine
            | Prop::Fireplace
    )
}

/// The machines in the shops of a tile, in its halls and in the homes whose front doors stand
/// open, where they are drawn. `lost_walls` is the record of a building, and `sells` what is
/// sold in a shop.
pub fn machines(
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    sells: &dyn Fn(&Place) -> Wares,
) -> Vec<Machine> {
    let mut found = crate::stock::coolers(tile, lost_walls, sells);
    let mut doors = OpenDoors::of(tile, lost_walls);
    for (building, house) in (0_u32..).zip(&tile.buildings) {
        let Some((site, corners, doorway)) = doors.doorway(building) else {
            continue;
        };
        if doorway.hall.is_some() {
            found.extend(crate::hall::hall_machines(tile, &mut doors, building));
            continue;
        }
        let walls = Walls::of(house, &corners, is_reversed(house, &site), false);
        let mut listen = |home: &Home| {
            for (index, level) in home.levels.iter().enumerate() {
                let (story, from, taken) = home.room(index);
                let room = (home.outline.as_slice(), from, taken.as_slice());
                for (prop, _, [back, _, front, _]) in standing(room, story, WALL_THICKNESS_M) {
                    if runs(prop) {
                        let middle = ((back.0 + front.0) * 0.5, (back.1 + front.1) * 0.5);
                        let up_m = level.floor_m + f64::from(prop.size_m().y) * 0.5;
                        let at = site.world(middle.0, middle.1, up_m);
                        found.push(Machine { prop, at });
                    }
                }
            }
        };
        // The halls of a building of flats are bare; its flats are furnished.
        if let Some(block) = Block::of(&walls, &corners, &doorway) {
            block.open_flats().for_each(&mut listen);
        } else if let Some(home) = Home::of(&walls, &corners, &doorway) {
            listen(&home);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrance::tests::street;
    use crate::mesh::OPEN_DOOR;
    use crate::paint::PAINT_FROM_LEVEL;

    const OPEN: u64 = 1 << OPEN_DOOR;

    #[test]
    fn a_grocery_has_coolers_until_its_wall_is_knocked_in_and_a_book_shop_has_none() {
        let mut tile = crate::tile::tests::sample();
        tile.id.level = PAINT_FROM_LEVEL;
        let of = |lost: u64, wares: Wares| machines(&tile, &|_| lost, &|_| wares);
        let coolers = of(0, Wares::Groceries);
        assert!(!coolers.is_empty());
        assert!(coolers.iter().all(|it| it.prop == Prop::DrinksCooler));
        let corner = tile.buildings[tile.places[0].building as usize].footprint[0];
        let corner = ow_geo::Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, 0.0);
        assert!(
            coolers
                .iter()
                .all(|it| it.at.distance(corner.to_ecef()) < 80.0)
        );
        assert!(of(1, Wares::Groceries).is_empty());
        assert!(of(0, Wares::Tools).is_empty());
    }

    #[test]
    fn a_refrigerator_is_heard_only_of_a_home_that_is_open() {
        let tile = street();
        let of = |lost: u64| machines(&tile, &|_| lost, &|_| Wares::General);
        assert!(of(0).is_empty());
        for machine in of(OPEN) {
            let inside = crate::home_inside(&tile, 0, OPEN, 0).unwrap();
            assert!(runs(machine.prop));
            assert!(machine.at.distance(inside.door) < 60.0, "{machine:?}");
        }
    }
}
