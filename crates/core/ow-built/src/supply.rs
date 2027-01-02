//! What brings power, water and the telephone to each quarter of a town: a yard with
//! transformers and the poles that lead from it, a house with pumps, and a mast.
//!
//! No map says where such things are, and these are made up. The tiles of a quarter
//! ([`Quarter`]) have them in turn, each where there is open level ground beside a street, if
//! there is. Everyone who reads a tile puts the same things in the same places.

use crate::fittings::FittingKind;
use crate::outdoors::OutdoorKind;
use crate::tile::{
    Barrier, BarrierKind, BuiltTile, GeoPoint, Pole, PoleKind, Road, RoadKind, RoadPoint, Standing,
};
use crate::works::Plan;
use ow_geo::Quarter;
use ow_math::polygon::holds_point;
use ow_math::{SeededRng, hypot, length_2d};

/// What a quarter is supplied with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Supply {
    /// Electricity.
    Power,
    /// Water under pressure.
    Water,
    /// The telephone.
    Phone,
}

impl Supply {
    /// Every one of them.
    pub const ALL: [Self; 3] = [Self::Power, Self::Water, Self::Phone];

    /// Its number among them.
    pub fn number(self) -> u8 {
        match self {
            Self::Power => 0,
            Self::Water => 1,
            Self::Phone => 2,
        }
    }

    /// The one with a number.
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// The ground what it needs takes up: along the street and away from it, in metres.
    fn lot_m(self) -> (f64, f64) {
        match self {
            Self::Power => (9.2, 7.0),
            Self::Water => (4.8, 3.2),
            Self::Phone => (4.4, 2.4),
        }
    }

    /// What stands there: each thing with how far it is along the street from the middle of
    /// its ground and how far away from the street, in metres.
    fn things(self) -> &'static [(OutdoorKind, f64, f64)] {
        match self {
            Self::Power => &[
                (OutdoorKind::SubstationTransformer, -2.9, 0.1),
                (OutdoorKind::SubstationTransformer, 0.6, 0.1),
                (OutdoorKind::SubstationGantry, -1.2, 2.5),
                (OutdoorKind::SwitchCabinets, 2.9, -2.3),
            ],
            Self::Water => &[
                (OutdoorKind::PumpHouse, -0.7, 0.1),
                (OutdoorKind::WaterValves, 1.65, 0.0),
            ],
            Self::Phone => &[
                (OutdoorKind::PhoneMast, -0.9, 0.0),
                (OutdoorKind::TelephoneCabinet, 1.2, 0.0),
            ],
        }
    }
}

impl FittingKind {
    /// What a quarter goes without when one of these is broken.
    pub fn supplies(self) -> Option<Supply> {
        let Self::Outdoor(kind) = self else {
            return None;
        };
        Some(match kind {
            OutdoorKind::SubstationTransformer
            | OutdoorKind::SubstationGantry
            | OutdoorKind::SwitchCabinets
            | OutdoorKind::GroundTransformer => Supply::Power,
            OutdoorKind::PumpHouse | OutdoorKind::WaterValves => Supply::Water,
            OutdoorKind::PhoneMast | OutdoorKind::TelephoneCabinet => Supply::Phone,
            _ => return None,
        })
    }
}

/// How many places are looked at in a tile for each of them, and how many that will do are
/// enough to choose from.
const TRIES: usize = 360;
const ENOUGH: usize = 14;
/// How much room there is between the pavement and such ground, and between that and a
/// building, a tree, a fence or a path, in metres.
const OFF_PAVEMENT_M: f64 = 0.5;
const OFF_BUILDINGS_M: f64 = 2.5;
const OFF_TREES_M: f64 = 1.0;
const OFF_FENCES_M: f64 = 0.6;
const OFF_PATHS_M: f64 = 0.5;
/// How far it keeps from the edge of its tile, so that nothing of the next is in the way, in
/// metres.
const OFF_EDGE_M: f64 = 12.0;
/// How much the street beside it may rise along it from its middle, in metres, for all of it
/// stands at one height, and how far that street may lean, as metres up for each metre.
const RISES_MOST_M: f64 = 0.17;
const LEANS_MOST: f64 = 0.03;
/// How far off buildings and other streets say how the ground lies, in metres, and how much
/// higher or lower than the street it may be there: so many metres, and so many more for each
/// metre it is away.
const GROUND_FROM_M: f64 = 45.0;
const LEVEL_WITHIN_M: f64 = 0.6;
const LEVEL_WITHIN: f64 = 0.05;
/// The same of what is farther than this counts for nothing in choosing, in metres.
const OPEN_ENOUGH_M: f64 = 25.0;
/// How high the railing round a yard is, and how wide the gap in it is, in metres.
const RAILING_M: f32 = 1.2;
const GAP_M: f64 = 1.8;
/// How many poles lead away from a yard, how far apart they are, how high, and how far from
/// the pavement, in metres.
const POLES: u32 = 4;
const POLES_APART_M: f64 = 31.0;
const POLE_M: f32 = 9.5;
const POLE_OFF_PAVEMENT_M: f64 = 0.35;
/// How near to a building, a tree or another street one may stand, in metres.
const POLE_CLEAR_M: f64 = 1.5;
/// How high over the ground the lines leave the frame in a yard, in metres.
const FRAME_M: f32 = 6.1;
const SUPPLY_SALT: u64 = 0x7375_7070_6c79;

