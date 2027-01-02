//! What lies along a street besides its surface: painted lines, a strip to
//! park on, and a pavement with its kerb.
//!
//! The map gives a road a line and a width. The rest is put where a street
//! of its kind would have it, and left out wherever another road crosses.

use crate::bike_lane::{GREEN, GREEN_M, bicycle, bicycles_at, bike_lane_m};
use crate::bridge::add_drawn_bridges;
use crate::car_park::add_deck_bays;
use crate::corners::{Corners, add_corners, corners};
use crate::holes::{add_holes, potholes_of};
use crate::lights::within_of_stretch;
use crate::mesh::{
    BALLAST_COLOR, BuiltMesh, ROAD_LIFT_M, linear, road_color, roads_mesh, variation,
};
use crate::rings::add_rings;
use crate::steps::add_flights;
use crate::tile::{BuiltTile, GeoPoint, PavedKind, Road, RoadKind, Roof};
use crate::turn_lanes::{LeftLane, Pocket, Ways, arrow, arrows_at, lanes_at};
use crate::verge::{add_pits, add_verge, verge_beside_m};
use crate::worn::{ROUND_COVER_M, covers_along, gutters, seed_of, worn};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::polygon::{holds_point, triangulate};
use ow_math::{DVec3, Vec3, hypot, length_2d};
use std::collections::BTreeMap;

/// The coarsest tile level whose streets are painted. In coarser tiles the
/// lines would be thinner than a pixel.
pub(crate) const PAINT_FROM_LEVEL: u8 = 15;
/// How high paint is drawn above the road's surface, in metres.
const PAINT_LIFT_M: f64 = 0.025;
/// The same of what has other paint on it.
const UNDER_PAINT_M: f64 = 0.012;
/// How far below the road's surface a pavement is drawn, in metres. Its
/// kerb stands out by its colour.
pub(crate) const PAVEMENT_DROP_M: f64 = 0.02;
/// How far below the road's surface the strip to park on is drawn, in
/// metres, so that a pavement that crosses its end covers it.
const PARKING_DROP_M: f64 = 0.04;
/// How far the strip to park on goes on under the road and the pavement beside it, which lie
/// higher, in metres. Seen from the side, the ground would otherwise show between them.
const GOES_UNDER_M: f64 = 0.8;
/// How far below the road's surface the paving at a corner is drawn, in metres: under all else,
/// so that what it goes on under hides it.
const CORNER_DROP_M: f64 = 0.065;
/// How far down the outer side of a pavement goes, in metres, so that none
/// floats where the ground falls away.
const SKIRT_M: f64 = 0.7;
/// The width of the strip to park on beside a residential street, in metres.
pub(crate) const PARKING_M: f64 = 2.1;
/// How wide the planted strip between the kerb and the pavement of a street with houses is, in
/// metres.
pub(crate) const VERGE_M: f64 = 1.3;
/// How wide the pavement beside that strip is, in metres.
const WALK_M: f64 = 1.5;
/// The width of a kerb, in metres.
pub(crate) const KERB_M: f64 = 0.16;
/// The width of a painted line, in metres.
const LINE_M: f64 = 0.13;
/// How far each of a pair of lines is from the middle of the pair, in
/// metres.
const PAIR_M: f64 = 0.15;
/// The length of a dash and of a dash with the gap after it, in metres.
const DASH_M: (f64, f64) = (3.0, 9.0);
/// How far a line along the edge of a one-way road is from it, in metres.
const EDGE_LINE_M: f64 = 0.4;
/// How far lines stop before the edge of a road that crosses, in metres.
const LINE_STOPS_M: f64 = 2.5;
/// Roads further apart than this in height do not meet, in metres.
const OVER_OR_UNDER_M: f64 = 2.5;
/// How often along a road it is asked whether anything is in the way, in
/// metres.
const STEP_M: f64 = 1.0;
/// How many times a step is halved to find where one road goes under another.
const HALVINGS: u32 = 5;
/// How far within the edge of a greater road a lesser one goes on, in metres.
const INTO_GREATER_M: f64 = 0.3;
/// The shortest stretch of anything that is drawn, in metres.
const SHORTEST_M: f64 = 0.8;
/// The shortest corner of a street that is paved, in metres.
const CORNER_FROM_M: f64 = 0.05;
/// The steps in which its end is looked for, in metres.
const FINE_STEP_M: f64 = 0.2;
/// The side of a square of the plan that lists what is in it, in metres.
const SQUARE_M: f64 = 24.0;
/// How far covers, drains and filled trenches keep from the edge of every other road, in
/// metres.
const WORN_CLEAR_M: f64 = 2.0;
/// The thickness of a stop line, in metres.
const STOP_LINE_M: f64 = 0.35;
/// The length of a dash and of a dash with its gap of the line beside a lane for bicycles where
/// cars may come over it, in metres.
const SHORT_DASH_M: (f64, f64) = (0.6, 1.8);
/// How wide a triangle is that is painted where cars give way, how long, and how far it is from
/// the next, in metres.
const TOOTH_M: (f64, f64, f64) = (0.45, 0.65, 0.3);
/// How far before the stop line the bars of a crossing begin and end, in
/// metres.
const BARS_M: (f64, f64) = (0.6, 2.4);
/// The width of a bar of a crossing, and of a bar with the gap after it, in
/// metres.
const BAR_M: (f64, f64) = (0.45, 1.0);
/// The narrowest road whose cars go both ways, in metres.
const TWO_WAY_FROM_M: f64 = 5.0;
/// How far the middle of each rail is from the middle of a track, and how
/// wide a rail is, in metres.
const RAIL_M: (f64, f64) = (0.7525, 0.075);
/// How far a sleeper reaches from the middle of a track, in metres.
const SLEEPER_HALF_M: f64 = 1.25;
/// The width of a sleeper, and of a sleeper with the gap after it, in
/// metres.
const SLEEPERS_M: (f64, f64) = (0.26, 0.76);
/// How far the bed of a track is below a road that crosses it, and how far it
/// goes on under the edge of one, in metres.
const BED_UNDER_M: (f64, f64) = (0.03, 1.0);
/// How far the top of a rail is above the bed of the track, in metres.
const RAIL_TOP_M: f64 = 0.05;
/// What a strip has for the distance it keeps from other roads when it goes
/// on across them, in metres.
const ACROSS_ROADS_M: f64 = f64::NEG_INFINITY;
/// Steel that is run on, as sRGB.
const RAIL_COLOR: [u8; 3] = [176, 178, 182];
/// Concrete sleepers in ballast, as sRGB.
const SLEEPER_COLOR: [u8; 3] = [136, 130, 122];
/// Trodden earth and old concrete, as sRGB.
pub(crate) const PATH_COLOR: [u8; 3] = [160, 153, 140];
/// Concrete, as sRGB.
pub(crate) const PAVEMENT_COLOR: [u8; 3] = [158, 155, 148];
/// The edge of the concrete, as sRGB.
pub(crate) const KERB_COLOR: [u8; 3] = [188, 186, 180];
/// The strip to park on, as sRGB.
const PARKING_COLOR: [u8; 3] = [111, 111, 112];
/// Paint between lanes that go the same way, as sRGB.
const WHITE: [u8; 3] = [226, 226, 220];
/// Paint between lanes that go opposite ways, as sRGB.
const YELLOW: [u8; 3] = [214, 170, 56];

/// The end of a road where cars stop for a junction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoadMark {
    /// The road's number in its tile.
    pub road: usize,
    /// Whether it is the road's last point that is at the junction.
    pub at_end: bool,
    /// How far from that point the cars stop, in metres.
    pub back_m: f64,
    /// Whether there are bars for people to cross on, between the stop line
    /// and the road across.
    pub crossing: bool,
    /// Whether cars only give way there, as before a roundabout: a row of triangles is painted
    /// instead of a line, and the sign is another one.
    pub gives_way: bool,
    /// Which ways cars may go on from there, where arrows say so.
    pub ways: Ways,
    /// From where they turn left.
    pub left: LeftLane,
}

/// What a strip along a road keeps off beside every other road.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeepsOff {
    /// Ways for cars alone: footpaths and other tracks beside a railway do not stop it.
    Cars,
    /// The road alone.
    Road,
    /// The strip to park on as well. What is laid along one of two streets that slope apart
    /// would stand out of that of the other.
    Parking,
    /// Its pavement too.
    Pavement,
}

/// A strip along a road, by its two edges: metres to the left of the
/// road's line, the second further left than the first.
#[derive(Clone, Copy)]
pub(crate) struct Strip {
    pub(crate) from_m: f64,
    pub(crate) to_m: f64,
    /// Metres above the road's surface.
    pub(crate) lift_m: f64,
    pub(crate) color: [u8; 3],
    /// The length of a dash and of a dash with its gap, in metres.
    pub(crate) dashes: Option<(f64, f64)>,
    /// How far it keeps from the edge of every other road, in metres.
    pub(crate) clear_m: f64,
    /// What beside other roads it keeps off as well.
    pub(crate) keeps_off: KeepsOff,
    /// Whether its outer side is drawn down to the ground.
    pub(crate) skirt: bool,
    /// Whether it is laid of slabs, one after another along it.
    pub(crate) slabs: bool,
    /// Whether there is none of it along a median, which is planted from kerb to kerb.
    pub(crate) off_medians: bool,
}

impl Strip {
    fn line(at_m: f64, color: [u8; 3], dashes: Option<(f64, f64)>) -> Self {
        Self {
            from_m: at_m - LINE_M * 0.5,
            to_m: at_m + LINE_M * 0.5,
            lift_m: PAINT_LIFT_M,
            color,
            dashes,
            clear_m: LINE_STOPS_M,
            keeps_off: KeepsOff::Road,
            skirt: false,
            slabs: false,
            off_medians: false,
        }
    }

    pub(crate) fn slab(from_m: f64, to_m: f64, drop_m: f64, color: [u8; 3]) -> Self {
        Self {
            from_m,
            to_m,
            lift_m: -drop_m,
            color,
            dashes: None,
            clear_m: 0.0,
            keeps_off: KeepsOff::Road,
            skirt: false,
            slabs: false,
            off_medians: false,
        }
    }

    /// Whether it is one of the lines between those who go one way and those who go the other.
    fn is_down_the_middle(&self) -> bool {
        self.color == YELLOW && (self.from_m + self.to_m).abs() < PAIR_M * 4.0
    }

    /// The same strip on the other side of the road.
    pub(crate) fn across(self) -> Self {
        Self {
            from_m: -self.from_m,
            to_m: -self.to_m,
            ..self
        }
    }
}

/// How wide the pavement of a kind of road is, with the planted strip along it, and how far from the road's
/// edge it begins, in metres. `None` for a road without one.
pub(crate) fn pavement(kind: RoadKind) -> Option<(f64, f64)> {
    match kind {
        RoadKind::Major => Some((2.6, 0.0)),
        RoadKind::Minor => Some((2.2, 0.0)),
        RoadKind::Residential => Some((KERB_M + VERGE_M + WALK_M, PARKING_M)),
        RoadKind::Motorway
        | RoadKind::Service
        | RoadKind::Path
        | RoadKind::Rail
        | RoadKind::Runway => None,
    }
}

