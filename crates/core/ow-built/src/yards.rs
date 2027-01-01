//! What people have in their yards: a shed, a table, a trampoline behind the house, and an urn
//! or a sign before it.
//!
//! No map says who has what, so each house draws its own, the same for whoever asks. What is
//! found here goes into the files of tiles, for only whoever makes those knows how high the
//! ground is behind a house.

use crate::entrance::{DoorIn, Streets, Wall, corners_of, doors_of};
use crate::lights::{Clear, to_stretch_m};
use crate::mesh::Site;
use crate::outdoors::OutdoorKind;
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::tile::{BuiltTile, GeoPoint, METRES_PER_DEGREE, Road, RoadKind, Roof};
use ow_math::polygon::holds_point;
use ow_math::{SeededRng, hypot};
use std::f64::consts::{PI, TAU};

/// Where in a yard a thing goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stands {
    /// With its back to the wall.
    AtWall,
    /// Out on the grass, with its back to the house.
    Free,
    /// Out on the grass, with its front to the house.
    Facing,
    /// Out on the grass, any way round.
    AnyWay,
}

/// What may be behind a house, where it goes, and how often against the others.
const BEHIND: &[(OutdoorKind, Stands, f64)] = &[
    (OutdoorKind::PatioSet, Stands::AnyWay, 1.6),
    (OutdoorKind::GardenSofa, Stands::AtWall, 1.0),
    (OutdoorKind::GardenShed, Stands::Facing, 1.1),
    (OutdoorKind::Trampoline, Stands::AnyWay, 0.9),
    (OutdoorKind::PlayTower, Stands::Facing, 0.7),
    (OutdoorKind::HotTub, Stands::AtWall, 0.7),
    (OutdoorKind::KettleGrill, Stands::AtWall, 1.2),
    (OutdoorKind::LawnChair, Stands::Free, 1.0),
    (OutdoorKind::RaisedBed, Stands::AnyWay, 0.8),
    (OutdoorKind::TiltedParasol, Stands::Facing, 0.6),
    (OutdoorKind::Hammock, Stands::Free, 0.6),
    (OutdoorKind::GardenPergola, Stands::Free, 0.5),
    (OutdoorKind::Greenhouse, Stands::Facing, 0.4),
    (OutdoorKind::ClothesLine, Stands::AnyWay, 0.6),
    (OutdoorKind::BrickOven, Stands::Facing, 0.35),
    (OutdoorKind::StoneFountain, Stands::AnyWay, 0.35),
    (OutdoorKind::PorchSwing, Stands::Free, 0.5),
    (OutdoorKind::DogHouse, Stands::AtWall, 0.5),
    (OutdoorKind::HenHouse, Stands::Facing, 0.35),
    (OutdoorKind::RabbitHutch, Stands::AtWall, 0.3),
    (OutdoorKind::LogStore, Stands::AtWall, 0.6),
    (OutdoorKind::RainBarrel, Stands::AtWall, 0.5),
    (OutdoorKind::WheeledBins, Stands::AtWall, 0.9),
    (OutdoorKind::Sandpit, Stands::AnyWay, 0.45),
    (OutdoorKind::PaddlingPool, Stands::AnyWay, 0.5),
    (OutdoorKind::BirdFeeder, Stands::AnyWay, 0.5),
    (OutdoorKind::GardenGazebo, Stands::Free, 0.35),
    (OutdoorKind::TreeHouse, Stands::Facing, 0.35),
    (OutdoorKind::PottingBench, Stands::AtWall, 0.5),
    (OutdoorKind::KoiPond, Stands::AnyWay, 0.4),
    (OutdoorKind::OutdoorKitchen, Stands::AtWall, 0.5),
    (OutdoorKind::OutdoorShower, Stands::Free, 0.3),
    (OutdoorKind::CoolingUnit, Stands::AtWall, 1.0),
    (OutdoorKind::PropaneTank, Stands::Free, 0.25),
    (OutdoorKind::StandbyGenerator, Stands::AtWall, 0.35),
    (OutdoorKind::PoolPump, Stands::AtWall, 0.3),
    (OutdoorKind::HomeBattery, Stands::AtWall, 0.4),
    (OutdoorKind::RaisedHenHouse, Stands::Facing, 0.3),
    (OutdoorKind::BarrelSmoker, Stands::AtWall, 0.4),
    (OutdoorKind::DrinksTub, Stands::AnyWay, 0.25),
    (OutdoorKind::PartyLights, Stands::Free, 0.5),
    (OutdoorKind::BirthdayTable, Stands::AnyWay, 0.25),
    (OutdoorKind::BounceCastle, Stands::Facing, 0.15),
    (OutdoorKind::HangingTire, Stands::Free, 0.3),
    (OutdoorKind::ClimbingDome, Stands::AnyWay, 0.25),
    (OutdoorKind::SandDigger, Stands::AnyWay, 0.25),
    (OutdoorKind::ArcheryTarget, Stands::Facing, 0.12),
    (OutdoorKind::GrindRail, Stands::Free, 0.12),
    (OutdoorKind::KickerRamp, Stands::AnyWay, 0.15),
    (OutdoorKind::TomatoPlants, Stands::AnyWay, 0.5),
    (OutdoorKind::GrapeVines, Stands::Free, 0.25),
    (OutdoorKind::BeanPoles, Stands::AnyWay, 0.35),
    (OutdoorKind::PumpkinPatch, Stands::AnyWay, 0.25),
    (OutdoorKind::LettuceRows, Stands::AnyWay, 0.35),
    (OutdoorKind::HerbSpiral, Stands::AnyWay, 0.25),
    (OutdoorKind::StrawberryTower, Stands::AnyWay, 0.25),
    (OutdoorKind::BambooClump, Stands::AnyWay, 0.4),
    (OutdoorKind::ElephantEars, Stands::AnyWay, 0.4),
    (OutdoorKind::OleanderBush, Stands::AnyWay, 0.4),
    (OutdoorKind::ButterflyBush, Stands::AnyWay, 0.35),
    (OutdoorKind::ClimbingRoses, Stands::AtWall, 0.5),
    (OutdoorKind::Hollyhocks, Stands::AtWall, 0.35),
    (OutdoorKind::Scarecrow, Stands::Free, 0.1),
];