/// Metres east and north.
type Place = (f64, f64);

/// The ground something takes up beside a street.
#[derive(Debug, Clone, Copy)]
struct Lot {
    middle: Place,
    /// One metre along the street and one away from it.
    along: Place,
    away: Place,
    half_m: (f64, f64),
    base_m: f64,
    /// The road it is beside and how far along that, and which side of it, 1 for the left.
    road: usize,
    along_m: f64,
    side: f64,
}

impl Lot {
    fn at(&self, along_m: f64, away_m: f64) -> Place {
        (
            self.middle.0 + self.along.0 * along_m + self.away.0 * away_m,
            self.middle.1 + self.along.1 * along_m + self.away.1 * away_m,
        )
    }

    /// Places all round its edge and in it, near enough to one another that no house fits
    /// between.
    fn places(&self) -> impl Iterator<Item = Place> + '_ {
        let steps = [-1.0, -0.5, 0.0, 0.5, 1.0];
        steps.into_iter().flat_map(move |along| {
            [-1.0, 0.0, 1.0].map(|away| self.at(along * self.half_m.0, away * self.half_m.1))
        })
    }

    fn outline(&self) -> [Place; 4] {
        let (long, deep) = self.half_m;
        [(-long, -deep), (long, -deep), (long, deep), (-long, deep)]
            .map(|(along, away)| self.at(along, away))
    }

    fn reach_m(&self) -> f64 {
        hypot(self.half_m.0, self.half_m.1)
    }
}

/// A line with how far it reaches from its middle, to pass over those that are far off.
struct Shape {
    line: Vec<Place>,
    middle: Place,
    reach_m: f64,
}

impl Shape {
    fn new(line: Vec<Place>) -> Option<Self> {
        let first = *line.first()?;
        let bounds = line.iter().fold((first, first), |(low, high), at| {
            (
                (low.0.min(at.0), low.1.min(at.1)),
                (high.0.max(at.0), high.1.max(at.1)),
            )
        });
        let ((west, south), (east, north)) = bounds;
        Some(Self {
            line,
            middle: ((west + east) * 0.5, (south + north) * 0.5),
            reach_m: hypot(east - west, north - south) * 0.5,
        })
    }

    fn may_be_within(&self, at: Place, metres: f64) -> bool {
        apart_m(self.middle, at) < self.reach_m + metres
    }

    /// How far its line is from a place, in metres; `is_ring` joins its ends.
    fn off_m(&self, at: Place, is_ring: bool) -> f64 {
        let ends = self.line.iter().zip(self.line.iter().skip(1));
        let last = self.line.last().zip(self.line.first()).filter(|_| is_ring);
        // Squares do to tell which is nearest, and one root at the end.
        let squares = ends.chain(last).map(|(a, b)| {
            let (east, north) = (b.0 - a.0, b.1 - a.1);
            let (right, up) = (at.0 - a.0, at.1 - a.1);
            let long = (east * east + north * north).max(f64::MIN_POSITIVE);
            let share = ((right * east + up * north) / long).clamp(0.0, 1.0);
            let (right, up) = (right - east * share, up - north * share);
            right * right + up * up
        });
        squares.fold(f64::INFINITY, f64::min).sqrt()
    }
}

fn apart_m(a: Place, b: Place) -> f64 {
    length_2d(b.0 - a.0, b.1 - a.1)
}