/// How high over the ground what is laid along a road is drawn, in metres, at a place so many
/// metres from its middle: its surface, the strip to park on or the pavement. `None` beyond
/// those. What stands there on the ground itself is drawn as much higher.
pub fn laid_over_m(road: &Road, from_middle_m: f64) -> Option<f64> {
    let half_m = f64::from(road.width_m) * 0.5;
    if from_middle_m <= half_m {
        return Some(if road.kind == RoadKind::Rail {
            ROAD_LIFT_M - BED_UNDER_M.0
        } else {
            ROAD_LIFT_M
        });
    }
    let (wide_m, begins_m) = pavement(road.kind)?;
    let beside_m = from_middle_m - half_m;
    if beside_m < begins_m {
        Some(ROAD_LIFT_M - PARKING_DROP_M)
    } else {
        (beside_m <= begins_m + wide_m).then_some(ROAD_LIFT_M - PAVEMENT_DROP_M)
    }
}

/// Everything along a road of a kind, `half_m` metres from its line to its
/// edge, with `lanes` lanes for each way.
fn strips(kind: RoadKind, half_m: f64, lanes: usize, one_way: bool) -> Vec<Strip> {
    let mut strips = Vec::new();
    match kind {
        RoadKind::Motorway | RoadKind::Major | RoadKind::Minor if one_way => {
            strips.push(Strip::line(half_m - EDGE_LINE_M, YELLOW, None));
            strips.push(Strip::line(EDGE_LINE_M - half_m, WHITE, None));
            for lane in 1..lanes {
                let at_m = half_m * (2.0 * lane as f64 / lanes as f64 - 1.0);
                strips.push(Strip::line(at_m, WHITE, Some(DASH_M)));
            }
        }
        RoadKind::Major | RoadKind::Minor => {
            if kind == RoadKind::Major {
                strips.push(Strip::line(PAIR_M, YELLOW, None));
                strips.push(Strip::line(-PAIR_M, YELLOW, None));
            } else {
                strips.push(Strip::line(0.0, YELLOW, Some(DASH_M)));
            }
            for lane in 1..lanes {
                let at_m = half_m * lane as f64 / lanes as f64;
                let line = Strip::line(at_m, WHITE, Some(DASH_M));
                strips.extend([line, line.across()]);
            }
        }
        // A footpath stops at a pavement, which is walked on from there, and
        // does not lie across a road.
        RoadKind::Path => strips.push(Strip {
            keeps_off: KeepsOff::Pavement,
            slabs: (PAVED_PATH_M.0..PAVED_PATH_M.1).contains(&(half_m * 2.0)),
            ..Strip::slab(-half_m, half_m, 0.0, PATH_COLOR)
        }),
        // The bed and the sleepers stop at a road that crosses and the rails
        // lie in it.
        RoadKind::Rail => {
            strips.push(Strip {
                clear_m: -BED_UNDER_M.1,
                keeps_off: KeepsOff::Cars,
                ..Strip::slab(-half_m, half_m, BED_UNDER_M.0, BALLAST_COLOR)
            });
            strips.push(Strip {
                dashes: Some(SLEEPERS_M),
                keeps_off: KeepsOff::Cars,
                ..Strip::slab(
                    -SLEEPER_HALF_M,
                    SLEEPER_HALF_M,
                    -PAINT_LIFT_M,
                    SLEEPER_COLOR,
                )
            });
            let rail = Strip {
                clear_m: ACROSS_ROADS_M,
                ..Strip::slab(
                    RAIL_M.0 - RAIL_M.1 * 0.5,
                    RAIL_M.0 + RAIL_M.1 * 0.5,
                    -RAIL_TOP_M,
                    RAIL_COLOR,
                )
            };
            strips.extend([rail, rail.across()]);
        }
        RoadKind::Motorway | RoadKind::Residential | RoadKind::Service | RoadKind::Runway => {}
    }
    if let Some((wide_m, begins_m)) = pavement(kind) {
        let inner_m = half_m + begins_m;
        // The planted strip is laid apart.
        let walked_m = verge_beside_m(kind).map_or(inner_m + KERB_M, |(_, to_m)| half_m + to_m);
        let mut beside = vec![
            Strip {
                keeps_off: KeepsOff::Parking,
                ..Strip::slab(inner_m, inner_m + KERB_M, PAVEMENT_DROP_M, KERB_COLOR)
            },
            Strip {
                keeps_off: KeepsOff::Parking,
                skirt: true,
                slabs: true,
                off_medians: true,
                ..Strip::slab(walked_m, inner_m + wide_m, PAVEMENT_DROP_M, PAVEMENT_COLOR)
            },
        ];
        if begins_m > 0.0 {
            beside.push(Strip::slab(
                half_m - GOES_UNDER_M,
                inner_m + GOES_UNDER_M,
                PARKING_DROP_M,
                PARKING_COLOR,
            ));
        }
        for strip in beside {
            strips.extend([strip, strip.across()]);
        }
        strips.extend(gutters(kind, half_m, inner_m));
    }
    strips
}

/// A place on the plan of a tile, in metres east and north of its middle.
pub(crate) type Plan = (f64, f64);

/// A straight stretch of road.
pub(crate) struct Stretch {
    /// The number of its road, and what that gives way to.
    road: usize,
    rank: Option<u8>,
    pub(crate) from: Plan,
    pub(crate) to: Plan,
    /// Half its width, in metres.
    half_m: f64,
    /// How far beyond its edge the strip to park on ends, in metres, or none.
    parking_m: f64,
    /// How far beyond its edge the pavement ends, in metres, or none.
    beside_m: f64,
    height_m: f64,
    /// How high it is at its two ends.
    heights_m: (f64, f64),
    /// How much it rises to its left there, as metres up for each metre across.
    leans: (f64, f64),
}

impl Stretch {
    /// How high its surface is at a place on it or beside it.
    pub(crate) fn surface_m(&self, at: Plan) -> f64 {
        let along = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        let long_m = hypot(along.0, along.1).max(1e-6);
        let off = (at.0 - self.from.0, at.1 - self.from.1);
        let share = (off.0 * along.0 + off.1 * along.1) / (long_m * long_m);
        let left_m = (off.1 * along.0 - off.0 * along.1) / long_m;
        let mix = |(one, other): (f64, f64)| one + (other - one) * share.clamp(0.0, 1.0);
        mix(self.heights_m) + mix(self.leans) * left_m
    }

    fn is_near(&self, at: Plan, clear_m: f64) -> bool {
        within_of_stretch(at, self.from, self.to, self.half_m + clear_m)
    }
}

/// What is in the way of a strip, by the squares of the plan it touches.
#[derive(Default)]
pub(crate) struct InTheWay {
    roads: BTreeMap<(i64, i64), Vec<Stretch>>,
    /// The numbers of buildings.
    buildings: BTreeMap<(i64, i64), Vec<usize>>,
    /// The outlines, each with the height its building begins at, in metres.
    outlines: Vec<(Footing, f64)>,
    /// The grass between the two halves of wide streets.
    medians: Vec<Footing>,
}

/// The outline of a building on the plan.
pub(crate) struct Footing {
    corners: Vec<Plan>,
    /// The least and the greatest of the corners, east and north.
    least: Plan,
    greatest: Plan,
}

impl Footing {
    pub(crate) fn new(corners: Vec<Plan>) -> Self {
        let (least, greatest) = box_around(&corners);
        Self {
            corners,
            least,
            greatest,
        }
    }

    pub(crate) fn holds(&self, at: Plan) -> bool {
        (self.least.0..=self.greatest.0).contains(&at.0)
            && (self.least.1..=self.greatest.1).contains(&at.1)
            && holds_point(&self.corners, at)
    }
}

/// The least and the greatest of some places, east and north.
fn box_around(places: &[Plan]) -> (Plan, Plan) {
    let start = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    places.iter().fold(start, |(least, greatest), at| {
        (
            (least.0.min(at.0), least.1.min(at.1)),
            (greatest.0.max(at.0), greatest.1.max(at.1)),
        )
    })
}

/// The square of the plan that a place is in.
pub(crate) fn square(at: Plan) -> (i64, i64) {
    (
        (at.0 / SQUARE_M).floor() as i64,
        (at.1 / SQUARE_M).floor() as i64,
    )
}

/// The squares that the box around some places touches, `room_m` metres
/// larger on every side.
pub(crate) fn squares(places: &[Plan], room_m: f64) -> impl Iterator<Item = (i64, i64)> + use<> {
    let (least, greatest) = box_around(places);
    let first = square((least.0 - room_m, least.1 - room_m));
    let last = square((greatest.0 + room_m, greatest.1 + room_m));
    (first.0..=last.0).flat_map(move |east| (first.1..=last.1).map(move |north| (east, north)))
}

impl InTheWay {
    pub(crate) fn new(
        tile: &BuiltTile,
        lines: &[Vec<Plan>],
        local: &dyn Fn(GeoPoint) -> Plan,
    ) -> Self {
        let mut found = Self::default();
        for (number, (road, line)) in tile.roads.iter().zip(lines).enumerate() {
            if road.kind == RoadKind::Path {
                continue;
            }
            let half_m = f64::from(road.width_m) * 0.5;
            let (wide_m, parking_m) = pavement(road.kind).unwrap_or_default();
            let beside_m = wide_m + parking_m;
            let lean = |point: usize| f64::from(road.leans.get(point).copied().unwrap_or(0.0));
            let stretches = line.windows(2).zip(road.points.windows(2));
            for (index, (pair, points)) in stretches.enumerate() {
                let ([a, b], [from, to]) = (pair, points) else {
                    continue;
                };
                let height_m = f64::from(from.height_m + to.height_m) * 0.5;
                for square in squares(pair, half_m + LINE_STOPS_M.max(beside_m)) {
                    let here = found.roads.entry(square).or_default();
                    here.push(Stretch {
                        road: number,
                        rank: rank(road.kind),
                        from: *a,
                        to: *b,
                        half_m,
                        parking_m,
                        beside_m,
                        height_m,
                        heights_m: (f64::from(from.height_m), f64::from(to.height_m)),
                        leans: (lean(index), lean(index + 1)),
                    });
                }
            }
        }
        for building in &tile.buildings {
            let outline: Vec<Plan> = building.footprint.iter().map(|p| local(*p)).collect();
            if outline.is_empty() {
                continue;
            }
            for square in squares(&outline, 0.0) {
                let here = found.buildings.entry(square).or_default();
                here.push(found.outlines.len());
            }
            found
                .outlines
                .push((Footing::new(outline), f64::from(building.base_m)));
        }
        let medians = tile.areas.iter();
        let medians = medians.filter(|area| area.kind == PavedKind::Median);
        found.medians.extend(medians.map(|area| {
            Footing::new(
                area.outline
                    .iter()
                    .map(|corner| local(corner.point))
                    .collect(),
            )
        }));
        found
    }