/// The same of what may be before one.
const BEFORE: &[(OutdoorKind, Stands, f64)] = &[
    (OutdoorKind::GardenUrn, Stands::AnyWay, 1.0),
    (OutdoorKind::Topiary, Stands::AnyWay, 0.9),
    (OutdoorKind::Agave, Stands::AnyWay, 1.1),
    (OutdoorKind::PricklyPear, Stands::AnyWay, 0.7),
    (OutdoorKind::RoseBush, Stands::AnyWay, 1.1),
    (OutdoorKind::StoneLion, Stands::Free, 0.4),
    (OutdoorKind::Flamingos, Stands::AnyWay, 0.35),
    (OutdoorKind::HouseForSaleSign, Stands::Free, 0.4),
    (OutdoorKind::BirdFeeder, Stands::AnyWay, 0.5),
    (OutdoorKind::Sundial, Stands::AnyWay, 0.35),
    (OutdoorKind::ChildBike, Stands::AnyWay, 0.7),
    (OutdoorKind::BasketballHoop, Stands::Free, 0.3),
    (OutdoorKind::PorchSwing, Stands::Free, 0.25),
    (OutdoorKind::PorchLanternPost, Stands::AnyWay, 0.6),
    (OutdoorKind::NumberStone, Stands::Free, 0.5),
    (OutdoorKind::PorchBench, Stands::AtWall, 0.8),
    (OutdoorKind::ParcelDropBox, Stands::AtWall, 0.4),
    (OutdoorKind::MilkCratePlanter, Stands::AtWall, 0.35),
    (OutdoorKind::WelcomePlank, Stands::AtWall, 0.4),
    (OutdoorKind::PathLight, Stands::AnyWay, 0.5),
    (OutdoorKind::HibiscusBush, Stands::AnyWay, 0.8),
    (OutdoorKind::AzaleaBush, Stands::AnyWay, 0.7),
    (OutdoorKind::LantanaBush, Stands::AnyWay, 0.6),
    (OutdoorKind::CamelliaBush, Stands::AnyWay, 0.5),
    (OutdoorKind::RosemaryBush, Stands::AnyWay, 0.4),
    (OutdoorKind::ManzanitaBush, Stands::AnyWay, 0.3),
    (OutdoorKind::ParadiseClump, Stands::AnyWay, 0.6),
    (OutdoorKind::SpanishYucca, Stands::AnyWay, 0.4),
    (OutdoorKind::AloePlant, Stands::AnyWay, 0.7),
    (OutdoorKind::SagoPalm, Stands::AnyWay, 0.5),
    (OutdoorKind::BlueFescue, Stands::AnyWay, 0.4),
    (OutdoorKind::IrisBed, Stands::AnyWay, 0.35),
    (OutdoorKind::AfricanLilies, Stands::AnyWay, 0.7),
    (OutdoorKind::GoldenPoppies, Stands::AnyWay, 0.5),
    (OutdoorKind::Daffodils, Stands::AnyWay, 0.3),
    (OutdoorKind::Marigolds, Stands::AnyWay, 0.35),
    (OutdoorKind::GeraniumBed, Stands::AnyWay, 0.5),
    (OutdoorKind::Dahlias, Stands::AnyWay, 0.3),
    (OutdoorKind::Foxgloves, Stands::AnyWay, 0.25),
    (OutdoorKind::ClippedHedge, Stands::Free, 0.5),
    (OutdoorKind::FloweringHedge, Stands::Free, 0.4),
    (OutdoorKind::SpiralTopiary, Stands::AnyWay, 0.3),
    (OutdoorKind::ConeTopiary, Stands::AnyWay, 0.4),
    (OutdoorKind::RabbitTopiary, Stands::Free, 0.12),
    (OutdoorKind::RockGroup, Stands::AnyWay, 0.5),
];