/// What is in the way in a tile, in metres east and north of its middle.
struct Ground {
    plan: Plan,
    half_m: Place,
    /// Each with the number of the road in the tile.
    roads: Vec<(usize, Shape)>,
    /// Each with how high the ground is at it, in metres.
    buildings: Vec<(Shape, f64)>,
    fences: Vec<Shape>,
    paved: Vec<Shape>,
    trees: Vec<Place>,
    /// Each with how far it reaches, in metres.
    things: Vec<(Place, f64)>,
}

impl Ground {
    fn of(tile: &BuiltTile) -> Self {
        let bounds = tile.id.bounds();
        let middle = bounds.center();
        let plan = Plan::at(GeoPoint::new(
            middle.longitude_rad.to_degrees(),
            middle.latitude_rad.to_degrees(),
        ));
        let corner = plan.metres(GeoPoint::new(
            bounds.east_rad.to_degrees(),
            bounds.north_rad.to_degrees(),
        ));
        let line = |points: &[RoadPoint]| {
            Shape::new(points.iter().map(|at| plan.metres(at.point)).collect())
        };
        let roads = tile.roads.iter().enumerate();
        let buildings = tile.buildings.iter().filter_map(|it| {
            let outline = it.footprint.iter().map(|at| plan.metres(*at)).collect();
            Some((Shape::new(outline)?, f64::from(it.base_m)))
        });
        let things = tile.standing.iter().map(|thing| {
            let (long, deep, _) = thing.kind.size_m();
            (plan.metres(thing.point), long.max(deep) * 0.5)
        });
        let poles = tile.poles.iter().map(|pole| (plan.metres(pole.point), 0.6));
        Self {
            half_m: corner,
            roads: roads
                .filter_map(|(number, road)| Some((number, line(&road.points)?)))
                .collect(),
            buildings: buildings.collect(),
            fences: (tile.barriers.iter())
                .filter_map(|it| line(&it.points))
                .collect(),
            paved: (tile.areas.iter())
                .filter_map(|it| line(&it.outline))
                .collect(),
            trees: tile.trees.iter().map(|it| plan.metres(it.point)).collect(),
            things: things.chain(poles).collect(),
            plan,
        }
    }

    /// Whether nothing is where a lot would be, and the ground there is level as far as what
    /// stands around says. Gives how far off the nearest building is, in metres.
    fn has_room(&self, tile: &BuiltTile, lot: &Lot) -> Option<f64> {
        let (middle, reach_m) = (lot.middle, lot.reach_m());
        let inside_m = reach_m + OFF_EDGE_M;
        if middle.0.abs() > self.half_m.0 - inside_m || middle.1.abs() > self.half_m.1 - inside_m {
            return None;
        }
        // Most are far off, which their shorter sides tell sooner than how far they are.
        let is_by = |places: &[Place], room_m: f64| {
            let within_m = reach_m + room_m;
            places.iter().any(|at| {
                (at.0 - middle.0).abs() < within_m
                    && (at.1 - middle.1).abs() < within_m
                    && apart_m(*at, middle) < within_m
            })
        };
        if is_by(&self.trees, OFF_TREES_M)
            || (self.things.iter()).any(|(at, wide)| is_by(&[*at], *wide + OFF_TREES_M))
        {
            return None;
        }
        for (number, shape) in &self.roads {
            if !shape.may_be_within(middle, GROUND_FROM_M) {
                continue;
            }
            let road = tile.roads.get(*number)?;
            let keeps_m = if road.kind == RoadKind::Path {
                f64::from(road.width_m) * 0.5 + OFF_PATHS_M
            } else {
                road.reaches_m() + OFF_PAVEMENT_M * 0.5
            };
            // A bridge says nothing of the ground under it.
            let is_level = |(at, point): (&Place, &RoadPoint)| {
                let off_m = apart_m(*at, middle);
                let higher_m = f64::from(point.height_m) - lot.base_m;
                off_m > GROUND_FROM_M || higher_m.abs() < LEVEL_WITHIN_M + off_m * LEVEL_WITHIN
            };
            if !shape.line.iter().zip(&road.points).all(is_level) {
                return None;
            }
            if shape.may_be_within(middle, reach_m + keeps_m)
                && shape.off_m(middle, false) < reach_m + keeps_m
                && lot.places().any(|at| shape.off_m(at, false) < keeps_m)
            {
                return None;
            }
        }
        let crosses = |shape: &Shape, room_m: f64, is_ring: bool| {
            if !shape.may_be_within(middle, reach_m + room_m) {
                return false;
            }
            // With its edge out of reach, all of the lot is inside of it or none.
            if shape.off_m(middle, is_ring) >= reach_m + room_m {
                return is_ring && holds_point(&shape.line, middle);
            }
            lot.places().any(|at| {
                shape.off_m(at, is_ring) < room_m || (is_ring && holds_point(&shape.line, at))
            })
        };
        if self
            .fences
            .iter()
            .any(|it| crosses(it, OFF_FENCES_M, false))
            || self.paved.iter().any(|it| crosses(it, OFF_PATHS_M, true))
        {
            return None;
        }
        let mut open_m = OPEN_ENOUGH_M;
        for (shape, base_m) in &self.buildings {
            if !shape.may_be_within(middle, GROUND_FROM_M) {
                continue;
            }
            let off_m = shape.off_m(middle, true);
            if crosses(shape, OFF_BUILDINGS_M, true)
                || shape.line.iter().any(|at| holds_point(&lot.outline(), *at))
                || (base_m - lot.base_m).abs() > LEVEL_WITHIN_M + off_m * LEVEL_WITHIN
            {
                return None;
            }
            open_m = open_m.min(off_m);
        }
        Some(open_m)
    }

