//! The two bays of a fire station: wide doorways on either side of the door people use, with
//! room behind each for a fire engine or an ambulance, and a ramp down to the ground before it.
//!
//! The doors that shut them are no part of the mesh: whoever runs the world hangs them where
//! [`station_bays`] says they are, and has them rise for whatever drives through.

use crate::entrance::{Doorway, OpenDoors};
use crate::garage::{DoorPart, Spot, add_jambs, add_ramp};
use crate::hall::Hall;
use crate::home::sides;
use crate::interior::Standing;
use crate::mesh::{BuiltMesh, FLOOR_LIFT_M, Hole, Site, WALL_THICKNESS_M, linear};
use crate::tile::BuiltTile;
use ow_math::DVec3;
use ow_math::polygon::holds_point;

/// A place, or a way, in metres east and north.
type Plan = (f64, f64);

/// How wide and how high the doorway of a bay is, in metres: a fire engine is 2.5 by 3.1.
pub(crate) const BAY_M: Plan = (3.8, 3.6);
/// How far a bay goes in from its door at least, in metres.
pub const BAY_DEEP_M: f64 = 11.8;
/// How far from the middle of the door for people the nearer edge of a bay is, at most and at
/// least, in metres.
const FROM_DOOR_M: Plan = (2.1, 1.25);
/// How far a bay keeps from the end of its wall, and from the partitions beside it, in metres.
const FROM_END_M: f64 = 0.6;
/// How much wall there is over the doorway of a bay at least, in metres.
const OVER_BAY_M: f64 = 0.3;
/// How far to either side of its doorway a bay is kept free, in metres.
const FREE_BESIDE_M: f64 = 0.1;
/// How far apart the floor of a bay is looked at, in metres.
const LOOKED_EVERY_M: f64 = 0.9;
/// The colour of the doors, as sRGB.
const DOOR_COLOR: [u8; 3] = [176, 34, 28];

/// The length of the front wall that a fire station needs for its bays, to either side of the
/// middle of the door people use, in metres.
pub const BAYS_ASIDE_M: f64 = FROM_DOOR_M.1 + BAY_M.0 + FROM_END_M;
/// How much wall the bays need over the floor of the station, in metres.
pub const BAYS_HIGH_M: f64 = BAY_M.1 + OVER_BAY_M;

/// The doorways of the bays of a hall behind this doorway, along the same wall, if it is a fire
/// station with room for them in a building with these corners, `high_m` metres high.
pub(crate) fn bays_beside(doorway: &Doorway, corners: &[Plan], high_m: f64) -> Option<[Hole; 2]> {
    if doorway.hall?.hall != Hall::FireStation || doorway.deep_m < BAY_DEEP_M {
        return None;
    }
    let (_, from, along, length_m) = sides(corners).find(|(index, ..)| *index == doorway.wall)?;
    let (start, end, foot, _) = doorway.hole;
    let middle_m = f64::midpoint(start, end);
    let aside_m = middle_m.min(length_m - middle_m).min(doorway.aside_m);
    let near_m = (aside_m - FROM_END_M - BAY_M.0).min(FROM_DOOR_M.0);
    let top = foot + BAY_M.1;
    if near_m < FROM_DOOR_M.1 || top + OVER_BAY_M > high_m {
        return None;
    }
    let bays = [
        (middle_m - near_m - BAY_M.0, middle_m - near_m, foot, top),
        (middle_m + near_m, middle_m + near_m + BAY_M.0, foot, top),
    ];
    let steps = (BAY_DEEP_M / LOOKED_EVERY_M).ceil() as u32;
    let is_whole = bays.iter().all(|bay| {
        (1..=steps).all(|step| {
            let in_m = BAY_DEEP_M * f64::from(step) / f64::from(steps);
            [bay.0, f64::midpoint(bay.0, bay.1), bay.1]
                .into_iter()
                .all(|along_m| holds_point(corners, inside(from, along, along_m, in_m)))
        })
    });
    is_whole.then_some(bays)
}

