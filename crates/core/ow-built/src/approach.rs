//! What leads up to a house and stands out from it: the drive to its garage, the path to its
//! door, the porch over that and a chimney.
//!
//! The map knows none of these. They are drawn from near only and are not solid. The porch and
//! the chimney are part of the house's mesh. Of the drives and the paths this says only where
//! they are, for they lie along ground that a built tile does not know.

use crate::covering::{Covering, Eaves, Skin};
use crate::entrance::{
    DoorIn, Doors, Streets, Wall, add_block, corners_of, door_ground_m, doors_of,
};
use crate::facade::{Front as Finish, WallWindows};
use crate::mesh::{BuiltMesh, OPEN_DOOR, Site, linear, tone_of, variation};
use crate::paint::{PAINT_FROM_LEVEL, PATH_COLOR, PAVEMENT_COLOR, Plan};
use crate::solar::add_panels;
use crate::solid::{At, add_arched_wall, add_beam, add_post};
use crate::style::{Look, Porch as PorchKind};
use crate::tile::{Building, BuiltTile, GeoPoint, Road, Roof};
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng, hypot};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

/// The least and the most a drive or a path is long, in metres, and the most it rises or
/// falls to the road for each metre.
const LONG_M: (f64, f64) = (0.8, 26.0);
const STEEPEST: f64 = 0.14;
/// How far a wall may stand over a pavement and its door still have a way over the planted strip
/// beside the street, in metres.
const MOST_OVER_M: f64 = 1.2;
/// How deep what stands on the ground goes into it, in metres.
const DEEP_M: f64 = 0.45;
/// How far over the ground a drive or a path lies, in metres.
const OVER_M: f64 = 0.05;
/// The same where it crosses the planted strip beside a street.
const OVER_VERGE_M: f64 = 0.085;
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

/// The porch of a house in a style, by its kind, all in metres. One with an arch: how much wider
/// than the door it is, how deep, how thick its walls are, how wide the arch and where it
/// springs, how high the wall is over the ground and how much its roof rises to the house.
const ARCHED_WIDER_M: f64 = 2.0;
const ARCHED_OUT_M: f64 = 1.7;
const ARCHED_WALL_M: f64 = 0.3;
const ARCH_M: Plan = (1.5, 1.75);
const ARCHED_HIGH_M: Plan = (2.9, 0.35);
/// How high the walls at its sides are over the ground.
const ARCHED_SIDE_M: f64 = 0.8;
/// A deep one on heavy posts: how deep it is, how high its beam is over the ground and how
/// thick, how much its roof rises to the house and how far it reaches past the posts, how far
/// it stays from the ends of the wall and from a garage, and the least it is wide.
const DEEP_OUT_M: f64 = 2.2;
const BEAM_M: Plan = (2.35, 0.22);
const DEEP_ROOF_M: Plan = (0.45, 0.4);
const DEEP_ASIDE_M: Plan = (0.15, 0.3);
const DEEP_LEAST_M: f64 = 3.0;
/// How wide its piers of stone are and how high over the ground, how wide the posts on them are
/// at their foot, how much narrower they end on each side, and how far apart they are at most.
const PIER_M: Plan = (0.5, 0.85);
const TAPERED_M: Plan = (0.34, 0.07);
const PIERS_APART_M: f64 = 3.6;
/// How high its floor is over the ground.
const DEEP_FLOOR_M: f64 = 0.12;
const PIER_STONE: [u8; 3] = [134, 122, 108];
/// One with a gable on columns: how much wider than the door it is, how deep, how high the beam
/// is over the ground and how thick, how thick a column is, and how steep the gable.
const GABLED_WIDER_M: f64 = 1.5;
const GABLED_OUT_M: f64 = 1.5;
const LINTEL_M: Plan = (2.45, 0.22);
const COLUMN_M: f64 = 0.2;
const GABLE_STEEP: f64 = 0.5;
/// A slab that hangs over the door: how much wider than that it is, how deep, how high over the
/// ground and how thick.
const SLAB_WIDER_M: f64 = 1.7;
const SLAB_OUT_M: f64 = 1.25;
const SLAB_M: Plan = (2.55, 0.12);
/// How far over the step the number of a house is whose door has an arch over it.
const OVER_ARCH_M: f64 = 2.9;