    /// Whether a pole can stand at a place beside a road.
    fn has_room_for_a_pole(&self, tile: &BuiltTile, at: Place) -> bool {
        let is_clear = |shape: &Shape, room_m: f64, is_ring: bool| {
            !shape.may_be_within(at, room_m)
                || (shape.off_m(at, is_ring) >= room_m
                    && !(is_ring && holds_point(&shape.line, at)))
        };
        let inside = at.0.abs() < self.half_m.0 - 2.0 && at.1.abs() < self.half_m.1 - 2.0;
        inside
            && self.trees.iter().all(|it| apart_m(*it, at) > POLE_CLEAR_M)
            && (self.things.iter()).all(|(it, wide)| apart_m(*it, at) > POLE_CLEAR_M * 0.5 + wide)
            && (self.buildings.iter()).all(|(shape, _)| is_clear(shape, POLE_CLEAR_M, true))
            && self.fences.iter().all(|shape| is_clear(shape, 0.4, false))
            && self.paved.iter().all(|shape| is_clear(shape, 0.3, true))
            && self.roads.iter().all(|(number, shape)| {
                let keeps_m = tile.roads.get(*number).map_or(0.0, |road| {
                    if road.kind == RoadKind::Path {
                        f64::from(road.width_m) * 0.5 + 0.3
                    } else {
                        road.reaches_m() + POLE_OFF_PAVEMENT_M * 0.5
                    }
                });
                is_clear(shape, keeps_m, false)
            })
    }

    fn road_point(&self, at: Place, height_m: f64) -> RoadPoint {
        RoadPoint {
            point: self.plan.point(at),
            height_m: height_m as f32,
        }
    }
}

/// A place beside a road: where its line is, one metre along it, the stretch, the share of
/// that, and how steep it is.
struct Beside {
    at: Place,
    way: Place,
    stretch: usize,
    share: f64,
    steep: f64,
}

/// The place so many metres along a road.
fn along(road: &Road, shape: &Shape, metres: f64) -> Option<Beside> {
    let mut left_m = metres;
    let ends = shape.line.iter().zip(shape.line.iter().skip(1));
    for (stretch, (a, b)) in ends.enumerate() {
        let long_m = apart_m(*a, *b);
        if left_m <= long_m && long_m > 0.1 {
            let share = left_m / long_m;
            let way = ((b.0 - a.0) / long_m, (b.1 - a.1) / long_m);
            let height = |at: usize| road.points.get(at).map(|point| f64::from(point.height_m));
            return Some(Beside {
                at: (a.0 + way.0 * left_m, a.1 + way.1 * left_m),
                way,
                stretch,
                share,
                steep: (height(stretch + 1)? - height(stretch)?) / long_m,
            });
        }
        left_m -= long_m;
    }
    None
}

fn length_m(shape: &Shape) -> f64 {
    let ends = shape.line.iter().zip(shape.line.iter().skip(1));
    ends.map(|(a, b)| apart_m(*a, *b)).sum()
}