/// How likely there is a first, a second and a further thing behind a house, and before it.
const CHANCES_BEHIND: [f64; 4] = [0.75, 0.5, 0.3, 0.15];
const CHANCES_BEFORE: [f64; 2] = [0.5, 0.25];
/// How many places are tried for each.
const TRIES: usize = 5;
/// The largest house that has any, by its ground in square metres and its height in metres.
const LARGEST_M2: f64 = 700.0;
const HIGHEST_M: f32 = 11.0;
/// How far a thing at a wall is from it, and how far one on the grass is from the house, from
/// and to, behind it and before it, where flowers grow along the wall, in metres.
const AT_WALL_M: f64 = 0.15;
const OUT_BEHIND_M: (f64, f64) = (0.9, 6.0);
const OUT_BEFORE_M: (f64, f64) = (1.1, 3.0);
/// The shortest wall anything is put behind, and how nearly it has to look away from the front,
/// as the cosine of what is between.
const SHORTEST_M: f64 = 3.0;
const LOOKS_BACK: f64 = 0.7;
/// How far a thing keeps from the edge of a road and of a street's pavement, from a tree, from
/// another building, from a fence, from another thing and from the way to a door, in metres.
const FROM_ROADS_M: f64 = 1.2;
const FROM_STREETS_M: f64 = 4.2;
const FROM_TREES_M: f64 = 0.7;
const FROM_WALLS_M: f64 = 1.2;
const FROM_FENCES_M: f64 = 0.35;
/// How far a thing keeps from the edge of a footpath, in metres.
const FROM_PATHS_M: f64 = 0.4;
const APART_M: f64 = 0.7;
const FROM_DOORS_M: f64 = 1.1;
/// How long the way to a garage is that is kept free, in metres.
const DRIVE_M: f64 = 9.0;
/// By how much a thing on the grass is turned out of line at most, in radians.
const AWRY_RAD: f64 = 0.16;

/// Something in the yard of a house.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YardThing {
    /// What it is.
    pub kind: OutdoorKind,
    /// Where the middle of its foot is.
    pub point: GeoPoint,
    /// The compass direction it faces, in radians clockwise from north.
    pub heading_rad: f64,
    /// The corners of the ground it stands on. That is to be as good as level.
    pub corners: [GeoPoint; 4],
}

/// The ground a thing takes up, in metres east and north.
#[derive(Clone, Copy)]
struct Footing {
    at: Plan,
    heading_rad: f64,
    /// Half its length from left to right and half its depth, in metres.
    half_m: Plan,
}

impl Footing {
    /// The place so many halves of it to the right and ahead of its middle, and so many metres
    /// more.
    fn place(&self, right: f64, ahead: f64, more_m: f64) -> Plan {
        let (sin, cos) = self.heading_rad.sin_cos();
        let right_m = right * (self.half_m.0 + more_m);
        let ahead_m = ahead * (self.half_m.1 + more_m);
        (
            self.at.0 + cos * right_m + sin * ahead_m,
            self.at.1 - sin * right_m + cos * ahead_m,
        )
    }

