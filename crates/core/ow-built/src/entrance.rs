//! The doors of buildings that nobody trades in, garages, and what stands on
//! flat roofs.
//!
//! The map has outlines and heights only, so these are ours: a building has
//! its door in the wall that looks on the nearest street, a house has a
//! garage beside it or on the alley behind, and a wide flat roof has machines
//! on it, the same for everybody who holds the same tile.

use crate::billboard::add_billboards;
use crate::dressing::{add_dressing, has_strip};
use crate::facade::is_house;
use crate::fittings::FittingKind;
use crate::flats::{MOST_OPEN_FLATS, open_flats};
use crate::garage::{GarageIn, garage_up_m};
use crate::glass::Walls;
use crate::goods::Gone;
use crate::hall::{HallIn, add_hall_doors, hall_doorway};
use crate::hillside::Stilts;
use crate::mesh::{
    BuiltMesh, DOOR_STEP_M, EIGHT_STEPS_UP, Hole, LESS_DEEP, MOST_LESS_DEEP, OPEN_DOOR, Site,
    WALL_THICKNESS_M, door_of, linear, local_corners, variation,
};
use crate::mural::add_murals;
use crate::own_walls::add_own_walls;
use crate::pads::PAD_RADIUS_M;
use crate::paint::{PAINT_FROM_LEVEL, Plan, is_paving_beside, is_street_on_foot};
use crate::room::{ASIDE_M, DEEP_M};
use crate::ruin::clear_ruins;
use crate::shine::{LANTERN_M, LANTERN_SIZE_M};
use crate::solar_tables::add_solar_tables;
use crate::tile::{
    Building, BuiltTile, GeoPoint, METRES_PER_DEGREE, Place, Purpose, Road, RoadKind, Roof,
};
use crate::trim::{add_balconies, add_trims};
use crate::verge::verge_beside_m;
use ow_geo::Geodetic;
use ow_math::polygon::{holds_origin, signed_area_m2};
use ow_math::{DVec3, SeededRng, hypot};
use std::collections::BTreeMap;

/// The farthest a street is from a wall that has its door on it, and an alley
/// from one that has its garage on it, in metres.
const STREET_WITHIN_M: f64 = 60.0;
const ALLEY_WITHIN_M: f64 = 14.0;
/// How squarely a wall looks at a road to be on it: the cosine of the most it
/// may look past it.
const LOOKS_AT: f64 = 0.6;
/// By how much a square of a distance may be out from its rounding, and more.
const NEARLY: f64 = 1.0 + 1e-9;
/// Of the walls that look on a street, those at most this much farther from it
/// than the nearest are as good, and the longest has the door, in metres.
const AS_NEAR_M: f64 = 4.0;
/// The shortest wall with a door, with a garage, with a door and a garage, and
/// with a door and a garage for two cars, in metres.
const DOOR_WALL_M: f64 = 2.4;
const GARAGE_WALL_M: f64 = 4.0;
const BOTH_WALL_M: f64 = 8.0;
const WIDE_WALL_M: f64 = 13.0;
/// The width and height of a house's door, of the double door of a larger
/// building, and of garages for one car and for two, in metres.
const DOOR_M: Plan = (1.0, 2.1);
const DOUBLE_DOOR_M: Plan = (2.0, 2.4);
const GARAGE_M: Plan = (2.7, 2.15);
const WIDE_GARAGE_M: Plan = (4.9, 2.15);
/// How far a garage is from the end of its wall, in metres.
const FROM_END_M: f64 = 0.7;
/// How far at most a door or a garage is moved along its wall so that it does not cut a window in
/// two, in what steps, and how much wall it keeps between it and the end of its room, in metres.
const DOOR_ASIDE_M: f64 = 1.4;
const ASIDE_STEP_M: f64 = 0.1;
const ROOM_BESIDE_M: f64 = 0.25;
/// How bad it is that a window stands out over a door, where one it cuts in two is 1.
const STANDS_OUT: f64 = 0.3;
/// How wide the frame round a door is, and how far the frame and the door in
/// it stand out from the wall, in metres.
const FRAME_M: f64 = 0.12;
const FRAME_OUT_M: f64 = 0.03;
const DOOR_OUT_M: f64 = 0.05;
/// How high a step is, how far it reaches out, how much wider than the door
/// it is to each side, and how deep it goes, in metres.
pub(crate) const STEP_M: f64 = 0.15;
const STEP_OUT_M: f64 = 0.8;
const STEP_ASIDE_M: f64 = 0.25;
/// How deep each further step before a door that stands open is, in metres,
/// and how many of them there are below the lowest place that door has.
const TREAD_M: f64 = 0.28;
const STEPS_DOWN: u32 = 12;
const STEP_DEEP_M: f64 = 0.5;
/// How thick the roof over a double door is, and how far it reaches out, in
/// metres.
const CANOPY_M: f64 = 0.18;
const CANOPY_OUT_M: f64 = 1.4;
/// Smaller buildings than this are sheds and garages with no door of their
/// own, in square metres.
const LEAST_AREA_M2: f64 = 30.0;

/// The colours front doors are painted, as sRGB.
const DOOR_COLORS: [[u8; 3]; 7] = [
    [112, 40, 36],
    [38, 58, 84],
    [84, 56, 36],
    [44, 66, 52],
    [232, 228, 220],
    [46, 44, 44],
    [186, 142, 58],
];
/// The colours of garage doors, as sRGB.
const GARAGE_COLORS: [[u8; 3]; 3] = [[222, 218, 208], [196, 188, 176], [138, 112, 88]];
const FRAME_COLOR: [u8; 3] = [238, 236, 230];
const DARK_FRAME_COLOR: [u8; 3] = [72, 72, 74];
const GLASS_COLOR: [u8; 3] = [46, 58, 66];
/// How much clear wall a lantern has on either side, in metres.
const LANTERN_CLEAR_M: f64 = 0.03;
/// The glass of a lantern beside a door by day, as sRGB.
const LANTERN_GLASS: [u8; 3] = [196, 190, 172];
const STEP_COLOR: [u8; 3] = [168, 164, 156];

/// A flat roof has machines on it from this area on, in square metres, one
/// for so many square metres, up to a number.
const MACHINES_FROM_M2: f64 = 260.0;
const MACHINE_EVERY_M2: f64 = 450.0;
const MOST_MACHINES: usize = 4;
/// The least and the most length, width and height of a machine, in metres.
const MACHINE_M: [(f64, f64); 3] = [(1.6, 3.2), (1.3, 2.2), (0.9, 1.7)];
/// From this height on a building has a stair to its roof, in metres, and the
/// length, width and height of the house over it.
const STAIR_FROM_M: f64 = 9.0;
const STAIR_HOUSE_M: [f64; 3] = [4.2, 2.8, 2.6];
/// The width and height of the door of a lift on a roof, the gap between its leaves on
/// either side, and how far before a door someone stands who has come out, in metres.
const LIFT_DOOR_M: Plan = (1.6, 2.15);
const LEAF_GAP_M: f64 = 0.01;
const COMES_OUT_M: f64 = 1.0;
const LIFT_DOOR_COLOR: [u8; 3] = [206, 158, 44];
/// How far from the edge of the roof all of it stays, in metres.
const FROM_EDGE_M: f64 = 1.5;
/// How often a place is looked for before a machine is left out.
const TRIES: usize = 6;
const MACHINE_COLOR: [u8; 3] = [176, 178, 178];

/// A piece of a road's centre line, in metres east and north of the first
/// point of the building it is asked about, with the height of each end.
#[derive(Debug, Clone, Copy)]
struct Stretch {
    from: Plan,
    to: Plan,
    heights_m: (f64, f64),
    /// How much higher it is at the end of its pavement on the left, at each end, in metres.
    left_m: (f64, f64),
    is_alley: bool,
    /// How far from the line the road and its pavement end, in metres.
    edge_m: f64,
    /// How far from there toward the line the planted strip beside it begins and ends, in
    /// metres, or nothing.
    verge_m: Option<Plan>,
}

impl Stretch {
    /// How high the end of its pavement is on one side, `share` of the way along, in metres.
    fn edge_height_m(&self, share: f64, is_left: bool) -> f64 {
        let mix = |(from, to): (f64, f64)| from + (to - from) * share;
        mix(self.heights_m) + mix(self.left_m) * if is_left { 1.0 } else { -1.0 }
    }

    /// The corner least east and north of what holds it, and the one opposite.
    fn area(&self) -> (Plan, Plan) {
        widened((self.from, self.from), self.to)
    }
}

/// The streets and alleys of a tile, in metres east and north of `middle`.
pub(crate) struct Streets {
    middle: GeoPoint,
    metres_per_degree: Plan,
    stretches: Vec<Stretch>,
    /// The corner least east and north, and the one opposite, of what holds each
    /// [`TOGETHER`] stretches that follow one another. They are often of one road, so most of
    /// a tile's are passed over at once.
    bounds: Vec<(Plan, Plan)>,
    /// How far the widest road ends from its line, in metres.
    widest_m: f64,
}

/// How many stretches are looked at, or passed over, together.
const TOGETHER: usize = 16;
/// An area that holds nothing, to be widened.
const NOWHERE: (Plan, Plan) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));

/// An area, by its corners least and most east and north, widened to hold a place.
fn widened((least, most): (Plan, Plan), at: Plan) -> (Plan, Plan) {
    (
        (least.0.min(at.0), least.1.min(at.1)),
        (most.0.max(at.0), most.1.max(at.1)),
    )
}

/// Whether two areas are within so many metres of each other each way.
fn are_near(one: (Plan, Plan), other: (Plan, Plan), within_m: f64) -> bool {
    let meet = |least: f64, most: f64, its_least: f64, its_most: f64| {
        least <= its_most + within_m && most >= its_least - within_m
    };
    meet(one.0.0, one.1.0, other.0.0, other.1.0) && meet(one.0.1, one.1.1, other.0.1, other.1.1)
}

impl Streets {
    pub(crate) fn of(tile: &BuiltTile) -> Option<Self> {
        // A building cleared away for a landmark has no outline left.
        let middle = tile
            .buildings
            .iter()
            .find_map(|building| building.footprint.first().copied())?;
        let east = METRES_PER_DEGREE * middle.latitude_deg.to_radians().cos();
        let mut streets = Self {
            middle,
            metres_per_degree: (east, METRES_PER_DEGREE),
            stretches: Vec::new(),
            bounds: Vec::new(),
            widest_m: 0.0,
        };
        streets.add(&tile.roads);
        Some(streets)
    }

