//! What leads up to a house and stands out from it: the drive to its garage, the path to its
//! door, the porch over that and a chimney.
//!
//! The map knows none of these. They are drawn from near only and are not solid. The porch and
//! the chimney are part of the house's mesh. Of the drives and the paths this says only where
//! they are, for they lie along ground that a built tile does not know.

use crate::entrance::{
    DoorIn, Doors, Streets, Wall, add_block, corners_of, door_ground_m, doors_of,
};
use crate::mesh::{BuiltMesh, OPEN_DOOR, Site, linear, tone_of, variation};
use crate::paint::{PAINT_FROM_LEVEL, PATH_COLOR, PAVEMENT_COLOR, Plan};
use crate::tile::{Building, BuiltTile, GeoPoint, Road, Roof};
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng, hypot};
use std::collections::{BTreeMap, BTreeSet};

/// The least and the most a drive or a path is long, in metres, and the most it rises or
/// falls to the road for each metre.
const LONG_M: (f64, f64) = (0.8, 26.0);
const STEEPEST: f64 = 0.14;
/// How deep what stands on the ground goes into it, in metres.
const DEEP_M: f64 = 0.45;
/// How far over the ground a drive or a path lies, in metres.
const OVER_M: f64 = 0.05;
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

/// The most and the least there is between a wall and the pavement of its street that is paved,
/// in metres. Beyond the most it is a garden or a car park.
const FRONTAGE_M: (f64, f64) = (0.25, 12.0);
/// The shortest wall with paving before it, and the longest piece that is laid of one colour,
/// in metres.
const FRONTAGE_WALL_M: f64 = 2.0;
const FRONTAGE_PIECE_M: f64 = 5.0;
/// How far the paving goes on under the pavement and the wall, in metres, so that no ground
/// shows between them.
const FRONTAGE_UNDER_M: f64 = 0.3;
/// How far over the ground it lies, in metres: under a drive that crosses it.
const FRONTAGE_OVER_M: f64 = 0.04;
/// The farthest two walls are apart round whose corner the paving goes on, in metres.
const FRONTAGE_CORNER_M: f64 = 15.0;
/// How far the paving before a wall goes under that of a street for people on foot, in metres:
/// the outermost of its strips may be left out near the walls.
const ON_FOOT_UNDER_M: f64 = 3.2;
/// The least and the most of its colour a piece has.
const FRONTAGE_TONES: (f64, f64) = (0.9, 1.02);

/// The share of houses with a porch, how much wider than its door and how deep it is, how high
/// its roof is over the step and how thick, and how thick its posts are, in metres.
const WITH_PORCH: f64 = 0.45;
const PORCH_WIDER_M: f64 = 1.0;
pub(crate) const PORCH_OUT_M: f64 = 1.5;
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

/// What a [`PavedWay`] is part of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WayKind {
    /// The drive to a garage or the path to a door.
    ToADoor,
    /// A car park, or an apron where aircraft stand, or what is painted on one.
    CarPark,
    /// A runway or a taxiway, or what is painted on one.
    Airfield,
    /// A sports ground, a playground or a part of a golf course, or what is painted on one.
    Ground,
    /// The paving between the wall of a shop, an office or a block of flats and the pavement
    /// of its street.
    Frontage,
}

/// A drive or a path that leads from a door to its road, or a piece of other paving.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PavedWay {
    /// Its corners: two at the house, and then the two at the road, going round.
    pub corners: [GeoPoint; 4],
    /// How far it is from the house to the road, in metres.
    pub long_m: f64,
    /// How wide it is, in metres.
    pub wide_m: f64,
    /// What it is paved with, as red, green and blue.
    pub color: [u8; 3],
    /// How far over the ground it lies, in metres.
    pub over_m: f64,
    /// What it is part of.
    pub kind: WayKind,
}

/// Adds the porches and chimneys of the houses of a tile that nobody trades in.
/// `lost_walls` names the wall sections knocked out of a building, one bit each: a broken
/// house has neither.
pub fn add_porches(mesh: &mut BuiltMesh, tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) {
    each_house(tile, &mut |index, lot, doors, corners| {
        let lost = lost_walls(index);
        if lost & ((1 << OPEN_DOOR) - 1) == 0 {
            lot.porch(mesh, doors);
            lot.chimney(mesh, doors, corners);
        }
    });
    mesh.bare_from_here();
}