    /// Whether a place beside or on the road `own`, `height_m` metres high,
    /// is outdoors and at least `clear_m` metres from the edge of every
    /// other road that is not above or below it.
    pub(crate) fn clear(&self, at: (Plan, f64), own: usize, clear_m: f64) -> bool {
        self.clear_of(at, own, &|_| clear_m)
    }

    /// The same with the distance to keep given for each road.
    fn clear_of(
        &self,
        (at, height_m): (Plan, f64),
        own: usize,
        clear_m: &dyn Fn(&Stretch) -> f64,
    ) -> bool {
        let here = square(at);
        let crossed = self.roads.get(&here).is_some_and(|roads| {
            roads.iter().any(|other| {
                other.road != own
                    && (other.height_m - height_m).abs() < OVER_OR_UNDER_M
                    && other.is_near(at, clear_m(other))
            })
        });
        !crossed && !self.is_built_on(at, height_m)
    }

    /// Whether a place is on the grass in the middle of a wide street.
    fn is_on_median(&self, at: Plan) -> bool {
        self.medians.iter().any(|median| median.holds(at))
    }

    /// The stretch of road whose pavement a place is in, wholly within `room_m` metres round
    /// it. Only for a road that has its pavement right beside it.
    pub(crate) fn pavement_under(
        &self,
        tile: &BuiltTile,
        at: Plan,
        room_m: f64,
    ) -> Option<&Stretch> {
        let near = self.roads.get(&square(at))?;
        let is_paved = |stretch: &&Stretch| {
            let is_larger = tile
                .roads
                .get(stretch.road)
                .is_some_and(|road| matches!(road.kind, RoadKind::Major | RoadKind::Minor));
            is_larger
                && !stretch.is_near(at, room_m + KERB_M)
                && stretch.is_near(at, stretch.beside_m - room_m)
        };
        let stretch = near.iter().find(is_paved)?;
        let alone = !near.iter().any(|other| other.is_near(at, room_m));
        (alone && !self.is_on_median(at)).then_some(stretch)
    }

    /// Whether a place is within a building, or under one.
    pub(crate) fn is_indoors(&self, at: Plan) -> bool {
        self.is_built_on(at, f64::INFINITY)
    }

    /// Whether a building stands on a place so many metres high. One that begins well over it,
    /// such as the roof of a platform, does not.
    fn is_built_on(&self, at: Plan, height_m: f64) -> bool {
        self.buildings.get(&square(at)).is_some_and(|numbers| {
            numbers
                .iter()
                .filter_map(|number| self.outlines.get(*number))
                .any(|(outline, base_m)| *base_m < height_m + OVER_OR_UNDER_M && outline.holds(at))
        })
    }
}

impl InTheWay {
    /// Whether a place on a road, and so many metres high, is on one of a kind it gives way
    /// to.
    fn is_on_greater(&self, (at, height_m): (Plan, f64), own_rank: u8) -> bool {
        self.roads.get(&square(at)).is_some_and(|roads| {
            roads.iter().any(|other| {
                other.rank.is_some_and(|rank| rank < own_rank)
                    && (other.height_m - height_m).abs() < OVER_OR_UNDER_M
                    && other.is_near(at, -INTO_GREATER_M)
            })
        })
    }

    /// Whether a place is at least `clear_m` metres from the edge of every
    /// road but `own`, however high.
    pub(crate) fn clear_below(&self, at: Plan, own: usize, clear_m: f64) -> bool {
        !self.roads.get(&square(at)).is_some_and(|roads| {
            roads
                .iter()
                .any(|other| other.road != own && other.is_near(at, clear_m))
        })
    }
}

/// A road laid out on the plan: at each of its points, how far along it is,
/// where it is, which way is left there, and how high the surface is.
pub(crate) struct Laid {
    pub(crate) points: Vec<LaidPoint>,
    /// How far along it each point of the road is, in metres.
    alongs: Vec<f64>,
}

#[derive(Clone, Copy)]
pub(crate) struct LaidPoint {
    pub(crate) along_m: f64,
    pub(crate) at: Plan,
    /// One metre to the left of the road, longer at a bend so that a strip
    /// keeps its width.
    pub(crate) left: Plan,
    pub(crate) height_m: f64,
    /// How much the surface rises to the left, as metres up for each metre across.
    pub(crate) lean: f64,
    /// How much it falls from its middle to its edges besides, in the same way, and how far
    /// those are from the middle, in metres.
    pub(crate) crown: f64,
    pub(crate) half_m: f64,
}

impl LaidPoint {
    /// A place so many metres to the left, and how high the surface is there.
    pub(crate) fn beside(&self, left_m: f64) -> (Plan, f64) {
        let at = (
            self.at.0 + self.left.0 * left_m,
            self.at.1 + self.left.1 * left_m,
        );
        let crown_m = self.crown * (self.half_m - left_m.abs()).max(0.0);
        (at, self.height_m + self.lean * left_m + crown_m)
    }
}

/// The sharpest a strip is widened at a bend, as a multiple of its width.
const SHARPEST: f64 = 2.5;

impl Laid {
    pub(crate) fn new(road: &Road, line: &[Plan]) -> Self {
        let mut alongs = Vec::with_capacity(line.len());
        let mut points: Vec<LaidPoint> = Vec::with_capacity(line.len());
        for (index, (at, point)) in line.iter().zip(&road.points).enumerate() {
            let along_m = match points.last() {
                Some(last) => {
                    let step_m = hypot(at.0 - last.at.0, at.1 - last.at.1);
                    if step_m < 1e-3 {
                        alongs.push(last.along_m);
                        continue;
                    }
                    last.along_m + step_m
                }
                None => 0.0,
            };
            alongs.push(along_m);
            points.push(LaidPoint {
                along_m,
                at: *at,
                left: (0.0, 0.0),
                height_m: f64::from(point.height_m),
                lean: f64::from(road.leans.get(index).copied().unwrap_or(0.0)),
                crown: f64::from(road.crowns.get(index).copied().unwrap_or(0.0)),
                half_m: f64::from(road.width_m) * 0.5,
            });
        }
        let ways: Vec<Plan> = points
            .windows(2)
            .filter_map(|pair| {
                let [a, b] = pair else { return None };
                let length_m = b.along_m - a.along_m;
                Some(((b.at.0 - a.at.0) / length_m, (b.at.1 - a.at.1) / length_m))
            })
            .collect();
        for (index, point) in points.iter_mut().enumerate() {
            let after = ways.get(index).or(ways.last());
            let before = index.checked_sub(1).and_then(|i| ways.get(i)).or(after);
            let (Some(a), Some(b)) = (before, after) else {
                continue;
            };
            let sum = (a.0 + b.0, a.1 + b.1);
            let length = hypot(sum.0, sum.1);
            let (way, widen) = if length < 1e-6 {
                (*b, 1.0)
            } else {
                let way = (sum.0 / length, sum.1 / length);
                (way, 1.0 / (way.0 * b.0 + way.1 * b.1).max(1.0 / SHARPEST))
            };
            point.left = (-way.1 * widen, way.0 * widen);
        }
        Self { points, alongs }
    }

    /// How far along the road one of its points is, in metres.
    pub(crate) fn along_m(&self, point: usize) -> Option<f64> {
        self.alongs.get(point).copied()
    }

    pub(crate) fn length_m(&self) -> f64 {
        self.points.last().map_or(0.0, |last| last.along_m)
    }

    /// The road a way along it, between its points if need be.
    pub(crate) fn at(&self, along_m: f64) -> Option<LaidPoint> {
        let next = self
            .points
            .partition_point(|point| point.along_m <= along_m)
            .clamp(1, self.points.len().max(2) - 1);
        let (a, b) = (self.points.get(next - 1)?, self.points.get(next)?);
        let share = ((along_m - a.along_m) / (b.along_m - a.along_m)).clamp(0.0, 1.0);
        let mix = |one: f64, other: f64| one + (other - one) * share;
        Some(LaidPoint {
            along_m,
            at: (mix(a.at.0, b.at.0), mix(a.at.1, b.at.1)),
            left: (mix(a.left.0, b.left.0), mix(a.left.1, b.left.1)),
            height_m: mix(a.height_m, b.height_m),
            lean: mix(a.lean, b.lean),
            crown: mix(a.crown, b.crown),
            half_m: a.half_m,
        })
    }

    /// Whether it is higher in its middle than the plane through its edges.
    fn is_crowned(&self) -> bool {
        self.points.iter().any(|point| point.crown > 0.0)
    }

    /// The middle of a strip a way along the road, and how high the surface is there.
    pub(crate) fn beside(&self, strip: &Strip, along_m: f64) -> Option<(Plan, f64)> {
        let out_m = (strip.from_m + strip.to_m) * 0.5;
        Some(self.at(along_m)?.beside(out_m))
    }

    /// The stretches of a road that are not wholly within one it gives way to, from one place
    /// along it to another in metres.
    fn not_under_greater(&self, half_m: f64, own_rank: u8, way: &InTheWay) -> Vec<(f64, f64)> {
        let length_m = self.length_m();
        let steps = (length_m / STEP_M).ceil().max(1.0) as u32;
        let along = |step: u32| length_m * f64::from(step) / f64::from(steps);
        let is_under = |along_m: f64| {
            self.at(along_m).is_some_and(|point| {
                [half_m, 0.0, -half_m].iter().all(|out_m| {
                    let at = (
                        point.at.0 + point.left.0 * out_m,
                        point.at.1 + point.left.1 * out_m,
                    );
                    way.is_on_greater((at, point.height_m), own_rank)
                })
            })
        };
        // Where it comes to be under the other between a place where it is not and one where
        // it is, to a few centimetres.
        let edge = |mut clear_m: f64, mut under_m: f64| {
            for _ in 0..HALVINGS {
                let middle_m = (clear_m + under_m) * 0.5;
                if is_under(middle_m) {
                    under_m = middle_m;
                } else {
                    clear_m = middle_m;
                }
            }
            under_m
        };
        let mut found: Vec<(f64, f64)> = Vec::new();
        let mut was_under = is_under(0.0);
        for step in 1..=steps {
            let (from_m, to_m) = (along(step - 1), along(step));
            let under = is_under(to_m);
            let piece = match (was_under, under) {
                (true, true) => None,
                (true, false) => Some((edge(to_m, from_m), to_m)),
                (false, true) => Some((from_m, edge(from_m, to_m))),
                (false, false) => Some((from_m, to_m)),
            };
            if let Some((from_m, to_m)) = piece {
                match found.last_mut() {
                    Some((_, last_m)) if *last_m >= from_m => *last_m = to_m,
                    _ => found.push((from_m, to_m)),
                }
            }
            was_under = under;
        }
        found
    }