/// The share of houses with a chimney, how wide and how deep it is, how far over the roof it
/// ends, and the shortest wall with one, in metres.
const WITH_CHIMNEY: f64 = 0.35;
const CHIMNEY_M: Plan = (1.1, 0.55);
const OVER_ROOF_M: f64 = 0.5;
const CHIMNEY_WALL_M: f64 = 4.0;
/// A chimney with no channel over this is laid in brick or stone, a paler one is plastered.
const PLASTERED_FROM: u8 = 175;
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

/// Adds the porches, chimneys and solar panels of the houses of a tile that nobody trades in.
/// `lost_walls` names the wall sections knocked out of a building, one bit each: a broken
/// house has none of them.
pub fn add_porches(mesh: &mut BuiltMesh, tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) {
    each_house(tile, &mut |index, lot, doors, corners| {
        let lost = lost_walls(index);
        if lost & ((1 << OPEN_DOOR) - 1) == 0 {
            lot.porch(mesh, doors);
            lot.chimney(mesh, doors, corners);
            let seed = (f64::from(variation(lot.building.footprint[0])) * 3e9) as u64;
            add_panels(mesh, &lot.site, lot.building, corners, seed);
        }
    });
    mesh.bare_from_here();
}

/// The houses of a tile whose number is not on the wall right over the door, each with how far
/// over its base the middle of the number is and how far out from the wall, in metres: on the
/// front of its porch, or over the arch of its door.
pub(crate) fn number_places(tile: &BuiltTile) -> BTreeMap<u32, Plan> {
    let mut found = BTreeMap::new();
    each_house(tile, &mut |index, lot, doors, _| {
        if let Some(porch) = lot.porch_place(doors) {
            found.extend(porch.number_m().map(|place| (index, place)));
        } else if lot.look.is_some_and(|look| look.arched_door)
            && let Some((wall, _, size_m)) = &doors.front
            && let Some(ground_m) = door_ground_m(lot.building, wall, size_m.1)
        {
            found.insert(index, (ground_m + OVER_ARCH_M, 0.0));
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
            let way = way.and_then(|door| lot.way(door, wide_m, alley, color));
            paved.extend(
                way.into_iter()
                    .flat_map(|(way, over_verge)| [way, over_verge])
                    .flatten(),
            );
        }
    });
    paved
}

/// The paving between the walls of a tile's shops, offices and blocks of flats and the
/// pavements of the streets they look on. `beside` are the roads of the tiles next to it: a
/// building at the edge of a tile often looks on one of those.
pub fn frontages(tile: &BuiltTile, beside: &[&Road]) -> Vec<PavedWay> {
    let mut paved = Vec::new();
    if let Some(frontages) = Frontages::of(tile, beside) {
        frontages.pave(tile, 0..tile.buildings.len(), &mut paved);
    }
    paved
}

/// The same a few buildings at a time, for whoever cannot wait for all of a tile.
pub struct Frontages {
    streets: Streets,
    on_foot: Streets,
    /// The buildings that somebody trades in.
    trades: BTreeSet<u32>,
}

impl Frontages {
    /// The streets that the buildings of a tile look on, or `None` when nothing is paved there.
    pub fn of(tile: &BuiltTile, beside: &[&Road]) -> Option<Self> {
        if tile.id.level < PAINT_FROM_LEVEL {
            return None;
        }
        let mut streets = Streets::of(tile)?;
        streets.add(beside.iter().copied());
        Some(Self {
            on_foot: streets.on_foot(tile, beside),
            trades: tile.places.iter().map(|place| place.building).collect(),
            streets,
        })
    }