    /// Adds the streets among more roads, such as those of the tile beside this one.
    pub(crate) fn add<'r>(&mut self, roads: impl IntoIterator<Item = &'r Road>) {
        for road in roads {
            let is_alley = match road.kind {
                RoadKind::Service => true,
                RoadKind::Major | RoadKind::Minor | RoadKind::Residential => false,
                _ => continue,
            };
            self.add_road(road, is_alley);
        }
    }

    /// Adds the streets for people on foot among roads, whose paving takes the place of a
    /// pavement. No door is put to look on one.
    pub(crate) fn add_on_foot<'r>(&mut self, roads: impl IntoIterator<Item = &'r Road>) {
        for road in roads {
            if is_street_on_foot(road) || is_paving_beside(road) {
                self.add_road(road, false);
            }
        }
    }

    /// Only the streets for people on foot of a tile and of the roads `beside` it.
    pub(crate) fn on_foot(&self, tile: &BuiltTile, beside: &[&Road]) -> Self {
        let mut streets = self.none();
        streets.add_on_foot(tile.roads.iter().chain(beside.iter().copied()));
        streets
    }

    /// Only those that a way ahead from inside an area can come to within so many metres. The
    /// area goes from its corner least east and north to the one opposite.
    pub(crate) fn within(&self, area: (Plan, Plan), within_m: f64) -> Self {
        // The least square a road is met, the farther its line is behind its edge.
        let reach_m = |edge_m: f64| within_m + edge_m / LOOKS_AT;
        let mut streets = self.none();
        for stretch in self.near(area, reach_m(self.widest_m)) {
            if are_near(stretch.area(), area, reach_m(stretch.edge_m)) {
                streets.push(*stretch);
            }
        }
        streets
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.stretches.is_empty()
    }

    /// Streets in the same frame, with none in it.
    fn none(&self) -> Self {
        Self {
            stretches: Vec::new(),
            bounds: Vec::new(),
            widest_m: 0.0,
            ..*self
        }
    }

    fn push(&mut self, stretch: Stretch) {
        if self.stretches.len().is_multiple_of(TOGETHER) {
            self.bounds.push(NOWHERE);
        }
        if let Some(bounds) = self.bounds.last_mut() {
            *bounds = widened(widened(*bounds, stretch.from), stretch.to);
        }
        self.widest_m = self.widest_m.max(stretch.edge_m);
        self.stretches.push(stretch);
    }

    /// Those within so many metres of an area each way, in their order.
    fn near(&self, area: (Plan, Plan), within_m: f64) -> impl Iterator<Item = &Stretch> {
        self.stretches
            .chunks(TOGETHER)
            .zip(&self.bounds)
            .filter(move |(_, bounds)| are_near(**bounds, area, within_m))
            .flat_map(|(stretches, _)| stretches)
            .filter(move |stretch| are_near(stretch.area(), area, within_m))
    }

    fn add_road(&mut self, road: &Road, is_alley: bool) {
        let edge_m = road.reaches_m();
        let half_m = f64::from(road.width_m) * 0.5;
        let verge_m = verge_beside_m(road.kind)
            .map(|(from_m, to_m)| (edge_m - half_m - to_m, edge_m - half_m - from_m));
        for (number, pair) in road.points.windows(2).enumerate() {
            let [a, b] = pair else { continue };
            let left_m = |share: f64| {
                road.surface_m(number, share, edge_m) - road.surface_m(number, share, 0.0)
            };
            let stretch = Stretch {
                from: self.plan(a.point),
                to: self.plan(b.point),
                heights_m: (f64::from(a.height_m), f64::from(b.height_m)),
                left_m: (left_m(0.0), left_m(1.0)),
                is_alley,
                edge_m,
                verge_m,
            };
            self.push(stretch);
        }
    }

    pub(crate) fn plan(&self, point: GeoPoint) -> Plan {
        (
            (point.longitude_deg - self.middle.longitude_deg) * self.metres_per_degree.0,
            (point.latitude_deg - self.middle.latitude_deg) * self.metres_per_degree.1,
        )
    }

    /// How far straight ahead of a place the nearest street, or alley, begins, and the
    /// height of the road there, both in metres, and from where to where on the way on from
    /// there the planted strip beside it is crossed. `outward` is one metre ahead.
    pub(crate) fn ahead(
        &self,
        from: Plan,
        outward: Plan,
        alleys: bool,
    ) -> Option<(f64, f64, Option<Plan>)> {
        self.stretches
            .iter()
            .filter(|stretch| stretch.is_alley == alleys)
            .filter_map(|stretch| {
                let way = (stretch.to.0 - stretch.from.0, stretch.to.1 - stretch.from.1);
                let to = (stretch.from.0 - from.0, stretch.from.1 - from.1);
                let cross = outward.0 * way.1 - outward.1 * way.0;
                let ahead_m = (to.0 * way.1 - to.1 * way.0) / cross;
                let share = (to.0 * outward.1 - to.1 * outward.0) / cross;
                // Most are not met, which is known without a root.
                if !(ahead_m > 0.0 && (0.0..=1.0).contains(&share)) {
                    return None;
                }
                // How squarely the way ahead meets the road, 0 to 1.
                let square = cross.abs() / hypot(way.0, way.1).max(1e-9);
                (square >= LOOKS_AT).then_some((
                    ahead_m - stretch.edge_m / square,
                    // The wall is on its left where it runs to the right as seen from there.
                    stretch.edge_height_m(share, cross > 0.0),
                    stretch
                        .verge_m
                        .map(|(near, far)| (near / square, far / square)),
                ))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The way from a place to the line of the nearest street that is no alley, in metres.
    pub(crate) fn nearest(&self, at: Plan) -> Option<Plan> {
        self.stretches
            .iter()
            .filter(|stretch| !stretch.is_alley)
            .map(|stretch| {
                let way = (stretch.to.0 - stretch.from.0, stretch.to.1 - stretch.from.1);
                let to = (at.0 - stretch.from.0, at.1 - stretch.from.1);
                let square = (way.0 * way.0 + way.1 * way.1).max(1e-9);
                let share = ((to.0 * way.0 + to.1 * way.1) / square).clamp(0.0, 1.0);
                (way.0 * share - to.0, way.1 * share - to.1)
            })
            .min_by(|a, b| hypot(a.0, a.1).total_cmp(&hypot(b.0, b.1)))
    }

    /// The streets, or the alleys, that may be near enough for a wall between these corners
    /// of a building to look on. The corners are in metres from the place `offset`.
    fn around(&self, offset: Plan, corners: &[Plan], alleys: bool) -> Vec<&Stretch> {
        let area = corners.iter().fold(NOWHERE, |area, corner| {
            widened(area, (offset.0 + corner.0, offset.1 + corner.1))
        });
        self.near(area, looks_within_m(alleys) * NEARLY)
            .filter(|stretch| stretch.is_alley == alleys)
            .collect()
    }

    /// How far the nearest street, or alley, is that a wall looks on from its
    /// middle, and the height of the road there, both in metres. `around` are
    /// those [near enough](Self::around).
    fn seen_from(
        around: &[&Stretch],
        middle: Plan,
        outward: Plan,
        alleys: bool,
    ) -> Option<(f64, f64)> {
        let within = looks_within_m(alleys);
        let mut nearest: Option<(f64, f64)> = None;
        // Nothing farther than this is asked how far exactly, a little more
        // than what can still be the nearest.
        let mut farthest_m2 = within * within * NEARLY;
        for stretch in around {
            let way = (stretch.to.0 - stretch.from.0, stretch.to.1 - stretch.from.1);
            let to = (middle.0 - stretch.from.0, middle.1 - stretch.from.1);
            let square = (way.0 * way.0 + way.1 * way.1).max(1e-9);
            let share = ((to.0 * way.0 + to.1 * way.1) / square).clamp(0.0, 1.0);
            let there = (way.0 * share - to.0, way.1 * share - to.1);
            if there.0 * there.0 + there.1 * there.1 > farthest_m2 {
                continue;
            }
            let distance = hypot(there.0, there.1);
            let faces = there.0 * outward.0 + there.1 * outward.1 >= distance * LOOKS_AT;
            let is_nearer = nearest.is_none_or(|(nearest_m, _)| distance < nearest_m);
            if distance < within && faces && is_nearer {
                let is_left = way.0 * to.1 - way.1 * to.0 > 0.0;
                nearest = Some((distance, stretch.edge_height_m(share, is_left)));
                farthest_m2 = distance * distance * NEARLY;
            }
        }
        nearest
    }
}

/// How far a wall looks for a street, or for an alley, in metres.
fn looks_within_m(alleys: bool) -> f64 {
    if alleys {
        ALLEY_WITHIN_M
    } else {
        STREET_WITHIN_M
    }
}

/// A wall of a building that looks on a road.
#[derive(Clone, Copy)]
pub(crate) struct Wall {
    pub(crate) from: Plan,
    /// One metre along it, and one metre out from it.
    pub(crate) along: Plan,
    pub(crate) out: Plan,
    pub(crate) length_m: f64,
    /// How far its road is, and how high it is there, in metres.
    pub(crate) road_m: (f64, f64),
}

/// The wall of a building, its corners counter-clockwise, that looks on the
/// nearest street, or on the nearest alley.
fn wall_on(
    streets: &Streets,
    building: &Building,
    corners: &[Plan],
    shortest_m: f64,
    alleys: bool,
) -> Option<Wall> {
    let first = building.footprint.first().copied()?;
    let offset = streets.plan(first);
    let around = streets.around(offset, corners, alleys);
    let walls: Vec<Wall> = corners
        .iter()
        .zip(corners.iter().cycle().skip(1))
        .enumerate()
        .filter_map(|(wall, (from, to))| {
            let way = (to.0 - from.0, to.1 - from.1);
            let length_m = hypot(way.0, way.1);
            if length_m < shortest_m || !building.looks_out(wall) {
                return None;
            }
            let along = (way.0 / length_m, way.1 / length_m);
            let out = (along.1, -along.0);
            let middle = (
                offset.0 + f64::midpoint(from.0, to.0),
                offset.1 + f64::midpoint(from.1, to.1),
            );
            Some(Wall {
                from: *from,
                along,
                out,
                length_m,
                road_m: Streets::seen_from(&around, middle, out, alleys)?,
            })
        })
        .collect();
    let nearest = walls
        .iter()
        .map(|wall| wall.road_m.0)
        .min_by(f64::total_cmp)?;
    walls
        .into_iter()
        .filter(|wall| wall.road_m.0 <= nearest + AS_NEAR_M)
        .max_by(|a, b| a.length_m.total_cmp(&b.length_m))
}

/// Adds what is on the walls of a tile's buildings and only seen from among
/// them: the balconies, the cornices, and the doors and garages of all that have no place of business in
/// them and all their walls. `lost_walls` names the wall
/// sections knocked out of a building, one bit each. With the buildings
/// themselves already in `mesh` it gives what
/// [`buildings_look_as`](crate::buildings_look_as) does.
pub fn add_entrances(mesh: &mut BuiltMesh, tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) {
    for part in 0..ENTRANCE_PARTS {
        add_entrances_part(mesh, tile, part, lost_walls);
    }
}

/// How many parts [`add_entrances_part`] adds its things in.
pub const ENTRANCE_PARTS: usize = 3;

/// Adds one part of what [`add_entrances`] does, for who shares that out over several frames.
/// Adding them all in turn, from 0 to less than [`ENTRANCE_PARTS`], gives the same.
pub fn add_entrances_part(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    part: usize,
    lost_walls: &dyn Fn(u32) -> u64,
) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    let from_index = mesh.indices.len();
    match part {
        0 => add_balconies(mesh, tile, lost_walls),
        1 => {
            add_trims(mesh, tile, lost_walls);
            add_billboards(mesh, tile, true);
            add_solar_tables(mesh, tile, lost_walls, true);
            add_murals(mesh, tile, lost_walls);
        }
        _ => add_ways_in(mesh, tile, lost_walls),
    }
    clear_ruins(mesh, from_index, tile, lost_walls);
}

/// Adds the doors and garages of the buildings that have no place of business in them, and the
/// doors of halls.
fn add_ways_in(mesh: &mut BuiltMesh, tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) {
    let Some(streets) = Streets::of(tile) else {
        return;
    };
    add_own_walls(mesh, tile, &streets, lost_walls);
    let mut trades = vec![false; tile.buildings.len()];
    for place in &tile.places {
        if let Some(trades) = trades.get_mut(place.building as usize) {
            *trades = true;
        }
    }
    for (index, (building, trades)) in tile.buildings.iter().zip(trades).enumerate() {
        let lost = lost_walls(index as u32);
        let whole = lost & ((1 << OPEN_DOOR) - 1) == 0;
        let open = door_steps(lost);
        if !trades && whole && building.roof != Roof::Deck {
            add_entrance(mesh, &streets, building, (open, garage_up_m(lost)));
        }
    }
    add_hall_doors(mesh, tile, lost_walls);
    mesh.bare_from_here();
}

/// Where the doors of a building are.
pub(crate) struct Doors {
    pub(crate) house: bool,
    /// A garage on the alley, one beside the front door, and the front door,
    /// each with its wall, where its middle is along that, and its size, in
    /// metres.
    pub(crate) alley: Option<DoorIn>,
    pub(crate) garage: Option<DoorIn>,
    pub(crate) front: Option<DoorIn>,
    /// How far to the right of the front door of a house, seen from inside, the lantern beside it
    /// hangs, in metres: less than 0 on the left, and `None` where there is no room.
    lantern_m: Option<f64>,
    pub(crate) door_color: [u8; 3],
    garage_color: [u8; 3],
}

pub(crate) type DoorIn = (Wall, f64, Plan);

impl Doors {
    fn front_kind(&self) -> Kind {
        if self.house {
            Kind::Single
        } else {
            Kind::Double
        }
    }
}

/// Whether people live behind the front door of a building with these doors.
fn is_home(doors: &Doors, building: &Building) -> bool {
    doors.house || building.purpose == Purpose::Flats
}

/// Works out where the doors of a building with the corners `corners`,
/// counter-clockwise, are. `None` for one too small to have any, or one that goes over a street.
pub(crate) fn doors_of(streets: &Streets, building: &Building, corners: &[Plan]) -> Option<Doors> {
    let first = building.footprint.first().copied()?;
    let area_m2 = signed_area_m2(corners);
    if area_m2.is_nan() || area_m2 < LEAST_AREA_M2 {
        return None;
    }
    if building.stilts.as_ref().is_some_and(Stilts::goes_over) {
        return None;
    }
    let house = is_house(building.purpose, f64::from(building.height_m), area_m2);
    let mut rng = SeededRng::new((f64::from(variation(first)) * 1e9) as u64);
    let look = building.style.look();
    let door_m = if house { DOOR_M } else { DOUBLE_DOOR_M };
    let shortest_m = door_m.0 + DOOR_WALL_M - DOOR_M.0;
    let front = wall_on(streets, building, corners, shortest_m, false);
    let alley = house
        .then(|| wall_on(streets, building, corners, GARAGE_WALL_M, true))
        .flatten()
        // A wall may look on a street and on an alley. The front door goes there, and the garage
        // beside it if there is room, not over it.
        .filter(|alley| front.is_none_or(|front| front.from != alley.from));
    let mut doors = Doors {
        house,
        alley: alley.map(|wall| (wall, wall.length_m / 2.0, GARAGE_M)),
        garage: None,
        front: None,
        lantern_m: None,
        door_color: pick(look.map_or(&DOOR_COLORS[..], |look| look.doors), &mut rng),
        garage_color: pick(
            look.map_or(&GARAGE_COLORS[..], |look| look.garages),
            &mut rng,
        ),
    };
    let at_start = rng.range(0.0, 1.0) < 0.5;
    let Some(wall) = front else {
        return Some(doors);
    };
    if !house {
        doors.front = Some((wall, wall.length_m / 2.0, door_m));
        return Some(doors);
    }
    let windows = windows_low_on(building, corners, &wall);
    if alley.is_some() || wall.length_m < BOTH_WALL_M {
        let share = rng.range(0.35, 0.65);
        let middle_m = (wall.length_m * share).clamp(door_m.0, wall.length_m - door_m.0);
        let middle_m = beside_windows(&windows, (middle_m, door_m), (0.0, wall.length_m));
        doors.lantern_m = lantern_by(&windows, middle_m, (0.0, wall.length_m));
        doors.front = Some((wall, middle_m, door_m));
        return Some(doors);
    }
    let garage_m = if wall.length_m < WIDE_WALL_M {
        GARAGE_M
    } else {
        WIDE_GARAGE_M
    };
    // The garage at one end, and the door in the middle of the rest.
    let garage_at = FROM_END_M + garage_m.0 / 2.0;
    let door_at = f64::midpoint(FROM_END_M + garage_m.0, wall.length_m);
    let from_start = |distance: f64| {
        if at_start {
            distance
        } else {
            wall.length_m - distance
        }
    };
    let garage_at = beside_windows(
        &windows,
        (from_start(garage_at), garage_m),
        (0.0, wall.length_m),
    );
    // The door has the wall on the longer side of it.
    let half_m = garage_m.0 / 2.0 + FRAME_M;
    let room = if at_start {
        (garage_at + half_m, wall.length_m)
    } else {
        (0.0, garage_at - half_m)
    };
    let door_at = beside_windows(&windows, (from_start(door_at), door_m), room);
    doors.lantern_m = lantern_by(&windows, door_at, room);
    doors.garage = Some((wall, garage_at, garage_m));
    doors.front = Some((wall, door_at, door_m));
    Some(doors)
}

/// The windows of the lowest storey of a wall: from where to where along it each is and how high
/// its foot and its top are over the ground at the door, in metres.
fn windows_low_on(building: &Building, corners: &[Plan], wall: &Wall) -> Vec<Hole> {
    let Some(index) = corners.iter().position(|corner| *corner == wall.from) else {
        return Vec::new();
    };
    // The first corner of a building is where its own plan begins.
    let reversed = corners.first() != Some(&(0.0, 0.0));
    let walls = Walls::of(building, corners, reversed, false);
    let Some(on) = walls.windows(index, true) else {
        return Vec::new();
    };
    let ground_m = door_ground_m(building, wall, DOOR_M.1).unwrap_or(0.0);
    let lifted = |(from, to, foot, top): Hole| (from, to, foot - ground_m, top - ground_m);
    let mut panes: Vec<Hole> = on.panes(wall.length_m).into_iter().map(lifted).collect();
    panes.retain(|(_, _, foot, top)| *foot < DOOR_M.1 && *top > 0.0);
    panes
}

/// Where the lantern beside a door is whose middle is `at` metres along its wall, as
/// [`Doors::lantern_m`] has it: on the right, or else on the left, where neither a window nor the
/// end of the `room`, which goes from where to where along the wall, is in the way.
fn lantern_by(windows: &[Hole], at: f64, room: (f64, f64)) -> Option<f64> {
    let half_m = LANTERN_SIZE_M.0 / 2.0 + LANTERN_CLEAR_M;
    let (low, high) = (
        LANTERN_M.1 - LANTERN_SIZE_M.1,
        LANTERN_M.1 + LANTERN_SIZE_M.1,
    );
    [LANTERN_M.0, -LANTERN_M.0].into_iter().find(|aside_m| {
        // The wall runs to the left of whoever looks out.
        let (from, to) = (at - aside_m - half_m, at - aside_m + half_m);
        let covers = |(start, end, foot, top): &Hole| {
            *start < to && *end > from && *foot < high && *top > low
        };
        from > room.0 && to < room.1 && !windows.iter().any(covers)
    })
}

/// Where the middle of a door is along its wall, for one that would be `at` metres along it: as
/// near to there as it cuts no window in two, if there is such a place in its room, which goes
/// from where to where along the wall.
fn beside_windows(windows: &[Hole], (at, size_m): (f64, Plan), room: (f64, f64)) -> f64 {
    let half_m = size_m.0 / 2.0 + FRAME_M;
    let spoils = |at: f64| {
        let of = |(from, to, _, top): &Hole| {
            if *to <= at - half_m || *from >= at + half_m {
                0.0
            } else if *from < at - half_m || *to > at + half_m {
                1.0
            } else if *top > size_m.1 {
                STANDS_OUT
            } else {
                0.0
            }
        };
        windows.iter().map(of).sum::<f64>()
    };
    let has_room =
        |at: f64| at - half_m >= room.0 + ROOM_BESIDE_M && at + half_m <= room.1 - ROOM_BESIDE_M;
    let steps = (DOOR_ASIDE_M / ASIDE_STEP_M) as i32;
    let aside = (1..=steps).flat_map(|step| [step, -step]);
    let places = aside
        .map(|step| at + f64::from(step) * ASIDE_STEP_M)
        .filter(|at| has_room(*at));
    let mut best = (at, spoils(at));
    for place in places {
        let spoiled = spoils(place);
        if spoiled < best.1 {
            best = (place, spoiled);
        }
    }
    best.0
}

/// Where something may stand along the wall of a building that looks on its street: the wall,
/// and what its doors take up of it, each from where to where along it, in metres.
pub(crate) fn front_of(
    streets: &Streets,
    building: &Building,
    corners: &[Plan],
) -> Option<(Wall, Vec<(f64, f64)>)> {
    let doors = doors_of(streets, building, corners)?;
    let (wall, middle_m, size_m) = doors.front?;
    let taken =
        |middle_m: f64, size_m: Plan| (middle_m - size_m.0 / 2.0, middle_m + size_m.0 / 2.0);
    let garage = doors.garage.map(|(_, at, size)| taken(at, size));
    let taken = std::iter::once(taken(middle_m, size_m)).chain(garage);
    Some((wall, taken.collect()))
}

/// A building's corners in metres east and north of its site,
/// counter-clockwise.
pub(crate) fn corners_of(building: &Building, site: &Site) -> Vec<Plan> {
    let mut corners = local_corners(building, site);
    if signed_area_m2(&corners) < 0.0 {
        corners.reverse();
    }
    corners
}

fn add_entrance(
    mesh: &mut BuiltMesh,
    streets: &Streets,
    building: &Building,
    (open, garage_up): (Option<u32>, Option<f64>),
) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let site = Site::at(first, f64::from(building.base_m));
    let corners = corners_of(building, &site);
    let Some(doors) = doors_of(streets, building, &corners) else {
        return;
    };
    if let Some((wall, middle_m, size_m)) = doors.front.as_ref().filter(|_| doors.house)
        && open.is_none()
    {
        let hung = Hung {
            site: &site,
            building,
            wall,
            middle_m: *middle_m,
            size_m: *size_m,
        };
        let taken = taken_by(&doors, building, &corners);
        add_dressing(mesh, &hung, &doors, (&corners, &taken));
    }
    if let (Some((wall, middle_m, size_m)), Some(aside_m)) = (&doors.front, doors.lantern_m) {
        let hung = Hung {
            site: &site,
            building,
            wall,
            middle_m: *middle_m,
            size_m: *size_m,
        };
        if let Some(foot_m) = hung.foot_m(Kind::Single) {
            let risen_m = open.map_or(0.0, |steps| f64::from(steps) * DOOR_STEP_M);
            hung.add_lantern(mesh, foot_m + risen_m, aside_m);
        }
    }
    let mut hang = |door: &Option<DoorIn>, kind: Kind, color: [u8; 3]| {
        if let Some((wall, middle_m, size_m)) = door {
            Hung {
                site: &site,
                building,
                wall,
                middle_m: *middle_m,
                size_m: *size_m,
            }
            .add(
                mesh,
                kind,
                color,
                match kind {
                    Kind::Single => open.map(|steps| f64::from(steps) * DOOR_STEP_M),
                    Kind::Garage => garage_up,
                    Kind::Double => open
                        .filter(|_| is_home(&doors, building))
                        .map(|steps| f64::from(steps) * DOOR_STEP_M),
                },
            );
        }
    };
    hang(&doors.alley, Kind::Garage, doors.garage_color);
    hang(&doors.garage, Kind::Garage, doors.garage_color);
    if doors.house {
        hang(&doors.front, Kind::Single, doors.door_color);
    } else {
        hang(&doors.front, Kind::Double, GLASS_COLOR);
    }
}

