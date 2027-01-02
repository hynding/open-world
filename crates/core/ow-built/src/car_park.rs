//! Car parks, aprons, runways and taxiways: what they are paved with, what is painted on them
//! and who parks there.
//!
//! The map has the outline of a car park and seldom more. Its bays are laid out as they would
//! be painted: in rows to both sides of aisles, along the lanes that lead through it if it has
//! any and along its longest side if not. Everybody who holds the same tile works out the same
//! bays, each with the same number.

use crate::approach::{PavedWay, WayKind};
use crate::grounds::laid_on;
use crate::lights::{Clear, within_of_stretch};
use crate::mesh::{BuiltMesh, linear};
use crate::paint::{Footing, PAINT_FROM_LEVEL, Plan};
use crate::parking::ParkingPlace;
use crate::sun_roof::piles_of;
use crate::tile::{Building, BuiltTile, GeoPoint, PavedArea, PavedKind, Road, RoadKind, Roof};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::polygon::signed_area_m2;
use ow_math::{DVec3, SeededRng, hypot, shorter_2d};

/// How wide a bay is, how long, and how wide the aisle between two rows of them, in metres.
pub(crate) const BAY_M: (f64, f64) = (2.6, 4.9);
const AISLE_M: f64 = 6.6;
/// From one aisle to the next, in metres.
const PERIOD_M: f64 = AISLE_M + 2.0 * BAY_M.1;
/// How far the first row is from the side of the car park, in metres.
const FROM_SIDE_M: f64 = 0.4;
/// How far the ends and the middle of a bay are from roads and from trees, in metres.
const FROM_ROADS_M: f64 = 0.3;
const FROM_TREES_M: f64 = 1.0;
/// How far the middle line of a bay in a garage is from the middle of any pile, in metres: half
/// the width of a car, half of a pile and some room.
const FROM_PILES_M: f64 = 1.6;
/// How wide a painted line is, in metres.
const LINE_M: f64 = 0.1;
/// How high over the ground the paving and the paint on it lie, in metres: under any road.
const PAVING_OVER_M: f64 = 0.025;
const PAINT_OVER_M: f64 = 0.07;
/// How high over the floor of a garage that is off the ground the paint on it is, in metres.
const DECK_PAINT_OVER_M: f64 = 0.015;
/// The most a piece of paving is long and wide, in metres.
const PIECE_M: (f64, f64) = (24.0, 12.0);
/// How far each goes over the next, in metres, so that no ground shows between them.
const LAPS_M: f64 = 0.2;
/// The shortest stretch of a lane that says anything of the aisles, and how much of its lanes
/// have to run one way for the aisles to run that way, in metres.
const STRETCH_M: f64 = 4.0;
const LANE_M: f64 = 12.0;
/// How much a lane may turn from the longest and still be an aisle, as the sine of the angle,
/// how near two lanes are that are one aisle, and how much nearer than usual two aisles may
/// be with two rows between them, in metres.
const ALIKE: f64 = 0.12;
const SAME_AISLE_M: f64 = 4.0;
const TIGHTER_M: f64 = 0.8;
/// The most aisles, and the most bays in a row.
const MOST_AISLES: usize = 80;
const MOST_BAYS: i32 = 200;
/// The numbers of the bays of a tile begin here, with this many for each car park.
const FIRST_NUMBER: u32 = 1 << 20;
const NUMBERS_EACH: u32 = 1 << 14;
/// How high over the ground a taxiway and a runway lie and the paint on them, in metres.
const TAXIWAY_OVER_M: (f64, f64) = (0.035, 0.065);
const RUNWAY_OVER_M: (f64, f64) = (0.05, 0.075);
/// How long the marks down the middle of a runway are, how far it is from one to the next, and
/// how wide they are, in metres.
const DASH_M: (f64, f64, f64) = (36.0, 60.0, 0.9);
/// The bars across the end of a runway: how many to each side of its middle, how far the first
/// is from there and one from the next, how wide and how long they are and how far from the
/// end, in metres.
const BARS: u32 = 6;
const BARS_M: [f64; 5] = [2.6, 3.3, 1.75, 45.0, 6.0];
/// The number at the end of a runway: how far it begins from the end, how high and how wide a
/// digit is, how far it is from one to the next, how wide its strokes are, and how far after
/// it the marks down the middle begin, in metres.
const NUMBER_M: [f64; 6] = [63.0, 18.0, 6.0, 3.0, 1.2, 12.0];
/// How far east of true north a compass points, in degrees: runways are numbered by the
/// compass. This is southern California's in the 2020s; another region needs its own.
const COMPASS_EAST_DEG: f64 = 11.7;
/// The strokes of each digit from 0 to 9: across its top, down its right, upper and lower,
/// across its foot, up its left, lower and upper, and across its middle, from the lowest bit.
const STROKES: [u8; 10] = [0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F];
/// How wide the line down the middle of a taxiway is, in metres.
const TAXI_LINE_M: f64 = 0.3;
const TAXI_YELLOW: [u8; 3] = [214, 170, 44];
/// The paint, new and old asphalt, and concrete, as sRGB.
const PAINT: [u8; 3] = [206, 206, 200];
const ASPHALTS: [[u8; 3]; 3] = [[92, 92, 95], [106, 106, 107], [120, 118, 115]];
const CONCRETE: [u8; 3] = [170, 167, 158];
/// The slabs of a courtyard.
const SLABS: [u8; 3] = [172, 154, 134];

/// How far apart aircraft stand on an apron, along a row and from row to row, in metres, how
/// far round the middle of each has to be clear, and how far that is from any taxiway.
const STANDS_M: (f64, f64) = (14.0, 24.0);
const STAND_ROOM_M: f64 = 6.5;
const OFF_TAXIWAYS_M: f64 = 10.0;
/// At how many places round a stand it is looked whether that is clear.
const LOOKS_ROUND: u32 = 8;
/// The mark on the ground at each: how long it is, how wide its bar is and how wide its lines
/// are, in metres.
const STAND_MARK_M: [f64; 3] = [7.0, 3.0, 0.15];