    /// Places all over it and so many metres round it.
    fn places(&self, more_m: f64) -> impl Iterator<Item = Plan> + '_ {
        const ACROSS: [f64; 4] = [-1.0, -0.34, 0.34, 1.0];
        ACROSS.into_iter().flat_map(move |right| {
            ACROSS
                .into_iter()
                .map(move |ahead| self.place(right, ahead, more_m))
        })
    }

    fn radius_m(&self) -> f64 {
        hypot(self.half_m.0, self.half_m.1)
    }
}

/// A rectangle from east to east and north to north, in metres.
type Bounds = (Plan, Plan);

fn bounds(line: &[Plan], more_m: f64) -> Bounds {
    let of = |of: fn(&Plan) -> f64| {
        let low = line.iter().map(of).fold(f64::INFINITY, f64::min);
        let high = line.iter().map(of).fold(f64::NEG_INFINITY, f64::max);
        (low - more_m, high + more_m)
    };
    (of(|at| at.0), of(|at| at.1))
}

fn is_within(((west, east), (south, north)): Bounds, at: Plan) -> bool {
    (west..=east).contains(&at.0) && (south..=north).contains(&at.1)
}

/// What there is round the yards of a tile, in metres east and north of its middle.
struct Yards<'a> {
    tile: &'a BuiltTile,
    clear: Clear,
    fences: Vec<(Bounds, Vec<Plan>)>,
    /// The footpaths, with half their width in metres.
    paths: Vec<(Bounds, Vec<Plan>, f64)>,
    paved: Vec<(Bounds, Vec<Plan>)>,
    edge: Bounds,
    taken: Vec<Footing>,
}

/// The nearest a fence and a thing may be for the one to matter to the other, in metres.
const LOOKS_M: f64 = 4.0;

impl Yards<'_> {
    /// Whether a thing may stand there, with nothing of a neighbour's near it.
    fn has_room(&self, footing: &Footing, roads_m: f64, own: &[Plan]) -> bool {
        let is_apart = self.taken.iter().all(|other| {
            let away_m = hypot(other.at.0 - footing.at.0, other.at.1 - footing.at.1);
            away_m > other.radius_m() + footing.radius_m() + APART_M
        });
        is_apart
            && footing.places(0.0).all(|at| {
                is_within(self.edge, at)
                    && !holds_point(own, at)
                    && self.clear.with_room(at, None, roads_m, FROM_TREES_M)
                    && (self.paved.iter())
                        .all(|(bounds, area)| !is_within(*bounds, at) || !holds_point(area, at))
            })
            && footing
                .places(FROM_WALLS_M)
                .all(|at| holds_point(own, at) || self.clear.with_room(at, None, 0.0, 0.0))
            && self.is_off_fences(footing)
            && self.is_off_paths(footing)
    }

    /// Whether whoever walks along a footpath meets nothing of it there.
    fn is_off_paths(&self, footing: &Footing) -> bool {
        let near = self
            .paths
            .iter()
            .filter(|(b, ..)| is_within(*b, footing.at));
        near.flat_map(|(_, line, half_m)| line.windows(2).map(move |pair| (pair, half_m)))
            .all(|(pair, half_m)| {
                let [a, b] = pair else { return true };
                footing
                    .places(0.0)
                    .all(|at| to_stretch_m(at, *a, *b).0 > half_m + FROM_PATHS_M)
            })
    }

    fn is_off_fences(&self, footing: &Footing) -> bool {
        let near = self
            .fences
            .iter()
            .filter(|(b, _)| is_within(*b, footing.at));
        near.flat_map(|(_, line)| line.windows(2)).all(|pair| {
            let [a, b] = pair else { return true };
            footing
                .places(0.0)
                .all(|at| to_stretch_m(at, *a, *b).0 > FROM_FENCES_M)
        })
    }
}

/// What a house keeps free: the way to a door along its wall, from where to where, and how far
/// out from it, in metres.
fn keeps_free(door: &DoorIn, out_m: f64) -> (Wall, Plan, f64) {
    let (wall, middle_m, size_m) = door;
    let half_m = size_m.0 * 0.5 + FROM_DOORS_M;
    (*wall, (middle_m - half_m, middle_m + half_m), out_m)
}

