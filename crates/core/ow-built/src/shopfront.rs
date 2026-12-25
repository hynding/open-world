//! The fronts of shops: a wide window on each side of the door, with an
//! awning over them.

use crate::facade::{Front as FacadeFront, WallWindows, clear_pane_uv};
use crate::mesh::{
    BuiltMesh, DoorInWall, Site, door_in_wall, is_knocked_in, linear, local_corners, tone_of,
};
use crate::polygon::signed_area_m2;
use crate::tile::{Building, Place};
use ow_math::{DVec3, SeededRng};

/// The widest a shop window is, and the narrowest worth having, in metres.
const WIDTH_M: (f64, f64) = (2.6, 0.7);
/// How far a window is from the door and from the end of the wall, in
/// metres.
const FROM_DOOR_M: f64 = 0.25;
const FROM_CORNER_M: f64 = 0.3;
/// How high above the floor a window begins and ends, in metres.
const HEIGHT_M: (f64, f64) = (0.45, 2.35);
/// How wide the frame round a window is, in metres.
const FRAME_M: f64 = 0.08;
/// How far the plain wall around a front stands out from the wall behind
/// it, which has windows, in metres.
const PLAIN_OUT_M: f64 = 0.02;
/// How far the frame and the glass stand out from the wall, in metres.
const OUT_M: (f64, f64) = (0.04, 0.06);
/// How high above the floor an awning hangs from the wall and how high its
/// outer edge is, how far out that is, and how deep the cloth along it
/// hangs, in metres.
const AWNING_M: (f64, f64, f64, f64) = (3.05, 2.6, 1.1, 0.22);
/// A building lower than this above the floor has no room for one, in metres.
const LOWEST_M: f64 = 3.2;
/// The frames, as sRGB.
const FRAME_COLOR: [u8; 3] = [52, 50, 48];
/// The cloths of awnings, as sRGB.
const CLOTHS: [[u8; 3]; 6] = [
    [150, 44, 40],
    [38, 84, 66],
    [36, 62, 110],
    [196, 150, 62],
    [92, 48, 74],
    [208, 200, 184],
];

/// A wall seen from outside: places on it are metres to the right of the
/// door's middle, metres above the floor and metres out from the wall.
struct Front<'a> {
    site: &'a Site,
    middle: (f64, f64),
    right: (f64, f64),
    out: (f64, f64),
    floor_m: f64,
}

impl Front<'_> {
    fn at(&self, right_m: f64, up_m: f64, out_m: f64) -> DVec3 {
        self.site.world(
            self.middle.0 + self.right.0 * right_m + self.out.0 * out_m,
            self.middle.1 + self.right.1 * right_m + self.out.1 * out_m,
            self.floor_m + up_m,
        )
    }

    /// An upright piece from one place to another to its right and above.
    fn upright(&self, from: (f64, f64), to: (f64, f64), out_m: f64) -> [DVec3; 4] {
        [
            self.at(from.0, from.1, out_m),
            self.at(to.0, from.1, out_m),
            self.at(to.0, to.1, out_m),
            self.at(from.0, to.1, out_m),
        ]
    }
}