/// A place on an apron where an aircraft stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AircraftStand {
    /// Where its middle is.
    pub point: GeoPoint,
    /// How high the ground is there, in metres above the ellipsoid.
    pub base_m: f32,
    /// The compass direction the aircraft faces, in radians.
    pub heading_rad: f64,
}

/// A bay, by the middle of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Bay {
    number: u32,
    pub(crate) at: Plan,
    /// The way from its aisle into it, one metre long.
    pub(crate) inward: Plan,
    /// Whether the bay to its right, seen from the aisle, is there too.
    has_right: bool,
}

impl Bay {
    /// The lines painted for it, each by its corners: one to its left, and one to its right
    /// unless the next bay has that.
    fn lines(&self) -> impl Iterator<Item = [Plan; 4]> + use<> {
        let (at, inward) = (self.at, self.inward);
        let line = move |aside_m: f64| {
            [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(aside, in_by)| {
                let (aside, in_m) = (aside_m + aside * LINE_M, in_by * BAY_M.1);
                (
                    at.0 + inward.1 * aside + inward.0 * in_m,
                    at.1 - inward.0 * aside + inward.1 * in_m,
                )
            })
        };
        let right = (!self.has_right).then(|| line(BAY_M.0 * 0.5));
        std::iter::once(line(-BAY_M.0 * 0.5)).chain(right)
    }
}

/// Paints the bays on the floors of garages that are off the ground.
pub(crate) fn add_deck_bays(mesh: &mut BuiltMesh, tile: &BuiltTile) {
    let mut clear: Option<Clear> = None;
    each_area(tile, &mut |index, laid, frame| {
        if laid.area.kind != PavedKind::CarDeck {
            return;
        }
        let clear = clear.get_or_insert_with(|| clear_of(tile, frame));
        let height_m = laid.plane().0 + DECK_PAINT_OVER_M;
        let world = |at: Plan| {
            let at = point_at(frame, at);
            Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, height_m).to_ecef()
        };
        for bay in laid.bays(first_number(index), &has_room_in(tile, laid, frame, clear)) {
            for corners in bay.lines() {
                mesh.quad(corners.map(world), linear(PAINT, 1.0));
            }
        }
    });
}

/// A paved area on the plan of its tile.
pub(crate) struct Laid<'a> {
    pub(crate) area: &'a PavedArea,
    pub(crate) outline: Footing,
    pub(crate) corners: Vec<Plan>,
    /// The way its aisles run, one metre long, and how far to the left of the middle of the
    /// tile the lines of those are that are known, in metres and in order.
    pub(crate) along: Plan,
    aisles_m: Vec<f64>,
}

pub(crate) fn dot(a: Plan, b: Plan) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

/// To the left of a way.
pub(crate) fn left_of(way: Plan) -> Plan {
    (-way.1, way.0)
}

fn sides(corners: &[Plan]) -> impl Iterator<Item = (Plan, Plan)> {
    let next = corners.iter().cycle().skip(1);
    corners.iter().zip(next).map(|(a, b)| (*a, *b))
}

/// The way from one place to another, one metre long, and how far it is in metres.
fn way(a: Plan, b: Plan) -> Option<(Plan, f64)> {
    let (east, north) = (b.0 - a.0, b.1 - a.1);
    let long_m = hypot(east, north);
    (long_m > 1e-6).then(|| ((east / long_m, north / long_m), long_m))
}

/// The middles of the lines that lie close together. Each is given by where it is and how
/// long, in metres.
fn together(mut lines: Vec<(f64, f64)>) -> Vec<f64> {
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut found: Vec<(f64, f64)> = Vec::new();
    for (at_m, long_m) in lines {
        match found.last_mut() {
            Some((middle_m, all_m)) if at_m - *middle_m < SAME_AISLE_M => {
                *middle_m += (at_m - *middle_m) * long_m / (*all_m + long_m);
                *all_m += long_m;
            }
            _ => found.push((at_m, long_m)),
        }
    }
    found.into_iter().map(|(middle_m, _)| middle_m).collect()
}