/// How good a road is to have such a thing beside it, if it is at all.
fn suits(kind: RoadKind) -> Option<f64> {
    match kind {
        RoadKind::Service => Some(4.0),
        RoadKind::Minor => Some(3.0),
        RoadKind::Residential => Some(1.5),
        RoadKind::Major => Some(0.0),
        RoadKind::Motorway | RoadKind::Path | RoadKind::Rail | RoadKind::Runway => None,
    }
}

/// The best place of some that are drawn for what brings a supply.
fn find_lot(tile: &BuiltTile, ground: &Ground, supply: Supply, rng: &mut SeededRng) -> Option<Lot> {
    let mut roads: Vec<(usize, &Shape, f64, f64)> = Vec::new();
    let mut all_m = 0.0;
    for (number, shape) in &ground.roads {
        let road = tile.roads.get(*number)?;
        if road.round.is_none()
            && road.bridges.is_empty()
            && let Some(good) = suits(road.kind)
        {
            all_m += length_m(shape);
            roads.push((*number, shape, all_m, good));
        }
    }
    let (long_m, deep_m) = supply.lot_m();
    let mut best: Option<(f64, Lot)> = None;
    let mut found = 0;
    for _ in 0..TRIES {
        let (drawn_m, side) = (
            rng.range(0.0, all_m.max(1.0)),
            if rng.chance(0.5) { 1.0 } else { -1.0 },
        );
        let after = roads.partition_point(|(.., to_m, _)| *to_m < drawn_m);
        let Some((number, shape, to_m, good)) = roads.get(after) else {
            continue;
        };
        let road = tile.roads.get(*number)?;
        let along_m = length_m(shape) - (to_m - drawn_m);
        let Some(beside) = along(road, shape, along_m) else {
            continue;
        };
        let out_m = road.reaches_m() + OFF_PAVEMENT_M + deep_m * 0.5;
        let lean = |at: usize| road.leans.get(at).copied().map_or(0.0, f64::from);
        let rises_m = beside.steep.abs() * long_m * 0.5;
        if rises_m > RISES_MOST_M || lean(beside.stretch).abs() > LEANS_MOST {
            continue;
        }
        let away = (-beside.way.1 * side, beside.way.0 * side);
        let lot = Lot {
            middle: (beside.at.0 + away.0 * out_m, beside.at.1 + away.1 * out_m),
            // So that whoever stands in the street has its right to their right.
            along: (away.1, -away.0),
            away,
            half_m: (long_m * 0.5, deep_m * 0.5),
            base_m: road.surface_m(beside.stretch, beside.share, 0.0),
            road: *number,
            along_m,
            side,
        };
        let Some(open_m) = ground.has_room(tile, &lot) else {
            continue;
        };
        let score = open_m + good - rises_m / RISES_MOST_M * 6.0;
        if best.is_none_or(|(most, _)| score > most) {
            best = Some((score, lot));
        }
        found += 1;
        if found >= ENOUGH {
            break;
        }
    }
    best.map(|(_, lot)| lot)
}

/// The poles that lead away from a yard along its street, and their wires.
fn lead_away(tile: &mut BuiltTile, ground: &mut Ground, lot: &Lot) {
    let Some(road) = tile.roads.get(lot.road) else {
        return;
    };
    let Some((_, shape)) = ground.roads.iter().find(|(number, _)| *number == lot.road) else {
        return;
    };
    let frame = lot.at(-1.2, 2.5);
    let lines = [1.0, -1.0].map(|way| {
        let mut poles: Vec<(Place, f64)> = Vec::new();
        for step in 0..POLES {
            let on_m = lot.half_m.0 + 4.0 + f64::from(step) * POLES_APART_M;
            // A little nearer where something is in the way.
            let stood = [0.0, -2.0, -4.0, 2.0, 4.0].into_iter().find_map(|more_m| {
                let beside = along(road, shape, lot.along_m + (on_m + more_m) * way)?;
                let out_m = (road.reaches_m() + POLE_OFF_PAVEMENT_M) * lot.side;
                let at = (
                    beside.at.0 - beside.way.1 * out_m,
                    beside.at.1 + beside.way.0 * out_m,
                );
                let base_m = road.surface_m(beside.stretch, beside.share, out_m);
                ground.has_room_for_a_pole(tile, at).then_some((at, base_m))
            });
            let Some(stood) = stood else { break };
            poles.push(stood);
        }
        poles
    });
    let Some(poles) = lines.into_iter().max_by_key(Vec::len) else {
        return;
    };
    if poles.is_empty() {
        return;
    }
    let mut wire = vec![ground.road_point(frame, lot.base_m + f64::from(FRAME_M))];
    for (at, base_m) in poles {
        let point = ground.plan.point(at);
        let wires_m = PoleKind::Timber.wires_at_m(f64::from(POLE_M));
        wire.push(ground.road_point(at, base_m + wires_m));
        tile.poles.push(Pole {
            kind: PoleKind::Timber,
            point,
            base_m: base_m as f32,
            height_m: POLE_M,
        });
        ground.things.push((at, 0.6));
    }
    tile.wires.push(wire);
}