    /// Adds the paving before some of the buildings of the same tile, by their numbers.
    pub fn pave(&self, tile: &BuiltTile, which: Range<usize>, paved: &mut Vec<PavedWay>) {
        let Self {
            streets, on_foot, ..
        } = self;
        let buildings = tile.buildings.iter().enumerate();
        for (index, building) in buildings.skip(which.start).take(which.len()) {
            let Some(first) = building.footprint.first().copied() else {
                continue;
            };
            if building.roof == Roof::Deck {
                continue;
            }
            let site = Site::at(first, f64::from(building.base_m));
            let corners = corners_of(building, &site);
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
            let is_house = || doors_of(streets, building, &corners).is_none_or(|doors| doors.house);
            let has_garden = || !self.trades.contains(&(index as u32)) && is_house();
            // To look for its doors takes longest, and most buildings stand back from the street.
            let before = Some(near(streets)).filter(|streets| !streets.is_empty());
            let front = Front {
                offset,
                streets: before.filter(|_| !has_garden()),
                on_foot: near(on_foot),
                site: &site,
            };
            if front.streets.is_none() && front.on_foot.is_empty() {
                continue;
            }
            let mut rng = SeededRng::new((f64::from(variation(first)) * 7e9) as u64);
            front.pave(&corners, &mut rng, paved);
        }
    }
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
        if let Some((deep_m, ..)) = self.on_foot.ahead(from, out, false)
            && (-ON_FOOT_UNDER_M..most_m).contains(&deep_m)
        {
            return Some((deep_m.max(0.0) + ON_FOOT_UNDER_M, PATH_COLOR));
        }
        let (deep_m, ..) = self.streets.as_ref()?.ahead(from, out, false)?;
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
            // Some walls on the map are shorter than twice the usual inset.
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
        paths.extend(way.and_then(|(way, _)| way).map(|way| {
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
                look: building.style.look(),
                rng: SeededRng::new((f64::from(variation(first)) * 3e9) as u64),
            };
            take(index, &mut lot, &doors, &corners);
        }
    }
}

/// Where a porch goes: its wall, from where to where along that, and how high the ground and
/// the underside of its roof are over the base of the house, all in metres.
struct Porch<'a> {
    kind: PorchKind,
    wall: &'a Wall,
    /// Where the middle of the door is along the wall.
    middle_m: f64,
    sides: Plan,
    ground_m: f64,
    roof_m: f64,
}

impl Porch<'_> {
    /// Where the number of the house is on it: how far over the base of the house and how far
    /// out from the wall. `None` where that is over the door as without a porch.
    fn number_m(&self) -> Option<Plan> {
        let over_m = |high_m: f64| self.ground_m + high_m;
        match self.kind {
            PorchKind::Small => Some((self.roof_m + PORCH_HIGH_M.1 * 0.5, PORCH_OUT_M)),
            PorchKind::Slab => Some((self.roof_m + SLAB_M.1 * 0.5, SLAB_OUT_M)),
            PorchKind::Gabled => Some((self.roof_m + LINTEL_M.1 * 0.5, GABLED_OUT_M)),
            PorchKind::Arched => {
                let top_m = ARCH_M.0 * 0.5 + ARCH_M.1;
                let middle_m = f64::midpoint(top_m, ARCHED_HIGH_M.0);
                Some((over_m(middle_m), ARCHED_OUT_M))
            }
            PorchKind::Deep => None,
        }
    }
}

/// From where to where along the wall of the door a deep porch goes: past the garage and not
/// quite to the ends. `None` where that is too short.
fn deep_sides(wall: &Wall, middle_m: f64, doors: &Doors) -> Option<Plan> {
    let (from_end_m, from_garage_m) = DEEP_ASIDE_M;
    let (mut left, mut right) = (from_end_m, wall.length_m - from_end_m);
    if let Some((_, garage_m, size_m)) = &doors.garage {
        let half = size_m.0 * 0.5 + from_garage_m;
        if *garage_m < middle_m {
            left = left.max(garage_m + half);
        } else {
            right = right.min(garage_m - half);
        }
    }
    (right - left >= DEEP_LEAST_M).then_some((left, right))
}