    /// The stretches of the road, from and to in metres along it, where a
    /// strip has nothing in its way.
    pub(crate) fn clear_stretches(
        &self,
        strip: &Strip,
        own: usize,
        way: &InTheWay,
    ) -> Vec<(f64, f64)> {
        self.stretches_where(strip, &|places, height_m| {
            if strip.off_medians && places.iter().any(|at| way.is_on_median(*at)) {
                return false;
            }
            places.iter().all(|at| {
                way.clear_of((*at, height_m), own, &|other| match strip.keeps_off {
                    KeepsOff::Cars if other.rank.is_none() => ACROSS_ROADS_M,
                    KeepsOff::Cars | KeepsOff::Road => strip.clear_m,
                    KeepsOff::Parking => strip.clear_m.max(other.parking_m),
                    KeepsOff::Pavement => strip.clear_m.max(other.beside_m),
                })
            })
        })
    }

    /// The stretches between those of `clear` where a strip is partly in another road and
    /// partly beside it: the corners of streets that do not cross squarely.
    fn corner_stretches(
        &self,
        strip: &Strip,
        clear: &[(f64, f64)],
        own: usize,
        way: &InTheWay,
    ) -> Vec<(f64, f64)> {
        let is_partly = |places: &[Plan; 3], height_m: f64| {
            places.iter().any(|at| way.clear((*at, height_m), own, 0.0))
                && !places.iter().any(|at| way.is_built_on(*at, height_m))
        };
        // On from there in finer steps to where it is all in the other road.
        let on = |mut along_m: f64, sign: f64| {
            for _ in 0..(STEP_M / FINE_STEP_M) as u32 {
                let next_m = along_m + sign * FINE_STEP_M;
                let goes_on = (0.0..=self.length_m()).contains(&next_m)
                    && self
                        .places_of(strip, next_m)
                        .is_some_and(|(places, height_m)| is_partly(&places, height_m));
                if !goes_on {
                    break;
                }
                along_m = next_m;
            }
            along_m
        };
        let mut found = Vec::new();
        for (from_m, to_m) in self.stretches_where(strip, &is_partly) {
            let mut begins_m = on(from_m, -1.0);
            for (clear_from_m, clear_to_m) in clear {
                if *clear_to_m > from_m && *clear_from_m < to_m {
                    found.push((begins_m, *clear_from_m));
                    begins_m = *clear_to_m;
                }
            }
            found.push((begins_m, on(to_m, 1.0)));
        }
        found.retain(|(from_m, to_m)| to_m - from_m > CORNER_FROM_M);
        found
    }

    /// The places of the two edges and the middle of a strip a way along the road, and how
    /// high the road is there.
    fn places_of(&self, strip: &Strip, along_m: f64) -> Option<([Plan; 3], f64)> {
        let point = self.at(along_m)?;
        let middle_m = (strip.from_m + strip.to_m) * 0.5;
        let places = [strip.from_m, middle_m, strip.to_m].map(|out_m| {
            (
                point.at.0 + point.left.0 * out_m,
                point.at.1 + point.left.1 * out_m,
            )
        });
        Some((places, point.height_m))
    }

    /// The stretches of the road where a strip is as `holds` says, which is asked with the
    /// places of its two edges and its middle, and how high the road is there.
    fn stretches_where(
        &self,
        strip: &Strip,
        holds: &dyn Fn(&[Plan; 3], f64) -> bool,
    ) -> Vec<(f64, f64)> {
        let length_m = self.length_m();
        let steps = (length_m / STEP_M).ceil().max(1.0);
        let mut stretches = Vec::new();
        let mut began: Option<f64> = None;
        let mut step = 0.0;
        while step <= steps {
            let along_m = length_m * step / steps;
            let clear = self
                .places_of(strip, along_m)
                .is_some_and(|(places, height_m)| holds(&places, height_m));
            match (clear, began) {
                (true, None) => began = Some(along_m),
                (false, Some(from_m)) => {
                    stretches.push((from_m, along_m - length_m / steps));
                    began = None;
                }
                _ => {}
            }
            step += 1.0;
        }
        if let Some(from_m) = began {
            stretches.push((from_m, length_m));
        }
        stretches.retain(|(from_m, to_m)| to_m - from_m >= SHORTEST_M);
        stretches
    }
}

/// Which road for cars is laid whole where two cross: the one with the lesser number. `None`
/// for what is not one.
pub(crate) fn rank(kind: RoadKind) -> Option<u8> {
    match kind {
        RoadKind::Motorway | RoadKind::Runway => Some(0),
        RoadKind::Major => Some(1),
        RoadKind::Minor => Some(2),
        RoadKind::Residential => Some(3),
        RoadKind::Service => Some(4),
        RoadKind::Path | RoadKind::Rail => None,
    }
}

/// The dashes of a line that fall in a stretch, counted from the start of
/// the road.
fn dashes_in(stretch: (f64, f64), dash: (f64, f64)) -> Vec<(f64, f64)> {
    let mut dashes = Vec::new();
    let mut from_m = (stretch.0 / dash.1).floor() * dash.1;
    while from_m < stretch.1 {
        let cut = (from_m.max(stretch.0), (from_m + dash.0).min(stretch.1));
        if cut.1 - cut.0 >= SHORTEST_M.min(dash.0 * 0.9) {
            dashes.push(cut);
        }
        from_m += dash.1;
    }
    dashes
}

/// Where the first texture coordinate of a pavement starts from, far beyond
/// where that of anything else in a tile's streets can be, and near enough that a 32-bit
/// number still tells millimetres apart at twice it.
pub const PAVED_FROM_U: f32 = 4_000.0;
/// How much less than how far east of its tile's middle a place on asphalt is its first texture
/// coordinate is, in metres: more than half of the width of a tile with pavements.
pub const ASPHALT_TO_U: f32 = 2_000.0;
/// From how wide to how wide a footpath is laid of slabs, in metres: the strips that streets
/// for people on foot are made of. Other paths are narrower and cycleways wider.
const PAVED_PATH_M: (f64, f64) = (2.05, 4.0);
/// From how wide to how wide a strip is that lies beside the one in the middle of such a
/// street, in metres.
const BESIDE_M: (f64, f64) = (2.75, 2.85);
/// The narrowest that the one in the middle is, in metres.
const NARROWEST_MIDDLE_M: f64 = 3.15;

/// Whether a road is paving beside the middle of a street for people on foot. The street is
/// laid in strips from wall to wall, of which the one in the middle is the way along it.
pub fn is_paving_beside(road: &Road) -> bool {
    road.kind == RoadKind::Path && (BESIDE_M.0..BESIDE_M.1).contains(&f64::from(road.width_m))
}

/// Whether a road is the middle strip of a street for people on foot, on which they walk.
pub fn is_street_on_foot(road: &Road) -> bool {
    road.kind == RoadKind::Path
        && (NARROWEST_MIDDLE_M..PAVED_PATH_M.1).contains(&f64::from(road.width_m))
}

/// How long a slab of a pavement is, in metres.
pub const SLAB_M: f32 = 1.5;
/// How wide a board of a pier's deck is, in metres.
pub const BOARD_M: f32 = 0.24;
/// The colour of a deck of boards, as sRGB. Other decks are of concrete.
pub const BOARDED_DECK: [u8; 3] = [150, 132, 110];
/// How far the boards are drawn over the top of the deck, in metres.
const BOARDS_LIFT_M: f64 = 0.012;

/// The mesh of every street in a tile: the roads, the lines painted on them,
/// and the parking strips and pavements beside them. A tile coarser than
/// level 15 has its roads alone.
///
/// The texture coordinates of a pavement are how far along and across it a
/// place is, in metres, the first over [`PAVED_FROM_U`]. Those of a deck of boards
/// are the same along the pier, over twice that. Those of asphalt and what is painted on it are
/// how far east and north of the tile's middle a place is, the first less
/// [`ASPHALT_TO_U`] and so below 0. Without pavements and boards there are none.
///
/// `marks` are the ends of roads where cars stop. The tile does not say
/// which those are: whoever runs the traffic does.
pub fn streets_mesh(tile: &BuiltTile, marks: &[RoadMark]) -> BuiltMesh {
    let mut mesh = if tile.id.level < PAINT_FROM_LEVEL {
        roads_mesh(tile)
    } else {
        // These are laid with what is painted on them.
        BuiltMesh::new(tile)
    };
    add_drawn_bridges(&mut mesh, tile);
    add_paint(&mut mesh, tile, marks);
    add_boards(&mut mesh, tile);
    add_deck_bays(&mut mesh, tile);
    add_flights(&mut mesh, tile);
    if !mesh.uvs.is_empty() {
        mesh.uvs.resize(mesh.positions.len(), [0.0; 2]);
        lie_on_the_plan(&mut mesh, tile);
    }
    mesh
}

/// Gives all of a mesh that has no texture coordinates of its own, which are not 0, those of its
/// place on the plan.
fn lie_on_the_plan(mesh: &mut BuiltMesh, tile: &BuiltTile) {
    let frame = LocalFrame::at(tile.id.bounds().center());
    let center = mesh.center;
    for (uv, place) in mesh.uvs.iter_mut().zip(&mesh.positions) {
        if *uv == [0.0; 2] {
            let at = frame.to_local(center + Vec3::from_array(*place).as_dvec3());
            let east = (at.x - f64::from(ASPHALT_TO_U)).min(-1.0);
            *uv = [east as f32, -at.z as f32];
        }
    }
}

/// Lays boards on the decks of the piers of a tile, across the longest side of each.
fn add_boards(mesh: &mut BuiltMesh, tile: &BuiltTile) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    let frame = LocalFrame::at(tile.id.bounds().center());
    let up = tile.id.bounds().center().up();
    let decks = tile
        .buildings
        .iter()
        .filter(|building| building.roof == Roof::Deck && building.roof_color == BOARDED_DECK);
    for deck in decks {
        let height_m = f64::from(deck.base_m + deck.height_m) + BOARDS_LIFT_M;
        let places: Vec<DVec3> = deck
            .footprint
            .iter()
            .map(|corner| {
                Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, height_m)
                    .to_ecef()
            })
            .collect();
        let flat: Vec<Plan> = places
            .iter()
            .map(|place| {
                let at = frame.to_local(*place);
                (at.x, -at.z)
            })
            .collect();
        let sides = flat.iter().zip(flat.iter().cycle().skip(1));
        let longest = sides
            .map(|(a, b)| (b.0 - a.0, b.1 - a.1))
            .max_by(|a, b| length_2d(a.0, a.1).total_cmp(&length_2d(b.0, b.1)));
        let Some((east, north)) = longest.filter(|side| length_2d(side.0, side.1) > 0.0) else {
            continue;
        };
        let long_m = length_2d(east, north);
        let along = |at: &Plan| (at.0 * east + at.1 * north) / long_m;
        let aside = |at: &Plan| (at.1 * east - at.0 * north) / long_m;
        let first_m = flat.iter().map(along).fold(f64::INFINITY, f64::min);
        let color = linear(BOARDED_DECK, 1.0);
        let ring: Vec<Option<u32>> = places
            .iter()
            .zip(&flat)
            .map(|(place, at)| {
                let vertex = mesh.vertex(*place, up, color)?;
                mesh.uvs.resize(vertex as usize, [0.0; 2]);
                let u = f64::from(PAVED_FROM_U) * 2.0 + along(at) - first_m;
                mesh.uvs.push([u as f32, aside(at) as f32]);
                Some(vertex)
            })
            .collect();
        let pick = |index: usize| ring.get(index).copied().flatten();
        for [a, b, c] in triangulate(&flat) {
            mesh.join([pick(a), pick(b), pick(c)]);
        }
    }
}