/// The houses of a tile with a porch, each with how far over its base the middle of the front
/// edge of the porch's roof is, in metres.
pub(crate) fn porches(tile: &BuiltTile) -> BTreeMap<u32, f64> {
    let mut found = BTreeMap::new();
    each_house(tile, &mut |index, lot, doors, _| {
        if let Some(porch) = lot.porch_place(doors) {
            found.insert(index, porch.roof_m + PORCH_HIGH_M.1 * 0.5);
        }
    });
    found
}

/// The drives and the paths of the houses of a tile that nobody trades in.
pub fn paved_ways(tile: &BuiltTile) -> Vec<PavedWay> {
    let mut paved = Vec::new();
    each_house(tile, &mut |_, lot, doors, _| {
        let color = DRIVES[lot.rng.index(DRIVES.len())];
        for (door, wide_m, alley) in [
            (&doors.garage, None, false),
            (&doors.alley, None, true),
            (&doors.front, Some(PATH_WIDE_M), false),
        ] {
            let way = door.as_ref();
            paved.extend(way.and_then(|door| lot.way(door, wide_m, alley, color)));
        }
    });
    paved
}

/// The paving between the walls of a tile's shops, offices and blocks of flats and the
/// pavements of the streets they look on. `beside` are the roads of the tiles next to it: a
/// building at the edge of a tile often looks on one of those.
pub fn frontages(tile: &BuiltTile, beside: &[&Road]) -> Vec<PavedWay> {
    let mut paved = Vec::new();
    if tile.id.level < PAINT_FROM_LEVEL {
        return paved;
    }
    let Some(mut streets) = Streets::of(tile) else {
        return paved;
    };
    streets.add(beside.iter().copied());
    let on_foot = streets.on_foot(tile, beside);
    let trades: BTreeSet<u32> = tile.places.iter().map(|place| place.building).collect();
    for (index, building) in (0_u32..).zip(&tile.buildings) {
        let Some(first) = building.footprint.first().copied() else {
            continue;
        };
        if building.roof == Roof::Deck {
            continue;
        }
        let site = Site::at(first, f64::from(building.base_m));
        let corners = corners_of(building, &site);
        let is_house = || doors_of(&streets, building, &corners).is_none_or(|doors| doors.house);
        let has_garden = !trades.contains(&index) && is_house();
        let offset = streets.plan(first);
        // Of a town's streets only those right before the building are asked about, for each
        // piece of its walls.
        let start = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        let around = corners.iter().fold(start, |(least, most), corner| {
            let (east, north) = (corner.0 + offset.0, corner.1 + offset.1);
            (
                (least.0.min(east), least.1.min(north)),
                (most.0.max(east), most.1.max(north)),
            )
        });
        let near = |streets: &Streets| streets.within(around, FRONTAGE_M.1);
        let front = Front {
            offset,
            streets: (!has_garden).then(|| near(&streets)),
            on_foot: near(&on_foot),
            site: &site,
        };
        let mut rng = SeededRng::new((f64::from(variation(first)) * 7e9) as u64);
        front.pave(&corners, &mut rng, &mut paved);
    }
    paved
}

/// What the paving before the walls of a building is worked out from.
struct Front<'a> {
    /// Where the building's first corner is among the streets.
    offset: Plan,
    /// The streets for cars, unless there is a garden before the building.
    streets: Option<Streets>,
    /// Those for people on foot, which are paved to the walls of all buildings.
    on_foot: Streets,
    site: &'a Site,
}