/// The front door of a house that nobody trades in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HouseDoor {
    /// The number of the house among the buildings of its tile.
    pub building: u32,
    /// The middle of the doorway.
    pub point: GeoPoint,
    /// How high the step before it is, in metres above the ellipsoid.
    pub step_m: f64,
    /// The compass direction the door looks, in radians.
    pub outward_rad: f64,
    /// How much floor the house has on all its storeys, in square metres.
    pub floor_m2: f64,
    /// How much higher the wall lets the doorway be when it stands open, in
    /// metres.
    pub rises_m: f64,
    /// How far to the right of the middle of the doorway, seen from inside, the lantern beside it
    /// hangs, in metres: less than 0 on the left. `None` where there is none.
    pub lantern_m: Option<f64>,
}

/// How many steps higher the front door of a house is that stands open, from
/// the house's record. `None` when it is shut.
pub fn door_steps(lost: u64) -> Option<u32> {
    (lost & (1 << OPEN_DOOR) != 0).then(|| {
        let more = (lost >> EIGHT_STEPS_UP) as u32 & 1;
        ((lost >> (OPEN_DOOR + 1)) as u32 & 7) + more * 8
    })
}

/// The steps before a front door that stands open so many steps higher than it was, from the
/// top: how far out from the wall the outer edge of each is, and how far its foot is below the
/// floor, in metres.
pub fn door_treads(steps: u32) -> impl Iterator<Item = (f64, f64)> {
    (0..=steps + STEPS_DOWN).map(|step| {
        let out_m = STEP_OUT_M + f64::from(step) * TREAD_M;
        (out_m, f64::from(step + 1) * DOOR_STEP_M)
    })
}