impl<'a> Laid<'a> {
    fn new(area: &'a PavedArea, corners: Vec<Plan>, lanes: &[(Plan, Plan)]) -> Option<Self> {
        let outline = Footing::new(corners.clone());
        let longest = |lines: &mut dyn Iterator<Item = (Plan, Plan)>| {
            lines
                .filter_map(|(a, b)| way(a, b).map(|(way, long_m)| (a, b, way, long_m)))
                .max_by(|a, b| a.3.total_cmp(&b.3))
        };
        // The stretches of lanes in it: which way each goes, how long it is and its middle.
        let lanes: Vec<(Plan, f64, Plan)> = lanes
            .iter()
            .map(|(a, b)| (*a, *b, ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5)))
            .filter(|(_, _, middle)| outline.holds(*middle))
            .filter_map(|(a, b, middle)| way(a, b).map(|(way, long_m)| (way, long_m, middle)))
            .filter(|lane| lane.1 >= STRETCH_M)
            .collect();
        let alike = |along: Plan| {
            let is_alike = move |way: Plan| dot(way, left_of(along)).abs() < ALIKE;
            lanes.iter().filter(move |lane| is_alike(lane.0))
        };
        let main = lanes
            .iter()
            .map(|lane| (lane.0, alike(lane.0).map(|other| other.1).sum::<f64>()))
            .filter(|(_, long_m)| *long_m >= LANE_M)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        let (along, aisles_m) = match main {
            Some((along, _)) => {
                let lines = alike(along).map(|lane| (dot(lane.2, left_of(along)), lane.1));
                (along, together(lines.collect()))
            }
            None => {
                let (a, b, along, _) = longest(&mut sides(&corners))?;
                let left = left_of(along);
                let middle = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
                let is_left = outline.holds((middle.0 + left.0, middle.1 + left.1));
                let side = if is_left { 1.0 } else { -1.0 };
                let in_m = FROM_SIDE_M + BAY_M.1 + AISLE_M * 0.5;
                (along, vec![dot(a, left) + in_m * side])
            }
        };
        Some(Self {
            area,
            outline,
            corners,
            along,
            aisles_m,
        })
    }

    /// The lines of all its aisles, and for each whether there is a row to its left and to
    /// its right. Where the known ones leave room for more there are more.
    fn aisles(&self) -> Vec<(f64, [bool; 2])> {
        let (low_m, high_m) = self.reach(left_of(self.along));
        let (Some(first), Some(last)) = (self.aisles_m.first(), self.aisles_m.last()) else {
            return Vec::new();
        };
        let beyond = |from_m: f64, by_m: f64| {
            (1..MOST_AISLES)
                .map(move |step| from_m + by_m * step as f64)
                .take_while(move |at_m| (low_m..=high_m).contains(at_m))
        };
        let mut lines: Vec<f64> = beyond(*first, -PERIOD_M).collect();
        lines.extend(beyond(*last, PERIOD_M));
        for (from_m, next_m) in self.aisles_m.iter().zip(self.aisles_m.iter().skip(1)) {
            let gap_m = next_m - from_m;
            let parts = ((gap_m + TIGHTER_M) / PERIOD_M).floor().max(1.0) as usize;
            lines.extend((1..parts).map(|part| from_m + gap_m * part as f64 / parts as f64));
        }
        lines.extend(&self.aisles_m);
        lines.sort_by(f64::total_cmp);
        lines.truncate(MOST_AISLES);
        let gap_m = |a: Option<&f64>, b: Option<&f64>| match (a, b) {
            (Some(a), Some(b)) => b - a,
            _ => f64::MAX,
        };
        let row = |index: usize, line_m: f64| {
            let before = index.checked_sub(1).and_then(|index| lines.get(index));
            // Where there is room for one row between two aisles, it is the first one's.
            let left = gap_m(Some(&line_m), lines.get(index + 1)) >= AISLE_M + BAY_M.1;
            let right = gap_m(before, Some(&line_m)) >= PERIOD_M - TIGHTER_M;
            (line_m, [left, right])
        };
        let numbered = lines.iter().enumerate();
        numbered
            .map(|(index, line_m)| row(index, *line_m))
            .collect()
    }

    /// A place so far along the aisles and to the left of them, on the plan.
    pub(crate) fn plan(&self, along_m: f64, left_m: f64) -> Plan {
        let left = left_of(self.along);
        (
            self.along.0 * along_m + left.0 * left_m,
            self.along.1 * along_m + left.1 * left_m,
        )
    }

    /// The least and the most of the corners along a way, in metres.
    pub(crate) fn reach(&self, way: Plan) -> (f64, f64) {
        let start = (f64::MAX, f64::MIN);
        self.corners.iter().fold(start, |(least, most), corner| {
            let at = dot(*corner, way);
            (least.min(at), most.max(at))
        })
    }

    /// Its bays, but for those that `is_clear` does not have there. `first` is the number of
    /// the first.
    pub(crate) fn bays(&self, first: u32, is_clear: &dyn Fn(Plan) -> bool) -> Vec<Bay> {
        let (from_m, to_m) = self.reach(self.along);
        let in_row = (((to_m - from_m) / BAY_M.0).floor() as i32).min(MOST_BAYS);
        let start_m = (from_m + to_m - f64::from(in_row) * BAY_M.0) * 0.5;
        let mut found: Vec<Bay> = Vec::new();
        let mut number = first;
        for (line_m, rows) in self.aisles() {
            for (side, has_row) in [1.0, -1.0].into_iter().zip(rows) {
                if !has_row {
                    continue;
                }
                let left_m = line_m + side * (AISLE_M + BAY_M.1) * 0.5;
                let mut had_last = false;
                for index in 0..in_row {
                    let along_m = start_m + (f64::from(index) + 0.5) * BAY_M.0;
                    let place = |along: f64, left: f64| {
                        self.plan(along_m + along * BAY_M.0, left_m + left * BAY_M.1)
                    };
                    let inside = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
                        .iter()
                        .all(|(along, left)| self.outline.holds(place(*along, *left)));
                    // The aisle that leads to it has to be there as well.
                    let has = inside
                        && self.outline.holds(self.plan(along_m, line_m))
                        && [-0.45, 0.0, 0.45]
                            .iter()
                            .all(|left| is_clear(place(0.0, *left)));
                    // Seen from the aisle, the row runs to the right on its left side.
                    if has
                        && had_last
                        && side < 0.0
                        && let Some(last) = found.last_mut()
                    {
                        last.has_right = true;
                    }
                    if has {
                        let left = left_of(self.along);
                        found.push(Bay {
                            number,
                            at: place(0.0, 0.0),
                            inward: (left.0 * side, left.1 * side),
                            has_right: had_last && side > 0.0,
                        });
                    }
                    had_last = has;
                    number = number.saturating_add(1).min(first + NUMBERS_EACH - 1);
                }
            }
        }
        found
    }

    /// The middles of the places where aircraft stand on it, with the way each faces, one
    /// metre long. `is_clear` says of a place whether nothing is there.
    fn stands(&self, is_clear: &dyn Fn(Plan) -> bool) -> Vec<(Plan, Plan)> {
        let left = left_of(self.along);
        let ((from_m, to_m), (low_m, high_m)) = (self.reach(self.along), self.reach(left));
        let across = ((high_m - low_m) / STANDS_M.1).floor().max(1.0);
        let row_m = (high_m - low_m) / across;
        let in_row = ((to_m - from_m) / STANDS_M.0).floor();
        let mut found = Vec::new();
        for row in 0..across as u32 {
            // Two rows at a time face each other over the way between them.
            let faces = if row.is_multiple_of(2) { 1.0 } else { -1.0 };
            for index in 0..in_row as u32 {
                let at = self.plan(
                    from_m + (f64::from(index) + 0.5) * STANDS_M.0,
                    low_m + (f64::from(row) + 0.5) * row_m,
                );
                let has_room = (0..LOOKS_ROUND).all(|look| {
                    let turn = f64::from(look) / f64::from(LOOKS_ROUND) * std::f64::consts::TAU;
                    let (sin, cos) = turn.sin_cos();
                    let there = (at.0 + sin * STAND_ROOM_M, at.1 + cos * STAND_ROOM_M);
                    self.outline.holds(there) && is_clear(there)
                });
                if has_room {
                    found.push((at, (left.0 * faces, left.1 * faces)));
                }
            }
        }
        found
    }

    /// The paving of it, in pieces with a pair of sides that run along the aisles.
    pub(crate) fn pieces(&self) -> Vec<[Plan; 4]> {
        let left = left_of(self.along);
        let turned: Vec<Plan> = self
            .corners
            .iter()
            .map(|corner| (dot(*corner, self.along), dot(*corner, left)))
            .collect();
        let mut levels: Vec<f64> = turned.iter().map(|corner| corner.1).collect();
        levels.sort_by(f64::total_cmp);
        levels.dedup_by(|a, b| (*a - *b).abs() < 0.05);
        let mut found = Vec::new();
        for pair in levels.windows(2) {
            let [low_m, high_m] = pair else { continue };
            let bands = ((high_m - low_m) / PIECE_M.1).ceil().max(1.0);
            for band in 0..bands as u32 {
                let level = |step: u32| low_m + (high_m - low_m) * f64::from(step) / bands;
                let (from_m, to_m) = (level(band), level(band + 1));
                let middle_m = (from_m + to_m) * 0.5;
                let at = |(a, b): (Plan, Plan), left_m: f64| {
                    a.0 + (b.0 - a.0) * ((left_m - a.1) / (b.1 - a.1)).clamp(0.0, 1.0)
                };
                let mut crossed: Vec<(Plan, Plan)> = sides(&turned)
                    .filter(|(a, b)| (a.1 > middle_m) != (b.1 > middle_m))
                    .collect();
                crossed.sort_by(|a, b| at(*a, middle_m).total_cmp(&at(*b, middle_m)));
                for two in crossed.as_chunks::<2>().0 {
                    let [first, second] = two;
                    let long_m = (at(*second, middle_m) - at(*first, middle_m)).abs();
                    let count = (long_m / PIECE_M.0).ceil().max(1.0);
                    let corner = |step: f64, left_m: f64| {
                        let (a, b) = (at(*first, left_m), at(*second, left_m));
                        self.plan(a + (b - a) * step / count, left_m)
                    };
                    let lap = LAPS_M / long_m.max(1.0) * count;
                    let (from_m, to_m) = (from_m - LAPS_M, to_m + LAPS_M);
                    for step in 0..count as u32 {
                        let (start, end) = (f64::from(step) - lap, f64::from(step + 1) + lap);
                        found.push([
                            corner(start, from_m),
                            corner(end, from_m),
                            corner(end, to_m),
                            corner(start, to_m),
                        ]);
                    }
                }
            }
        }
        found
    }

    /// What is painted on a runway or a taxiway.
    fn marks(&self) -> Vec<[Plan; 4]> {
        // Its middle line, from both sides.
        let back = self.corners.iter().rev();
        let sides = self.corners.iter().zip(back).take(self.corners.len() / 2);
        let line: Vec<Plan> = sides
            .map(|(a, b)| ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5))
            .collect();
        // A bar from so far along a way to so far, and so far to its left.
        let bar = |from: Plan, along: Plan, reach_m: (f64, f64), left_m: f64, wide_m: f64| {
            let left = left_of(along);
            let corner = |along_m: f64, left_m: f64| {
                (
                    from.0 + along.0 * along_m + left.0 * left_m,
                    from.1 + along.1 * along_m + left.1 * left_m,
                )
            };
            let (low_m, high_m) = (left_m - wide_m * 0.5, left_m + wide_m * 0.5);
            [
                corner(reach_m.0, low_m),
                corner(reach_m.1, low_m),
                corner(reach_m.1, high_m),
                corner(reach_m.0, high_m),
            ]
        };
        let ways = line
            .windows(2)
            .filter_map(|pair| way(*pair.first()?, *pair.get(1)?).map(|on| (pair, on)))
            .filter_map(|(pair, (along, long_m))| Some((*pair.first()?, along, long_m)));
        match self.area.kind {
            PavedKind::Taxiway => ways
                .map(|(from, along, long_m)| bar(from, along, (0.0, long_m), 0.0, TAXI_LINE_M))
                .collect(),
            PavedKind::Runway | PavedKind::RunwayEnd => {
                let is_end = self.area.kind == PavedKind::RunwayEnd;
                let [first_m, apart_m, wide_m, bar_m, in_m] = BARS_M;
                let mut marks = Vec::new();
                let [number_m, high_m, _, _, _, after_m] = NUMBER_M;
                for (from, along, long_m) in ways {
                    let has_number = is_end && long_m > number_m + high_m;
                    if has_number {
                        marks.extend(number_marks(along).into_iter().map(
                            |(reach_m, left_m, wide_m)| bar(from, along, reach_m, left_m, wide_m),
                        ));
                    }
                    let clear_m = number_m + high_m + after_m;
                    let clear_m = if has_number { clear_m } else { 0.0 };
                    let (dash_m, next_m, dash_wide_m) = DASH_M;
                    for dash in 0..(long_m / next_m).ceil() as u32 {
                        // The bars are where the first mark would be.
                        let start_m = f64::from(dash) * next_m;
                        let reach_m = (start_m, (start_m + dash_m).min(long_m));
                        let reach_m = (reach_m.0.max(clear_m), reach_m.1);
                        if (!is_end || dash > 0) && reach_m.0 < reach_m.1 {
                            marks.push(bar(from, along, reach_m, 0.0, dash_wide_m));
                        }
                    }
                    let reach_m = (in_m, in_m + bar_m);
                    for number in 0..if is_end { BARS } else { 0 } {
                        let left_m = first_m + f64::from(number) * apart_m;
                        for left_m in [left_m, -left_m] {
                            marks.push(bar(from, along, reach_m, left_m, wide_m));
                        }
                    }
                }
                marks
            }
            _ => Vec::new(),
        }
    }

    /// How the ground lies: its height at the middle of the tile, and how much it rises for
    /// each metre east and north, from its corners.
    pub(crate) fn plane(&self) -> (f64, Plan) {
        let count = self.corners.len().max(1) as f64;
        let heights = || {
            let outline = self.area.outline.iter();
            outline.map(|corner| f64::from(corner.height_m))
        };
        let middle_m = heights().sum::<f64>() / count;
        let sum = |of: &dyn Fn(Plan) -> f64| self.corners.iter().map(|c| of(*c)).sum::<f64>();
        let (east, north) = (sum(&|c| c.0) / count, sum(&|c| c.1) / count);
        let (mut ee, mut en, mut nn, mut eh, mut nh) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (corner, height_m) in self.corners.iter().zip(heights()) {
            let (e, n, h) = (corner.0 - east, corner.1 - north, height_m - middle_m);
            ee += e * e;
            en += e * n;
            nn += n * n;
            eh += e * h;
            nh += n * h;
        }
        let square = ee * nn - en * en;
        let rise = if square > 1.0 {
            ((eh * nn - nh * en) / square, (nh * ee - eh * en) / square)
        } else {
            (0.0, 0.0)
        };
        (middle_m - rise.0 * east - rise.1 * north, rise)
    }
}

