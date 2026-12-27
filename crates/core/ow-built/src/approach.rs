//! What leads up to a house and stands out from it: the drive to its garage, the path to its
//! door, the porch over that and a chimney.
//!
//! The map knows none of these. They are drawn from near only and are not solid; the drives
//! and paths lie a few centimetres over the ground.

use crate::entrance::{
    DoorIn, Doors, Streets, Wall, add_block, corners_of, door_ground_m, doors_of,
};
use crate::mesh::{BuiltMesh, OPEN_DOOR, Site, linear, tone_of, variation};
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::tile::{Building, BuiltTile, GeoPoint, Roof};
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng};
use std::collections::BTreeSet;

/// The least and the most a drive or a path is long, in metres, and the most it rises or
/// falls to the road for each metre.
const LONG_M: (f64, f64) = (0.8, 26.0);
const STEEPEST: f64 = 0.14;
/// How far it lies over the ground at the house, how far under the road's surface it ends,
/// which is level with the pavement, and how far down its sides go, in metres.
const OVER_M: f64 = 0.05;
const UNDER_ROAD_M: f64 = 0.02;
const DEEP_M: f64 = 0.45;
/// How much wider than its garage a drive is and how wide a path is, in metres.
const DRIVE_WIDER_M: f64 = 0.5;
const PATH_WIDE_M: f64 = 1.2;
/// Concrete, bricks and dark paving, as sRGB.
const DRIVES: [[u8; 3]; 4] = [
    [178, 173, 163],
    [166, 160, 150],
    [150, 112, 92],
    [112, 110, 108],
];

/// The share of houses with a porch, how much wider than its door and how deep it is, how high
/// its roof is over the step and how thick, and how thick its posts are, in metres.
const WITH_PORCH: f64 = 0.45;
const PORCH_WIDER_M: f64 = 1.0;
const PORCH_OUT_M: f64 = 1.5;
const PORCH_HIGH_M: (f64, f64) = (2.35, 0.22);
const POST_M: f64 = 0.13;
const WOOD: [u8; 3] = [232, 229, 220];

/// The share of houses with a chimney, how wide and how deep it is, how far over the roof it
/// ends, and the shortest wall with one, in metres.
const WITH_CHIMNEY: f64 = 0.35;
const CHIMNEY_M: Plan = (1.1, 0.55);
const OVER_ROOF_M: f64 = 0.5;
const CHIMNEY_WALL_M: f64 = 4.0;
const CHIMNEYS: [[u8; 3]; 3] = [[142, 84, 66], [168, 152, 132], [206, 198, 184]];

/// Adds what leads up to the houses of a tile that nobody trades in, and their porches and
/// chimneys. `lost_walls` names the wall sections knocked out of a building, one bit each: a
/// broken house keeps only its drive and its path.
pub fn add_approaches(mesh: &mut BuiltMesh, tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) {
    each_house(tile, &mut |index, lot, doors, corners| {
        let paving = linear(
            DRIVES[lot.rng.index(DRIVES.len())],
            lot.rng.range(0.92, 1.05) as f32,
        );
        for way in lot.ways(doors) {
            way.pave(mesh, &lot.site, paving);
        }
        let lost = lost_walls(index);
        if lost & ((1 << OPEN_DOOR) - 1) == 0 {
            lot.porch(mesh, doors);
            lot.chimney(mesh, doors, corners);
        }
    });
    mesh.bare_from_here();
}

/// The drives and the paths of a tile's houses, each by the corners of the ground it covers.
pub fn paved_ways(tile: &BuiltTile) -> Vec<[GeoPoint; 4]> {
    let mut paved = Vec::new();
    each_house(tile, &mut |_, lot, doors, _| {
        for way in lot.ways(doors) {
            let corner = |along: f64, out: f64| {
                let at = Geodetic::from_ecef(by_wall(&lot.site, way.wall, along, 0.0, out));
                GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
            };
            paved.push([
                corner(way.left_m, 0.0),
                corner(way.right_m, 0.0),
                corner(way.right_m, way.long_m),
                corner(way.left_m, way.long_m),
            ]);
        }
    });
    paved
}