impl Front<'_> {
    /// How far it is from a place at the wall to the pavement straight ahead, in metres, if
    /// what is between is paved, and what colour that is, as red, green and blue.
    fn deep_m(&self, from: Plan, out: Plan) -> Option<(f64, [u8; 3])> {
        let from = (from.0 + self.offset.0, from.1 + self.offset.1);
        let (least_m, most_m) = FRONTAGE_M;
        if let Some((deep_m, _)) = self.on_foot.ahead(from, out, false)
            && (-ON_FOOT_UNDER_M..most_m).contains(&deep_m)
        {
            return Some((deep_m.max(0.0) + ON_FOOT_UNDER_M, PATH_COLOR));
        }
        let (deep_m, _) = self.streets.as_ref()?.ahead(from, out, false)?;
        (least_m..most_m)
            .contains(&deep_m)
            .then_some((deep_m + FRONTAGE_UNDER_M, PAVEMENT_COLOR))
    }

    fn pave(&self, corners: &[Plan], rng: &mut SeededRng, paved: &mut Vec<PavedWay>) {
        let ahead = |at: Plan, way: Plan, far_m: f64| (at.0 + way.0 * far_m, at.1 + way.1 * far_m);
        let mut lay = |plan: [Plan; 4], long_m: f64, wide_m: f64, color: [u8; 3]| {
            let tone = rng.range(FRONTAGE_TONES.0, FRONTAGE_TONES.1);
            let corner = |(east, north): Plan| {
                let at = Geodetic::from_ecef(self.site.world(east, north, 0.0));
                GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
            };
            paved.push(PavedWay {
                corners: plan.map(corner),
                long_m,
                wide_m,
                color: color.map(|part| (f64::from(part) * tone).min(255.0) as u8),
                over_m: FRONTAGE_OVER_M,
                kind: WayKind::Frontage,
            });
        };
        let mut walls: Vec<PavedWall> = Vec::new();
        for (from, to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
            let long_m = hypot(to.0 - from.0, to.1 - from.1);
            if long_m < 1e-3 {
                continue;
            }
            let along = ((to.0 - from.0) / long_m, (to.1 - from.1) / long_m);
            let out = (along.1, -along.0);
            let pieces = (long_m / FRONTAGE_PIECE_M).ceil().max(1.0) as usize;
            let piece_m = long_m / pieces as f64;
            // Some walls are a centimetre long.
            let inset_m = (long_m * 0.5).min(0.01);
            let mut last: Option<f64> = None;
            let mut wall = PavedWall {
                long_m,
                ends: [None; 2],
            };
            for edge in 0..=pieces {
                // Not quite at the ends, where the street next to it might be met.
                let along_m = (edge as f64 * piece_m).clamp(inset_m, long_m - inset_m);
                let at = ahead(*from, along, along_m);
                let is_long = long_m >= FRONTAGE_WALL_M;
                let deep = is_long.then(|| self.deep_m(at, out)).flatten();
                let deep_m = deep.map(|(deep_m, _)| deep_m);
                let end = deep_m.map(|deep_m| (at, out, deep_m));
                if edge == 0 {
                    wall.ends[0] = end;
                }
                wall.ends[1] = end;
                if let Some((near_m, (far_m, color))) = last.zip(deep) {
                    let start = ahead(*from, along, (along_m - piece_m).max(0.0));
                    let [a, b] = [start, at].map(|at| ahead(at, out, -FRONTAGE_UNDER_M));
                    let plan = [a, b, ahead(at, out, far_m), ahead(start, out, near_m)];
                    lay(plan, near_m.max(far_m), piece_m, color);
                }
                last = deep_m;
            }
            walls.push(wall);
        }
        // Round the corners, and past short walls between two paved ones, such as one that is
        // set across the corner of a street.
        for (index, wall) in walls.iter().enumerate() {
            let Some((at, out, deep_m)) = wall.ends[1] else {
                continue;
            };
            let mut passed_m = 0.0;
            let after = walls.iter().cycle().skip(index + 1).take(walls.len() - 1);
            let next = after
                .take_while(|wall| {
                    let is_near = passed_m <= FRONTAGE_CORNER_M;
                    if wall.ends[0].is_none() {
                        passed_m += wall.long_m;
                    }
                    is_near
                })
                .find_map(|wall| wall.ends[0]);
            let Some((to, next, next_m)) = next else {
                continue;
            };
            // How sharply it turns round, and only outward.
            let turns = out.0 * next.1 - out.1 * next.0;
            let gap = (to.0 - at.0, to.1 - at.1);
            if turns < 0.2 || hypot(gap.0, gap.1) > FRONTAGE_CORNER_M {
                continue;
            }
            let (side, aside) = (ahead(at, out, deep_m), ahead(to, next, next_m));
            // Where the edges of both pavings meet. A wall runs a quarter turn left of the
            // way out of it.
            let (along, along_next) = ((-out.1, out.0), (-next.1, next.0));
            let off = (aside.0 - side.0, aside.1 - side.1);
            let far_m = (off.0 * along_next.1 - off.1 * along_next.0) / turns;
            if !(0.0..FRONTAGE_CORNER_M + FRONTAGE_M.1).contains(&far_m) {
                continue;
            }
            let meets = ahead(side, along, far_m);
            let wide_m = far_m.max(deep_m);
            lay([at, to, aside, meets], wide_m, next_m, PAVEMENT_COLOR);
            lay([at, meets, side, side], deep_m, far_m, PAVEMENT_COLOR);
        }
    }
}

/// A wall and the paving at both its ends, if there is any: the place at the wall, the way
/// out of it and how deep it is, in metres.
struct PavedWall {
    long_m: f64,
    ends: [Option<(Plan, Plan, f64)>; 2],
}