/// The number of a runway for those who land along a way: the tenth of what their compass
/// says, from 1 to 36.
fn runway_number(along: Plan) -> usize {
    let compass_deg = along.0.atan2(along.1).to_degrees() - COMPASS_EAST_DEG;
    match (compass_deg.rem_euclid(360.0) / 10.0).round() as usize {
        0 => 36,
        number => number,
    }
}

/// The strokes of the number of a runway that is landed on along a way: from how far to how
/// far along it each is, how far left of its middle, and how wide, in metres.
fn number_marks(along: Plan) -> Vec<((f64, f64), f64, f64)> {
    let [from_m, high_m, wide_m, gap_m, stroke_m, _] = NUMBER_M;
    let number = runway_number(along);
    let mut marks = Vec::new();
    for (digit, side) in [(number / 10, 1.0), (number % 10, -1.0)] {
        let middle_m = side * (wide_m + gap_m) * 0.5;
        let strokes = STROKES.get(digit).copied().unwrap_or(0);
        let edge_m = (wide_m - stroke_m) * 0.5;
        let half_m = high_m * 0.5;
        let across = |up_m: f64| ((from_m + up_m, from_m + up_m + stroke_m), middle_m, wide_m);
        // The upright strokes end where those across begin.
        let up = |up_m: f64, left_m: f64| {
            let reach_m = (up_m + stroke_m * 0.5, up_m + half_m - stroke_m * 0.5);
            let reach_m = (from_m + reach_m.0, from_m + reach_m.1);
            (reach_m, middle_m + left_m, stroke_m)
        };
        let all = [
            across(high_m - stroke_m),
            up(half_m, -edge_m),
            up(0.0, -edge_m),
            across(0.0),
            up(0.0, edge_m),
            up(half_m, edge_m),
            across(half_m - stroke_m * 0.5),
        ];
        let drawn = (0..).zip(all).filter(|(bit, _)| strokes >> bit & 1 == 1);
        marks.extend(drawn.map(|(_, mark)| mark));
    }
    marks
}

