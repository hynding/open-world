//! What stands behind shops, restaurants and blocks of flats: bags of rubbish, crates, kegs,
//! meters, and furniture nobody wants.

use super::kinds::{BACK_OF_FLATS, BACK_OF_SHOP};
use super::{
    DRIVE_M, FROM_DOORS_M, House, YardThing, Yards, draw, footing_by, rear_of, seed_of, thing_at,
};
use crate::entrance::{Streets, corners_of, doors_of};
use crate::mesh::Site;
use crate::outdoors::OutdoorKind;
use crate::paint::Plan;
use crate::tile::{Purpose, Roof};
use ow_math::SeededRng;

/// A building smaller than this, by its ground in square metres, is a kiosk and has nothing.
const LEAST_M2: f64 = 60.0;
/// One thing to so much of its rear wall, in metres, and the most of them behind one building.
const TO_A_THING_M: f64 = 4.0;
const MOST: usize = 7;
/// How many places are tried for each.
const TRIES: usize = 6;
/// How far the things keep from the edge of an alley, in metres: bins stand right beside it.
const FROM_ALLEYS_M: f64 = 0.05;
/// Which draws these are, apart from those for the yards of houses.
const SEED: u64 = 0xBAC_0F5;

/// Puts things behind a building, if it `trades` or has flats.
pub(super) fn furnish(
    yards: &mut Yards<'_>,
    streets: &Streets,
    ((number, local, point_at), trades): (House<'_>, bool),
    found: &mut Vec<YardThing>,
) {
    let Some(building) = yards.tile.buildings.get(number) else {
        return;
    };
    let kinds = match (trades, building.purpose) {
        (true, _) => BACK_OF_SHOP,
        (false, Purpose::Flats) => BACK_OF_FLATS,
        _ => return,
    };
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let corners = corners_of(building, &Site::at(first, f64::from(building.base_m)));
    if building.roof == Roof::Deck || crate::signed_area_m2(&corners) < LEAST_M2 {
        return;
    }
    let doors = doors_of(streets, building, &corners);
    let Some((front, ..)) = doors.and_then(|doors| doors.front) else {
        return;
    };
    let Some(wall) = rear_of(&corners, front.out) else {
        return;
    };
    let offset = local(first);
    let own: Vec<Plan> = (corners.iter())
        .map(|at| (at.0 + offset.0, at.1 + offset.1))
        .collect();
    let mut rng = SeededRng::new(seed_of(first) ^ SEED);
    // The door for goods, somewhere along it, and the way to that.
    let door_m = rng.range(0.0, wall.length_m);
    let wanted = ((wall.length_m / TO_A_THING_M) as usize).clamp(1, MOST);
    let mut has: Vec<OutdoorKind> = Vec::new();
    for _ in 0..wanted * TRIES {
        let Some((kind, stands)) = draw(kinds, &mut rng) else {
            return;
        };
        let footing = footing_by(&wall, offset, (kind, stands), (0.0, 0.0), &mut rng);
        let is_in_the_way = footing.places(0.0).any(|at| {
            let off = (at.0 - offset.0 - wall.from.0, at.1 - offset.1 - wall.from.1);
            let along_m = off.0 * wall.along.0 + off.1 * wall.along.1;
            let away_m = off.0 * wall.out.0 + off.1 * wall.out.1;
            (along_m - door_m).abs() < FROM_DOORS_M && away_m < DRIVE_M
        });
        if has.contains(&kind) || is_in_the_way || !yards.has_room(&footing, FROM_ALLEYS_M, &own) {
            continue;
        }
        has.push(kind);
        yards.taken.push(footing);
        found.push(thing_at(kind, &footing, point_at));
        if has.len() == wanted {
            return;
        }
    }
}