/// How deep the rooms of a house whose front door stands open go from there, in metres, from the
/// house's record.
pub fn home_deep_m(lost: u64) -> f64 {
    DEEP_M - f64::from((lost >> LESS_DEEP) as u32 & MOST_LESS_DEEP)
}

/// The front doorway of a house that stands open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Doorway {
    /// The number of its wall once the corners run counter-clockwise.
    pub(crate) wall: usize,
    pub(crate) hole: Hole,
    /// How deep the rooms behind it go, in metres.
    pub(crate) deep_m: f64,
    /// How far they go to either side of it, in metres.
    pub(crate) aside_m: f64,
    /// What people walk into here, if it is not a home.
    pub(crate) hall: Option<HallIn>,
    /// Whether it leads into one flat of several, all on one floor.
    pub(crate) is_flat: bool,
    /// The numbers of the flats that stand open, or 0, if it leads into a hall with flats off it.
    pub(crate) flats: Option<[u8; MOST_OPEN_FLATS]>,
    /// The doorways of the two bays beside it, if it is that of a fire station with room for them.
    pub(crate) bays: Option<[Hole; 2]>,
    /// Its garage, if that is to be a room.
    pub(crate) garage: Option<GarageIn>,
}

impl Doorway {
    /// All that stands open with it, each with the number of its wall.
    pub(crate) fn holes(&self) -> impl Iterator<Item = (usize, Hole)> + '_ {
        let bays = self.bays.iter().flatten().map(|bay| (self.wall, *bay));
        let garage = self.garage.iter().map(|garage| (garage.wall, garage.hole));
        std::iter::once((self.wall, self.hole))
            .chain(bays)
            .chain(garage)
    }
}

/// The houses of a tile whose front doors stand open, and its halls.
pub(crate) struct OpenDoors<'a> {
    tile: &'a BuiltTile,
    lost_walls: &'a dyn Fn(u32) -> u64,
    /// Looked for once a door stands open.
    streets: Option<Option<Streets>>,
    /// The place in each building that has one: a shop before a hall.
    places: BTreeMap<u32, &'a Place>,
}

impl<'a> OpenDoors<'a> {
    pub(crate) fn of(tile: &'a BuiltTile, lost_walls: &'a dyn Fn(u32) -> u64) -> Self {
        let mut places = BTreeMap::new();
        for place in &tile.places {
            let kept = places.entry(place.building).or_insert(place);
            if place.is_shop() && !kept.is_shop() {
                *kept = place;
            }
        }
        Self {
            tile,
            lost_walls,
            streets: None,
            places,
        }
    }

    /// The front doorway of a house if it stands open, or of a hall, with the building's place
    /// and its corners, which run counter-clockwise.
    pub(crate) fn doorway(&mut self, index: u32) -> Option<(Site, Vec<Plan>, Doorway)> {
        self.with_door(index, &mut |_, _, _| {})
    }

    fn with_door(
        &mut self,
        index: u32,
        take: &mut dyn FnMut(&Hung<'_>, &Doorway, u32),
    ) -> Option<(Site, Vec<Plan>, Doorway)> {
        let lost = (self.lost_walls)(index);
        let tile = self.tile;
        if tile.id.level < PAINT_FROM_LEVEL {
            return None;
        }
        if let Some(place) = self.places.get(&index) {
            let mut found = hall_doorway(tile, place, lost)?;
            if let Some(within) = &mut found.2.hall {
                within.gone = Gone::of(self.lost_walls, index);
            }
            return Some(found);
        }
        let steps = door_steps(lost)?;
        let house = tile.buildings.get(index as usize)?;
        if house.roof == Roof::Deck {
            return None;
        }
        let streets = self.streets.get_or_insert_with(|| Streets::of(tile));
        let streets = streets.as_ref()?;
        let site = Site::at(house.footprint.first().copied()?, f64::from(house.base_m));
        let corners = corners_of(house, &site);
        let doors = doors_of(streets, house, &corners).filter(|doors| is_home(doors, house))?;
        let kind = doors.front_kind();
        let (wall, middle_m, size_m) = &doors.front?;
        let hung = Hung {
            site: &site,
            building: house,
            wall,
            middle_m: *middle_m,
            size_m: *size_m,
        };
        let foot = hung.foot_m(kind)? + f64::from(steps) * DOOR_STEP_M;
        let half = size_m.0 / 2.0;
        let doorway = Doorway {
            wall: corners.iter().position(|corner| *corner == wall.from)?,
            hole: (middle_m - half, middle_m + half, foot, foot + size_m.1),
            deep_m: home_deep_m(lost),
            aside_m: ASIDE_M,
            hall: None,
            bays: None,
            is_flat: !doors.house,
            flats: open_flats(lost).filter(|_| !doors.house),
            garage: garage_up_m(lost).and_then(|up_m| {
                let (wall, middle_m, size_m) = doors.garage.as_ref().or(doors.alley.as_ref())?;
                let hung = Hung {
                    site: &site,
                    building: house,
                    wall,
                    middle_m: *middle_m,
                    size_m: *size_m,
                };
                GarageIn::of(&hung, &corners, hung.foot_m(Kind::Garage)?, up_m)
            }),
        };
        take(&hung, &doorway, steps);
        Some((site, corners, doorway))
    }

    /// The colour of a house's garage door.
    pub(crate) fn garage_color(&mut self, index: u32) -> Option<[f32; 4]> {
        let tile = self.tile;
        let house = tile.buildings.get(index as usize)?;
        let streets = self.streets.get_or_insert_with(|| Streets::of(tile));
        let site = Site::at(house.footprint.first().copied()?, f64::from(house.base_m));
        let doors = doors_of(streets.as_ref()?, house, &corners_of(house, &site))?;
        Some(linear(doors.garage_color, 1.0))
    }

    /// Adds the steps up to the front door of a house that stands open to the tile's mesh, for
    /// they are walked on, and gives its doorway, or that of a hall.
    pub(crate) fn add_way_in(&mut self, mesh: &mut BuiltMesh, index: u32) -> Option<Doorway> {
        let mut add = |hung: &Hung<'_>, doorway: &Doorway, steps: u32| {
            let at = |along: f64, up: f64, out: f64| hung.at(along, up, out);
            let (start, end, foot, _) = doorway.hole;
            add_steps(mesh, &at, (start, end), foot, steps + STEPS_DOWN);
        };
        let (_, _, doorway) = self.with_door(index, &mut add)?;
        Some(doorway)
    }
}