/// Calls `take` with each paved area of a tile, its number and a frame at the middle of the
/// tile.
pub(crate) fn each_area(tile: &BuiltTile, take: &mut dyn FnMut(u32, &Laid<'_>, &LocalFrame)) {
    if tile.areas.is_empty() {
        return;
    }
    let frame = LocalFrame::at(tile.id.bounds().center());
    let local = |point: GeoPoint| {
        let at = frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef(),
        );
        (at.x, -at.z)
    };
    let mut lanes: Vec<(Plan, Plan)> = Vec::new();
    // The ramps of a garage do not say how the aisles of its floors run.
    let on_the_ground = |road: &&Road| road.kind == RoadKind::Service && road.bridges.is_empty();
    for road in tile.roads.iter().filter(on_the_ground) {
        lanes.extend(road.points.windows(2).filter_map(|pair| match pair {
            [a, b] => Some((local(a.point), local(b.point))),
            _ => None,
        }));
    }
    for (number, area) in (0_u32..).zip(&tile.areas) {
        // Only what is looked for from the air is laid out of coarser tiles.
        if tile.id.level < PAINT_FROM_LEVEL && !area.kind.is_of_an_airfield() {
            continue;
        }
        let corners: Vec<Plan> = area.outline.iter().map(|c| local(c.point)).collect();
        if corners.len() < 3 {
            continue;
        }
        let is_car_park = area.kind.has_bays();
        // No lane of the map leads over a floor that is off the ground.
        let has_lanes = is_car_park && area.kind != PavedKind::CarDeck;
        let lanes = if has_lanes { lanes.as_slice() } else { &[] };
        if let Some(laid) = Laid::new(area, corners, lanes) {
            take(number, &laid, &frame);
        }
    }
}

fn first_number(area: u32) -> u32 {
    FIRST_NUMBER.saturating_add(area.saturating_mul(NUMBERS_EACH))
}

pub(crate) fn point_at(frame: &LocalFrame, at: Plan) -> GeoPoint {
    let place = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
    GeoPoint::new(
        place.longitude_rad.to_degrees(),
        place.latitude_rad.to_degrees(),
    )
}

/// Whether a bay of an area may be at a place: outdoors and clear of the roads and trees of its
/// tile, or in a garage clear of the roads and of what the floors over it stand on. The lanes
/// under a floor that is off the ground are not in its way.
fn has_room_in<'a>(
    tile: &BuiltTile,
    laid: &Laid<'_>,
    frame: &LocalFrame,
    clear: &'a Clear,
) -> impl Fn(Plan) -> bool + use<'a> {
    let kind = laid.area.kind;
    let is_garage = matches!(kind, PavedKind::Garage | PavedKind::CarDeck);
    let piles = is_garage.then(|| piles_in(tile, laid, frame));
    move |at| match &piles {
        None => clear.with_room(at, None, FROM_ROADS_M, FROM_TREES_M),
        Some(piles) => {
            let is_near = |pile: &Plan| shorter_2d(pile.0 - at.0, pile.1 - at.1, FROM_PILES_M);
            (kind == PavedKind::CarDeck || clear.is_off_roads(at, None, FROM_ROADS_M))
                && !piles.iter().any(is_near)
        }
    }
}