/// A house and the ground before it.
struct Lot<'a> {
    site: Site,
    /// Where its first corner is among the streets.
    offset: Plan,
    streets: &'a Streets,
    building: &'a Building,
    look: Option<&'static Look>,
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
    /// said, and the piece of it that crosses the planted strip beside the road.
    fn way(
        &self,
        (wall, middle_m, size_m): &DoorIn,
        wide_m: Option<f64>,
        alley: bool,
        color: [u8; 3],
    ) -> Option<(Option<PavedWay>, Option<PavedWay>)> {
        let from = (
            self.offset.0 + wall.from.0 + wall.along.0 * middle_m,
            self.offset.1 + wall.from.1 + wall.along.1 * middle_m,
        );
        let (long_m, road_m, verge_m) = self.streets.ahead(from, wall.out, alley)?;
        let rises_m = road_m - f64::from(self.building.base_m);
        let foot_m = door_ground_m(self.building, wall, size_m.1)?;
        let is_easy = (rises_m - foot_m).abs() <= STEEPEST * long_m;
        if !(-MOST_OVER_M..LONG_M.1).contains(&long_m) || !is_easy {
            return None;
        }
        let wide_m = wide_m.unwrap_or(size_m.0 + DRIVE_WIDER_M);
        let corner = |aside: f64, out: f64| {
            let at = by_wall(&self.site, wall, middle_m + aside * wide_m, 0.0, out);
            let at = Geodetic::from_ecef(at);
            GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
        };
        let piece = |from_m: f64, to_m: f64, over_m: f64| PavedWay {
            corners: [
                corner(-0.5, from_m),
                corner(0.5, from_m),
                corner(0.5, to_m),
                corner(-0.5, to_m),
            ],
            long_m: to_m - from_m,
            wide_m,
            color,
            over_m,
            kind: WayKind::ToADoor,
        };
        let over_verge =
            verge_m.map(|(near_m, far_m)| piece(long_m + near_m, long_m + far_m, OVER_VERGE_M));
        // A door right on the pavement has none of its own to it.
        let own = (long_m >= LONG_M.0).then(|| piece(0.0, long_m, OVER_M));
        Some((own, over_verge))
    }

    /// Where the porch over the front door goes, if the house has one.
    fn porch_place<'d>(&mut self, doors: &'d Doors) -> Option<Porch<'d>> {
        let (kind, share) = self
            .look
            .map_or((PorchKind::Small, WITH_PORCH), |look| look.porch);
        let has_one = self.rng.chance(share);
        let (wall, middle_m, size_m) = doors.front.as_ref().filter(|_| has_one)?;
        let ground_m = door_ground_m(self.building, wall, size_m.1)?;
        let place = |kind: PorchKind| {
            // How much wider than the door it is, how high the underside of its roof is over
            // the ground, and how much more all of it needs.
            let (wider_m, high_m, over_m) = match kind {
                PorchKind::Small => (PORCH_WIDER_M, PORCH_HIGH_M.0, PORCH_HIGH_M.1),
                PorchKind::Arched => (ARCHED_WIDER_M, ARCHED_HIGH_M.0, ARCHED_HIGH_M.1),
                PorchKind::Deep => (0.0, BEAM_M.0, BEAM_M.1),
                PorchKind::Gabled => {
                    let rise_m = (size_m.0 + GABLED_WIDER_M) * 0.5 * GABLE_STEEP;
                    (GABLED_WIDER_M, LINTEL_M.0, LINTEL_M.1 + rise_m)
                }
                PorchKind::Slab => (SLAB_WIDER_M, SLAB_M.0, SLAB_M.1),
            };
            let half = (size_m.0 + wider_m) * 0.5;
            let (left, right) = if kind == PorchKind::Deep {
                deep_sides(wall, *middle_m, doors)?
            } else {
                (middle_m - half, middle_m + half)
            };
            let roof_m = ground_m + high_m;
            let is_fit = left >= 0.0
                && right <= wall.length_m
                && roof_m + over_m <= f64::from(self.building.height_m);
            is_fit.then_some(Porch {
                kind,
                wall,
                middle_m: *middle_m,
                sides: (left, right),
                ground_m,
                roof_m,
            })
        };
        // A low wall has room for a small one at least.
        place(kind).or_else(|| place(PorchKind::Small).filter(|_| kind != PorchKind::Arched))
    }

    /// The porch over the front door, if the house has one.
    fn porch(&mut self, mesh: &mut BuiltMesh, doors: &Doors) {
        let Some(porch) = self.porch_place(doors) else {
            return;
        };
        match porch.kind {
            PorchKind::Small => self.small_porch(mesh, &porch),
            PorchKind::Arched => self.arched_porch(mesh, &porch),
            PorchKind::Deep => self.deep_porch(mesh, &porch),
            PorchKind::Gabled => self.gabled_porch(mesh, &porch),
            PorchKind::Slab => {
                let at =
                    |along: f64, up: f64, out: f64| by_wall(&self.site, porch.wall, along, up, out);
                let (left, right) = porch.sides;
                let place = (left, right, porch.roof_m, porch.roof_m + SLAB_M.1);
                add_block(mesh, &at, place, SLAB_OUT_M, true, self.trim());
            }
        }
    }

    /// The paint of the trim of the house.
    fn trim(&self) -> [f32; 4] {
        linear(self.look.map_or(WOOD, |look| look.trim), 1.0)
    }

    /// The outside of the roof of a porch, covered as the house is.
    fn skin(&self) -> Skin {
        let color = self.building.roof_color;
        let covering = self
            .look
            .map_or_else(|| Covering::of(color), |look| look.covering);
        let ground = self.site.world(0.0, 0.0, 0.0);
        Skin {
            color: linear(color, tone_of(self.building.footprint[0])),
            covering: Some(covering),
            from: ground,
            up: self.site.world(0.0, 0.0, 1.0) - ground,
            eaves: Eaves::PLAIN,
        }
    }

    /// A wall of stucco with an arch in it before the door, low walls at its sides, and tiles
    /// over it.
    fn arched_porch(&self, mesh: &mut BuiltMesh, porch: &Porch<'_>) {
        // To the left of whoever looks at the door, out from the wall, and up.
        let at = |left: f64, out: f64, up: f64| {
            by_wall(&self.site, porch.wall, porch.middle_m - left, up, out)
        };
        let half = (porch.sides.1 - porch.sides.0) * 0.5;
        let color = linear(
            self.building.wall_color,
            tone_of(self.building.footprint[0]),
        );
        let foot_m = porch.ground_m - DEEP_M;
        let (high_m, rise_m) = ARCHED_HIGH_M;
        add_arched_wall(
            mesh,
            &at,
            ((-half, half), ARCHED_OUT_M, ARCHED_WALL_M),
            (foot_m, porch.ground_m + high_m),
            (ARCH_M.0, porch.ground_m + ARCH_M.1),
            color,
        );
        let deep = (0.0, ARCHED_OUT_M - ARCHED_WALL_M);
        for side in [(-half, -half + ARCHED_WALL_M), (half - ARCHED_WALL_M, half)] {
            let rises = (foot_m, porch.ground_m + ARCHED_SIDE_M);
            add_post(mesh, &at, (side, deep), rises, 0.0, color);
        }
        let past = 0.15;
        let sides = (-half - past, half + past);
        let over = porch.ground_m + high_m;
        let far = ARCHED_OUT_M + past;
        self.lean_to(mesh, &at, (sides, far), (over, over + rise_m));
    }

    /// Adds a roof that slopes from the wall of the house, where it is highest, down to its
    /// edge so far out, with a board along that edge.
    fn lean_to(
        &self,
        mesh: &mut BuiltMesh,
        at: At<'_>,
        ((left, right), far): (Plan, f64),
        (low, high): Plan,
    ) {
        const THICK_M: f64 = 0.1;
        let skin = self.skin();
        let corners = |under: f64| {
            [
                at(right, far, low - under),
                at(left, far, low - under),
                at(left, 0.0, high - under),
                at(right, 0.0, high - under),
            ]
        };
        let (top, foot) = (corners(0.0), corners(THICK_M));
        skin.face(mesh, &top);
        let trim = self.trim();
        let [a, b, c, d] = foot;
        mesh.quad([d, c, b, a], trim);
        for side in 0..3 {
            let next = side + 1;
            mesh.quad([foot[side], foot[next], top[next], top[side]], trim);
        }
        mesh.quad([foot[3], foot[0], top[0], top[3]], trim);
    }

    /// A roof along the wall on tapered posts, each on a pier of stone, and a floor under it.
    fn deep_porch(&self, mesh: &mut BuiltMesh, porch: &Porch<'_>) {
        let at = |left: f64, out: f64, up: f64| by_wall(&self.site, porch.wall, -left, up, out);
        let (left, right) = (-porch.sides.1, -porch.sides.0);
        let trim = self.trim();
        let foot_m = porch.ground_m - DEEP_M;
        let floor_m = porch.ground_m + DEEP_FLOOR_M;
        let floor = ((left, right), (0.0, DEEP_OUT_M));
        add_post(
            mesh,
            &at,
            floor,
            (foot_m, floor_m),
            0.0,
            linear(DRIVES[0], 1.0),
        );
        let (pier_m, pier_high_m) = PIER_M;
        let (post_m, narrows_m) = TAPERED_M;
        let stone = linear(PIER_STONE, tone_of(self.building.footprint[0]));
        let gaps = ((right - left - pier_m) / PIERS_APART_M).ceil().max(1.0) as u32;
        // No pier stands before the door.
        let door = -porch.middle_m;
        let middle_out = DEEP_OUT_M - pier_m * 0.5;
        for step in 0..=gaps {
            let share = f64::from(step) / f64::from(gaps);
            let middle = left + pier_m * 0.5 + (right - left - pier_m) * share;
            if (middle - door).abs() < pier_m * 0.5 + 0.55 {
                continue;
            }
            let round = |wide: f64| {
                let half = wide * 0.5;
                (
                    (middle - half, middle + half),
                    (middle_out - half, middle_out + half),
                )
            };
            let pier_top_m = porch.ground_m + pier_high_m;
            add_post(mesh, &at, round(pier_m), (foot_m, pier_top_m), 0.0, stone);
            let rises = (pier_top_m, porch.roof_m);
            add_post(mesh, &at, round(post_m), rises, narrows_m, trim);
        }
        let beam_m = porch.roof_m + BEAM_M.1;
        let across = (middle_out - 0.11, middle_out + 0.11);
        let rises = |_| (porch.roof_m, beam_m);
        add_beam(mesh, &at, ((left, right), across), &rises, trim);
        // It rises as much as the wall allows.
        let (rise_m, past_m) = DEEP_ROOF_M;
        let most_m = f64::from(self.building.height_m) - beam_m;
        let sides = (left - past_m * 0.5, right + past_m * 0.5);
        let far = DEEP_OUT_M + past_m;
        let high_m = beam_m + 0.1 + rise_m.min(most_m.max(0.0));
        self.lean_to(mesh, &at, (sides, far), (beam_m, high_m));
    }

    /// A gable on two columns.
    fn gabled_porch(&self, mesh: &mut BuiltMesh, porch: &Porch<'_>) {
        let at = |left: f64, out: f64, up: f64| {
            by_wall(&self.site, porch.wall, porch.middle_m - left, up, out)
        };
        let half = (porch.sides.1 - porch.sides.0) * 0.5;
        let trim = self.trim();
        let out = (GABLED_OUT_M - 0.05 - COLUMN_M, GABLED_OUT_M - 0.05);
        for side in [(-half, -half + COLUMN_M), (half - COLUMN_M, half)] {
            let rises = (porch.ground_m - DEEP_M, porch.roof_m);
            add_post(mesh, &at, (side, out), rises, 0.015, trim);
        }
        let top_m = porch.roof_m + LINTEL_M.1;
        let whole = ((-half, half), (0.0, GABLED_OUT_M));
        add_beam(mesh, &at, whole, &|_| (porch.roof_m, top_m), trim);
        let (past, far) = (0.15, GABLED_OUT_M + 0.12);
        let wide = half + past;
        let ridge_m = top_m + half * GABLE_STEEP;
        let edge_m = top_m - past * GABLE_STEEP + 0.02;
        mesh.triangle(
            [
                at(half, GABLED_OUT_M, top_m),
                at(-half, GABLED_OUT_M, top_m),
                at(0.0, GABLED_OUT_M, ridge_m),
            ],
            trim,
        );
        let skin = self.skin();
        let over_m = ridge_m + 0.02;
        let (near_top, far_top) = (at(0.0, 0.0, over_m), at(0.0, far, over_m));
        let right = [
            at(-wide, 0.0, edge_m),
            at(-wide, far, edge_m),
            far_top,
            near_top,
        ];
        let left = [
            at(wide, far, edge_m),
            at(wide, 0.0, edge_m),
            near_top,
            far_top,
        ];
        for side in [right, left] {
            skin.face(mesh, &side);
            // From below, for whoever stands at the door.
            let [a, b, c, d] = side;
            mesh.quad([d, c, b, a], trim);
        }
    }

    /// A small roof on two posts over the front door.
    fn small_porch(&self, mesh: &mut BuiltMesh, porch: &Porch<'_>) {
        let Porch {
            wall,
            sides: (left, right),
            ground_m,
            roof_m,
            ..
        } = *porch;
        let thick_m = PORCH_HIGH_M.1;
        let site = &self.site;
        let at = |along: f64, up: f64, out: f64| by_wall(site, wall, along, up, out);
        let roof = linear(self.building.roof_color, 1.0);
        let place = (left - 0.15, right + 0.15, roof_m, roof_m + thick_m);
        add_block(mesh, &at, place, PORCH_OUT_M, true, roof);
        let wood = self.trim();
        for start in [left, right - POST_M] {
            let post =
                |along: f64, up: f64, out: f64| at(along, up, out + PORCH_OUT_M - POST_M - 0.1);
            let place = (start, start + POST_M, ground_m - DEEP_M, roof_m);
            add_block(mesh, &post, place, POST_M, false, wood);
        }
    }

    /// A chimney against the longest wall that has no door in it.
    fn chimney(&mut self, mesh: &mut BuiltMesh, doors: &Doors, corners: &[Plan]) {
        let colors = self.look.map_or(&CHIMNEYS[..], |look| look.chimneys);
        let color = colors[self.rng.index(colors.len())];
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
        let is_brick = color.iter().all(|channel| *channel <= PLASTERED_FROM);
        // The bricks of the picture are red and dark themselves.
        let color = match is_brick {
            true => color.map(|channel| channel + ((255 - channel) / 5) * 2),
            false => color,
        };
        let color = linear(color, tone_of(self.building.footprint[0]));
        let (left, right) = (middle_m - wide_m * 0.5, middle_m + wide_m * 0.5);
        let high_m = top_m + DEEP_M;
        let bricks = |across_m: f64| {
            let heights_m = (0.0, high_m);
            (is_brick.then(|| WallWindows::narrow(Finish::Brick, across_m, heights_m, 0.0, 0)))
                .flatten()
        };
        let from_foot = |along: f64, up: f64, out: f64| at(along, up - DEEP_M, out);
        let face = (0.0, wide_m, 0.0, high_m);
        let side = (0.0, deep_m, 0.0, high_m);
        let front = |across: f64, up: f64| from_foot(left + across, up, deep_m);
        mesh.windowed_wall(bricks(wide_m), &front, face, color);
        let on_left = |across: f64, up: f64| from_foot(left, up, across);
        mesh.windowed_wall(bricks(deep_m), &on_left, side, color);
        let on_right = |across: f64, up: f64| from_foot(right, up, deep_m - across);
        mesh.windowed_wall(bricks(deep_m), &on_right, side, color);
        let low_m = f64::from(self.building.height_m) - 0.3 + DEEP_M;
        let back = |across: f64, up: f64| from_foot(right - across, up, 0.0);
        mesh.windowed_wall(bricks(wide_m), &back, (0.0, wide_m, low_m, high_m), color);
        let lid = [(left, deep_m), (right, deep_m), (right, 0.0), (left, 0.0)];
        mesh.wall_quad(lid.map(|(along, out)| at(along, top_m, out)), None, color);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::tile::tests::sample;

    /// A house 10 m north of a street, so many millionths of a degree east of the first.
    pub(crate) fn house(east: u32) -> BuiltTile {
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
    fn a_wall_of_a_centimetre_is_paved_round_like_any_other() {
        let mut tile = sample();
        let mut twin = tile.buildings[0].footprint[1];
        twin.latitude_deg += 0.008 / 110_900.0;
        tile.buildings[0].footprint.insert(2, twin);
        assert!(!frontages(&tile, &[]).is_empty());
    }

    #[test]
    fn a_house_has_a_drive_and_a_path_as_far_as_the_pavement() {
        let mut tile = house(0);
        tile.roads[0].width_m = 6.275;
        let (over_verge, ways): (Vec<_>, Vec<_>) = paved_ways(&tile)
            .into_iter()
            .partition(|way| way.over_m == OVER_VERGE_M);
        assert_eq!(ways.len(), 2);
        // Each goes on over the planted strip beyond the pavement.
        assert_eq!(over_verge.len(), 2);
        for (way, over) in ways.iter().zip(&over_verge) {
            assert!((1.29..1.32).contains(&over.long_m), "{}", over.long_m);
            assert_eq!((way.wide_m, way.color), (over.wide_m, over.color));
        }
        assert!(ways.iter().any(|way| way.wide_m < 1.5));
        assert!(ways.iter().any(|way| way.wide_m > 2.5));
        let wall = tile.buildings[0].footprint[0].latitude_deg;
        for way in ways {
            // The road's middle is 10 m off, and from 10 m east on comes nearer by an eighth.
            // Half of it, the parked cars, the planted strip and the pavement take 8.2 m of that, straight across.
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
        // Some of the chimneys are brick, which has a place in the picture of the walls.
        let has_bricks = |east: u32| {
            let mesh = porches(&house(east), 0);
            mesh.uvs.iter().any(|uv| *uv != crate::BARE_WALL_UV)
        };
        assert!((0..40).any(has_bricks) && !(0..40).all(has_bricks));
        assert!(whole.iter().all(|count| *count < 120));
        assert_eq!(porches(&house(0), 0).triangle_count(), whole[0]);
        assert!((0..40).all(|east| porches(&house(east), 1).triangle_count() == 0));
        assert_eq!(porches(&sample(), 0).triangle_count(), 0);
    }

    #[test]
    fn each_style_has_its_own_porch_which_stands_out_from_the_wall_and_not_over_the_roof() {
        let mut kinds = std::collections::BTreeSet::new();
        for style in crate::Style::ALL {
            let Some(look) = style.look() else { continue };
            let mut with_one = 0;
            for east in 0..12 {
                let mut tile = house(east);
                tile.roads[0].width_m = 6.275;
                tile.buildings[0].style = style;
                tile.buildings[0].roof = Roof::Flat;
                tile.buildings[0].height_m = 5.0;
                let mesh = porches(&tile, 0);
                if mesh.positions.is_empty() {
                    continue;
                }
                with_one += 1;
                assert!(mesh.triangle_count() < 400, "{style:?}");
                let up = mesh.center.normalize_or(DVec3::Y);
                let floor = &tile.buildings[0];
                let foot = Geodetic::from_degrees(
                    floor.footprint[0].latitude_deg,
                    floor.footprint[0].longitude_deg,
                    f64::from(floor.base_m),
                )
                .to_ecef();
                for at in &mesh.positions {
                    let at = mesh.center + DVec3::new(at[0].into(), at[1].into(), at[2].into());
                    let over_m = (at - foot).dot(up);
                    // A chimney goes on over the roof, and only that.
                    assert!((-1.0..9.0).contains(&over_m), "{style:?} {over_m}");
                }
            }
            // Some have a chimney and no porch.
            assert!(
                f64::from(with_one) > 5.0 * look.porch.1,
                "{style:?} {with_one}"
            );
            kinds.insert(look.porch.0 as u8);
        }
        assert_eq!(kinds.len(), 5);
    }
}