/// What the shut doors and garages of a building take up of its walls, with the number of each
/// wall as its `corners` run, which is counter-clockwise.
pub(crate) fn doors_in(
    tile: &BuiltTile,
    building: &Building,
    corners: &[Plan],
) -> Vec<(usize, Hole)> {
    let doors = Streets::of(tile).and_then(|streets| doors_of(&streets, building, corners));
    doors.map_or_else(Vec::new, |doors| taken_by(&doors, building, corners))
}

/// The same of doors that are known.
fn taken_by(doors: &Doors, building: &Building, corners: &[Plan]) -> Vec<(usize, Hole)> {
    [&doors.alley, &doors.garage, &doors.front]
        .into_iter()
        .flatten()
        .filter_map(|(wall, middle_m, size_m)| {
            let index = corners.iter().position(|corner| *corner == wall.from)?;
            let foot_m = door_ground_m(building, wall, size_m.1)?;
            let half_m = size_m.0 / 2.0 + FRAME_M;
            let mut top_m = foot_m + STEP_M + size_m.1 + CANOPY_M;
            // Nobody breaks a window behind a strip of wood.
            if *size_m == DOOR_M && has_strip(building) {
                top_m = f64::from(building.height_m);
            }
            Some((index, (middle_m - half_m, middle_m + half_m, 0.0, top_m)))
        })
        .collect()
}

/// How high a storey of a house is, in metres.
const STOREY_M: f64 = 3.0;
/// The most floor a flat has, in square metres.
const MOST_FLAT_M2: f64 = 120.0;

/// The front doors of a tile's houses, as they are drawn: a tile too coarse
/// to have its doors drawn has none.
pub fn house_doors(tile: &BuiltTile) -> Vec<HouseDoor> {
    front_doors(tile, |doors, _| doors.house)
}

/// The same of the buildings with flats in them. Behind each is the flat on the floor of the
/// street, which is all the floor that is counted.
pub fn flat_doors(tile: &BuiltTile) -> Vec<HouseDoor> {
    let is_flats = |doors: &Doors, building: &Building| !doors.house && is_home(doors, building);
    let mut found = front_doors(tile, is_flats);
    for door in &mut found {
        let deep = |building: &Building| f64::from(building.height_m) / STOREY_M;
        let building = tile.buildings.get(door.building as usize);
        let storeys = building.map_or(1.0, deep).round().max(1.0);
        door.floor_m2 = (door.floor_m2 / storeys).min(MOST_FLAT_M2);
    }
    found
}

/// Tells of each front door and each garage of the houses of a tile: the number of the building,
/// and the corner that its wall begins at, the corners counter-clockwise, in metres from the
/// first.
pub(crate) fn each_door(tile: &BuiltTile, take: &mut dyn FnMut(usize, Plan)) {
    let Some(streets) = Streets::of(tile) else {
        return;
    };
    let houses = tile.buildings.iter().enumerate();
    for (index, house) in houses.filter(|(_, it)| it.purpose == Purpose::House) {
        let Some(first) = house.footprint.first().copied() else {
            continue;
        };
        let corners = corners_of(house, &Site::at(first, f64::from(house.base_m)));
        let Some(doors) = doors_of(&streets, house, &corners) else {
            continue;
        };
        for (wall, ..) in [doors.front, doors.garage, doors.alley]
            .into_iter()
            .flatten()
        {
            take(index, wall.from);
        }
    }
}

fn front_doors(tile: &BuiltTile, wanted: impl Fn(&Doors, &Building) -> bool) -> Vec<HouseDoor> {
    if tile.id.level < PAINT_FROM_LEVEL {
        return Vec::new();
    }
    let Some(streets) = Streets::of(tile) else {
        return Vec::new();
    };
    let trades: Vec<u32> = tile.places.iter().map(|place| place.building).collect();
    let mut found = Vec::new();
    for (building, house) in (0_u32..).zip(&tile.buildings) {
        if trades.contains(&building) || house.roof == Roof::Deck {
            continue;
        }
        let Some(first) = house.footprint.first().copied() else {
            continue;
        };
        let site = Site::at(first, f64::from(house.base_m));
        let corners = corners_of(house, &site);
        let doors = doors_of(&streets, house, &corners).filter(|doors| wanted(doors, house));
        let Some(doors) = doors else {
            continue;
        };
        let Some((wall, middle_m, size_m)) = &doors.front else {
            continue;
        };
        let hung = Hung {
            site: &site,
            building: house,
            wall,
            middle_m: *middle_m,
            size_m: *size_m,
        };
        let Some(foot_m) = hung.foot_m(doors.front_kind()) else {
            continue;
        };
        let at = Geodetic::from_ecef(hung.at(*middle_m, foot_m, 0.0));
        let storeys = (f64::from(house.height_m) / STOREY_M).round().max(1.0);
        found.push(HouseDoor {
            building,
            point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
            step_m: at.height_m,
            outward_rad: wall.out.0.atan2(wall.out.1),
            floor_m2: signed_area_m2(&corners) * storeys,
            rises_m: hung.most_foot_m() - foot_m,
            lantern_m: doors.lantern_m,
        });
    }
    found
}

fn pick(colors: &[[u8; 3]], rng: &mut SeededRng) -> [u8; 3] {
    let index = (rng.range(0.0, 1.0) * colors.len() as f64) as usize;
    colors.get(index).copied().unwrap_or(FRAME_COLOR)
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// The door of a house, with a step before it.
    Single,
    /// The glass doors of a larger building, with a roof over them.
    Double,
    /// The door of a garage.
    Garage,
}

/// A place by a wall: metres along it, up, and out from it.
pub(crate) type ByWall<'a> = &'a dyn Fn(f64, f64, f64) -> DVec3;

/// A block that reaches out from a wall, seen from all sides but the wall's,
/// and from below only when it hangs.
pub(crate) fn add_block(
    mesh: &mut BuiltMesh,
    at: ByWall<'_>,
    (start, end, low, high): (f64, f64, f64, f64),
    out: f64,
    hangs: bool,
    color: [f32; 4],
) {
    mesh.quad(
        [
            at(start, low, out),
            at(end, low, out),
            at(end, high, out),
            at(start, high, out),
        ],
        color,
    );
    mesh.quad(
        [
            at(start, high, out),
            at(end, high, out),
            at(end, high, 0.0),
            at(start, high, 0.0),
        ],
        color,
    );
    mesh.quad(
        [
            at(start, low, 0.0),
            at(start, low, out),
            at(start, high, out),
            at(start, high, 0.0),
        ],
        color,
    );
    mesh.quad(
        [
            at(end, low, out),
            at(end, low, 0.0),
            at(end, high, 0.0),
            at(end, high, out),
        ],
        color,
    );
    if hangs {
        mesh.quad(
            [
                at(start, low, 0.0),
                at(end, low, 0.0),
                at(end, low, out),
                at(start, low, out),
            ],
            color,
        );
    }
}

/// Adds steps before a doorway that starts and ends at `door` along its wall:
/// the highest at `foot`, and `count` more below it.
pub(crate) fn add_steps(mesh: &mut BuiltMesh, at: ByWall<'_>, door: Plan, foot: f64, count: u32) {
    for step in 0..=count {
        let high = foot - f64::from(step) * DOOR_STEP_M;
        add_block(
            mesh,
            at,
            (
                door.0 - STEP_ASIDE_M,
                door.1 + STEP_ASIDE_M,
                high - DOOR_STEP_M,
                high,
            ),
            STEP_OUT_M + f64::from(step) * TREAD_M,
            false,
            linear(STEP_COLOR, 1.0),
        );
    }
}

/// How high a wall lets the foot of a door so high be above the building's base, in metres.
fn most_foot_m(building: &Building, high_m: f64) -> f64 {
    f64::from(building.height_m) - high_m - CANOPY_M
}

/// How high the ground before a door so high in a wall is taken to be, in metres above the
/// building's base: as high as its road where the wall allows. `None` when that is too low.
pub(crate) fn door_ground_m(building: &Building, wall: &Wall, high_m: f64) -> Option<f64> {
    let highest = most_foot_m(building, high_m) - STEP_M;
    if highest < 0.0 {
        return None;
    }
    let above_m = wall.road_m.1 - f64::from(building.base_m);
    Some(above_m.clamp(0.0, highest))
}

/// A door in a wall.
pub(crate) struct Hung<'a> {
    pub(crate) site: &'a Site,
    pub(crate) building: &'a Building,
    pub(crate) wall: &'a Wall,
    /// Where its middle is along the wall, in metres.
    pub(crate) middle_m: f64,
    pub(crate) size_m: Plan,
}