fn draw(
    kinds: &[(OutdoorKind, Stands, f64)],
    rng: &mut SeededRng,
) -> Option<(OutdoorKind, Stands)> {
    let all: f64 = kinds.iter().map(|(_, _, share)| share).sum();
    let mut left = rng.range(0.0, all);
    kinds.iter().find_map(|(kind, stands, share)| {
        left -= share;
        (left < 0.0).then_some((*kind, *stands))
    })
}

/// The wall of a house that looks away from the front most nearly and is long enough, the
/// longest of them, with its corners counter-clockwise.
fn rear_of(corners: &[Plan], front: Plan) -> Option<Wall> {
    let ends = corners.iter().zip(corners.iter().cycle().skip(1));
    ends.filter_map(|(from, to)| {
        let length_m = hypot(to.0 - from.0, to.1 - from.1);
        let along = (
            (to.0 - from.0) / length_m.max(1e-6),
            (to.1 - from.1) / length_m.max(1e-6),
        );
        let out = (along.1, -along.0);
        let looks_back = -(out.0 * front.0 + out.1 * front.1);
        (length_m >= SHORTEST_M && looks_back >= LOOKS_BACK).then_some(Wall {
            from: *from,
            along,
            out,
            length_m,
            road_m: (0.0, 0.0),
        })
    })
    .max_by(|a, b| a.length_m.total_cmp(&b.length_m))
}

/// What stands in the yards of the houses of a tile. It is to be complete but for these, with
/// its trees, and a tile only seen from far off has none.
pub fn yard_things(tile: &BuiltTile) -> Vec<YardThing> {
    if tile.id.level < PAINT_FROM_LEVEL {
        return Vec::new();
    }
    let Some(streets) = Streets::of(tile) else {
        return Vec::new();
    };
    let area = tile.id.bounds();
    let middle = (
        f64::midpoint(area.west_rad, area.east_rad).to_degrees(),
        f64::midpoint(area.south_rad, area.north_rad).to_degrees(),
    );
    let east_m = METRES_PER_DEGREE * middle.1.to_radians().cos();
    let local = |point: GeoPoint| {
        (
            (point.longitude_deg - middle.0) * east_m,
            (point.latitude_deg - middle.1) * METRES_PER_DEGREE,
        )
    };
    let point_at = |at: Plan| {
        GeoPoint::new(
            middle.0 + at.0 / east_m,
            middle.1 + at.1 / METRES_PER_DEGREE,
        )
    };
    let half_m = (
        (area.east_rad - area.west_rad).to_degrees() * 0.5 * east_m,
        (area.north_rad - area.south_rad).to_degrees() * 0.5 * METRES_PER_DEGREE,
    );
    let fences = tile.barriers.iter().map(|barrier| {
        let line: Vec<Plan> = barrier.points.iter().map(|at| local(at.point)).collect();
        (bounds(&line, LOOKS_M), line)
    });
    let is_path = |road: &&Road| road.kind == RoadKind::Path;
    let paths = tile.roads.iter().filter(is_path).map(|road| {
        let line: Vec<Plan> = road.points.iter().map(|at| local(at.point)).collect();
        let half_m = f64::from(road.width_m) * 0.5;
        (bounds(&line, half_m + LOOKS_M), line, half_m)
    });
    let paved = tile.areas.iter().map(|area| {
        let line: Vec<Plan> = area.outline.iter().map(|at| local(at.point)).collect();
        (bounds(&line, 0.0), line)
    });
    let mut yards = Yards {
        tile,
        clear: Clear::new(tile, &local),
        fences: fences.collect(),
        paths: paths.collect(),
        paved: paved.collect(),
        edge: ((-half_m.0, half_m.0), (-half_m.1, half_m.1)),
        // What the map knows of takes room too.
        taken: (tile.standing.iter())
            .map(|thing| {
                let (long, deep, _) = thing.kind.size_m();
                Footing {
                    at: local(thing.point),
                    heading_rad: 0.0,
                    half_m: (long * 0.5, deep * 0.5),
                }
            })
            .collect(),
    };
    let mut trades = vec![false; tile.buildings.len()];
    for place in &tile.places {
        if let Some(trades) = trades.get_mut(place.building as usize) {
            *trades = true;
        }
    }
    let mut found = Vec::new();
    for (number, trades) in trades.into_iter().enumerate() {
        if !trades {
            furnish(
                &mut yards,
                &streets,
                (number, &local, &point_at),
                &mut found,
            );
        }
    }
    found
}