/// The place so far along a wall and so far in from it, in metres.
fn inside(from: Plan, along: Plan, along_m: f64, in_m: f64) -> Plan {
    (
        from.0 + along.0 * along_m - along.1 * in_m,
        from.1 + along.1 * along_m + along.0 * in_m,
    )
}

/// The floor of the bays of a hall, on which nothing stands but what drives in.
pub(crate) fn bays_taken(doorway: &Doorway, corners: &[Plan]) -> Vec<Standing> {
    let wall = sides(corners).find(|(index, ..)| *index == doorway.wall);
    let Some((_, from, along, _)) = wall else {
        return Vec::new();
    };
    let bays = doorway.bays.iter().flatten();
    bays.map(|(start, end, ..)| {
        let (start, end) = (start - FREE_BESIDE_M, end + FREE_BESIDE_M);
        [
            inside(from, along, start, 0.0),
            inside(from, along, end, 0.0),
            inside(from, along, end, BAY_DEEP_M),
            inside(from, along, start, BAY_DEEP_M),
        ]
    })
    .collect()
}

/// Adds the insides of the doorways of the bays of a hall and the ramps before them.
pub(crate) fn add_bays(mesh: &mut BuiltMesh, site: &Site, corners: &[Plan], doorway: &Doorway) {
    let wall = sides(corners).find(|(index, ..)| *index == doorway.wall);
    let Some((_, from, along, _)) = wall else {
        return;
    };
    let on_wall = |along_m: f64, up_m: f64, in_m: f64| {
        let (east, north) = inside(from, along, along_m, in_m);
        site.world(east, north, up_m)
    };
    for bay in doorway.bays.iter().flatten() {
        add_jambs(mesh, &on_wall, *bay, (0.0, WALL_THICKNESS_M));
        add_ramp(mesh, &on_wall, *bay);
    }
}

/// One bay of a fire station.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StationBay {
    /// The number of its building in its tile.
    pub building: u32,
    /// Its door, which looks out at the street.
    pub door: DoorPart,
    /// The middle of its sill at the outside of the wall, in Earth-centred metres. Its floor is
    /// as high all the way in, and [`BAY_DEEP_M`] of that is free.
    pub sill: DVec3,
}