impl Hung<'_> {
    pub(crate) fn at(&self, along: f64, up: f64, out: f64) -> DVec3 {
        let wall = self.wall;
        self.site.world(
            wall.from.0 + wall.along.0 * along + wall.out.0 * out,
            wall.from.1 + wall.along.1 * along + wall.out.1 * out,
            up,
        )
    }

    /// A flat panel that looks out from the wall.
    pub(crate) fn panel(
        &self,
        mesh: &mut BuiltMesh,
        (start, end, low, high): (f64, f64, f64, f64),
        out: f64,
        color: [f32; 4],
    ) {
        mesh.quad(
            [
                self.at(start, low, out),
                self.at(end, low, out),
                self.at(end, high, out),
                self.at(start, high, out),
            ],
            color,
        );
    }

    /// A block that reaches out from the wall, seen from all sides but the
    /// wall's, and from below only when it hangs.
    fn block(
        &self,
        mesh: &mut BuiltMesh,
        (start, end, low, high): (f64, f64, f64, f64),
        out: f64,
        hangs: bool,
        color: [f32; 4],
    ) {
        let at = |along: f64, up: f64, out: f64| self.at(along, up, out);
        add_block(mesh, &at, (start, end, low, high), out, hangs, color);
    }

    /// How high the wall lets the foot of the door be above the building's
    /// base, in metres.
    fn most_foot_m(&self) -> f64 {
        most_foot_m(self.building, self.size_m.1)
    }

    /// How high the foot of the door is above the building's base, in
    /// metres. `None` when the wall is too low for it.
    fn foot_m(&self, kind: Kind) -> Option<f64> {
        // The ground slopes, and the building's base is its lowest corner:
        // the door is as high as the road before it if the wall allows.
        let ground = door_ground_m(self.building, self.wall, self.size_m.1)?;
        Some(ground + if kind == Kind::Single { STEP_M } else { 0.0 })
    }

    /// Adds the lantern beside a door whose foot is so high, `aside_m` metres to the right of it
    /// seen from inside: its glass, dark, between a foot and a lid that are on the wall.
    fn add_lantern(&self, mesh: &mut BuiltMesh, foot: f64, aside_m: f64) {
        // The wall runs to the left of whoever looks out.
        let (middle, up) = (self.middle_m - aside_m, foot + LANTERN_M.1);
        let (half, high) = (LANTERN_SIZE_M.0 / 2.0, LANTERN_SIZE_M.1 / 2.0);
        let out = LANTERN_M.2 + half;
        let metal = linear(DARK_FRAME_COLOR, 1.0);
        let parts = [
            (half, -high, high, out, linear(LANTERN_GLASS, 1.0)),
            (half + 0.025, high, high + 0.05, out + 0.025, metal),
            (half + 0.01, -high - 0.03, -high, out + 0.01, metal),
        ];
        for (half, low, high, out, color) in parts {
            let place = (middle - half, middle + half, up + low, up + high);
            self.block(mesh, place, out, true, color);
        }
    }

    fn add(&self, mesh: &mut BuiltMesh, kind: Kind, color: [u8; 3], open: Option<f64>) {
        let Some(foot) = self.foot_m(kind) else {
            return;
        };
        let foot = foot + open.unwrap_or(0.0);
        let open = open.is_some();
        let half = self.size_m.0 / 2.0;
        let (start, end) = (self.middle_m - half, self.middle_m + half);
        let top = foot + self.size_m.1;
        let frame = if kind == Kind::Double {
            DARK_FRAME_COLOR
        } else {
            let look = self.building.style.look();
            look.map_or(FRAME_COLOR, |look| look.trim)
        };
        let color = linear(color, 1.0);
        if open {
            // Two posts and what lies across them, and the door swung in
            // against the wall beside it.
            for (left, right, low) in [
                (start - FRAME_M, start, foot),
                (end, end + FRAME_M, foot),
                (start, end, top),
            ] {
                let place = (left, right, low, top + FRAME_M);
                self.panel(mesh, place, FRAME_OUT_M, linear(frame, 1.0));
            }
            let leaf = |along: f64, up: f64| self.at(along, up, -WALL_THICKNESS_M - DOOR_OUT_M);
            let hung = start - self.size_m.0;
            // The door of a garage goes up, and is hung by whoever runs the world.
            if hung > 0.0 && kind == Kind::Single {
                mesh.quad(
                    [
                        leaf(start, foot),
                        leaf(hung, foot),
                        leaf(hung, top),
                        leaf(start, top),
                    ],
                    color,
                );
            }
        } else {
            self.panel(
                mesh,
                (
                    start - FRAME_M,
                    end + FRAME_M,
                    foot - STEP_DEEP_M,
                    top + FRAME_M,
                ),
                FRAME_OUT_M,
                linear(frame, 1.0),
            );
        }
        // How many leaves are beside and above one another, and the gap
        // between them.
        let (abreast, stacked, gap) = match kind {
            Kind::Single => (1, 1, 0.0),
            Kind::Double => (2, 1, 0.06),
            Kind::Garage => (1, 4, 0.03),
        };
        let (wide, high) = (
            self.size_m.0 / f64::from(abreast),
            self.size_m.1 / f64::from(stacked),
        );
        for column in 0..if open { 0 } else { abreast } {
            for row in 0..stacked {
                let left = start + wide * f64::from(column);
                let low = foot + high * f64::from(row);
                self.panel(
                    mesh,
                    (left + gap, left + wide - gap, low + gap, low + high - gap),
                    DOOR_OUT_M,
                    color,
                );
            }
        }
        match kind {
            Kind::Single if open => {}
            Kind::Single => self.block(
                mesh,
                (
                    start - STEP_ASIDE_M,
                    end + STEP_ASIDE_M,
                    foot - STEP_DEEP_M,
                    foot,
                ),
                STEP_OUT_M,
                false,
                linear(STEP_COLOR, 1.0),
            ),
            Kind::Double => self.block(
                mesh,
                (
                    start - STEP_ASIDE_M,
                    end + STEP_ASIDE_M,
                    top,
                    top + CANOPY_M,
                ),
                CANOPY_OUT_M,
                true,
                linear(DARK_FRAME_COLOR, 1.0),
            ),
            Kind::Garage => {}
        }
    }
}

/// Something that stands on a flat roof: a machine, or the house over the stair and
/// the lift.
struct OnRoof {
    middle: Plan,
    /// One metre along its longer side.
    along: Plan,
    /// Its length, width and height, in metres.
    size_m: [f64; 3],
    is_stair: bool,
}

impl OnRoof {
    /// Its corners, or those of a place so much wider to each side, counter-clockwise.
    fn ring(&self, more_m: f64) -> [Plan; 4] {
        let half = (self.size_m[0] / 2.0 + more_m, self.size_m[1] / 2.0 + more_m);
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y): Plan| self.at(x * half.0, y * half.1))
    }

    /// The place so far along it and across from its middle.
    fn at(&self, along_m: f64, across_m: f64) -> Plan {
        let (x, y) = self.along;
        (
            self.middle.0 + x * along_m - y * across_m,
            self.middle.1 + y * along_m + x * across_m,
        )
    }
}

/// What stands on a wide flat roof: machines, and on a high building the house over
/// its stair, which comes first. `corners` are the building's, counter-clockwise, and
/// `roof_m` is how high the roof is above its base. They keep clear of `pads`, where
/// helicopters land.
fn on_roof(corners: &[Plan], pads: &[Plan], (roof_m, draw): (f64, f64)) -> Vec<OnRoof> {
    let area_m2 = signed_area_m2(corners);
    let (Some(first), Some(second)) = (corners.first(), corners.get(1)) else {
        return Vec::new();
    };
    let way = (second.0 - first.0, second.1 - first.1);
    let length_m = hypot(way.0, way.1);
    if area_m2.is_nan() || area_m2 < MACHINES_FROM_M2 || length_m < 1e-6 {
        return Vec::new();
    }
    let along = (way.0 / length_m, way.1 / length_m);
    let (mut least, mut most) = (*first, *first);
    for corner in corners {
        least = (least.0.min(corner.0), least.1.min(corner.1));
        most = (most.0.max(corner.0), most.1.max(corner.1));
    }
    let mut rng = SeededRng::new((draw * 1e9) as u64);
    let is_on_roof = |place: Plan| {
        let seen: Vec<Plan> = corners
            .iter()
            .map(|corner| (corner.0 - place.0, corner.1 - place.1))
            .collect();
        holds_origin(&seen)
    };
    let count = ((area_m2 / MACHINE_EVERY_M2).ceil() as usize).min(MOST_MACHINES);
    let mut found = Vec::new();
    for number in 0..count {
        let is_stair = number == 0 && roof_m >= STAIR_FROM_M;
        let size_m = if is_stair {
            STAIR_HOUSE_M
        } else {
            MACHINE_M.map(|(least, most)| rng.range(least, most))
        };
        let clear_m = PAD_RADIUS_M + hypot(size_m[0] / 2.0, size_m[1] / 2.0);
        let spot = (0..TRIES)
            .map(|_| OnRoof {
                middle: (rng.range(least.0, most.0), rng.range(least.1, most.1)),
                along,
                size_m,
                is_stair,
            })
            .find(|spot| {
                let is_clear = pads
                    .iter()
                    .all(|pad| hypot(pad.0 - spot.middle.0, pad.1 - spot.middle.1) > clear_m);
                is_clear && spot.ring(FROM_EDGE_M).into_iter().all(is_on_roof)
            });
        found.extend(spot);
    }
    found
}

/// The places on a building where helicopters land, in metres east and north of its
/// site, whose height is `base_m`.
pub(crate) fn pads_on(tile: &BuiltTile, site: &Site, base_m: f64) -> Vec<Plan> {
    tile.standing
        .iter()
        .filter(|thing| thing.kind == FittingKind::Helipad)
        .map(|pad| site.local(pad.point, base_m))
        .map(|(east, north, _)| (east, north))
        .collect()
}

/// The middles of the machines on a flat roof and how far each reaches from there, in metres,
/// as [`add_roof_machines`] has them.
pub(crate) fn roof_machines(
    corners: &[Plan],
    pads: &[Plan],
    (roof_m, draw): (f64, f64),
) -> Vec<(Plan, f64)> {
    on_roof(corners, pads, (roof_m, draw))
        .iter()
        .map(|thing| (thing.middle, hypot(thing.size_m[0], thing.size_m[1]) / 2.0))
        .collect()
}