/// Adds the fronts of the shops in a building, at `places`. Whatever knocks
/// a wall in takes the shop windows in it too: `lost_walls` names the
/// sections that are, one bit each.
pub(crate) fn add_shopfronts(
    mesh: &mut BuiltMesh,
    building: &Building,
    places: &[&Place],
    lost_walls: u64,
) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    if building.footprint.len() < 3 {
        return;
    }
    let base = f64::from(building.base_m);
    let site = Site::at(first, base);
    let corners = local_corners(building, &site);
    // Outside is to the right of a wall when the corners run
    // counter-clockwise seen from above. Whoever stands there and looks at
    // the wall then sees it run from left to right.
    let along_is_right = signed_area_m2(&corners) >= 0.0;
    let doors: Vec<(&Place, DoorInWall)> = places
        .iter()
        .filter_map(|place| Some((*place, door_in_wall(&corners, place)?)))
        .collect();
    for (index, (place, door)) in doors.iter().enumerate() {
        let floor_m = f64::from(place.floor_m) - base;
        let wall_height = f64::from(building.height_m);
        if wall_height - floor_m.max(0.0) < LOWEST_M
            || is_knocked_in(&corners, wall_height, usize::from(place.edge), lost_walls)
        {
            continue;
        }
        // Half way to the next door is the next shop's.
        let next_m = doors
            .iter()
            .enumerate()
            .filter(|(other, (at, _))| *other != index && at.edge == place.edge)
            .map(|(_, (_, other))| (other.middle - door.middle).abs() * 0.5)
            .fold(f64::INFINITY, f64::min);
        let (before, after) = (door.middle, door.length - door.middle);
        let sign = if along_is_right { 1.0 } else { -1.0 };
        let (left_m, right_m) = if along_is_right {
            (before, after)
        } else {
            (after, before)
        };
        let room = |side_m: f64| side_m.min(next_m) - FROM_CORNER_M;
        let front = Front {
            site: &site,
            middle: (
                door.from.0 + door.along.0 * door.middle,
                door.from.1 + door.along.1 * door.middle,
            ),
            right: (door.along.0 * sign, door.along.1 * sign),
            out: (door.along.1 * sign, -door.along.0 * sign),
            floor_m,
        };
        // Plain wall over the windows the wall would have there, to the ends
        // of the bays the front reaches into.
        let plain = linear(building.wall_color, tone_of(first));
        let (bay_m, storey_m) =
            WallWindows::on(FacadeFront::Stucco, door.length, wall_height, 0.0, 0)
                .map_or((1.0, 0.0), |w| w.cell_m());
        let plain_top_m = (AWNING_M.0).max(storey_m - floor_m);
        let inner = door.width * 0.5 + FROM_DOOR_M;
        let mut reach = (door.width * 0.5, door.width * 0.5);
        for (side, room_m) in [(-1.0, room(left_m)), (1.0, room(right_m))] {
            let outer = room_m.min(inner + WIDTH_M.0);
            if outer - inner < WIDTH_M.1 {
                continue;
            }
            let (from, to) = if side < 0.0 {
                reach.0 = outer;
                (-outer, -inner)
            } else {
                reach.1 = outer;
                (inner, outer)
            };
            // From this side's end of the wall, a whole number of bays.
            let end_m = if side < 0.0 { left_m } else { right_m };
            let bays = ((end_m - outer) / bay_m).max(0.0).floor();
            let plain_m = (end_m - bays * bay_m).min(next_m);
            let edges = if side < 0.0 {
                (-plain_m, -door.width * 0.5)
            } else {
                (door.width * 0.5, plain_m)
            };
            mesh.wall_quad(
                front.upright((edges.0, 0.0), (edges.1, plain_top_m), PLAIN_OUT_M),
                None,
                plain,
            );
            mesh.wall_quad(
                front.upright((from, HEIGHT_M.0), (to, HEIGHT_M.1), OUT_M.0),
                None,
                linear(FRAME_COLOR, 1.0),
            );
            mesh.wall_quad(
                front.upright(
                    (from + FRAME_M, HEIGHT_M.0 + FRAME_M),
                    (to - FRAME_M, HEIGHT_M.1 - FRAME_M),
                    OUT_M.1,
                ),
                Some(clear_pane_uv()),
                [1.0; 4],
            );
        }
        let cloth = SeededRng::new(u64::from(place.seed)).index(CLOTHS.len());
        let color = linear(CLOTHS.get(cloth).copied().unwrap_or(FRAME_COLOR), 1.0);
        add_awning(mesh, &front, (-reach.0, reach.1), color);
    }
}