type TakeHouse<'a> = dyn FnMut(u32, &mut Lot<'_>, &Doors, &[Plan]) + 'a;

/// Gives `take` each house of a tile that nobody trades in, with its number, its doors and
/// its corners. A tile only seen from far off gives none.
fn each_house(tile: &BuiltTile, take: &mut TakeHouse<'_>) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    let Some(streets) = Streets::of(tile) else {
        return;
    };
    let trades: BTreeSet<u32> = tile.places.iter().map(|place| place.building).collect();
    for (index, building) in (0_u32..).zip(&tile.buildings) {
        if building.roof == Roof::Deck || trades.contains(&index) {
            continue;
        }
        let Some(first) = building.footprint.first().copied() else {
            continue;
        };
        let site = Site::at(first, f64::from(building.base_m));
        let corners = corners_of(building, &site);
        let doors = doors_of(&streets, building, &corners).filter(|doors| doors.house);
        if let Some(doors) = doors {
            let mut lot = Lot {
                site,
                offset: streets.plan(first),
                streets: &streets,
                building,
                rng: SeededRng::new((f64::from(variation(first)) * 3e9) as u64),
            };
            take(index, &mut lot, &doors, &corners);
        }
    }
}

/// A house and the ground before it.
struct Lot<'a> {
    site: Site,
    /// Where its first corner is among the streets.
    offset: Plan,
    streets: &'a Streets,
    building: &'a Building,
    rng: SeededRng,
}

/// A place so far along a wall, up from the house's base and out from the wall, in metres.
fn by_wall(site: &Site, wall: &Wall, along: f64, up: f64, out: f64) -> DVec3 {
    site.world(
        wall.from.0 + wall.along.0 * along + wall.out.0 * out,
        wall.from.1 + wall.along.1 * along + wall.out.1 * out,
        up,
    )
}

/// The way from a door to its road, along the wall from one place to another and so far out
/// from it, with its height over the house's base at each end, all in metres.
struct Way<'a> {
    wall: &'a Wall,
    left_m: f64,
    right_m: f64,
    long_m: f64,
    begin_m: f64,
    end_m: f64,
}

impl Way<'_> {
    fn pave(&self, mesh: &mut BuiltMesh, site: &Site, color: [f32; 4]) {
        let (left, right, long_m) = (self.left_m, self.right_m, self.long_m);
        let at = |along: f64, down: f64, out: f64| {
            let up = self.begin_m + (self.end_m - self.begin_m) * out / long_m;
            by_wall(site, self.wall, along, up - down, out)
        };
        let faces = [
            [
                at(left, 0.0, long_m),
                at(right, 0.0, long_m),
                at(right, 0.0, 0.0),
                at(left, 0.0, 0.0),
            ],
            [
                at(left, DEEP_M, 0.0),
                at(left, DEEP_M, long_m),
                at(left, 0.0, long_m),
                at(left, 0.0, 0.0),
            ],
            [
                at(right, DEEP_M, long_m),
                at(right, DEEP_M, 0.0),
                at(right, 0.0, 0.0),
                at(right, 0.0, long_m),
            ],
        ];
        for face in faces {
            mesh.quad(face, color);
        }
    }
}