/// Adds what stands on a wide flat roof, as [`on_roof`] has it. The house over a stair
/// has the door of the lift.
pub(crate) fn add_roof_machines(
    mesh: &mut BuiltMesh,
    site: &Site,
    corners: &[Plan],
    pads: &[Plan],
    (roof_m, draw): (f64, f64),
) {
    let color = linear(MACHINE_COLOR, 0.9 + 0.2 * draw as f32);
    for thing in on_roof(corners, pads, (roof_m, draw)) {
        let ring = thing.ring(0.0);
        let low = ring.map(|corner| site.world(corner.0, corner.1, roof_m));
        let high = ring.map(|corner| site.world(corner.0, corner.1, roof_m + thing.size_m[2]));
        for side in 0..4 {
            let next = (side + 1) % 4;
            mesh.quad([low[side], low[next], high[next], high[side]], color);
        }
        mesh.quad(high, color);
        if !thing.is_stair {
            continue;
        }
        let wall = -thing.size_m[1] / 2.0;
        let mut panel = |(start, end): Plan, (low, high): Plan, out_m: f64, color: [u8; 3]| {
            let at = |along: f64, up: f64| {
                let (x, y) = thing.at(along, wall - out_m);
                site.world(x, y, roof_m + up)
            };
            mesh.quad(
                [at(start, low), at(end, low), at(end, high), at(start, high)],
                linear(color, 1.0),
            );
        };
        let half = LIFT_DOOR_M.0 / 2.0;
        let frame = (-half - FRAME_M, half + FRAME_M);
        panel(
            frame,
            (0.0, LIFT_DOOR_M.1 + FRAME_M),
            FRAME_OUT_M,
            DARK_FRAME_COLOR,
        );
        for leaf in [(-half, -LEAF_GAP_M), (LEAF_GAP_M, half)] {
            panel(leaf, (0.02, LIFT_DOOR_M.1), DOOR_OUT_M, LIFT_DOOR_COLOR);
        }
    }
}

/// A lift from the street door of a building to its roof.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lift {
    /// Where someone stands who comes out of the street door, on the step before it,
    /// and the compass direction they look then, in radians.
    pub street: (Geodetic, f64),
    /// The same for the door on the roof.
    pub roof: (Geodetic, f64),
}