fn add_awning(mesh: &mut BuiltMesh, front: &Front<'_>, (from, to): (f64, f64), color: [f32; 4]) {
    let (high, low, out, hangs) = AWNING_M;
    let top = [
        front.at(from, low, out),
        front.at(to, low, out),
        front.at(to, high, OUT_M.0),
        front.at(from, high, OUT_M.0),
    ];
    let [a, b, c, d] = top;
    mesh.wall_quad([a, b, c, d], None, color);
    mesh.wall_quad([d, c, b, a], None, color);
    let cloth = front.upright((from, low - hangs), (to, low), out);
    let [a, b, c, d] = cloth;
    mesh.wall_quad([a, b, c, d], None, color);
    mesh.wall_quad([b, a, d, c], None, color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use crate::{BARE_WALL_UV, buildings_mesh, buildings_mesh_as};
    use ow_geo::Geodetic;
    use ow_math::Vec3;

    #[test]
    fn a_shop_has_windows_beside_its_door_and_an_awning_over_the_pavement() {
        let mut tile = sample();
        let whole = buildings_mesh(&tile).triangle_count();
        let knocked = buildings_mesh_as(&tile, &|_| 1);
        assert!(knocked.uvs.iter().all(|uv| *uv != clear_pane_uv()[0]));
        let mut fronts = BuiltMesh::new(&tile);
        let places: Vec<&Place> = tile.places.iter().collect();
        add_shopfronts(&mut fronts, &tile.buildings[0], &places, 0);
        // Plain wall, frame and glass on each side, and the awning's four pieces.
        assert!(whole > fronts.triangle_count());
        assert_eq!(fronts.triangle_count(), (2 * 3 + 4) * 2);
        assert_eq!(fronts.uvs.len(), fronts.positions.len());
        let panes = fronts.uvs.iter().filter(|uv| **uv != BARE_WALL_UV).count();
        assert_eq!(panes, 2 * 4);
        for position in &fronts.positions {
            let at = Geodetic::from_ecef(fronts.center + Vec3::from_array(*position).as_dvec3());
            let north_m = (at.latitude_rad.to_degrees() - 34.0086) * 110_900.0;
            // The door is in the south wall, so all of it is south of that.
            assert!((-1.2..0.0).contains(&north_m), "{north_m}");
            assert!((12.4..15.8).contains(&at.height_m), "{}", at.height_m);
        }
        // The windows face whoever stands in the street.
        let glass = fronts
            .uvs
            .iter()
            .position(|uv| *uv != BARE_WALL_UV)
            .unwrap();
        let normal = Vec3::from_array(fronts.normals[glass]).as_dvec3();
        let here = fronts.center + Vec3::from_array(fronts.positions[glass]).as_dvec3();
        let ahead = Geodetic::from_ecef(here + normal);
        assert!(ahead.latitude_rad < Geodetic::from_ecef(here).latitude_rad);
        // The other way round, the same.
        tile.buildings[0].footprint.reverse();
        tile.places[0].edge = 2;
        let mut turned = BuiltMesh::new(&tile);
        let places: Vec<&Place> = tile.places.iter().collect();
        add_shopfronts(&mut turned, &tile.buildings[0], &places, 0);
        assert_eq!(turned.triangle_count(), fronts.triangle_count());
        let normal = Vec3::from_array(turned.normals[glass]).as_dvec3();
        let here = turned.center + Vec3::from_array(turned.positions[glass]).as_dvec3();
        let ahead = Geodetic::from_ecef(here + normal);
        assert!(ahead.latitude_rad < Geodetic::from_ecef(here).latitude_rad);
    }

    #[test]
    fn a_low_building_and_a_short_wall_go_without() {
        let mut tile = sample();
        tile.buildings[0].height_m = 3.0;
        let places: Vec<&Place> = tile.places.iter().collect();
        let mut fronts = BuiltMesh::new(&tile);
        add_shopfronts(&mut fronts, &tile.buildings[0], &places, 0);
        assert_eq!(fronts.triangle_count(), 0);
    }
}