impl Lot<'_> {
    /// The drives and the path of a house.
    fn ways<'d>(&self, doors: &'d Doors) -> Vec<Way<'d>> {
        [
            (&doors.garage, None, false),
            (&doors.alley, None, true),
            (&doors.front, Some(PATH_WIDE_M), false),
        ]
        .into_iter()
        .filter_map(|(door, wide_m, alley)| self.way(door.as_ref()?, wide_m, alley))
        .collect()
    }

    /// The way from a door to its road, as wide as a drive to the door if nothing else is
    /// said.
    fn way<'d>(&self, door: &'d DoorIn, wide_m: Option<f64>, alley: bool) -> Option<Way<'d>> {
        let (wall, middle_m, size_m) = door;
        let from = (
            self.offset.0 + wall.from.0 + wall.along.0 * middle_m,
            self.offset.1 + wall.from.1 + wall.along.1 * middle_m,
        );
        let (long_m, road_m) = self.streets.ahead(from, wall.out, alley)?;
        let begin_m = door_ground_m(self.building, wall, size_m.1)? + OVER_M;
        let end_m = road_m - f64::from(self.building.base_m) - UNDER_ROAD_M;
        let is_easy = (end_m - begin_m).abs() <= STEEPEST * long_m;
        if !(LONG_M.0..LONG_M.1).contains(&long_m) || !is_easy {
            return None;
        }
        let half_m = wide_m.unwrap_or(size_m.0 + DRIVE_WIDER_M) * 0.5;
        Some(Way {
            wall,
            left_m: middle_m - half_m,
            right_m: middle_m + half_m,
            long_m,
            begin_m,
            end_m,
        })
    }

    /// A small roof on two posts over the front door.
    fn porch(&mut self, mesh: &mut BuiltMesh, doors: &Doors) {
        let has_one = self.rng.chance(WITH_PORCH);
        let Some((wall, middle_m, size_m)) = doors.front.as_ref().filter(|_| has_one) else {
            return;
        };
        let Some(ground_m) = door_ground_m(self.building, wall, size_m.1) else {
            return;
        };
        let (high_m, thick_m) = PORCH_HIGH_M;
        let half = (size_m.0 + PORCH_WIDER_M) * 0.5;
        let (left, right) = (middle_m - half, middle_m + half);
        let roof_m = ground_m + high_m;
        if left < 0.0
            || right > wall.length_m
            || roof_m + thick_m > f64::from(self.building.height_m)
        {
            return;
        }
        let site = &self.site;
        let at = |along: f64, up: f64, out: f64| by_wall(site, wall, along, up, out);
        let roof = linear(self.building.roof_color, 1.0);
        let place = (left - 0.15, right + 0.15, roof_m, roof_m + thick_m);
        add_block(mesh, &at, place, PORCH_OUT_M, true, roof);
        let wood = linear(WOOD, 1.0);
        for start in [left, right - POST_M] {
            let post =
                |along: f64, up: f64, out: f64| at(along, up, out + PORCH_OUT_M - POST_M - 0.1);
            let place = (start, start + POST_M, ground_m - DEEP_M, roof_m);
            add_block(mesh, &post, place, POST_M, false, wood);
        }
    }

    /// A chimney against the longest wall that has no door in it.
    fn chimney(&mut self, mesh: &mut BuiltMesh, doors: &Doors, corners: &[Plan]) {
        let color = CHIMNEYS[self.rng.index(CHIMNEYS.len())];
        if !self.rng.chance(WITH_CHIMNEY) || self.building.roof == Roof::Flat {
            return;
        }
        let taken: Vec<Plan> = [&doors.front, &doors.alley]
            .into_iter()
            .flatten()
            .map(|(wall, _, _)| wall.from)
            .collect();
        let walls = corners.iter().zip(corners.iter().cycle().skip(1));
        let free = walls.filter(|(from, _)| !taken.contains(from));
        let length = |(from, to): &(&Plan, &Plan)| (to.0 - from.0).hypot(to.1 - from.1);
        let longest = free.max_by(|a, b| length(a).total_cmp(&length(b)));
        let Some((from, to)) = longest.filter(|wall| length(wall) >= CHIMNEY_WALL_M) else {
            return;
        };
        let long_m = length(&(from, to));
        let along = ((to.0 - from.0) / long_m, (to.1 - from.1) / long_m);
        let wall = Wall {
            from: *from,
            along,
            out: (along.1, -along.0),
            length_m: long_m,
            road_m: (0.0, 0.0),
        };
        let middle_m = long_m * self.rng.range(0.4, 0.6);
        let (wide_m, deep_m) = CHIMNEY_M;
        let top_m = f64::from(self.building.height_m + self.building.roof_height_m) + OVER_ROOF_M;
        let site = &self.site;
        // Its back is inside the wall, and over the roof it is seen from behind as well.
        let at = |along: f64, up: f64, out: f64| by_wall(site, &wall, along, up, out - 0.1);
        let color = linear(color, tone_of(self.building.footprint[0]));
        let (left, right) = (middle_m - wide_m * 0.5, middle_m + wide_m * 0.5);
        let place = (left, right, -DEEP_M, top_m);
        add_block(mesh, &at, place, deep_m, false, color);
        let low_m = f64::from(self.building.height_m) - 0.3;
        let back = [
            at(right, low_m, 0.0),
            at(left, low_m, 0.0),
            at(left, top_m, 0.0),
            at(right, top_m, 0.0),
        ];
        mesh.quad(back, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use ow_math::Vec3;

    /// A house 10 m north of a street, so many millionths of a degree east of the first.
    fn house(east: u32) -> BuiltTile {
        let mut tile = sample();
        tile.places.clear();
        for building in &mut tile.buildings {
            for corner in &mut building.footprint {
                corner.longitude_deg += f64::from(east) * 1e-6;
            }
        }
        tile
    }

    fn approaches(tile: &BuiltTile, lost: u64) -> BuiltMesh {
        let mut mesh = BuiltMesh::new(tile);
        add_approaches(&mut mesh, tile, &|_| lost);
        assert_eq!(mesh.uvs.len(), mesh.positions.len());
        mesh
    }

    #[test]
    fn a_house_has_a_drive_and_a_path_as_far_as_the_pavement() {
        let tile = house(0);
        let mesh = approaches(&tile, 1);
        // Two slabs of a top and two sides.
        assert_eq!(mesh.triangle_count(), 2 * 3 * 2);
        let site = Site::at(tile.buildings[0].footprint[0], 0.0);
        let origin = site.world(0.0, 0.0, 0.0);
        let north = site.world(0.0, 1.0, 0.0) - origin;
        let from_wall = mesh.positions.iter().map(|at| {
            let at = mesh.center + Vec3::from_array(*at).as_dvec3();
            (at - origin).dot(north)
        });
        let (far, near) = from_wall.fold((0.0_f64, -9.0_f64), |(far, near), at| {
            (far.min(at), near.max(at))
        });
        // The road's middle is 10 m off. Half of it, the parked cars and the pavement take
        // 4.5, 2.1 and 1.6 m of that.
        assert!((far + 1.8).abs() < 0.1, "the drives end {far} m off");
        assert!(near.abs() < 0.2, "they begin {near} m off");
        assert_eq!(paved_ways(&tile).len(), 2);
        for at in &mesh.positions {
            let at = Geodetic::from_ecef(mesh.center + Vec3::from_array(*at).as_dvec3());
            assert!((11.0..13.5).contains(&at.height_m), "{}", at.height_m);
        }
    }

    #[test]
    fn some_houses_have_porches_and_chimneys_and_a_shop_has_nothing() {
        let count = |lost: u64| -> Vec<usize> {
            (0..40)
                .map(|east| approaches(&house(east), lost).triangle_count())
                .collect()
        };
        let (whole, broken) = (count(0), count(1));
        let more = whole.iter().zip(&broken).filter(|(a, b)| a > b).count();
        assert!((8..38).contains(&more), "{more} of 40 have either");
        assert!(whole.iter().all(|count| *count < 120));
        assert_eq!(whole, count(0));
        assert_eq!(approaches(&sample(), 0).triangle_count(), 0);
    }
}