/// The streets of a tile on the plan around a frame: what is in the way there, each road laid
/// out, but for those of a single point, and the rounded corners between them.
pub(crate) fn streets_of(
    tile: &BuiltTile,
    frame: &LocalFrame,
) -> (InTheWay, Vec<Option<Laid>>, Corners) {
    let local = |point: GeoPoint| {
        let at = frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef(),
        );
        (at.x, -at.z)
    };
    let lines: Vec<Vec<Plan>> = tile
        .roads
        .iter()
        .map(|road| road.points.iter().map(|p| local(p.point)).collect())
        .collect();
    let way = InTheWay::new(tile, &lines, &local);
    let roads: Vec<Option<Laid>> = tile
        .roads
        .iter()
        .zip(&lines)
        .map(|(road, line)| Some(Laid::new(road, line)).filter(|laid| laid.points.len() > 1))
        .collect();
    let corners = corners(tile, &roads, &way);
    (way, roads, corners)
}

/// Adds the lines, parking strips and pavements of every road in a tile.
fn add_paint(mesh: &mut BuiltMesh, tile: &BuiltTile, marks: &[RoadMark]) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    let frame = LocalFrame::at(tile.id.bounds().center());
    let world = |at: Plan, height_m: f64| {
        let foot = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
        Geodetic { height_m, ..foot }.to_ecef()
    };
    let up = tile.id.bounds().center().up();
    let (way, roads, corners) = streets_of(tile, &frame);
    add_corners(mesh, &world, up, (&corners.round, &roads), ROAD_LIFT_M);
    add_bicycles(mesh, &world, up, tile, (&way, &roads));
    add_teeth(mesh, &world, up, tile, (&roads, marks));
    add_arrows(mesh, &world, up, tile, (&roads, marks));
    add_rings(mesh, &world, up, (tile, &frame), (&way, &roads));
    let holes = potholes_of(tile, &frame, &roads, &way);
    add_holes(mesh, &world, up, &roads, &holes);
    for (own, (road, laid)) in tile.roads.iter().zip(&roads).enumerate() {
        if let Some(laid) = laid {
            add_verge(mesh, &world, up, (own, road, laid), &way);
        }
    }
    add_pits(mesh, &world, up, (tile, &frame), &way);
    let mut lay = |strip: &Strip, laid: &Laid, piece: (f64, f64)| {
        lay_strip(mesh, &world, up, strip, laid, piece);
    };
    for (own, (road, laid)) in tile.roads.iter().zip(&roads).enumerate() {
        // What a roundabout has is laid already.
        let Some(laid) = laid.as_ref().filter(|_| road.round.is_none()) else {
            continue;
        };
        // Steps are made by themselves.
        if road.steps {
            continue;
        }
        let half_m = f64::from(road.width_m) * 0.5;
        if let Some(rank) = rank(road.kind) {
            let surface = Strip::slab(half_m, -half_m, 0.0, road_color(road.kind));
            for piece in laid.not_under_greater(half_m, rank, &way) {
                lay(&surface, laid, piece);
            }
        }
        let pockets = Pockets::of((own, road), laid.length_m(), marks);
        for strip in strips(
            road.kind,
            half_m,
            road.lanes_each_way(),
            road.goes_one_way(),
        ) {
            let mut stretches = laid.clear_stretches(&strip, own, &way);
            if strip.is_down_the_middle() {
                stretches = pockets.beyond(&stretches);
            }
            for stretch in stretches {
                let pieces = match strip.dashes {
                    Some(dash) => dashes_in(stretch, dash),
                    None => vec![stretch],
                };
                for piece in pieces {
                    lay(&strip, laid, piece);
                }
            }
        }
        if let Some(wide_m) = bike_lane_m(road) {
            let line = Strip::line(half_m - wide_m, WHITE, None);
            for strip in [line, line.across()] {
                let clear = laid.clear_stretches(&strip, own, &way);
                for piece in pockets.beyond(&clear) {
                    lay(&strip, laid, piece);
                }
                for piece in pockets.beside(&clear) {
                    for dash in dashes_in(piece, SHORT_DASH_M) {
                        lay(&strip, laid, dash);
                    }
                }
            }
            let own_marks = marks.iter().filter(|mark| mark.road == own);
            for (strip, piece) in own_marks.filter_map(|mark| {
                let far_m = (mark.back_m + GREEN_M).min(laid.length_m() * 0.5);
                (far_m > mark.back_m).then(|| {
                    let green = Strip::slab(half_m - wide_m, half_m, -UNDER_PAINT_M, GREEN);
                    if mark.at_end {
                        let ends_m = laid.length_m() - mark.back_m;
                        (green.across(), (laid.length_m() - far_m, ends_m))
                    } else {
                        (green, (mark.back_m, far_m))
                    }
                })
            }) {
                lay(&strip, laid, piece);
            }
        }
        for (strip, stretch) in pockets.lines() {
            let clear = laid.clear_stretches(&strip, own, &way);
            for piece in within(&clear, stretch) {
                lay(&strip, laid, piece);
            }
        }
        if let Some((wide_m, begins_m)) = pavement(road.kind) {
            let beside = Strip {
                slabs: true,
                ..Strip::slab(
                    half_m,
                    half_m + begins_m + wide_m,
                    CORNER_DROP_M,
                    PAVEMENT_COLOR,
                )
            };
            for (strip, side) in [(beside, 1.0), (beside.across(), -1.0)] {
                let clear = laid.clear_stretches(&strip, own, &way);
                for piece in laid.corner_stretches(&strip, &clear, own, &way) {
                    if !corners.has_paved(own, side, piece) {
                        lay(&strip, laid, piece);
                    }
                }
            }
        }
        for thing in worn_on(road, half_m, laid) {
            let is_clear = thing.iter().all(|(strip, piece)| {
                let ends = [piece.0, (piece.0 + piece.1) * 0.5, piece.1];
                let mut places = ends.iter().map(|along_m| laid.beside(strip, *along_m));
                places.all(|at| at.is_some_and(|at| way.clear(at, own, WORN_CLEAR_M)))
            });
            if is_clear {
                for (strip, piece) in &thing {
                    lay(strip, laid, *piece);
                }
            }
        }
        for mark in marks
            .iter()
            .filter(|mark| mark.road == own && !mark.gives_way)
        {
            for (strip, piece) in at_junction(mark, road.goes_one_way(), half_m, laid.length_m()) {
                let middle = laid.beside(&strip, (piece.0 + piece.1) * 0.5);
                if middle.is_some_and(|at| way.clear(at, own, strip.clear_m)) {
                    lay(&strip, laid, piece);
                }
            }
        }
    }
}

/// The parts of some stretches that are within another.
fn within(stretches: &[(f64, f64)], other: (f64, f64)) -> Vec<(f64, f64)> {
    let parts = stretches.iter();
    parts
        .map(|(from_m, to_m)| (from_m.max(other.0), to_m.min(other.1)))
        .filter(|(from_m, to_m)| to_m - from_m > SHORTEST_M)
        .collect()
}

/// The lanes for turning left in the middle of a road, each with whether it is at the end of the
/// road's line.
struct Pockets {
    at: Vec<(bool, Pocket)>,
    length_m: f64,
}

impl Pockets {
    fn of((own, road): (usize, &Road), length_m: f64, marks: &[RoadMark]) -> Self {
        let own_marks = marks.iter().filter(|mark| mark.road == own);
        let at = own_marks.filter_map(|mark| match mark.left {
            LeftLane::Middle(pocket) if road.round.is_none() => Some((mark.at_end, pocket)),
            _ => None,
        });
        Self {
            at: at.collect(),
            length_m,
        }
    }

    /// The stretch of the road from so many metres from one of its ends to so many.
    fn along(&self, at_end: bool, near_m: f64, far_m: f64) -> (f64, f64) {
        if at_end {
            (self.length_m - far_m, self.length_m - near_m)
        } else {
            (near_m, far_m)
        }
    }

    /// The parts of some stretches where there is none, and no way into one.
    fn beyond(&self, stretches: &[(f64, f64)]) -> Vec<(f64, f64)> {
        let (mut from_m, mut to_m) = (f64::NEG_INFINITY, f64::INFINITY);
        for (at_end, pocket) in &self.at {
            let (near, far) = self.along(*at_end, 0.0, pocket.reaches_m());
            if *at_end {
                to_m = to_m.min(near);
            } else {
                from_m = from_m.max(far);
            }
        }
        if self.at.is_empty() {
            return stretches.to_vec();
        }
        within(stretches, (from_m, to_m))
    }

    /// The parts of some stretches beside one or beside the way into it.
    fn beside(&self, stretches: &[(f64, f64)]) -> Vec<(f64, f64)> {
        let all = self.at.iter();
        all.flat_map(|(at_end, pocket)| {
            within(stretches, self.along(*at_end, 0.0, pocket.reaches_m()))
        })
        .collect()
    }

    /// The lines along them: yellow to the side of those who come the other way, and white to
    /// that of those who go by. Each with the stretch of road it is on.
    fn lines(&self) -> Vec<(Strip, (f64, f64))> {
        let all = self.at.iter();
        all.flat_map(|(at_end, pocket)| {
            // Left of the road's line, for whoever comes to its end, is left of them too.
            let left = if *at_end { 1.0 } else { -1.0 };
            let out_m = pocket.half_wide_m() * left;
            let stretch = self.along(*at_end, pocket.back_m, pocket.back_m + pocket.long_m);
            [
                (Strip::line(out_m, YELLOW, None), stretch),
                (Strip::line(-out_m, WHITE, None), stretch),
            ]
        })
        .collect()
    }
}