/// The ways from the front doors of the houses of a tile that nobody trades in to their
/// roads, each from the wall to the end at the road.
pub fn front_paths(tile: &BuiltTile) -> Vec<(GeoPoint, GeoPoint)> {
    let paths = front_paths_of_houses(tile).into_iter();
    paths.map(|(_, door, road)| (door, road)).collect()
}

/// The same, each after the place of its house among the buildings of the tile.
pub fn front_paths_of_houses(tile: &BuiltTile) -> Vec<(u32, GeoPoint, GeoPoint)> {
    let mut paths = Vec::new();
    each_house(tile, &mut |index, lot, doors, _| {
        let front = doors.front.as_ref();
        let way = front.and_then(|door| lot.way(door, Some(PATH_WIDE_M), false, DRIVES[0]));
        paths.extend(way.map(|way| {
            let between = |a: GeoPoint, b: GeoPoint| {
                GeoPoint::new(
                    f64::midpoint(a.longitude_deg, b.longitude_deg),
                    f64::midpoint(a.latitude_deg, b.latitude_deg),
                )
            };
            let [a, b, c, d] = way.corners;
            (index, between(a, b), between(c, d))
        }));
    });
    paths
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

/// Where a porch goes: its wall, from where to where along that, and how high the ground and
/// the underside of its roof are over the base of the house, all in metres.
struct Porch<'a> {
    wall: &'a Wall,
    sides: Plan,
    ground_m: f64,
    roof_m: f64,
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

impl Lot<'_> {
    /// The way from a door to its road, as wide as a drive to the door if nothing else is
    /// said.
    fn way(
        &self,
        (wall, middle_m, size_m): &DoorIn,
        wide_m: Option<f64>,
        alley: bool,
        color: [u8; 3],
    ) -> Option<PavedWay> {
        let from = (
            self.offset.0 + wall.from.0 + wall.along.0 * middle_m,
            self.offset.1 + wall.from.1 + wall.along.1 * middle_m,
        );
        let (long_m, road_m) = self.streets.ahead(from, wall.out, alley)?;
        let rises_m = road_m - f64::from(self.building.base_m);
        let foot_m = door_ground_m(self.building, wall, size_m.1)?;
        let is_easy = (rises_m - foot_m).abs() <= STEEPEST * long_m;
        if !(LONG_M.0..LONG_M.1).contains(&long_m) || !is_easy {
            return None;
        }
        let wide_m = wide_m.unwrap_or(size_m.0 + DRIVE_WIDER_M);
        let corner = |aside: f64, out: f64| {
            let at = by_wall(&self.site, wall, middle_m + aside * wide_m, 0.0, out);
            let at = Geodetic::from_ecef(at);
            GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
        };
        Some(PavedWay {
            corners: [
                corner(-0.5, 0.0),
                corner(0.5, 0.0),
                corner(0.5, long_m),
                corner(-0.5, long_m),
            ],
            long_m,
            wide_m,
            color,
            over_m: OVER_M,
            kind: WayKind::ToADoor,
        })
    }

    /// Where the porch over the front door goes, if the house has one.
    fn porch_place<'d>(&mut self, doors: &'d Doors) -> Option<Porch<'d>> {
        let has_one = self.rng.chance(WITH_PORCH);
        let (wall, middle_m, size_m) = doors.front.as_ref().filter(|_| has_one)?;
        let ground_m = door_ground_m(self.building, wall, size_m.1)?;
        let (high_m, thick_m) = PORCH_HIGH_M;
        let half = (size_m.0 + PORCH_WIDER_M) * 0.5;
        let (left, right) = (middle_m - half, middle_m + half);
        let roof_m = ground_m + high_m;
        if left < 0.0
            || right > wall.length_m
            || roof_m + thick_m > f64::from(self.building.height_m)
        {
            return None;
        }
        Some(Porch {
            wall,
            sides: (left, right),
            ground_m,
            roof_m,
        })
    }

    /// A small roof on two posts over the front door.
    fn porch(&mut self, mesh: &mut BuiltMesh, doors: &Doors) {
        let Some(porch) = self.porch_place(doors) else {
            return;
        };
        let Porch {
            wall,
            sides: (left, right),
            ground_m,
            roof_m,
        } = porch;
        let thick_m = PORCH_HIGH_M.1;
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
        let length = |(from, to): &(&Plan, &Plan)| hypot(to.0 - from.0, to.1 - from.1);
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

    fn porches(tile: &BuiltTile, lost: u64) -> BuiltMesh {
        let mut mesh = BuiltMesh::new(tile);
        add_porches(&mut mesh, tile, &|_| lost);
        assert_eq!(mesh.uvs.len(), mesh.positions.len());
        mesh
    }

    #[test]
    fn the_ground_before_a_shop_is_paved_as_far_as_the_pavement() {
        assert!(frontages(&house(0), &[]).is_empty(), "a house has a garden");
        let mut tile = sample();
        let laid = frontages(&tile, &[]);
        assert!(!laid.is_empty());
        let wall = tile.buildings[0].footprint[0].latitude_deg;
        let north_m = |at: GeoPoint| (at.latitude_deg - wall) * 110_900.0;
        for way in &laid {
            let [a, b, c, d] = way.corners;
            // From under the wall to under the pavement, 1.8 m off at the most.
            assert!((north_m(a) - FRONTAGE_UNDER_M).abs() < 0.1, "{way:?}");
            assert!((north_m(b) - FRONTAGE_UNDER_M).abs() < 0.1, "{way:?}");
            assert!(north_m(c) < -0.3 && north_m(c) > -2.3, "{way:?}");
            assert!(north_m(d) < -0.3 && north_m(d) > -2.3, "{way:?}");
            assert!(a.longitude_deg < b.longitude_deg && d.longitude_deg < c.longitude_deg);
            assert!(way.wide_m <= FRONTAGE_PIECE_M + 1e-6);
        }
        // It is the same if the street is one of the tile beside it.
        let roads = std::mem::take(&mut tile.roads);
        assert!(frontages(&tile, &[]).is_empty());
        assert_eq!(frontages(&tile, &roads.iter().collect::<Vec<_>>()), laid);
    }

    #[test]
    fn a_wall_of_a_centimetre_is_no_trouble() {
        let mut tile = sample();
        let laid = frontages(&tile, &[]);
        let corners = &mut tile.buildings[0].footprint;
        let mut by_it = corners[0];
        by_it.latitude_deg += 4e-8;
        corners.push(by_it);
        assert_eq!(frontages(&tile, &[]).len(), laid.len());
    }

    #[test]
    fn a_house_has_a_drive_and_a_path_as_far_as_the_pavement() {
        let tile = house(0);
        let ways = paved_ways(&tile);
        assert_eq!(ways.len(), 2);
        assert!(ways.iter().any(|way| way.wide_m < 1.5));
        assert!(ways.iter().any(|way| way.wide_m > 2.5));
        let wall = tile.buildings[0].footprint[0].latitude_deg;
        for way in ways {
            // The road's middle is 10 m off, and from 10 m east on comes nearer by an eighth.
            // Half of it, the parked cars and the pavement take 8.2 m of that, straight across.
            let from = tile.buildings[0].footprint[0].longitude_deg;
            let middle = (way.corners[0].longitude_deg + way.corners[1].longitude_deg) / 2.0;
            let bends_m = ((middle - from) * 92_300.0 - 10.0).max(0.0) / 8.0;
            let across = if bends_m > 0.0 {
                8.0_f64.hypot(1.0) / 8.0
            } else {
                1.0
            };
            let long_m = 10.0 - bends_m - 8.2 * across;
            assert!(
                (way.long_m - long_m).abs() < 0.05,
                "{} m long, not {long_m}",
                way.long_m
            );
            let north_m = |at: GeoPoint| (at.latitude_deg - wall) * 110_900.0;
            let [a, b, c, d] = way.corners.map(north_m);
            assert!(a.abs() < 0.1 && b.abs() < 0.1, "it begins at the wall");
            assert!((c + way.long_m).abs() < 0.1 && (d + way.long_m).abs() < 0.1);
        }
        assert!(paved_ways(&sample()).is_empty());
        let paths = front_paths(&tile);
        let [(door, road)] = paths.as_slice() else {
            unreachable!("one house has one front path: {paths:?}")
        };
        let north_m = |at: &GeoPoint| (at.latitude_deg - wall) * 110_900.0;
        assert!(north_m(door).abs() < 0.1, "it begins at the wall");
        assert!(north_m(road) < -0.5, "it leads to the road");
    }

    #[test]
    fn some_houses_have_porches_and_chimneys_and_a_shop_has_neither() {
        let whole: Vec<usize> = (0..40)
            .map(|east| porches(&house(east), 0).triangle_count())
            .collect();
        let have = whole.iter().filter(|count| **count > 0).count();
        assert!((8..38).contains(&have), "{have} of 40 have either");
        assert!(whole.iter().all(|count| *count < 120));
        assert_eq!(porches(&house(0), 0).triangle_count(), whole[0]);
        assert!((0..40).all(|east| porches(&house(east), 1).triangle_count() == 0));
        assert_eq!(porches(&sample(), 0).triangle_count(), 0);
    }
}