/// The middles of the piles that stand on an area, or go through it into the ground.
fn piles_in(tile: &BuiltTile, laid: &Laid<'_>, frame: &LocalFrame) -> Vec<Plan> {
    let mut found = Vec::new();
    let (floor_m, _) = laid.plane();
    let is_over = |deck: &&Building| {
        // On the ground, which may lie aslant, all of them are.
        deck.roof == Roof::Deck
            && (laid.area.kind != PavedKind::CarDeck || f64::from(deck.base_m) > floor_m)
    };
    for deck in tile.buildings.iter().filter(is_over) {
        let corners = deck.footprint.iter().map(|corner| {
            let at = Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, 0.0);
            let at = frame.to_local(at.to_ecef());
            (at.x, -at.z)
        });
        let mut corners: Vec<Plan> = corners.collect();
        if signed_area_m2(&corners) < 0.0 {
            corners.reverse();
        }
        let piles = piles_of(deck, &corners);
        let piles = piles.into_iter().flat_map(|piles| piles.at);
        found.extend(piles.filter(|at| laid.outline.holds(*at)));
    }
    found
}

/// The bays of a tile's car parks as places to park. Only those whose numbers are `wanted`
/// are given.
pub(crate) fn bays_to_park_in(tile: &BuiltTile, clear: &Clear) -> Vec<ParkingPlace> {
    let mut places = Vec::new();
    each_area(tile, &mut |index, laid, frame| {
        if !laid.area.kind.has_bays() {
            return;
        }
        let (height_m, rise) = laid.plane();
        for bay in laid.bays(first_number(index), &has_room_in(tile, laid, frame, clear)) {
            // Most drive in forward, and some back in.
            let backs_in = SeededRng::new(u64::from(bay.number)).next_f64() < 0.2;
            let turn = if backs_in { -1.0 } else { 1.0 };
            let faces = (bay.inward.0 * turn, bay.inward.1 * turn);
            places.push(ParkingPlace {
                number: bay.number,
                point: point_at(frame, bay.at),
                base_m: (height_m + dot(rise, bay.at)) as f32,
                heading_rad: faces.0.atan2(faces.1),
                climb: dot(rise, faces),
                on_floor: laid.area.kind == PavedKind::CarDeck,
            });
        }
    });
    places
}

/// Whether a place is clear for an aircraft to stand: outdoors, and off the roads, the trees,
/// the taxiways and the helipads of its tile.
fn is_free_to_stand<'a>(
    tile: &'a BuiltTile,
    clear: &'a Clear,
    frame: &'a LocalFrame,
) -> impl Fn(Plan) -> bool + 'a {
    let local = |point: GeoPoint| {
        let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
        let at = frame.to_local(at.to_ecef());
        (at.x, -at.z)
    };
    let airfield = tile.areas.iter().filter(|a| a.kind.is_of_an_airfield());
    let edges: Vec<(Plan, Plan)> = airfield
        .flat_map(|area| {
            let corners: Vec<Plan> = area.outline.iter().map(|c| local(c.point)).collect();
            sides(&corners).collect::<Vec<_>>()
        })
        .collect();
    let pads = tile.standing.iter();
    let pads: Vec<Plan> = pads
        .filter(|thing| thing.kind == crate::fittings::FittingKind::Helipad)
        .map(|pad| local(pad.point))
        .collect();
    move |at: Plan| {
        let near = |place: &Plan| {
            hypot(place.0 - at.0, place.1 - at.1) < crate::pads::PAD_RADIUS_M + STAND_ROOM_M
        };
        clear.with_room(at, None, FROM_ROADS_M, FROM_TREES_M)
            && !pads.iter().any(near)
            && !edges
                .iter()
                .any(|(a, b)| within_of_stretch(at, *a, *b, OFF_TAXIWAYS_M - STAND_ROOM_M))
    }
}

/// The places on a tile's aprons where aircraft stand. Everybody who holds the tile comes to
/// the same ones, in the same order.
pub fn aircraft_stands(tile: &BuiltTile) -> Vec<AircraftStand> {
    let mut found = Vec::new();
    if !tile.areas.iter().any(|area| area.kind == PavedKind::Apron) {
        return found;
    }
    each_area(tile, &mut |_, laid, frame| {
        if laid.area.kind != PavedKind::Apron {
            return;
        }
        let clear = clear_of(tile, frame);
        let (height_m, rise) = laid.plane();
        for (at, faces) in laid.stands(&is_free_to_stand(tile, &clear, frame)) {
            found.push(AircraftStand {
                point: point_at(frame, at),
                base_m: (height_m + dot(rise, at)) as f32,
                heading_rad: faces.0.atan2(faces.1),
            });
        }
    });
    found
}

/// What a tile leaves clear, in the plan of its frame.
pub(crate) fn clear_of(tile: &BuiltTile, frame: &LocalFrame) -> Clear {
    Clear::new(tile, &|point: GeoPoint| {
        let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
        let at = frame.to_local(at.to_ecef());
        (at.x, -at.z)
    })
}