/// Paints the arrows that say which way cars go on from each lane, and the line that leads
/// round a lane for turning left.
fn add_arrows(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    up: DVec3,
    tile: &BuiltTile,
    (roads, marks): (&[Option<Laid>], &[RoadMark]),
) {
    let (white, yellow) = (linear(WHITE, 1.0), linear(YELLOW, 1.0));
    for mark in marks.iter().filter(|mark| mark.ways.left || mark.ways.on) {
        let (Some(road), Some(Some(laid))) = (tile.roads.get(mark.road), roads.get(mark.road))
        else {
            continue;
        };
        let length_m = laid.length_m();
        // To the right of whoever comes, and so far from where they are going.
        let mut corner = |right_m: f64, from_end_m: f64, color: [f32; 4]| {
            let (along_m, left_m) = if mark.at_end {
                (length_m - from_end_m, -right_m)
            } else {
                (from_end_m, right_m)
            };
            let (at, height_m) = laid.at(along_m)?.beside(left_m);
            mesh.vertex(world(at, height_m + ROAD_LIFT_M + PAINT_LIFT_M), up, color)
        };
        let mut faces: Vec<[Option<u32>; 4]> = Vec::new();
        let room_m = match mark.left {
            LeftLane::Middle(pocket) => {
                let opens_m = mark.back_m + pocket.long_m;
                let half_m = LINE_M * 0.5;
                let out_m = pocket.half_wide_m();
                faces.push([
                    corner(half_m, pocket.reaches_m(), yellow),
                    corner(half_m - out_m, opens_m, yellow),
                    corner(-half_m - out_m, opens_m, yellow),
                    corner(-half_m, pocket.reaches_m(), yellow),
                ]);
                pocket.long_m
            }
            _ => length_m * 0.5 - mark.back_m,
        };
        for (right_m, ways) in lanes_at(road, mark.left, mark.ways) {
            for foot_m in arrows_at(room_m) {
                faces.extend(arrow(ways).into_iter().map(|face| {
                    face.map(|(aside_m, ahead_m)| {
                        corner(right_m + aside_m, mark.back_m + foot_m - ahead_m, white)
                    })
                }));
            }
        }
        for corners in faces {
            face(mesh, corners, true);
        }
    }
}

/// Paints the triangles before a place where cars give way, with their points to whoever comes.
fn add_teeth(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    up: DVec3,
    tile: &BuiltTile,
    (roads, marks): (&[Option<Laid>], &[RoadMark]),
) {
    let color = linear(WHITE, 1.0);
    for mark in marks.iter().filter(|mark| mark.gives_way) {
        let (Some(road), Some(Some(laid))) = (tile.roads.get(mark.road), roads.get(mark.road))
        else {
            continue;
        };
        let (one_way, length_m) = (road.goes_one_way(), laid.length_m());
        if (one_way && !mark.at_end) || (mark.back_m + TOOTH_M.1) * 2.0 > length_m {
            continue;
        }
        let half_m = f64::from(road.width_m) * 0.5 - TOOTH_M.2;
        let from_m = if one_way || half_m * 2.0 < TWO_WAY_FROM_M {
            -half_m
        } else {
            TOOTH_M.2
        };
        let along_m = |back_m: f64| {
            if mark.at_end {
                length_m - back_m
            } else {
                back_m
            }
        };
        // To the right of whoever comes.
        let side = if mark.at_end { -1.0 } else { 1.0 };
        let every_m = TOOTH_M.0 + TOOTH_M.2;
        let count = ((half_m - from_m + TOOTH_M.2) / every_m).floor().max(0.0) as u32;
        let (Some(line), Some(points)) = (
            laid.at(along_m(mark.back_m)),
            laid.at(along_m(mark.back_m + TOOTH_M.1)),
        ) else {
            continue;
        };
        for tooth in 0..count {
            let near_m = from_m + f64::from(tooth) * every_m;
            let mut corner = |on: &LaidPoint, out_m: f64| {
                let (at, height_m) = on.beside(out_m * side);
                mesh.vertex(world(at, height_m + ROAD_LIFT_M + PAINT_LIFT_M), up, color)
            };
            let [a, b, c] = [
                corner(&line, near_m),
                corner(&line, near_m + TOOTH_M.0),
                corner(&points, near_m + TOOTH_M.0 * 0.5),
            ];
            // Seen from above it runs the same way round at both ends of a road.
            mesh.join([a, c, b]);
        }
    }
}

/// Paints the bicycles on the lanes for them.
fn add_bicycles(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    up: DVec3,
    tile: &BuiltTile,
    (way, roads): (&InTheWay, &[Option<Laid>]),
) {
    let color = linear(WHITE, 1.0);
    let faces = bicycle();
    for (own, (road, laid)) in tile.roads.iter().zip(roads).enumerate() {
        let (Some(laid), Some(wide_m)) = (laid, bike_lane_m(road)) else {
            continue;
        };
        let out_m = (f64::from(road.width_m) - wide_m) * 0.5;
        // Those on the right ride the way the road runs, those on the left the other.
        for (runs, along_m) in [1.0, -1.0]
            .into_iter()
            .flat_map(|runs| bicycles_at(laid.length_m()).map(move |along_m| (runs, along_m)))
        {
            let from_m = if runs > 0.0 {
                along_m
            } else {
                laid.length_m() - along_m
            };
            let place = |right_m: f64, ahead_m: f64| {
                let point = laid.at(from_m + ahead_m * runs)?;
                Some(point.beside(-runs * (out_m + right_m)))
            };
            if !place(0.0, 1.0).is_some_and(|at| way.clear(at, own, LINE_STOPS_M)) {
                continue;
            }
            for corners in &faces {
                let corners = corners.map(|(right_m, ahead_m)| {
                    let (at, height_m) = place(right_m, ahead_m)?;
                    mesh.vertex(world(at, height_m + ROAD_LIFT_M + PAINT_LIFT_M), up, color)
                });
                face(mesh, corners, true);
            }
        }
    }
}

/// Where the iron covers of a road are that nothing else is laid over: how far along it and to
/// the left of its line, in metres.
pub(crate) fn covers_on(
    (own, road, laid): (usize, &Road, &Laid),
    way: &InTheWay,
) -> Vec<(f64, f64)> {
    let (Some(_), Some(first)) = (pavement(road.kind), road.points.first()) else {
        return Vec::new();
    };
    let half_m = f64::from(road.width_m) * 0.5;
    let seed = seed_of(variation(first.point));
    let lanes = (road.lanes_each_way(), road.goes_one_way());
    let mut found = covers_along((road.kind, seed), (half_m, laid.length_m()), lanes);
    found.retain(|(along_m, left_m)| {
        [-ROUND_COVER_M, 0.0, ROUND_COVER_M].iter().all(|ahead_m| {
            let at = laid.at(along_m + ahead_m);
            at.is_some_and(|at| way.clear(at.beside(*left_m), own, WORN_CLEAR_M))
        })
    });
    found
}

/// The drains, covers and filled trenches of a road.
fn worn_on(road: &Road, half_m: f64, laid: &Laid) -> Vec<Vec<(Strip, (f64, f64))>> {
    let (Some((_, begins_m)), Some(first)) = (pavement(road.kind), road.points.first()) else {
        return Vec::new();
    };
    let seed = seed_of(variation(first.point));
    let lanes = (road.lanes_each_way(), road.goes_one_way());
    worn(
        (road.kind, seed),
        (half_m, laid.length_m()),
        lanes,
        (half_m + begins_m, KERB_M),
    )
}

/// The bars and the line at one end of a road `length_m` metres long and
/// `half_m` metres from its line to its edge, each with the stretch of the
/// road it lies along.
fn at_junction(
    mark: &RoadMark,
    one_way: bool,
    half_m: f64,
    length_m: f64,
) -> Vec<(Strip, (f64, f64))> {
    if mark.back_m <= BARS_M.1 || mark.back_m * 2.0 > length_m {
        return Vec::new();
    }
    // A stretch given by how far it is from the junction.
    let along = |near_m: f64, far_m: f64| {
        if mark.at_end {
            (length_m - far_m, length_m - near_m)
        } else {
            (near_m, far_m)
        }
    };
    // Cars keep right: they come to the end of a road on its right, and to
    // its start on its left.
    let side = if mark.at_end { -1.0 } else { 1.0 };
    let (near_m, far_m) = if one_way || half_m * 2.0 < TWO_WAY_FROM_M {
        (-half_m * side, half_m * side)
    } else {
        (PAIR_M * side, half_m * side)
    };
    let painted = |from_m: f64, to_m: f64| Strip {
        from_m,
        to_m,
        ..Strip {
            clear_m: 0.0,
            ..Strip::line(0.0, WHITE, None)
        }
    };
    let mut found = Vec::new();
    // Nobody comes to the start of a one-way road.
    if !one_way || mark.at_end {
        found.push((
            painted(near_m, far_m),
            along(mark.back_m - STOP_LINE_M, mark.back_m),
        ));
    }
    if mark.crossing {
        let bars = (half_m * 2.0 / BAR_M.1).floor();
        let band = along(mark.back_m - BARS_M.1, mark.back_m - BARS_M.0);
        let mut bar = 0.0;
        while bar < bars {
            let middle_m = (bar + 0.5 - bars * 0.5) * BAR_M.1;
            let strip = painted(middle_m - BAR_M.0 * 0.5, middle_m + BAR_M.0 * 0.5);
            found.push((strip, band));
            bar += 1.0;
        }
    }
    found
}

/// Lays a piece of a strip along a road, `piece` being where it starts and
/// ends in metres along it.
pub(crate) fn lay_strip(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    up: DVec3,
    strip: &Strip,
    laid: &Laid,
    piece: (f64, f64),
) {
    if strip.from_m * strip.to_m < 0.0 && laid.is_crowned() {
        // Two halves that meet on the ridge.
        for (from_m, to_m) in [(strip.from_m, 0.0), (0.0, strip.to_m)] {
            let half = Strip {
                from_m,
                to_m,
                ..*strip
            };
            lay_strip(mesh, world, up, &half, laid, piece);
        }
        return;
    }
    let color = linear(strip.color, 1.0);
    let between = laid
        .points
        .iter()
        .filter(|point| point.along_m > piece.0 && point.along_m < piece.1)
        .copied();
    let along = laid
        .at(piece.0)
        .into_iter()
        .chain(between)
        .chain(laid.at(piece.1));
    let mut before: Option<[Option<u32>; 3]> = None;
    for point in along {
        let over_m = ROAD_LIFT_M + strip.lift_m;
        let edge = |out_m: f64, height_m: f64| {
            let (at, surface_m) = point.beside(out_m);
            world(at, surface_m + height_m)
        };
        let mut corner = |out_m: f64, height_m: f64| {
            let vertex = mesh.vertex(edge(out_m, height_m), up, color)?;
            if strip.slabs {
                mesh.uvs.resize(vertex as usize, [0.0; 2]);
                let along = f64::from(PAVED_FROM_U) + point.along_m;
                mesh.uvs
                    .push([along as f32, (out_m - strip.from_m).abs() as f32]);
            }
            Some(vertex)
        };
        let inner = corner(strip.from_m, over_m);
        let outer = corner(strip.to_m, over_m);
        let foot = if strip.skirt {
            corner(strip.to_m, over_m - SKIRT_M)
        } else {
            None
        };
        if let Some([last_inner, last_outer, last_foot]) = before {
            let left = strip.to_m > strip.from_m;
            face(mesh, [last_inner, inner, outer, last_outer], left);
            face(mesh, [last_outer, outer, foot, last_foot], left);
        }
        before = Some([inner, outer, foot]);
    }
}