/// A house by its number, and how places are turned into metres and back.
type House<'a> = (
    usize,
    &'a dyn Fn(GeoPoint) -> Plan,
    &'a dyn Fn(Plan) -> GeoPoint,
);

fn furnish(
    yards: &mut Yards<'_>,
    streets: &Streets,
    (number, local, point_at): House<'_>,
    found: &mut Vec<YardThing>,
) {
    let Some(building) = yards.tile.buildings.get(number) else {
        return;
    };
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    if building.height_m > HIGHEST_M || building.roof == Roof::Deck {
        return;
    }
    let corners = corners_of(building, &Site::at(first, f64::from(building.base_m)));
    if crate::signed_area_m2(&corners) > LARGEST_M2 {
        return;
    }
    let Some(doors) = doors_of(streets, building, &corners).filter(|doors| doors.house) else {
        return;
    };
    let Some(front) = doors.front else { return };
    let offset = local(first);
    let own: Vec<Plan> = (corners.iter())
        .map(|at| (at.0 + offset.0, at.1 + offset.1))
        .collect();
    let free: Vec<(Wall, Plan, f64)> = std::iter::once(keeps_free(&front, DRIVE_M))
        .chain(doors.garage.iter().map(|door| keeps_free(door, DRIVE_M)))
        .chain(doors.alley.iter().map(|door| keeps_free(door, DRIVE_M)))
        .collect();
    // To the steps of the map, so that whoever makes the tile again draws the same.
    let steps = |degrees: f64| (degrees * 1e6).round() as i64 as u64;
    let mut rng =
        SeededRng::new(steps(first.longitude_deg).rotate_left(32) ^ steps(first.latitude_deg));
    let rear = rear_of(&corners, front.0.out);
    let wanted = CHANCES_BEHIND
        .iter()
        .map(|chance| (rear, BEHIND, *chance, OUT_BEHIND_M, FROM_ROADS_M))
        .chain(
            CHANCES_BEFORE
                .iter()
                .map(|chance| (Some(front.0), BEFORE, *chance, OUT_BEFORE_M, FROM_STREETS_M)),
        );
    let mut has: Vec<OutdoorKind> = Vec::new();
    for (wall, kinds, chance, out_m, roads_m) in wanted {
        // Drawn whether it is wanted or not, so that one does not change the next.
        let is_wanted = rng.next_f64() < chance;
        let mut rng = rng.fork(has.len() as u64 + 1);
        let Some(wall) = wall.filter(|_| is_wanted) else {
            continue;
        };
        for _ in 0..TRIES {
            let Some((kind, stands)) = draw(kinds, &mut rng) else {
                continue;
            };
            let (long, deep, _) = kind.size_m();
            let (half_m, outward) = ((long * 0.5, deep * 0.5), wall.out.0.atan2(wall.out.1));
            let awry = rng.range(-AWRY_RAD, AWRY_RAD);
            let (heading_rad, reach_m) = match stands {
                Stands::AtWall => (outward, half_m.1),
                Stands::Free => (outward + awry, half_m.1),
                Stands::Facing => (outward + PI + awry, half_m.1),
                Stands::AnyWay => (rng.range(0.0, TAU), hypot(half_m.0, half_m.1)),
            };
            let away_m = match stands {
                Stands::AtWall => AT_WALL_M,
                _ => rng.range(out_m.0, out_m.1),
            } + reach_m;
            let along_m = rng.range(0.0, wall.length_m);
            let at = (
                offset.0 + wall.from.0 + wall.along.0 * along_m + wall.out.0 * away_m,
                offset.1 + wall.from.1 + wall.along.1 * along_m + wall.out.1 * away_m,
            );
            let footing = Footing {
                at,
                heading_rad,
                half_m,
            };
            let in_a_way = footing.places(0.0).any(|at| {
                free.iter().any(|(wall, (from_m, to_m), out_m)| {
                    let off = (at.0 - offset.0 - wall.from.0, at.1 - offset.1 - wall.from.1);
                    let along_m = off.0 * wall.along.0 + off.1 * wall.along.1;
                    let away_m = off.0 * wall.out.0 + off.1 * wall.out.1;
                    (*from_m..=*to_m).contains(&along_m) && (-1.0..=*out_m).contains(&away_m)
                })
            });
            if has.contains(&kind) || in_a_way || !yards.has_room(&footing, roads_m, &own) {
                continue;
            }
            has.push(kind);
            yards.taken.push(footing);
            let corner = |right, ahead| point_at(footing.place(right, ahead, 0.0));
            found.push(YardThing {
                kind,
                point: point_at(at),
                heading_rad,
                corners: [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
            });
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lights::tests::street;
    use crate::tile::{Barrier, BarrierKind, Building, RoadPoint};

    /// A street with a row of houses 14 m north of it, 30 m apart.
    fn row() -> BuiltTile {
        let mut tile = street();
        // Where the houses are: the edge of a tile runs by the end of the street.
        let (north, east) = (34.0086_f64.to_radians(), (-118.497_f64).to_radians());
        tile.id = ow_geo::TileId::containing(15, north, east);
        tile.roads[0].kind = RoadKind::Residential;
        tile.roads[0].width_m = 8.0;
        tile.standing.clear();
        tile.trees.clear();
        tile.buildings.clear();
        let east = METRES_PER_DEGREE * 34.0086_f64.to_radians().cos();
        for house in 0..9 {
            let at = |east_m: f64, north_m: f64| {
                GeoPoint::new(
                    -118.4986 + (30.0 * f64::from(house) + 12.0 + east_m) / east,
                    34.0086 + north_m / METRES_PER_DEGREE,
                )
            };
            tile.buildings.push(Building {
                footprint: vec![at(0.0, 14.0), at(13.0, 14.0), at(13.0, 24.0), at(0.0, 24.0)],
                base_m: 12.0,
                height_m: 4.0,
                roof: Roof::Gabled,
                roof_height_m: 2.0,
                wall_color: [200, 190, 180],
                roof_color: [120, 90, 80],
                purpose: crate::Purpose::House,
                style: crate::Style::Plain,
                ground_m: Vec::new(),
            });
        }
        tile
    }

    fn north_m(at: GeoPoint) -> f64 {
        (at.latitude_deg - 34.0086) * METRES_PER_DEGREE
    }

    #[test]
    fn houses_have_things_behind_them_and_some_before_them() {
        let tile = row();
        let found = yard_things(&tile);
        assert_eq!(found, yard_things(&tile));
        let behind = found.iter().filter(|thing| north_m(thing.point) > 24.0);
        let before = found.iter().filter(|thing| north_m(thing.point) < 14.0);
        let (behind, before) = (behind.count(), before.count());
        assert!(
            behind >= 6 && (1..=9).contains(&before),
            "{behind} {before}"
        );
        assert_eq!(behind + before, found.len());
        for thing in &found {
            for corner in thing.corners {
                // Neither in a house nor on the pavement.
                let north_m = north_m(corner);
                assert!(!(13.99..24.01).contains(&north_m), "{thing:?}");
                assert!(north_m > 4.0 + FROM_STREETS_M - 0.01, "{thing:?}");
            }
        }
    }

    #[test]
    fn nothing_is_put_through_a_fence_or_into_the_house_behind() {
        let mut tile = row();
        let whole = yard_things(&tile);
        let mut fence = tile.roads[0].points.clone();
        for point in &mut fence {
            point.point.latitude_deg += 27.5 / METRES_PER_DEGREE;
        }
        tile.barriers.push(Barrier {
            kind: BarrierKind::Fence,
            points: fence
                .into_iter()
                .map(|p| RoadPoint {
                    height_m: 12.0,
                    ..p
                })
                .collect(),
            height_m: 1.8,
        });
        let fenced = yard_things(&tile);
        assert_ne!(fenced, whole);
        for thing in &fenced {
            let sides = thing.corners.map(|corner| north_m(corner) > 27.5);
            assert!(sides.iter().all(|side| *side == sides[0]), "{thing:?}");
        }
    }

    #[test]
    fn nothing_stands_on_a_footpath_behind_the_houses() {
        let mut tile = row();
        let whole = yard_things(&tile);
        let mut path = tile.roads[0].clone();
        path.kind = RoadKind::Path;
        path.width_m = 2.0;
        for point in &mut path.points {
            point.point.latitude_deg += 28.0 / METRES_PER_DEGREE;
        }
        tile.roads.push(path);
        let kept_off = yard_things(&tile);
        assert_ne!(kept_off, whole);
        for thing in &kept_off {
            let sides = thing.corners.map(|corner| north_m(corner) - 28.0);
            let is_clear = sides.iter().all(|side| *side > 1.3) || sides.iter().all(|s| *s < -1.3);
            assert!(is_clear, "{thing:?}");
        }
    }
}