/// What the tiles of a quarter have, by which of its tiles it is and how many there are. Each
/// is looked for in two of them, as there is not room everywhere, or in the only one.
fn of_tile(place: usize, count: usize) -> Vec<Supply> {
    let all = Supply::ALL.len();
    let first = (0..all).map(|turn| (turn % count, turn));
    let second = (0..all).map(|turn| ((turn + all) % count, turn));
    let mut turns: Vec<usize> = (first.chain(second))
        .filter(|(at, _)| *at == place)
        .map(|(_, turn)| turn)
        .collect();
    turns.sort_unstable();
    turns.dedup();
    let turns = turns.into_iter();
    turns
        .filter_map(|turn| Supply::ALL.get(turn).copied())
        .collect()
}

/// Puts what brings power, water and the telephone into a tile. It is to be done once, when
/// a tile is read, before anything is changed in it: it all comes after what the tile has.
/// Returns what was put where.
pub fn lay_supplies(tile: &mut BuiltTile) -> Vec<(Supply, GeoPoint)> {
    let mut laid = Vec::new();
    if tile.id.level != Quarter::LEVEL || tile.roads.is_empty() {
        return laid;
    }
    let tiles = Quarter::of(tile.id).tiles();
    let Some(place) = tiles.iter().position(|id| *id == tile.id) else {
        return laid;
    };
    let mut ground = Ground::of(tile);
    let seed = u64::from(tile.id.x) << 32 | u64::from(tile.id.y);
    for supply in of_tile(place, tiles.len()) {
        let mut rng = SeededRng::new(seed ^ SUPPLY_SALT).fork(u64::from(supply.number()));
        let Some(lot) = find_lot(tile, &ground, supply, &mut rng) else {
            continue;
        };
        // They look at the street.
        let heading_rad = (-lot.away.0).atan2(-lot.away.1);
        for (kind, along_m, away_m) in supply.things() {
            let at = lot.at(*along_m, *away_m);
            tile.standing.push(Standing {
                kind: FittingKind::Outdoor(*kind),
                point: ground.plan.point(at),
                base_m: lot.base_m as f32,
                heading_rad: Some(heading_rad),
            });
        }
        if supply == Supply::Power {
            let (long, deep) = lot.half_m;
            let gap = (-long + 1.0, -long + 1.0 + GAP_M);
            let corners = [
                (gap.1, -deep),
                (long, -deep),
                (long, deep),
                (-long, deep),
                (-long, -deep),
                (gap.0, -deep),
            ];
            let points =
                corners.map(|(along, away)| ground.road_point(lot.at(along, away), lot.base_m));
            tile.barriers.push(Barrier {
                kind: BarrierKind::Fence,
                points: points.to_vec(),
                height_m: RAILING_M,
            });
            lead_away(tile, &mut ground, &lot);
        }
        ground.things.push((lot.middle, lot.reach_m()));
        laid.push((supply, ground.plan.point(lot.middle)));
    }
    laid
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::TileId;

    /// A tile with a long straight street through its middle and a house.
    fn street(steep: f32) -> BuiltTile {
        let id = TileId::containing(15, 34.01_f64.to_radians(), (-118.49_f64).to_radians());
        let mut tile = BuiltTile::empty(id);
        let ground = Ground::of(&tile);
        let on = |east: f64| RoadPoint {
            point: ground.plan.point((east, 3.0)),
            height_m: 20.0 + east as f32 * steep,
        };
        tile.roads.push(Road {
            points: vec![on(-240.0), on(-50.0), on(80.0), on(240.0)],
            width_m: 9.0,
            kind: RoadKind::Minor,
            ..Road::default()
        });
        tile
    }

    fn laid(tile: &BuiltTile, supply: Supply) -> (BuiltTile, Option<Lot>) {
        let ground = Ground::of(tile);
        let mut rng = SeededRng::new(5);
        (tile.clone(), find_lot(tile, &ground, supply, &mut rng))
    }

    #[test]
    fn each_supply_has_room_beside_a_level_street_and_none_by_a_steep_one() {
        let (level, steep) = (street(0.0), street(0.12));
        for supply in Supply::ALL {
            let (_, lot) = laid(&level, supply);
            let lot = lot.unwrap();
            assert!((lot.middle.1 - 3.0).abs() > 4.5 + lot.half_m.1, "{lot:?}");
            assert!((lot.base_m - 20.0).abs() < 1e-3);
            assert!(laid(&steep, supply).1.is_none());
            assert_eq!(Supply::from_number(supply.number()), Some(supply));
        }
        assert_eq!(Supply::from_number(3), None);
    }

    #[test]
    fn what_stands_on_a_lot_is_on_it_and_apart() {
        for supply in Supply::ALL {
            let (long, deep) = supply.lot_m();
            let things = supply.things();
            let half = |kind: OutdoorKind| {
                let (wide, thick, _) = kind.size_m();
                (wide * 0.5, thick * 0.5)
            };
            for (at, (kind, along, away)) in things.iter().enumerate() {
                let (wide, thick) = half(*kind);
                assert!(along.abs() + wide <= long * 0.5 - 0.0, "{kind:?}");
                assert!(away.abs() + thick <= deep * 0.5, "{kind:?}");
                assert_eq!(FittingKind::Outdoor(*kind).supplies(), Some(supply));
                for (other, along_2, away_2) in things.iter().skip(at + 1) {
                    let (wide_2, thick_2) = half(*other);
                    assert!(
                        (along - along_2).abs() > wide + wide_2
                            || (away - away_2).abs() > thick + thick_2,
                        "{kind:?} and {other:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_quarter_has_each_in_one_of_its_tiles() {
        for count in 1..12 {
            let all: Vec<Supply> = (0..count).flat_map(|place| of_tile(place, count)).collect();
            for supply in Supply::ALL {
                assert!(all.contains(&supply), "{count}");
            }
        }
    }

    #[test]
    fn a_tile_is_given_the_same_each_time_and_comes_first_what_it_had() {
        let plain = street(0.0);
        let (mut one, mut other) = (plain.clone(), plain.clone());
        let was = lay_supplies(&mut one);
        assert!(!was.is_empty());
        assert_eq!(lay_supplies(&mut other), was);
        assert_eq!(one, other);
        assert_eq!(one.roads, plain.roads);
        // A coarser tile has nothing.
        let mut coarse = BuiltTile {
            id: plain.id.parent().unwrap(),
            ..plain
        };
        assert!(lay_supplies(&mut coarse).is_empty());
    }

    #[test]
    fn poles_lead_away_from_a_yard_with_a_wire_from_its_frame() {
        let (mut tile, lot) = laid(&street(0.0), Supply::Power);
        let mut ground = Ground::of(&tile);
        lead_away(&mut tile, &mut ground, &lot.unwrap());
        assert!((2..=POLES as usize).contains(&tile.poles.len()));
        assert_eq!(tile.wires.len(), 1);
        assert_eq!(tile.wires[0].len(), tile.poles.len() + 1);
    }

    #[test]
    fn nothing_stands_in_a_house_or_a_tree() {
        let mut tile = street(0.0);
        let ground = Ground::of(&tile);
        // Houses along both sides, too near for anything but the gap between two.
        for side in [-1.0, 1.0] {
            for number in -12..12 {
                let (east, north) = (f64::from(number) * 20.0, 3.0 + side * 16.0);
                let at = |x: f64, y: f64| ground.plan.point((east + x, north + y));
                tile.buildings.push(crate::Building {
                    footprint: vec![at(0.0, -5.0), at(18.0, -5.0), at(18.0, 5.0), at(0.0, 5.0)],
                    base_m: 20.0,
                    height_m: 6.0,
                    roof: crate::Roof::Flat,
                    roof_height_m: 0.0,
                    wall_color: [200; 3],
                    roof_color: [90; 3],
                    purpose: crate::Purpose::House,
                    style: crate::Style::Plain,
                    ground_m: Vec::new(),
                    courts: Vec::new(),
                    stilts: None,
                });
            }
        }
        for supply in Supply::ALL {
            assert!(laid(&tile, supply).1.is_none(), "{supply:?}");
        }
    }
}