/// Joins four corners into a face, turned round if `forward` is false.
fn face(mesh: &mut BuiltMesh, corners: [Option<u32>; 4], forward: bool) {
    let [a, b, c, d] = corners;
    if forward {
        mesh.join([a, b, c]);
        mesh.join([a, c, d]);
    } else {
        mesh.join([a, c, b]);
        mesh.join([a, d, c]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lights::tests::street;
    use crate::verge::tests::is_plant;
    use crate::worn::{GUTTER_COLOR, IRON_COLOR, MOUTH_COLOR};
    use crate::{Building, RoadPoint};
    use ow_math::Vec3;

    /// The middles of the triangles of what is painted in a tile, in metres
    /// east and north of the middle of the street, with their colours.
    fn painted(tile: &BuiltTile, marks: &[RoadMark]) -> Vec<(Plan, [f32; 4])> {
        let mesh = streets_mesh(tile, marks);
        let up = tile.id.bounds().center().up().as_vec3();
        assert_eq!(mesh.positions.len(), mesh.colors.len());
        assert_eq!(mesh.positions.len(), mesh.normals.len());
        mesh.indices
            .chunks(3)
            .filter_map(|triangle| {
                let [a, b, c] =
                    [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[triangle[i] as usize]));
                let facing = (b - a).cross(c - a).normalize_or(Vec3::ZERO);
                let color = mesh.colors[triangle[0] as usize];
                if is_plant(color) {
                    return None;
                }
                assert!(facing.dot(up) > -1e-3, "a face looks down");
                let middle = mesh.center + ((a + b + c) * (1.0 / 3.0)).as_dvec3();
                let at = Geodetic::from_ecef(middle);
                // A skirt stands upright and is not looked at here.
                (facing.dot(up) > 0.9).then(|| {
                    (
                        (
                            (at.longitude_rad.to_degrees() + 118.4986) * 92_300.0,
                            (at.latitude_rad.to_degrees() - 34.0086) * 110_900.0,
                        ),
                        color,
                    )
                })
            })
            .collect()
    }

    fn of(color: [u8; 3], painted: &[(Plan, [f32; 4])]) -> Vec<Plan> {
        let color = linear(color, 1.0);
        painted
            .iter()
            .filter(|(_, c)| *c == color)
            .map(|(at, _)| *at)
            .collect()
    }

    #[test]
    fn only_pavements_are_laid_of_slabs_that_go_on_along_them() {
        let mesh = streets_mesh(&street(), &[]);
        assert_eq!(mesh.uvs.len(), mesh.positions.len());
        let paved = linear(PAVEMENT_COLOR, 1.0);
        let mut longest = 0.0_f32;
        for (uv, color) in mesh.uvs.iter().zip(&mesh.colors) {
            assert_eq!(uv[0] >= PAVED_FROM_U, *color == paved, "{uv:?}");
            longest = longest.max(uv[0] - PAVED_FROM_U);
        }
        assert!(longest > SLAB_M * 10.0, "{longest}");
    }

    #[test]
    fn a_lesser_road_ends_within_the_edge_of_a_greater_one() {
        let mut tile = street();
        tile.buildings.clear();
        // A drive that begins on the line of the street and goes north from it.
        let mut drive = tile.roads[0].clone();
        drive.kind = RoadKind::Service;
        drive.width_m = 4.0;
        drive.points.truncate(2);
        for (point, north_m) in drive.points.iter_mut().zip([0.0, 40.0]) {
            point.point = GeoPoint::new(-118.4970, 34.0086 + north_m / 110_900.0);
            point.height_m = 13.5;
        }
        tile.roads.push(drive);
        let found = of(road_color(RoadKind::Service), &painted(&tile, &[]));
        assert_eq!(found.len(), 2, "{found:?}");
        // The nearest face has two of its corners at the near end and one 40 m away.
        let nearest = (found[1].1.min(found[0].1) * 3.0 - 40.0) * 0.5;
        // The edge is 4.5 m from the line.
        assert!((3.0..4.4).contains(&nearest), "{nearest}");
        // The greater one is laid whole.
        let street = of(road_color(RoadKind::Residential), &painted(&tile, &[]));
        assert!(street.len() == 4, "{street:?}");
    }

    #[test]
    fn a_strip_of_a_street_for_people_on_foot_is_laid_of_slabs_and_a_footpath_is_not() {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Path;
        for (width_m, has_slabs) in [(2.0, false), (2.8, true), (3.3, true), (4.3, false)] {
            tile.roads[0].width_m = width_m;
            let mesh = streets_mesh(&tile, &[]);
            let is_paved = mesh.uvs.iter().any(|uv| uv[0] >= PAVED_FROM_U);
            assert_eq!(is_paved, has_slabs, "{width_m}");
        }
        for (width_m, is_beside) in [(2.0, false), (2.8, true), (3.0, false), (3.3, false)] {
            tile.roads[0].width_m = width_m;
            assert_eq!(is_paving_beside(&tile.roads[0]), is_beside, "{width_m}");
            assert_eq!(
                is_street_on_foot(&tile.roads[0]),
                width_m == 3.3,
                "{width_m}"
            );
        }
    }

    #[test]
    fn a_street_with_houses_has_a_pavement_on_each_side_past_the_parked_cars() {
        let tile = street();
        let painted = painted(&tile, &[]);
        let pavement = of(PAVEMENT_COLOR, &painted);
        assert!(pavement.iter().any(|at| at.1 > 0.0));
        assert!(pavement.iter().any(|at| at.1 < 0.0));
        for at in &pavement {
            let beside_m = at.1.abs() - 4.5;
            assert!((PARKING_M..PARKING_M + 3.0).contains(&beside_m), "{at:?}");
        }
        // The strip to park on goes on under both, so that no ground shows beside it. These
        // are the middles of its triangles: a third of its width from either side.
        let parking = of(PARKING_COLOR, &painted);
        let beside = parking.iter().map(|at| at.1.abs() - 4.5);
        let third_m = (PARKING_M + 2.0 * GOES_UNDER_M) / 3.0;
        assert!(!parking.is_empty());
        for beside_m in beside {
            let inner_m = beside_m + GOES_UNDER_M;
            let is_whole =
                (inner_m - third_m).abs() < 0.05 || (inner_m - 2.0 * third_m).abs() < 0.05;
            assert!(is_whole, "{beside_m}");
        }
    }

    #[test]
    fn a_main_road_has_a_pair_of_yellow_lines_and_dashes_between_its_lanes() {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Major;
        tile.roads[0].width_m = 16.0;
        let painted = painted(&tile, &[]);
        assert!(of(YELLOW, &painted).iter().all(|at| at.1.abs() < 0.3));
        let dashes = of(WHITE, &painted);
        assert!(dashes.len() > 20, "{}", dashes.len());
        assert!(dashes.iter().all(|at| (at.1.abs() - 4.0).abs() < 0.2));
        assert!(of(PARKING_COLOR, &painted).is_empty());
    }

    #[test]
    fn what_is_laid_along_a_street_is_over_the_ground_by_what_it_is() {
        let mut road = street().roads.remove(0);
        road.width_m = 8.0;
        let over = |road: &Road, out_m: f64| {
            laid_over_m(road, out_m).map(|over_m| (over_m * 100.0).round())
        };
        assert_eq!(over(&road, 1.0), Some(8.0));
        assert_eq!(over(&road, 5.0), Some(4.0));
        assert_eq!(over(&road, 6.5), Some(6.0));
        assert_eq!(over(&road, 8.5), Some(6.0));
        assert_eq!(over(&road, 9.2), None);
        road.kind = RoadKind::Path;
        assert_eq!((over(&road, 3.9), over(&road, 4.1)), (Some(8.0), None));
    }

    #[test]
    fn a_wide_street_has_lanes_for_bicycles_that_are_green_at_a_junction() {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Minor;
        tile.roads[0].width_m = 10.5;
        let mark = RoadMark {
            road: 0,
            at_end: true,
            back_m: 5.0,
            crossing: true,
            gives_way: false,
            ways: Ways::default(),
            left: LeftLane::Shared,
        };
        let painted = painted(&tile, &[mark]);
        let green = of(GREEN, &painted);
        // On the right of the way to the junction.
        assert!(!green.is_empty());
        assert!(
            green.iter().all(|at| (3.6..5.3).contains(&-at.1)),
            "{green:?}"
        );
        let is_wheel = |at: &&Plan| (3.9..5.1).contains(&at.1.abs());
        let marks = of(WHITE, &painted);
        let on = |side: f64| {
            marks
                .iter()
                .filter(is_wheel)
                .filter(|at| at.1 * side > 0.0)
                .count()
        };
        assert!(on(1.0) > 60 && on(-1.0) > 60, "{} {}", on(1.0), on(-1.0));
    }

    #[test]
    fn a_side_street_and_a_house_break_the_pavement_and_a_footpath_does_not() {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Major;
        let whole = of(PAVEMENT_COLOR, &painted(&tile, &[])).len();
        let at = |east_m: f64, north_m: f64| {
            GeoPoint::new(-118.4986 + east_m / 92_300.0, 34.0086 + north_m / 110_900.0)
        };
        let mut side = tile.roads[0].clone();
        side.points = [0.0, 60.0]
            .map(|north_m| RoadPoint {
                point: at(20.0, north_m),
                height_m: 12.0,
            })
            .to_vec();
        side.width_m = 6.0;
        side.kind = RoadKind::Path;
        tile.roads.push(side);
        assert_eq!(of(PAVEMENT_COLOR, &painted(&tile, &[])).len(), whole);
        tile.roads[1].kind = RoadKind::Service;
        let broken = painted(&tile, &[]);
        assert!(of(PAVEMENT_COLOR, &broken).len() > whole);
        // The side street is open on the north, and the far side is whole.
        let on_side = |at: &&Plan| (at.0 - 20.0).abs() < 2.5 && at.1 > 0.0;
        assert_eq!(of(PAVEMENT_COLOR, &broken).iter().find(on_side), None);
        tile.buildings.push(Building {
            footprint: vec![
                at(-40.0, -9.0),
                at(-20.0, -9.0),
                at(-20.0, -4.6),
                at(-40.0, -4.6),
            ],
            base_m: 12.0,
            height_m: 5.0,
            roof: crate::Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200; 3],
            roof_color: [90; 3],
            purpose: crate::Purpose::Other,
            style: crate::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        });
        let inside = |at: &&Plan| (-39.0..-21.0).contains(&at.0) && at.1 < 0.0;
        assert_eq!(
            of(PAVEMENT_COLOR, &painted(&tile, &[])).iter().find(inside),
            None
        );
    }

    #[test]
    fn a_corner_between_streets_that_cross_aslant_is_paved() {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Major;
        let mut aslant = tile.roads[0].clone();
        aslant.points = [0.0, 60.0]
            .map(|out_m| RoadPoint {
                point: GeoPoint::new(
                    -118.4986 + (20.0 + out_m) / 92_300.0,
                    34.0086 + out_m / 110_900.0,
                ),
                height_m: 12.0,
            })
            .to_vec();
        aslant.width_m = 6.0;
        aslant.kind = RoadKind::Service;
        tile.roads.push(aslant);
        let paved = |tile: &BuiltTile| {
            let mesh = streets_mesh(tile, &[]);
            let low = mesh.colors.iter().zip(&mesh.positions);
            low.filter(|(color, _)| **color == linear(PAVEMENT_COLOR, 1.0))
                .count()
        };
        let mut without = tile.clone();
        without.roads[1].points = without.roads[1]
            .points
            .iter()
            .map(|at| RoadPoint {
                height_m: at.height_m + 30.0,
                ..*at
            })
            .collect();
        // Two strips instead of one on that side, and a corner at each side of the street.
        assert!(paved(&tile) >= paved(&without) + 12);
    }

    #[test]
    fn a_footpath_on_a_slope_leans_with_it() {
        let mut tile = street();
        tile.buildings.clear();
        tile.trees.clear();
        tile.roads.truncate(1);
        tile.roads[0].kind = RoadKind::Path;
        let heights = |tile: &BuiltTile| -> (f64, f64) {
            let mesh = streets_mesh(tile, &[]);
            let up = tile.id.bounds().center().up().as_vec3();
            let along = mesh.positions.iter().map(|at| {
                let at = Vec3::new(at[0], at[1], at[2]);
                f64::from(at.dot(up))
            });
            along.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), up_m| {
                (low.min(up_m), high.max(up_m))
            })
        };
        let level = heights(&tile);
        tile.roads[0].leans = vec![0.2; tile.roads[0].points.len()];
        let aslant = heights(&tile);
        let rises_m = f64::from(tile.roads[0].width_m) * 0.1;
        assert!(
            (aslant.1 - level.1 - rises_m).abs() < 0.05,
            "{level:?} {aslant:?}"
        );
        assert!(
            (level.0 - aslant.0 - rises_m).abs() < 0.05,
            "{level:?} {aslant:?}"
        );
    }

    #[test]
    fn a_footpath_stops_at_the_pavement_on_each_side_of_a_road() {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Major;
        let half_m = f64::from(tile.roads[0].width_m) * 0.5;
        let mut path = tile.roads[0].clone();
        path.points = [-30.0, 30.0]
            .map(|north_m| RoadPoint {
                point: GeoPoint::new(-118.4986 + 20.0 / 92_300.0, 34.0086 + north_m / 110_900.0),
                height_m: 12.0,
            })
            .to_vec();
        path.width_m = 2.0;
        path.kind = RoadKind::Path;
        tile.roads.push(path);
        let path = of(PATH_COLOR, &painted(&tile, &[]));
        assert!(path.iter().any(|at| at.1 > 0.0) && path.iter().any(|at| at.1 < 0.0));
        for at in &path {
            assert!(at.1.abs() > half_m + 2.6, "{at:?}");
        }
    }

    #[test]
    fn a_junction_has_bars_to_cross_on_and_a_line_where_cars_stop() {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Major;
        let length_m = {
            let east = |i: usize| tile.roads[0].points[i].point.longitude_deg * 92_300.0;
            east(tile.roads[0].points.len() - 1) - east(0)
        };
        let end_m = {
            let last = tile.roads[0].points.last().unwrap();
            (last.point.longitude_deg + 118.4986) * 92_300.0
        };
        let mark = |at_end, crossing| RoadMark {
            road: 0,
            at_end,
            back_m: 8.0,
            crossing,
            gives_way: false,
            ways: Ways::default(),
            left: LeftLane::Shared,
        };
        let line = of(WHITE, &painted(&tile, &[mark(true, false)]));
        assert_eq!(line.len(), 2, "{line:?}");
        for at in &line {
            // Whoever drives east keeps to the south side.
            assert!((end_m - at.0 - 7.8).abs() < 0.5 && at.1 < 0.0, "{at:?}");
        }
        let start = of(WHITE, &painted(&tile, &[mark(false, false)]));
        assert!(start.iter().all(|at| at.1 > 0.0));
        assert!((line[0].0 - start[0].0 - (length_m - 15.6)).abs() < 1.0);
        let crossing = of(WHITE, &painted(&tile, &[mark(true, true)]));
        assert_eq!(crossing.len(), 2 + 2 * 9);
        assert!(crossing.iter().all(|at| end_m - at.0 > 5.0));
    }

    #[test]
    fn a_town_street_has_gutters_drains_and_covers_and_a_service_road_has_none() {
        let mut tile = street();
        let last = tile.roads[0].points.last_mut().unwrap();
        last.point.longitude_deg += 400.0 / 92_300.0;
        for kind in [RoadKind::Residential, RoadKind::Major] {
            tile.roads[0].kind = kind;
            let begins_m = pavement(kind).unwrap().1;
            let kerb_m = f64::from(tile.roads[0].width_m) * 0.5 + begins_m;
            let painted = painted(&tile, &[]);
            let gutters = of(GUTTER_COLOR, &painted);
            assert!(gutters.iter().any(|at| at.1 > 0.0));
            assert!(gutters.iter().any(|at| at.1 < 0.0));
            for at in &gutters {
                assert!((-0.4..0.02).contains(&(at.1.abs() - kerb_m)), "{at:?}");
            }
            let mouths = of(MOUTH_COLOR, &painted);
            assert!((4..=28).contains(&mouths.len()), "{}", mouths.len());
            for at in &mouths {
                assert!((-0.1..0.2).contains(&(at.1.abs() - kerb_m)), "{at:?}");
            }
            let covers = of(IRON_COLOR, &painted);
            assert!((54..=234).contains(&covers.len()), "{}", covers.len());
            assert!(covers.iter().all(|at| at.1.abs() < kerb_m - 1.0));
            assert_eq!(painted, self::painted(&tile, &[]), "the same each time");
        }
        tile.roads[0].kind = RoadKind::Service;
        let painted = painted(&tile, &[]);
        for color in [GUTTER_COLOR, MOUTH_COLOR, IRON_COLOR] {
            assert_eq!(of(color, &painted), Vec::new());
        }
    }

    #[test]
    fn a_coarse_tile_has_its_roads_alone() {
        let mut tile = street();
        tile.id = tile.id.parent().unwrap();
        assert_eq!(streets_mesh(&tile, &[]), roads_mesh(&tile));
    }

    #[test]
    fn a_track_has_rails_that_lie_in_the_road_across_and_sleepers_that_do_not() {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Rail;
        let line: Vec<RoadPoint> = tile.roads[0].points.clone();
        let of = |tile: &BuiltTile, color: [u8; 3]| {
            let color = linear(color, 1.0);
            painted(tile, &[])
                .into_iter()
                .filter(|(_, c)| *c == color)
                .map(|(at, _)| at)
                .collect::<Vec<_>>()
        };
        let rails = of(&tile, RAIL_COLOR);
        let sleepers = of(&tile, SLEEPER_COLOR);
        assert!(!rails.is_empty() && sleepers.len() > 100);
        // A road over the middle of it takes sleepers away and no rail.
        let mut road = tile.roads[0].clone();
        road.kind = RoadKind::Service;
        let middle = line[0].point;
        let last = line[line.len() - 1].point;
        let (longitude, latitude) = (
            (middle.longitude_deg + last.longitude_deg) * 0.5,
            (middle.latitude_deg + last.latitude_deg) * 0.5,
        );
        let turned = (
            (last.latitude_deg - middle.latitude_deg) * 0.2 + 1e-4,
            (last.longitude_deg - middle.longitude_deg) * 0.2 + 1e-4,
        );
        road.points = [-1.0, 1.0]
            .map(|side| RoadPoint {
                point: GeoPoint::new(longitude + turned.0 * side, latitude - turned.1 * side),
                height_m: line[0].height_m,
            })
            .to_vec();
        tile.roads.push(road);
        assert_eq!(of(&tile, RAIL_COLOR).len(), rails.len());
        // A footpath along it takes nothing away.
        let crossed = of(&tile, SLEEPER_COLOR).len();
        let mut path = tile.roads[0].clone();
        path.kind = RoadKind::Path;
        tile.roads.push(path);
        assert_eq!(of(&tile, SLEEPER_COLOR).len(), crossed);
        assert!(of(&tile, SLEEPER_COLOR).len() < sleepers.len());
    }

    #[test]
    fn a_street_is_painted_under_a_roof_high_over_it_and_not_in_a_building() {
        let mut tile = street();
        let line = tile.roads[0].points.clone();
        let (a, b) = (line[0].point, line[line.len() - 1].point);
        let mut roof = crate::tile::tests::sample().buildings[0].clone();
        let aside = 2e-4;
        roof.footprint = vec![
            GeoPoint::new(a.longitude_deg - aside, a.latitude_deg - aside),
            GeoPoint::new(b.longitude_deg + aside, a.latitude_deg - aside),
            GeoPoint::new(b.longitude_deg + aside, b.latitude_deg + aside),
            GeoPoint::new(a.longitude_deg - aside, b.latitude_deg + aside),
        ];
        let highest_m = line.iter().map(|p| p.height_m).fold(f32::MIN, f32::max);
        roof.base_m = highest_m + 4.0;
        tile.buildings.clear();
        let open = painted(&tile, &[]).len();
        tile.buildings = vec![roof];
        assert_eq!(painted(&tile, &[]).len(), open);
        tile.buildings[0].base_m = line[0].height_m - 1.0;
        assert!(painted(&tile, &[]).len() < open);
    }

    #[test]
    fn a_pier_has_boards_across_it_and_a_platform_has_none() {
        let mut tile = crate::tile::tests::sample();
        tile.roads.clear();
        tile.buildings[0].roof = Roof::Deck;
        assert!(streets_mesh(&tile, &[]).positions.is_empty());
        tile.buildings[0].roof_color = BOARDED_DECK;
        let mesh = streets_mesh(&tile, &[]);
        assert_eq!(mesh.positions.len(), tile.buildings[0].footprint.len());
        let along = mesh.uvs.iter().map(|uv| uv[0] - PAVED_FROM_U * 2.0);
        let (least, most) = along.fold((f32::MAX, f32::MIN), |(l, m), u| (l.min(u), m.max(u)));
        assert!(least >= 0.0 && most > 1.0, "{least} {most}");
        let up = tile.id.bounds().center().up().as_vec3();
        for corners in mesh.indices.chunks(3) {
            let at =
                |index: usize| ow_math::Vec3::from_array(mesh.positions[corners[index] as usize]);
            assert!((at(1) - at(0)).cross(at(2) - at(0)).dot(up) > 0.0);
        }
    }
}
