//! How far the room behind a street door goes.
//!
//! A building can be a whole block deep and the ground under it climbs, so its
//! room is not the whole of its footprint but a box behind the door, with
//! partitions where the footprint goes on. Whoever says how high the floor
//! lies asks here which ground is under it.

use crate::mesh::{Site, local_corners};
use crate::tile::{Building, GeoPoint};
use ow_geo::Geodetic;
use ow_math::hypot;
use ow_math::polygon::holds_point;

/// A place, or a way, in metres east and north.
type Plan = (f64, f64);

/// How deep a room goes from its door, in metres.
pub(crate) const DEEP_M: f64 = 8.0;
/// How far the room of a shop or a house goes to either side of its door, in metres.
pub(crate) const ASIDE_M: f64 = 6.0;
/// How far apart the ground under a room is asked for, in metres.
const GROUND_EVERY_M: f64 = 1.0;
/// The least length a partition has, in metres.
const LEAST_PARTITION_M: f64 = 0.05;

/// The box behind a door: the middle of its doorway, and one metre into the
/// building.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Behind {
    pub door: Plan,
    pub inward: Plan,
    /// How deep the box goes, in metres.
    pub deep_m: f64,
    /// How far it goes to either side of the door, in metres.
    pub aside_m: f64,
}

impl Behind {
    /// The place this far to the right of the door, seen from inside looking
    /// out, and this far in.
    pub(crate) fn at(&self, aside: f64, deep: f64) -> Plan {
        let along = (self.inward.1, -self.inward.0);
        (
            self.door.0 + along.0 * aside + self.inward.0 * deep,
            self.door.1 + along.1 * aside + self.inward.1 * deep,
        )
    }

    /// The partitions a building with these corners needs, each from one end
    /// to the other.
    pub(crate) fn partitions(&self, corners: &[Plan]) -> Vec<(Plan, Plan)> {
        let (aside_m, deep_m) = (self.aside_m, self.deep_m);
        let ways = [
            (self.at(-aside_m, 0.0), self.at(-aside_m, deep_m)),
            (self.at(-aside_m, deep_m), self.at(aside_m, deep_m)),
            (self.at(aside_m, deep_m), self.at(aside_m, 0.0)),
        ];
        ways.into_iter()
            .flat_map(|(from, to)| within(corners, from, to))
            .collect()
    }

    /// The corners of the room in a building with these corners.
    pub(crate) fn outline(&self, corners: &[Plan]) -> Vec<Plan> {
        let along = (self.inward.1, -self.inward.0);
        let mut room = corners.to_vec();
        for (out, most) in [
            (self.inward, self.deep_m),
            (along, self.aside_m),
            ((-along.0, -along.1), self.aside_m),
        ] {
            room = cut_off(&room, self.door, out, most);
        }
        room
    }
}

/// What is left of a room with these corners without all that is more than `most` metres from a
/// place, counted along the way `out`.
pub(crate) fn cut_off(room: &[Plan], place: Plan, out: Plan, most: f64) -> Vec<Plan> {
    let past = |at: Plan| (at.0 - place.0) * out.0 + (at.1 - place.1) * out.1 - most;
    let next = room.iter().cycle().skip(1);
    let mut kept = Vec::with_capacity(room.len() + 2);
    for (from, to) in room.iter().zip(next) {
        let (a, b) = (past(*from), past(*to));
        if a <= 0.0 {
            kept.push(*from);
        }
        if (a < 0.0 && b > 0.0) || (a > 0.0 && b < 0.0) {
            kept.push(between(*from, *to, a / (a - b)));
        }
    }
    kept
}

fn between(from: Plan, to: Plan, share: f64) -> Plan {
    (
        from.0 + (to.0 - from.0) * share,
        from.1 + (to.1 - from.1) * share,
    )
}

/// The stretches of a straight way that are inside a polygon.
fn within(corners: &[Plan], from: Plan, to: Plan) -> Vec<(Plan, Plan)> {
    let way = (to.0 - from.0, to.1 - from.1);
    let next = corners.iter().cycle().skip(1);
    let mut cuts: Vec<f64> = corners
        .iter()
        .zip(next)
        .filter_map(|(a, b)| {
            let edge = (b.0 - a.0, b.1 - a.1);
            let across = way.0 * edge.1 - way.1 * edge.0;
            let off = (a.0 - from.0, a.1 - from.1);
            let share = (off.0 * edge.1 - off.1 * edge.0) / across;
            let on_edge = (off.0 * way.1 - off.1 * way.0) / across;
            ((0.0..=1.0).contains(&share) && (0.0..=1.0).contains(&on_edge)).then_some(share)
        })
        .chain([0.0, 1.0])
        .collect();
    cuts.sort_by(f64::total_cmp);
    let length_m = hypot(way.0, way.1);
    cuts.windows(2)
        .filter(|two| (two[1] - two[0]) * length_m > LEAST_PARTITION_M)
        .filter(|two| holds_point(corners, between(from, to, f64::midpoint(two[0], two[1]))))
        .map(|two| (between(from, to, two[0]), between(from, to, two[1])))
        .collect()
}