/// The bays of a hall of a tile, if it is a fire station that stands and has them: that to the
/// left of whoever comes out of the door for people is last.
pub fn station_bays(
    tile: &BuiltTile,
    building: u32,
    lost_walls: &dyn Fn(u32) -> u64,
) -> Option<[StationBay; 2]> {
    let mut doors = OpenDoors::of(tile, lost_walls);
    let (site, corners, doorway) = doors.doorway(building)?;
    let bays = doorway.bays?;
    let (_, from, along, _) = sides(&corners).find(|(index, ..)| *index == doorway.wall)?;
    let outward: Plan = (along.1, -along.0);
    Some(bays.map(|(start, end, foot, _)| {
        let at = |in_m: f64, up_m: f64| {
            let (east, north) = inside(from, along, f64::midpoint(start, end), in_m);
            site.world(east, north, up_m)
        };
        StationBay {
            building,
            door: DoorPart {
                shut: Spot {
                    at: at(WALL_THICKNESS_M * 0.5, foot),
                    heading_rad: outward.0.atan2(outward.1),
                },
                size_m: BAY_M,
                color: linear(DOOR_COLOR, 1.0),
            },
            sill: at(0.0, foot + FLOOR_LIFT_M),
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hall::tests::town;
    use crate::{hall_inside, hall_looks, solid_as, window_panes};

    #[test]
    fn a_fire_station_has_a_bay_on_each_side_of_its_door_if_there_is_room() {
        let bays = |hall, walls| station_bays(&town(hall, 3, walls), 0, &|_| 0);
        let [one, other] = bays(Hall::FireStation, (24.0, 18.0, 8.0)).unwrap();
        assert!((one.sill.distance(other.sill) - (2.0 * FROM_DOOR_M.0 + BAY_M.0)).abs() < 0.01);
        assert_eq!(one.door.size_m, BAY_M);
        // The south wall is the front, so they look south.
        assert!((one.door.shut.heading_rad.abs() - std::f64::consts::PI).abs() < 1e-3);
        // A shorter front has them nearer the door, and a short, shallow or low one has none.
        let near = bays(Hall::FireStation, (11.6, 18.0, 8.0)).unwrap();
        assert!(near[0].sill.distance(near[1].sill) < one.sill.distance(other.sill));
        for walls in [(10.0, 18.0, 8.0), (24.0, 9.0, 8.0), (24.0, 18.0, 4.2)] {
            assert_eq!(bays(Hall::FireStation, walls), None, "{walls:?}");
        }
        assert_eq!(bays(Hall::Office, (24.0, 18.0, 8.0)), None);
        let tile = town(Hall::FireStation, 3, (24.0, 18.0, 8.0));
        assert_eq!(station_bays(&tile, 0, &|_| 1 << crate::FALLEN), None);
    }

    #[test]
    fn a_way_goes_through_the_wall_of_a_bay_and_nothing_stands_in_it() {
        let tile = town(Hall::FireStation, 3, (24.0, 18.0, 8.0));
        let bays = station_bays(&tile, 0, &|_| 0).unwrap();
        assert!(hall_inside(&tile, 0, &|_| 0).unwrap().desk.is_some());
        let solid = solid_as(&tile, &|_| 0, &|_| &[]);
        let looks = hall_looks(&tile, 0, &|_| 0).unwrap();
        for bay in bays {
            let frame = ow_geo::LocalFrame::at_ecef(bay.sill);
            let (sin, cos) = bay.door.shut.heading_rad.sin_cos();
            // From the ramp to the far end, at the height of a bonnet, left, middle and right.
            for aside_m in [-1.6, 0.0, 1.6] {
                let at = |out_m: f64| {
                    let flat = DVec3::new(
                        sin * out_m + cos * aside_m,
                        1.2,
                        -cos * out_m + sin * aside_m,
                    );
                    frame.to_world(flat)
                };
                let (from, to) = (at(3.0), at(-BAY_DEEP_M + 0.2));
                for (what, mesh) in [("solid", &solid), ("looks", &looks)] {
                    assert!(!meets(mesh, from, to), "{what} {aside_m}");
                }
            }
            // There is a wall beside it.
            let at = |out_m: f64| {
                let aside_m = BAY_M.0 * 0.5 + 0.4;
                frame.to_world(DVec3::new(
                    sin * out_m + cos * aside_m,
                    1.2,
                    -cos * out_m + sin * aside_m,
                ))
            };
            assert!(meets(&solid, at(3.0), at(-1.0)));
        }
        for pane in window_panes(&tile, 0) {
            for bay in &bays {
                assert!(pane.middle.distance(bay.sill) > BAY_M.0 * 0.5);
            }
        }
    }

    /// Whether a straight way goes through a triangle of a mesh.
    fn meets(mesh: &BuiltMesh, from: DVec3, to: DVec3) -> bool {
        let at = |index: u32| {
            let [x, y, z] = mesh.positions[index as usize];
            mesh.center + DVec3::new(x.into(), y.into(), z.into())
        };
        mesh.indices.chunks(3).any(|three| {
            let [a, b, c] = [at(three[0]), at(three[1]), at(three[2])];
            let normal = (b - a).cross(c - a);
            let (near, far) = ((from - a).dot(normal), (to - a).dot(normal));
            if near * far >= 0.0 {
                return false;
            }
            let place = from + (to - from) * (near / (near - far));
            [(a, b), (b, c), (c, a)]
                .into_iter()
                .all(|(one, next)| (next - one).cross(place - one).dot(normal) >= 0.0)
        })
    }
}