/// The paving of what a tile has of one kind, its car parks and aprons, its runways and
/// taxiways or its sports grounds, and what is painted on it.
pub fn paved_areas(tile: &BuiltTile, of: WayKind) -> Vec<PavedWay> {
    let mut paved = Vec::new();
    let mut clear: Option<Clear> = None;
    each_area(tile, &mut |index, laid, frame| {
        // What floats, and the floors of garages off the ground, lie along no ground.
        if laid.area.kind.is_afloat() || laid.area.kind == PavedKind::CarDeck {
            return;
        }
        let kind = if laid.area.kind.is_of_an_airfield() {
            WayKind::Airfield
        } else if laid.area.kind.is_a_ground() {
            WayKind::Ground
        } else {
            WayKind::CarPark
        };
        if kind != of {
            return;
        }
        let mut lay = |corners: [Plan; 4], color: [u8; 3], over_m: f64| {
            // Going round the way that a drive does, with the clock.
            let [d, c, b, a] = corners;
            let long_m = |a: Plan, b: Plan| hypot(b.0 - a.0, b.1 - a.1);
            paved.push(PavedWay {
                corners: [a, b, c, d].map(|corner| point_at(frame, corner)),
                long_m: long_m(b, c).max(long_m(a, d)),
                wide_m: long_m(a, b).max(long_m(d, c)),
                color,
                over_m,
                kind,
            });
        };
        if kind == WayKind::Ground {
            for (corners, color, over_m) in laid_on(laid) {
                lay(corners, color, over_m);
            }
            return;
        }
        let (color, over_m) = match laid.area.kind {
            PavedKind::CarPark => {
                let seed = laid.corners.first().map_or(0.0, |c| c.0 * 7.0 + c.1 * 13.0);
                let color = ASPHALTS[SeededRng::new(seed.abs() as u64).index(ASPHALTS.len())];
                (color, PAVING_OVER_M)
            }
            PavedKind::Taxiway => (ASPHALTS[2], TAXIWAY_OVER_M.0),
            PavedKind::Runway | PavedKind::RunwayEnd => (ASPHALTS[1], RUNWAY_OVER_M.0),
            PavedKind::Courtyard => (SLABS, PAVING_OVER_M),
            _ => (CONCRETE, PAVING_OVER_M),
        };
        for piece in laid.pieces() {
            lay(piece, color, over_m);
        }
        for mark in laid.marks() {
            if laid.area.kind == PavedKind::Taxiway {
                lay(mark, TAXI_YELLOW, TAXIWAY_OVER_M.1);
            } else {
                lay(mark, PAINT, RUNWAY_OVER_M.1);
            }
        }
        let is_bare = matches!(laid.area.kind, PavedKind::Forecourt | PavedKind::Courtyard);
        if kind == WayKind::Airfield || is_bare {
            return;
        }
        let clear = clear.get_or_insert_with(|| clear_of(tile, frame));
        if laid.area.kind == PavedKind::Apron {
            let [long_m, bar_m, line_m] = STAND_MARK_M;
            for (at, faces) in laid.stands(&is_free_to_stand(tile, clear, frame)) {
                let right = (faces.1, -faces.0);
                let mut mark = |ahead_m: (f64, f64), half_m: f64| {
                    let corner = |aside_m: f64, ahead_m: f64| {
                        (
                            at.0 + right.0 * aside_m + faces.0 * ahead_m,
                            at.1 + right.1 * aside_m + faces.1 * ahead_m,
                        )
                    };
                    let corners = [
                        corner(-half_m, ahead_m.0),
                        corner(half_m, ahead_m.0),
                        corner(half_m, ahead_m.1),
                        corner(-half_m, ahead_m.1),
                    ];
                    lay(corners, TAXI_YELLOW, PAINT_OVER_M);
                };
                let front_m = long_m * 0.5;
                mark((-front_m, front_m), line_m * 0.5);
                mark((front_m, front_m + line_m), bar_m * 0.5);
            }
            return;
        }
        for bay in laid.bays(first_number(index), &has_room_in(tile, laid, frame, clear)) {
            for corners in bay.lines() {
                lay(corners, PAINT, PAINT_OVER_M);
            }
        }
    });
    paved
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::lights::tests::street;
    use crate::mesh::piles_under;
    use crate::tile::RoadPoint;

    /// The street of the tests with a car park 60 m by 40 m north of it, on ground that
    /// rises a metre in fifty to the north.
    pub(crate) fn with_car_park(kind: PavedKind) -> BuiltTile {
        let mut tile = street();
        let corner = |(east_m, north_m): Plan| RoadPoint {
            point: GeoPoint::new(-118.4986 + east_m / 92_300.0, 34.0086 + north_m / 110_900.0),
            height_m: (13.0 + north_m * 0.02) as f32,
        };
        let outline = [(100.0, 20.0), (160.0, 20.0), (160.0, 60.0), (100.0, 60.0)];
        tile.areas = vec![PavedArea {
            kind,
            outline: outline.map(corner).to_vec(),
        }];
        tile
    }

    fn all_paved(tile: &BuiltTile) -> Vec<PavedWay> {
        let mut paved = paved_areas(tile, WayKind::CarPark);
        paved.extend(paved_areas(tile, WayKind::Airfield));
        paved
    }

    pub(crate) fn metres(point: GeoPoint) -> Plan {
        (
            (point.longitude_deg + 118.4986) * 92_300.0,
            (point.latitude_deg - 34.0086) * 110_900.0,
        )
    }

    pub(crate) fn places(tile: &BuiltTile) -> Vec<ParkingPlace> {
        let frame = LocalFrame::at(tile.id.bounds().center());
        let clear = Clear::new(tile, &|point: GeoPoint| {
            let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
            let at = frame.to_local(at.to_ecef());
            (at.x, -at.z)
        });
        bays_to_park_in(tile, &clear)
    }

    #[test]
    fn cars_park_between_the_piles_of_a_garage() {
        let mut tile = with_car_park(PavedKind::Garage);
        let open = places(&tile).len();
        let footprint: Vec<GeoPoint> = tile.areas[0].outline.iter().map(|c| c.point).collect();
        let floor = crate::Building {
            footprint,
            base_m: 23.0,
            height_m: 0.9,
            roof: Roof::Deck,
            roof_height_m: 3.4,
            wall_color: [200; 3],
            roof_color: [110; 3],
            purpose: crate::Purpose::Other,
            style: crate::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        };
        tile.buildings.push(floor.clone());
        let parked = places(&tile);
        assert!(
            !parked.is_empty() && parked.len() < open,
            "{}",
            parked.len()
        );
        let site = |point: GeoPoint| {
            let first = floor.footprint[0];
            let east_m = (point.longitude_deg - first.longitude_deg) * 92_300.0;
            (
                east_m,
                (point.latitude_deg - first.latitude_deg) * 110_900.0,
            )
        };
        let mut corners: Vec<Plan> = floor.footprint.iter().map(|c| site(*c)).collect();
        if signed_area_m2(&corners) < 0.0 {
            corners.reverse();
        }
        let piles = piles_under(&corners, 3.4).unwrap();
        assert!(piles.at.len() > 8 && piles.half_m < 0.25);
        for place in &parked {
            let at = site(place.point);
            for pile in &piles.at {
                assert!((pile.0 - at.0).hypot(pile.1 - at.1) > 1.2);
            }
        }
        // On open ground a roof leaves no room.
        tile.areas[0].kind = PavedKind::CarPark;
        assert_eq!(places(&tile).len(), 0);
    }

    #[test]
    fn a_car_park_has_rows_of_bays_at_right_angles_to_its_aisles() {
        let found = places(&with_car_park(PavedKind::CarPark));
        // Two aisles of 60 m with a row to each side, and 23 bays to a row.
        assert_eq!(found.len(), 4 * 23, "{found:?}");
        for place in &found {
            let (east_m, north_m) = metres(place.point);
            assert!((101.0..159.0).contains(&east_m) && (22.5..57.5).contains(&north_m));
            assert!(place.heading_rad.cos().abs() > 0.99, "{place:?}");
            let expected_m = 13.0 + north_m * 0.02;
            assert!((f64::from(place.base_m) - expected_m).abs() < 0.05);
            assert!((place.climb - 0.02 * place.heading_rad.cos().signum()).abs() < 2e-3);
        }
        let mut numbers: Vec<u32> = found.iter().map(|place| place.number).collect();
        numbers.dedup();
        assert_eq!(numbers.len(), found.len());
        assert!(numbers[0] >= FIRST_NUMBER);
    }

    #[test]
    fn a_lane_through_it_has_its_bays_beside_it_and_a_tree_takes_one_away() {
        let mut tile = with_car_park(PavedKind::CarPark);
        let whole = places(&tile).len();
        let mut lane = tile.roads[0].clone();
        lane.kind = RoadKind::Service;
        lane.width_m = 4.0;
        lane.points.truncate(2);
        for (point, north_m) in lane.points.iter_mut().zip([10.0, 58.0]) {
            point.point =
                GeoPoint::new(-118.4986 + 130.0 / 92_300.0, 34.0086 + north_m / 110_900.0);
        }
        tile.roads.push(lane);
        let found = places(&tile);
        // The rows now run north, and nobody stands on the lane.
        assert!(found.len() > whole / 2, "{}", found.len());
        for place in &found {
            assert!(place.heading_rad.sin().abs() > 0.99, "{place:?}");
            assert!((metres(place.point).0 - 130.0).abs() > 5.0, "{place:?}");
        }
        let mut tree = crate::tile::tests::sample().trees[0];
        tree.point = found[3].point;
        tile.trees.push(tree);
        assert!(places(&tile).len() < found.len());
    }

    #[test]
    fn the_paving_covers_it_once_and_an_apron_has_no_bays() {
        let tile = with_car_park(PavedKind::Apron);
        assert!(places(&tile).is_empty());
        let paved = all_paved(&tile);
        // With the clock, as drives go.
        let area_m2: f64 = paved
            .iter()
            .map(|way| ow_math::polygon::signed_area_m2(&way.corners.map(metres)))
            .sum();
        assert!((-2_700.0..-2_400.0).contains(&area_m2), "{area_m2}");
        let painted = all_paved(&with_car_park(PavedKind::CarPark));
        let lines = painted.iter().filter(|way| way.color == PAINT).count();
        // One line more than there are bays in each row.
        assert_eq!(lines, 4 * 24);
        assert!(lines > paved.len());
        let mut coarse = tile;
        coarse.id = coarse.id.parent().unwrap();
        assert!(all_paved(&coarse).is_empty());
        // A runway shows from afar.
        coarse.areas[0].kind = PavedKind::Runway;
        assert!(!all_paved(&coarse).is_empty());
    }

    #[test]
    fn a_runway_has_bars_at_its_end_and_a_taxiway_a_yellow_line() {
        // 60 m long from its first side to its last.
        let painted = |kind, paint: [u8; 3]| {
            let mut tile = with_car_park(kind);
            tile.areas[0].outline.rotate_left(1);
            let paved = all_paved(&tile);
            paved.into_iter().filter(|way| way.color == paint).count()
        };
        assert_eq!(painted(PavedKind::Runway, PAINT), 1);
        assert_eq!(painted(PavedKind::RunwayEnd, PAINT), 12);
        assert_eq!(painted(PavedKind::Taxiway, TAXI_YELLOW), 1);
        assert_eq!(painted(PavedKind::Apron, PAINT), 0);
    }

    #[test]
    fn a_runway_is_numbered_by_the_compass_from_the_side_it_is_landed_on() {
        let along = |true_deg: f64| true_deg.to_radians().sin_cos();
        // Santa Monica's, both ways, and one that is landed on due north.
        assert_eq!(runway_number(along(225.0)), 21);
        assert_eq!(runway_number(along(45.0)), 3);
        assert_eq!(runway_number(along(COMPASS_EAST_DEG)), 36);
        // A two and a one: five strokes and two, the two to the left.
        let marks = number_marks(along(225.0));
        assert_eq!(marks.len(), 7);
        assert_eq!(
            marks.iter().filter(|(_, left_m, _)| *left_m > 0.0).count(),
            5
        );
        for ((from_m, to_m), left_m, wide_m) in marks {
            assert!(from_m >= NUMBER_M[0] && to_m <= NUMBER_M[0] + NUMBER_M[1] + 0.01);
            assert!(from_m < to_m && left_m.abs() + wide_m * 0.5 < 8.0);
        }
    }

    #[test]
    fn aircraft_stand_in_rows_on_an_apron_clear_of_its_taxiway() {
        let mut tile = with_car_park(PavedKind::Apron);
        let stands = aircraft_stands(&tile);
        assert_eq!(stands.len(), 4, "{stands:?}");
        for stand in &stands {
            let (east_m, north_m) = metres(stand.point);
            assert!((106.0..154.0).contains(&east_m) && (26.0..54.0).contains(&north_m));
            assert!(stand.heading_rad.cos().abs() > 0.99);
        }
        assert_eq!(aircraft_stands(&with_car_park(PavedKind::CarPark)), []);
        // A taxiway along its east side takes the last one away.
        let mut taxiway = with_car_park(PavedKind::Taxiway).areas.remove(0);
        for corner in &mut taxiway.outline {
            corner.point.longitude_deg += 55.0 / 92_300.0;
        }
        tile.areas.push(taxiway);
        assert_eq!(aircraft_stands(&tile).len(), 3);
    }
}