/// Places all over the floor of the room behind a door of a building, given
/// the middle of its doorway and the compass direction into the building, in
/// radians. The floor has to lie over the ground at each of them.
pub fn room_places(building: &Building, door: GeoPoint, inward_rad: f64) -> Vec<GeoPoint> {
    home_places(building, door, inward_rad, DEEP_M)
}

/// The same for the room of a house that goes only so deep, in metres.
pub fn home_places(
    building: &Building,
    door: GeoPoint,
    inward_rad: f64,
    deep_m: f64,
) -> Vec<GeoPoint> {
    places_behind(building, door, inward_rad, (deep_m, ASIDE_M))
}

/// The same for the room of a hall of a size, as [`hall_room_m`](crate::hall_room_m) has it.
pub fn hall_places(
    building: &Building,
    door: GeoPoint,
    inward_rad: f64,
    size: u8,
) -> Vec<GeoPoint> {
    places_behind(building, door, inward_rad, crate::hall::hall_room_m(size))
}

fn places_behind(
    building: &Building,
    door: GeoPoint,
    inward_rad: f64,
    (deep_m, aside_m): (f64, f64),
) -> Vec<GeoPoint> {
    let base_m = f64::from(building.base_m);
    let site = Site::at(door, base_m);
    let corners = local_corners(building, &site);
    let behind = Behind {
        door: (0.0, 0.0),
        inward: inward_rad.sin_cos(),
        deep_m,
        aside_m,
    };
    let steps = |most: f64| (most / GROUND_EVERY_M).round() as i32;
    let mut found = Vec::new();
    for aside in -steps(aside_m)..=steps(aside_m) {
        for deep in 0..=steps(deep_m) {
            let at = behind.at(
                f64::from(aside) * GROUND_EVERY_M,
                f64::from(deep) * GROUND_EVERY_M,
            );
            // The doorway itself is on the outline.
            if (aside, deep) == (0, 0) || holds_point(&corners, at) {
                let place = Geodetic::from_ecef(site.world(at.0, at.1, 0.0));
                found.push(GeoPoint::new(
                    place.longitude_rad.to_degrees(),
                    place.latitude_rad.to_degrees(),
                ));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use ow_math::polygon::signed_area_m2;

    const SOUTH_DOOR: Behind = Behind {
        door: (15.0, 0.0),
        inward: (0.0, 1.0),
        deep_m: DEEP_M,
        aside_m: ASIDE_M,
    };

    #[test]
    fn a_deep_building_has_a_room_of_its_own_size() {
        let block = [(0.0, 0.0), (30.0, 0.0), (30.0, 40.0), (0.0, 40.0)];
        assert_eq!(SOUTH_DOOR.partitions(&block).len(), 3);
        let room = SOUTH_DOOR.outline(&block);
        assert!((signed_area_m2(&room) - 2.0 * ASIDE_M * DEEP_M).abs() < 1e-9);
    }

    #[test]
    fn a_small_building_is_all_room() {
        let small = [(10.0, 0.0), (20.0, 0.0), (20.0, 7.0), (10.0, 7.0)];
        assert!(SOUTH_DOOR.partitions(&small).is_empty());
        assert_eq!(SOUTH_DOOR.outline(&small), small);
    }

    #[test]
    fn partitions_stay_inside_a_building_with_a_yard() {
        // A block with a yard cut into its north side, from 3 m in.
        let yard = [
            (0.0, 0.0),
            (30.0, 0.0),
            (30.0, 40.0),
            (18.0, 40.0),
            (18.0, 3.0),
            (12.0, 3.0),
            (12.0, 40.0),
            (0.0, 40.0),
        ];
        let partitions = SOUTH_DOOR.partitions(&yard);
        // The two sides, and the back on either side of the yard.
        assert_eq!(partitions.len(), 4);
        for (from, to) in partitions {
            assert!(holds_point(&yard, between(from, to, 0.5)));
        }
    }

    #[test]
    fn the_places_of_a_room_are_on_its_floor() {
        let tile = sample();
        let door = crate::door_of(&tile, &tile.places[0]).unwrap();
        let building = &tile.buildings[tile.places[0].building as usize];
        let places = room_places(building, door.point, door.inward_rad);
        assert!(places.len() > 20, "{}", places.len());
        assert_eq!(places.len(), {
            let mut apart = places.clone();
            apart.dedup();
            apart.len()
        });
    }
}