/// The lifts of a tile: one in every building with glass doors on the street, or with a hall, in
/// which nobody trades, and a house on its flat roof. A tile too coarse to have its
/// doors drawn has none.
pub fn lifts(tile: &BuiltTile) -> Vec<Lift> {
    if tile.id.level < PAINT_FROM_LEVEL {
        return Vec::new();
    }
    let Some(streets) = Streets::of(tile) else {
        return Vec::new();
    };
    let lift_in = |building: &Building, hall: Option<&Place>| {
        let first = building.footprint.first().copied()?;
        let base_m = f64::from(building.base_m);
        let roof_m = f64::from(building.height_m);
        let site = Site::at(first, base_m);
        let corners = corners_of(building, &site);
        let street = if let Some(place) = hall {
            let door = door_of(tile, place)?;
            let outward_rad = door.inward_rad + std::f64::consts::PI;
            let (east, north, _) = site.local(door.point, base_m);
            let at = site.world(
                east + outward_rad.sin() * COMES_OUT_M,
                north + outward_rad.cos() * COMES_OUT_M,
                f64::from(door.floor_m) - base_m,
            );
            (Geodetic::from_ecef(at), outward_rad)
        } else {
            let doors = doors_of(&streets, building, &corners).filter(|doors| !doors.house)?;
            let (wall, middle_m, size_m) = &doors.front?;
            let hung = Hung {
                site: &site,
                building,
                wall,
                middle_m: *middle_m,
                size_m: *size_m,
            };
            let foot_m = hung.foot_m(Kind::Double)?;
            let at = hung.at(*middle_m, foot_m, COMES_OUT_M);
            (Geodetic::from_ecef(at), wall.out.0.atan2(wall.out.1))
        };
        let pads = pads_on(tile, &site, base_m);
        let house = on_roof(&corners, &pads, (roof_m, f64::from(variation(first))))
            .into_iter()
            .find(|thing| thing.is_stair)?;
        let (x, y) = house.at(0.0, -house.size_m[1] / 2.0 - COMES_OUT_M);
        let (along_x, along_y) = house.along;
        Some(Lift {
            street,
            roof: (
                Geodetic::from_ecef(site.world(x, y, roof_m)),
                along_y.atan2(-along_x),
            ),
        })
    };
    (0_u32..)
        .zip(&tile.buildings)
        .filter(|(_, building)| {
            building.roof == Roof::Flat && f64::from(building.height_m) >= STAIR_FROM_M
        })
        .filter_map(|(index, building)| {
            let mut places = tile.places.iter().filter(|place| place.building == index);
            let hall = places.clone().next();
            (!places.any(Place::is_shop)).then(|| lift_in(building, hall))?
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::mesh::{buildings_look_as, buildings_mesh};
    use crate::tile::Roof;
    use crate::tile::tests::sample;
    use ow_math::Vec3;

    /// The sample without its shop: a house 10 m north of a street.
    pub(crate) fn street() -> BuiltTile {
        let mut tile = sample();
        tile.places.clear();
        tile
    }

    fn heights(mesh: &BuiltMesh, from: usize) -> (f64, f64) {
        mesh.positions[from..]
            .iter()
            .map(|at| Geodetic::from_ecef(mesh.center + Vec3::from_array(*at).as_dvec3()).height_m)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |range, height| {
                (range.0.min(height), range.1.max(height))
            })
    }

    #[test]
    fn streets_are_passed_over_together_only_where_none_of_them_is_near() {
        let mut streets = Streets::of(&street()).unwrap().none();
        let mut rng = SeededRng::new(5);
        let mut at = (0.0, 0.0);
        for number in 0..200 {
            // Now and then the next road begins somewhere else.
            if number % 23 == 0 {
                at = (rng.range(-900.0, 900.0), rng.range(-900.0, 900.0));
            }
            let to = (at.0 + rng.range(-60.0, 60.0), at.1 + rng.range(-60.0, 60.0));
            streets.push(Stretch {
                from: at,
                to,
                heights_m: (0.0, 0.0),
                left_m: (0.0, 0.0),
                is_alley: number % 5 == 0,
                edge_m: rng.range(3.0, 12.0),
                verge_m: None,
            });
            at = to;
        }
        let mut some = 0;
        for _ in 0..200 {
            let corner = (rng.range(-900.0, 900.0), rng.range(-900.0, 900.0));
            let area = widened((corner, corner), (corner.0 + 20.0, corner.1 + 15.0));
            let found: Vec<Plan> = streets.near(area, 60.0).map(|one| one.from).collect();
            let all = streets.stretches.iter();
            let are: Vec<Plan> = all
                .filter(|one| are_near(one.area(), area, 60.0))
                .map(|one| one.from)
                .collect();
            some += usize::from(!found.is_empty());
            assert_eq!(found, are);
        }
        assert!((20..200).contains(&some), "{some}");
    }

    #[test]
    fn a_house_has_a_door_and_a_garage_that_look_on_its_street() {
        let tile = street();
        let plain = buildings_mesh(&tile);
        let looks = buildings_look_as(&tile, &|_| 0);
        let from = plain.positions.len();
        // A frame and a door, a step of four faces, a frame and four boards, and a lantern of
        // three blocks of five faces.
        assert_eq!(looks.positions.len() - from, (2 + 4 + 5 + 3 * 5) * 4);
        assert_eq!(looks.uvs.len(), looks.positions.len());
        // All of it is on the south side, and none of it looks back in.
        let site = Site::at(tile.buildings[0].footprint[0], 12.5);
        let north = (site.world(0.0, 1.0, 0.0) - site.world(0.0, 0.0, 0.0)).as_vec3();
        for (at, normal) in looks.positions[from..].iter().zip(&looks.normals[from..]) {
            let world = looks.center + Vec3::from_array(*at).as_dvec3() - site.world(0.0, 0.0, 0.0);
            let north_m = world.dot(north.as_dvec3());
            assert!((-1.0..0.1).contains(&north_m), "{north_m}");
            assert!(Vec3::from_array(*normal).dot(north) < 0.01);
        }
        let (low, high) = heights(&looks, from);
        assert!((11.9..12.6).contains(&low) && high < 15.0, "{low} {high}");
    }

    #[test]
    fn a_lantern_hangs_where_no_window_and_no_end_of_the_wall_is() {
        let room = (0.0, 6.0);
        let before = |from: f64, to: f64| (from, to, 0.9, 2.0);
        assert_eq!(lantern_by(&[], 3.0, room), Some(LANTERN_M.0));
        // What is on the right of whoever looks out is nearer the start of the wall.
        let right = before(1.0, 2.3);
        assert_eq!(lantern_by(&[right], 3.0, room), Some(-LANTERN_M.0));
        let left = before(3.7, 5.0);
        assert_eq!(lantern_by(&[right, left], 3.0, room), None);
        assert_eq!(lantern_by(&[], 0.8, room), Some(-LANTERN_M.0));
        // A low one is under it.
        assert_eq!(
            lantern_by(&[(1.0, 2.3, 0.2, 1.2)], 3.0, room),
            Some(LANTERN_M.0)
        );
    }

    #[test]
    fn a_house_says_where_its_door_is_and_a_shop_has_none() {
        let tile = street();
        let doors = house_doors(&tile);
        assert_eq!(doors.len(), 1);
        let door = doors[0];
        // It looks south, on the street, and is where it is drawn.
        assert!(door.outward_rad.cos() < -0.99, "{door:?}");
        let at = Geodetic::from_degrees(
            door.point.latitude_deg,
            door.point.longitude_deg,
            door.step_m,
        )
        .to_ecef();
        let from = buildings_mesh(&tile).positions.len();
        let looks = buildings_look_as(&tile, &|_| 0);
        let nearest = looks.positions[from..]
            .iter()
            .map(|p| (looks.center + Vec3::from_array(*p).as_dvec3()).distance(at))
            .fold(f64::INFINITY, f64::min);
        assert!(nearest < 0.7, "{nearest}");
        assert!(door.floor_m2 > 30.0);
        assert!(house_doors(&sample()).is_empty());
        // One cleared away for a landmark does not take the others' doors.
        let mut cleared = tile.clone();
        let mut gone = tile.buildings[0].clone();
        gone.footprint.clear();
        cleared.buildings.insert(0, gone);
        assert_eq!(house_doors(&cleared).len(), 1);
    }

    #[test]
    fn a_house_that_stands_open_has_a_way_in_up_its_steps() {
        let tile = street();
        let door = house_doors(&tile)[0];
        assert!(door.rises_m > 3.0 * DOOR_STEP_M, "{door:?}");
        let solid_at = |mesh: &BuiltMesh, out_m: f64, up_m: f64| {
            // How high the first thing under a place before or behind the
            // door is over the door's old foot.
            let place = Geodetic::from_degrees(
                door.point.latitude_deg - out_m / METRES_PER_DEGREE,
                door.point.longitude_deg,
                door.step_m + up_m,
            );
            let from = (place.to_ecef() - mesh.center).as_vec3();
            let down = (Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0).to_ecef()
                - place.to_ecef())
            .normalize_or(DVec3::ZERO)
            .as_vec3();
            let corner = |index: u32| Vec3::from_array(mesh.positions[index as usize]) - from;
            mesh.indices
                .chunks(3)
                .filter_map(|of| {
                    let (a, b, c) = (corner(of[0]), corner(of[1]), corner(of[2]));
                    let normal = (b - a).cross(c - a);
                    let along = normal.dot(down);
                    let far = a.dot(normal) / along;
                    let at = down * far;
                    let in_side = |a: Vec3, b: Vec3| (b - a).cross(at - a).dot(normal) >= 0.0;
                    (far > 0.0 && in_side(a, b) && in_side(b, c) && in_side(c, a))
                        .then_some(up_m - f64::from(far))
                })
                .fold(f64::NEG_INFINITY, f64::max)
        };
        let steps = 2_u32;
        let record = 1 << OPEN_DOOR | u64::from(steps) << (OPEN_DOOR + 1);
        let open = crate::buildings_solid(&tile, &|_| record);
        let rise = f64::from(steps) * DOOR_STEP_M;
        // Up the steps, over the sill and on to the floor, never more than a
        // person climbs at once.
        let way: Vec<f64> = (0..40)
            .map(|step| solid_at(&open, 2.0 - f64::from(step) * 0.1, rise + 1.9))
            .collect();
        assert!(
            way[0] < -0.1 && (way[39] - rise - 0.06).abs() < 0.03,
            "{way:?}"
        );
        assert!(
            way.windows(2).all(|two| (two[1] - two[0]).abs() < 0.2),
            "{way:?}"
        );
        // Shut, there is no floor inside.
        assert!(solid_at(&buildings_mesh(&tile), -1.0, 1.9) < -2.0);
        // It has a frame and a door that has swung in.
        let looks = buildings_look_as(&tile, &|_| record);
        assert!(looks.positions.len() > open.positions.len());
    }

    #[test]
    fn a_shop_a_broken_building_and_one_far_from_streets_have_none() {
        let count = |tile: &BuiltTile, lost: u64| {
            buildings_look_as(tile, &|_| lost).positions.len()
                - crate::buildings_mesh_as(tile, &|_| lost).positions.len()
        };
        assert_eq!(count(&sample(), 0), 0);
        assert_eq!(count(&street(), 1), 0);
        let mut nowhere = street();
        nowhere.roads.clear();
        assert_eq!(count(&nowhere, 0), 0);
        let mut far = street();
        far.id = ow_geo::TileId::containing(PAINT_FROM_LEVEL - 1, 0.59, -2.06);
        assert_eq!(count(&far, 0), 0);
    }

    #[test]
    fn a_door_is_as_high_as_a_road_above_the_foot_of_its_building() {
        let mut tile = street();
        for point in &mut tile.roads[0].points {
            point.height_m = 14.0;
        }
        let from = buildings_mesh(&tile).positions.len();
        let (low, high) = heights(&buildings_look_as(&tile, &|_| 0), from);
        assert!((13.4..13.7).contains(&low), "{low}");
        assert!((16.1..16.6).contains(&high), "{high}");
    }

    #[test]
    fn a_house_with_an_alley_behind_has_its_garage_there() {
        let mut tile = street();
        let mut alley = tile.roads[0].clone();
        alley.kind = RoadKind::Service;
        for point in &mut alley.points {
            // 14 m north of the houses' north wall is too far, 8 m is not.
            point.point.latitude_deg += 28.0 / METRES_PER_DEGREE;
        }
        tile.roads.push(alley);
        let site = Site::at(tile.buildings[0].footprint[0], 12.5);
        let north = site.world(0.0, 1.0, 0.0) - site.world(0.0, 0.0, 0.0);
        let from = buildings_mesh(&tile).positions.len();
        let looks = buildings_look_as(&tile, &|_| 0);
        let behind = looks.normals[from..]
            .iter()
            .filter(|normal| Vec3::from_array(**normal).dot(north.as_vec3()) > 0.9)
            .count();
        assert_eq!(behind, 5 * 4);
    }

    #[test]
    fn a_garage_is_never_painted_over_the_front_door() {
        let mut tile = street();
        let mut alley = tile.roads[0].clone();
        alley.kind = RoadKind::Service;
        for point in &mut alley.points {
            // Between the street and the house, whose wall looks on both.
            point.point.latitude_deg += 3.0 / METRES_PER_DEGREE;
        }
        tile.roads.push(alley);
        let streets = Streets::of(&tile).unwrap();
        let building = &tile.buildings[0];
        let site = Site::at(building.footprint[0], f64::from(building.base_m));
        let doors = doors_of(&streets, building, &corners_of(building, &site)).unwrap();
        assert!(doors.alley.is_none());
        let (_, front_m, front) = doors.front.unwrap();
        let (_, garage_m, garage) = doors.garage.unwrap();
        assert!((front_m - garage_m).abs() > f64::midpoint(front.0, garage.0));
    }

    #[test]
    fn a_door_moves_aside_so_that_it_cuts_no_window_in_two() {
        let windows = [(2.0, 3.0, 0.8, 2.0), (6.0, 7.0, 0.8, 2.4)];
        let room = (0.0, 12.0);
        // It is let be where no window is, or where one is all behind it.
        assert_eq!(beside_windows(&windows, (4.5, DOOR_M), room), 4.5);
        assert_eq!(beside_windows(&windows, (2.6, GARAGE_M), room), 2.6);
        // It goes the shorter way past one that it would cut, and only where there is room.
        let moved = beside_windows(&windows, (3.3, DOOR_M), room);
        assert!((3.61..3.75).contains(&moved), "{moved}");
        let held = beside_windows(&windows, (3.3, DOOR_M), (2.4, 4.3));
        assert_eq!(held, 3.3);
        // One that stands out over a garage is better than one cut in two, and none is best.
        let past = beside_windows(&windows, (5.2, GARAGE_M), room);
        assert!(past + 1.47 < 6.05 && past - 1.47 > 2.95, "{past}");
    }

    #[test]
    fn a_lift_goes_from_the_street_door_to_the_house_on_the_roof() {
        let mut tile = street();
        let building = &mut tile.buildings[0];
        let (from, to) = (building.footprint[0], building.footprint[2]);
        let wide = GeoPoint::new(
            to.longitude_deg * 2.0 - from.longitude_deg,
            to.latitude_deg * 2.0 - from.latitude_deg,
        );
        building.footprint = vec![
            from,
            GeoPoint::new(wide.longitude_deg, from.latitude_deg),
            wide,
            GeoPoint::new(from.longitude_deg, wide.latitude_deg),
        ];
        assert_eq!(lifts(&tile), [], "a house has none");
        tile.buildings[0].roof = Roof::Flat;
        tile.buildings[0].height_m = 30.0;
        let [lift] = lifts(&tile)[..] else {
            panic!("one lift");
        };
        let roof_m = f64::from(tile.buildings[0].base_m) + 30.0;
        assert!((lift.roof.0.height_m - roof_m).abs() < 0.01, "{lift:?}");
        assert!(lift.street.0.height_m < roof_m - 25.0, "{lift:?}");
        // Whoever comes out on the roof stands before the painted door of its house.
        let mesh = buildings_mesh(&tile);
        let painted = linear(LIFT_DOOR_COLOR, 1.0);
        let door: Vec<DVec3> = mesh
            .positions
            .iter()
            .zip(&mesh.colors)
            .filter(|(_, color)| color[0] == painted[0] && color[2] == painted[2])
            .map(|(at, _)| mesh.center + Vec3::from_array(*at).as_dvec3())
            .collect();
        assert_eq!(door.len(), 8);
        let stands = lift.roof.0.to_ecef();
        for corner in door {
            assert!((0.8..2.6).contains(&corner.distance(stands)), "{corner:?}");
        }
        // In a shop's building the door is the shop's.
        tile.places = sample().places;
        assert_eq!(lifts(&tile), []);
    }

    #[test]
    fn a_wide_flat_roof_has_machines_well_inside_its_edge() {
        let mut tile = street();
        let building = &mut tile.buildings[0];
        let (from, to) = (building.footprint[0], building.footprint[2]);
        let wide = GeoPoint::new(
            to.longitude_deg * 2.0 - from.longitude_deg,
            to.latitude_deg * 2.0 - from.latitude_deg,
        );
        building.footprint = vec![
            from,
            GeoPoint::new(wide.longitude_deg, from.latitude_deg),
            wide,
            GeoPoint::new(from.longitude_deg, wide.latitude_deg),
        ];
        building.roof = Roof::Flat;
        building.height_m = 12.0;
        let site = Site::at(from, 12.5);
        let mesh = buildings_mesh(&tile);
        let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
        let mut above = 0;
        for at in &mesh.positions {
            let world = mesh.center + Vec3::from_array(*at).as_dvec3();
            let place = Geodetic::from_ecef(world);
            if (world - site.world(0.0, 0.0, 0.0)).dot(up) > 12.5 {
                above += 1;
                let east = (place.longitude_rad.to_degrees() - from.longitude_deg)
                    / (wide.longitude_deg - from.longitude_deg);
                let north = (place.latitude_rad.to_degrees() - from.latitude_deg)
                    / (wide.latitude_deg - from.latitude_deg);
                assert!((0.03..0.97).contains(&east), "{east}");
                assert!((0.05..0.95).contains(&north), "{north}");
            }
        }
        assert!(above >= 12, "{above}");
        // The same every time.
        assert_eq!(mesh.positions, buildings_mesh(&tile).positions);
    }
}
