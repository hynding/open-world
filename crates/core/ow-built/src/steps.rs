//! Flights of steps outdoors.
//!
//! The map has a flight of steps as a line that climbs with the ground. Where the line has
//! climbed as much as a step is high, the next tread begins: on a steep hill they are as deep as
//! a foot, and where the hill is gentle each goes on as a landing. Every tread is over the
//! ground all along, so that nothing of the hill comes through it.

use crate::entrance::add_block;
use crate::mesh::{BuiltMesh, Site, linear};
use crate::paint::{Laid, LaidPoint, PAINT_FROM_LEVEL, Plan};
use crate::tile::{BuiltTile, GeoPoint, Road, RoadKind};
use ow_math::hypot;

/// How high a step is at most, in metres.
const RISE_M: f64 = 0.17;
/// Ground that climbs less than this from one end to the other has no steps, in metres.
const LEAST_CLIMB_M: f64 = 0.12;
/// How much of the lean of the ground across a flight its treads are lifted by at most, in
/// metres.
const LIFTED_MOST_M: f64 = 0.3;
/// How far the treads are over the ground beside what is under them, in metres.
const OVER_GROUND_M: f64 = 0.03;
/// The walls on both sides: how wide, how far over the edges of the treads, and how far down
/// into the ground, in metres.
const CHEEK_M: (f64, f64, f64) = (0.18, 0.06, 0.6);
/// The rails: how high over the edges of the treads, how thick, and how far apart their posts
/// are, in metres.
const RAIL_M: (f64, f64, f64) = (0.92, 0.05, 1.9);
/// A flight that climbs less has no rails, in metres.
const RAILED_FROM_M: f64 = 0.5;
/// How far from the line of another way a rail is, so that people get onto the steps there, in
/// metres besides half the width of that.
const GATE_M: f64 = 0.5;
/// Where the first tread is so far over the ground, in metres, a lower one goes before it, as
/// deep as this.
const HIGH_FIRST_M: f64 = 0.2;
const BEFORE_M: f64 = 0.34;
/// How far over or under a road a place is that is not at it, in metres.
const OVER_OR_UNDER_M: f64 = 2.5;
/// The colours of the treads, of what is upright between them, of the walls and of the rails,
/// as sRGB.
const TREAD: [u8; 3] = [186, 180, 168];
const RISER: [u8; 3] = [142, 137, 127];
const CHEEK: [u8; 3] = [168, 162, 150];
const RAIL: [u8; 3] = [64, 70, 74];

/// One tread: from where to where along the steps it goes, and how high it is, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tread {
    from_m: f64,
    to_m: f64,
    top_m: f64,
}

/// The treads of a flight whose line is laid out, in the order of the line. Heights are in
/// metres, over what those of the line are over.
fn treads_of(laid: &Laid) -> Vec<Tread> {
    let (Some(first), Some(last)) = (laid.points.first(), laid.points.last()) else {
        return Vec::new();
    };
    // Each place is taken as high as the higher side of the ground there.
    let high = |point: &LaidPoint| {
        point.height_m + (point.lean.abs() * point.half_m).min(LIFTED_MOST_M) + OVER_GROUND_M
    };
    let climb_m = (high(last) - high(first)).abs();
    if climb_m < LEAST_CLIMB_M {
        return Vec::new();
    }
    let rise_m = climb_m / (climb_m / RISE_M).ceil();
    let mut treads = Vec::new();
    let mut tread = Tread {
        from_m: 0.0,
        to_m: 0.0,
        top_m: high(first),
    };
    for pair in laid.points.windows(2) {
        let [a, b] = pair else { continue };
        let (from_m, to_m) = (high(a), high(b));
        let along = |height_m: f64| {
            let share = (height_m - from_m) / (to_m - from_m);
            a.along_m + (b.along_m - a.along_m) * share.clamp(0.0, 1.0)
        };
        loop {
            // A tread ends where the ground comes up to it, or falls a whole step under it.
            let (ends_m, next_m) = if to_m > tread.top_m + 1e-6 {
                (along(tread.top_m), tread.top_m + rise_m)
            } else if to_m < tread.top_m - rise_m - 1e-6 {
                (along(tread.top_m - rise_m), tread.top_m - rise_m)
            } else {
                break;
            };
            tread.to_m = ends_m;
            if tread.to_m - tread.from_m > 1e-3 {
                treads.push(tread);
            }
            tread = Tread {
                from_m: ends_m,
                to_m: ends_m,
                top_m: next_m,
            };
        }
    }
    tread.to_m = last.along_m;
    if tread.to_m - tread.from_m > 1e-3 {
        treads.push(tread);
    }
    treads
}

/// A flight of steps as it lies in its tile.
struct Flight {
    site: Site,
    laid: Laid,
    half_m: f64,
    treads: Vec<Tread>,
}

impl Flight {
    fn of(road: &Road) -> Option<Self> {
        let first = road.points.first().filter(|_| road.steps)?;
        let site = Site::at(first.point, 0.0);
        let line = plan_of(&site, road);
        let laid = Laid::new(road, &line);
        if laid.points.len() < 2 {
            return None;
        }
        let treads = treads_of(&laid);
        Some(Self {
            site,
            half_m: f64::from(road.width_m) * 0.5,
            laid,
            treads,
        })
    }

    /// The places of its line from one place along it to another, with both of them.
    fn between(&self, from_m: f64, to_m: f64) -> Vec<LaidPoint> {
        let inner = self.laid.points.iter().copied();
        let inner = inner.filter(|at| at.along_m > from_m + 1e-3 && at.along_m < to_m - 1e-3);
        let ends = [self.laid.at(from_m), self.laid.at(to_m)];
        let [start, end] = ends;
        start.into_iter().chain(inner).chain(end).collect()
    }

    /// How high the treads are at a place along it: the line through their edges.
    fn edge_m(&self, along_m: f64) -> Option<f64> {
        let at = self.treads.partition_point(|tread| tread.to_m < along_m);
        let tread = self.treads.get(at).or(self.treads.last())?;
        let next = self.treads.get(at + 1);
        let before = at.checked_sub(1).and_then(|at| self.treads.get(at));
        // Where it climbs, from the edge of this tread to that of the next, and back down.
        let share = (along_m - tread.from_m) / (tread.to_m - tread.from_m).max(1e-6);
        let share = share.clamp(0.0, 1.0);
        let (from_m, to_m) = match (before, next) {
            (_, Some(next)) if next.top_m > tread.top_m => (tread.top_m, next.top_m),
            (Some(before), _) if before.top_m > tread.top_m => (before.top_m, tread.top_m),
            _ => (tread.top_m, tread.top_m),
        };
        // A landing is level but for its last step.
        let long_m = tread.to_m - tread.from_m;
        let step_m = long_m.min(0.45);
        let share = if to_m > from_m {
            ((share * long_m - (long_m - step_m)) / step_m).max(0.0)
        } else {
            (share * long_m / step_m).min(1.0)
        };
        Some(from_m + (to_m - from_m) * share)
    }
}

fn plan_of(site: &Site, road: &Road) -> Vec<Plan> {
    let points = road.points.iter();
    points
        .map(|point| {
            let (east, north, _) = site.local(point.point, 0.0);
            (east, north)
        })
        .collect()
}

/// A way that steps lead to or by: its line in metres, how high it is, and how far from that
/// line it keeps the steps and their rails.
struct Beside {
    line: Vec<Plan>,
    heights_m: Vec<f64>,
    treads_off_m: f64,
    rails_off_m: f64,
}

impl Beside {
    /// How far a place is from its line where it is about as high, in metres.
    fn off_m(&self, at: Plan, height_m: f64) -> f64 {
        let pairs = self.line.windows(2).zip(self.heights_m.windows(2));
        pairs
            .filter_map(|(pair, heights_m)| {
                let ([a, b], [low_m, high_m]) = (pair, heights_m) else {
                    return None;
                };
                let way = (b.0 - a.0, b.1 - a.1);
                let share = ((at.0 - a.0) * way.0 + (at.1 - a.1) * way.1)
                    / (way.0 * way.0 + way.1 * way.1).max(1e-9);
                let share = share.clamp(0.0, 1.0);
                let here_m = low_m + (high_m - low_m) * share;
                ((here_m - height_m).abs() < OVER_OR_UNDER_M)
                    .then(|| hypot(a.0 + way.0 * share - at.0, a.1 + way.1 * share - at.1))
            })
            .fold(f64::INFINITY, f64::min)
    }
}

/// The ways of a tile that may be near some steps, as their site has them.
fn beside(tile: &BuiltTile, own: usize, flight: &Flight) -> Vec<Beside> {
    let reach = |line: &[Plan]| {
        let start = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        line.iter().fold(start, |(least, most), at| {
            (
                (least.0.min(at.0), least.1.min(at.1)),
                (most.0.max(at.0), most.1.max(at.1)),
            )
        })
    };
    let points: Vec<Plan> = flight.laid.points.iter().map(|point| point.at).collect();
    let (least, most) = reach(&points);
    let others = tile.roads.iter().enumerate();
    others
        .filter(|(number, _)| *number != own)
        .filter_map(|(_, road)| {
            let line = plan_of(&flight.site, road);
            let half_m = f64::from(road.width_m) * 0.5;
            let on_foot = matches!(road.kind, RoadKind::Path | RoadKind::Rail);
            let reaches_m = road.reaches_m();
            let far_m = reaches_m + 3.0;
            let (from, to) = reach(&line);
            let is_near = from.0 < most.0 + far_m
                && to.0 > least.0 - far_m
                && from.1 < most.1 + far_m
                && to.1 > least.1 - far_m;
            is_near.then(|| Beside {
                heights_m: road
                    .points
                    .iter()
                    .map(|at| f64::from(at.height_m))
                    .collect(),
                line,
                // Steps go on over a path that they meet, but not over a street.
                treads_off_m: if on_foot { -1.0 } else { reaches_m },
                rails_off_m: if on_foot { half_m + GATE_M } else { reaches_m },
            })
        })
        .collect()
}

/// Adds the flights of steps of a tile: their treads, the walls beside them and the rails on
/// those. People walk on them, so they are solid as well as seen.
pub(crate) fn add_flights(mesh: &mut BuiltMesh, tile: &BuiltTile) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    for (number, road) in tile.roads.iter().enumerate() {
        let Some(flight) = Flight::of(road) else {
            continue;
        };
        add_flight(mesh, &flight, &beside(tile, number, &flight));
    }
}

fn add_flight(mesh: &mut BuiltMesh, flight: &Flight, others: &[Beside]) {
    let site = &flight.site;
    let (tread_color, riser_color) = (linear(TREAD, 1.0), linear(RISER, 1.0));
    let at = |point: &LaidPoint, left_m: f64, up_m: f64| {
        let (east, north) = (
            point.at.0 + point.left.0 * left_m,
            point.at.1 + point.left.1 * left_m,
        );
        site.world(east, north, up_m)
    };
    let half_m = flight.half_m;
    let is_clear = |tread: &Tread| {
        let middle = flight.laid.at(f64::midpoint(tread.from_m, tread.to_m));
        middle.is_some_and(|point| {
            let mut others = others.iter();
            others.all(|it| it.off_m(point.at, tread.top_m) > it.treads_off_m)
        })
    };
    let clear: Vec<bool> = flight.treads.iter().map(is_clear).collect();
    for (number, tread) in flight.treads.iter().enumerate() {
        if clear.get(number) != Some(&true) {
            continue;
        }
        let along = flight.between(tread.from_m, tread.to_m);
        for pair in along.windows(2) {
            let [a, b] = pair else { continue };
            mesh.quad(
                [
                    at(a, -half_m, tread.top_m),
                    at(b, -half_m, tread.top_m),
                    at(b, half_m, tread.top_m),
                    at(a, half_m, tread.top_m),
                ],
                tread_color,
            );
        }
        // What is upright at each end that a lower tread, or the ground, lies before.
        let under_m = |other: Option<usize>, point: &LaidPoint| {
            let other = other.and_then(|other| flight.treads.get(other));
            other.map_or(point.height_m - OVER_GROUND_M, |other| other.top_m)
        };
        if let Some(a) = along.first() {
            let low_m = under_m(number.checked_sub(1), a);
            if low_m < tread.top_m - 1e-3 {
                mesh.quad(
                    [
                        at(a, half_m, low_m),
                        at(a, -half_m, low_m),
                        at(a, -half_m, tread.top_m),
                        at(a, half_m, tread.top_m),
                    ],
                    riser_color,
                );
            }
        }
        if let Some(b) = along.last() {
            let low_m = under_m(Some(number + 1), b);
            if low_m < tread.top_m - 1e-3 {
                mesh.quad(
                    [
                        at(b, -half_m, low_m),
                        at(b, half_m, low_m),
                        at(b, half_m, tread.top_m),
                        at(b, -half_m, tread.top_m),
                    ],
                    riser_color,
                );
            }
        }
    }
    let ends = [
        (flight.treads.first(), clear.first(), -1.0),
        (flight.treads.last(), clear.last(), 1.0),
    ];
    for (tread, is_clear, ahead) in ends {
        let Some(tread) = tread.filter(|_| is_clear == Some(&true)) else {
            continue;
        };
        let along_m = if ahead < 0.0 {
            tread.from_m
        } else {
            tread.to_m
        };
        let Some(end) = flight.laid.at(along_m) else {
            continue;
        };
        let high_m = tread.top_m - end.height_m;
        if high_m < HIGH_FIRST_M {
            continue;
        }
        // To the left of one who goes up the line is across it, and ahead is a quarter back.
        let way = (end.left.1 * ahead, -end.left.0 * ahead);
        let place = |left_m: f64, out_m: f64, up_m: f64| {
            site.world(
                end.at.0 + end.left.0 * left_m + way.0 * out_m,
                end.at.1 + end.left.1 * left_m + way.1 * out_m,
                up_m,
            )
        };
        let (top_m, foot_m) = (
            end.height_m + high_m * 0.5,
            end.height_m - OVER_GROUND_M * 4.0,
        );
        let half_m = half_m * ahead;
        let mut face = |corners: [(f64, f64, f64); 4], color: [f32; 4]| {
            mesh.quad(corners.map(|(left, out, up)| place(left, out, up)), color);
        };
        let (near, far) = (0.0, BEFORE_M);
        face(
            [
                (half_m, near, top_m),
                (-half_m, near, top_m),
                (-half_m, far, top_m),
                (half_m, far, top_m),
            ],
            tread_color,
        );
        face(
            [
                (-half_m, far, foot_m),
                (half_m, far, foot_m),
                (half_m, far, top_m),
                (-half_m, far, top_m),
            ],
            riser_color,
        );
        for (left_m, from, to) in [(half_m, far, near), (-half_m, near, far)] {
            face(
                [
                    (left_m, from, foot_m),
                    (left_m, to, foot_m),
                    (left_m, to, top_m),
                    (left_m, from, top_m),
                ],
                riser_color,
            );
        }
    }
    // The walls and the rails go on past whole runs of treads.
    let mut runs: Vec<(f64, f64)> = Vec::new();
    for (tread, clear) in flight.treads.iter().zip(&clear) {
        match runs.last_mut() {
            Some(run) if *clear && tread.from_m - run.1 < 1e-3 => run.1 = tread.to_m,
            _ if *clear => runs.push((tread.from_m, tread.to_m)),
            _ => {}
        }
    }
    for run in runs {
        for side in [1.0, -1.0] {
            add_side(mesh, flight, others, run, side);
        }
    }
}

/// Adds the wall and the rail on one side of a run of treads: 1 is to the left.
fn add_side(
    mesh: &mut BuiltMesh,
    flight: &Flight,
    others: &[Beside],
    (from_m, to_m): (f64, f64),
    side: f64,
) {
    let (wide_m, over_m, deep_m) = CHEEK_M;
    let (inner_m, outer_m) = (flight.half_m * side, (flight.half_m + wide_m) * side);
    let steps = ((to_m - from_m) / RAIL_M.2).ceil().max(1.0) as usize;
    let places = (0..=steps).map(|step| from_m + (to_m - from_m) * step as f64 / steps as f64);
    let places: Vec<(LaidPoint, f64)> = places
        .filter_map(|along_m| Some((flight.laid.at(along_m)?, flight.edge_m(along_m)?)))
        .collect();
    let at = |point: &LaidPoint, left_m: f64, up_m: f64| {
        let (east, north) = (
            point.at.0 + point.left.0 * left_m,
            point.at.1 + point.left.1 * left_m,
        );
        flight.site.world(east, north, up_m)
    };
    let (cheek, rail) = (linear(CHEEK, 1.0), linear(RAIL, 1.0));
    let climbs_m = {
        let tops = flight.treads.iter().map(|tread| tread.top_m);
        let (low, high) = tops.fold((f64::MAX, f64::MIN), |(low, high), top| {
            (low.min(top), high.max(top))
        });
        high - low
    };
    let is_free = |(point, edge_m): &(LaidPoint, f64)| {
        let place = (
            point.at.0 + point.left.0 * outer_m,
            point.at.1 + point.left.1 * outer_m,
        );
        let mut others = others.iter();
        others.all(|it| it.off_m(place, *edge_m) > it.rails_off_m)
    };
    for pair in places.windows(2) {
        let [a, b] = pair else { continue };
        let mut faces = |low: [f64; 2], high: [f64; 2], lefts: (f64, f64), color: [f32; 4]| {
            let corners = [
                at(&a.0, lefts.0, low[0]),
                at(&b.0, lefts.0, low[1]),
                at(&b.0, lefts.1, high[1]),
                at(&a.0, lefts.1, high[0]),
            ];
            let [p, q, r, s] = corners;
            mesh.quad(
                if side > 0.0 {
                    [q, p, s, r]
                } else {
                    [p, q, r, s]
                },
                color,
            );
        };
        let (is_a, is_b) = (is_free(a), is_free(b));
        let tops = [a.1 + over_m, b.1 + over_m];
        let feet = [a.0.height_m - deep_m, b.0.height_m - deep_m];
        if is_a && is_b {
            // The side that looks away, the top, and the side over the treads.
            faces(feet, tops, (outer_m, outer_m), cheek);
            faces(tops, tops, (outer_m, inner_m), cheek);
            let under = tops.map(|top_m| top_m - over_m - RISE_M - 0.05);
            faces(tops, under, (inner_m, inner_m), cheek);
        }
        if climbs_m < RAILED_FROM_M || !is_a || !is_b {
            continue;
        }
        let (high_m, thick_m, _) = RAIL_M;
        let middle_m = f64::midpoint(inner_m, outer_m);
        let (out_m, in_m) = (
            middle_m + side * thick_m * 0.5,
            middle_m - side * thick_m * 0.5,
        );
        for up_m in [high_m, high_m * 0.52] {
            let top = [a.1 + up_m, b.1 + up_m];
            let under = top.map(|top_m| top_m - thick_m);
            faces(under, top, (out_m, out_m), rail);
            faces(top, top, (out_m, in_m), rail);
            faces(top, under, (in_m, in_m), rail);
            faces(under, under, (in_m, out_m), rail);
        }
    }
    if climbs_m < RAILED_FROM_M {
        return;
    }
    for (point, edge_m) in places.iter().filter(|place| is_free(place)) {
        let middle_m = f64::midpoint(inner_m, outer_m);
        let long_m = hypot(point.left.0, point.left.1).max(1e-6);
        let left = (point.left.0 / long_m, point.left.1 / long_m);
        let half_m = RAIL_M.1 * 0.5;
        let foot = (
            point.at.0 + point.left.0 * middle_m - left.0 * half_m,
            point.at.1 + point.left.1 * middle_m - left.1 * half_m,
        );
        // Along the steps, up, and out to the left.
        let at = |along_m: f64, up_m: f64, out_m: f64| {
            flight.site.world(
                foot.0 - left.1 * along_m + left.0 * out_m,
                foot.1 + left.0 * along_m + left.1 * out_m,
                up_m,
            )
        };
        // Seen from behind it is a block of its own.
        let back = |along_m: f64, up_m: f64, out_m: f64| at(-along_m, up_m, RAIL_M.1 - out_m);
        let place = (-half_m, half_m, *edge_m, edge_m + RAIL_M.0 - RAIL_M.1);
        add_block(mesh, &at, place, RAIL_M.1, false, rail);
        add_block(mesh, &back, place, RAIL_M.1, false, rail);
    }
}

/// Whether a place may be on a flight of steps, going by latitude and longitude alone. This is
/// asked for everybody who walks and drives in every step of a session, and nearly always the
/// answer is no.
fn may_be_on(flight: &Road, at: GeoPoint) -> bool {
    /// Less than there are metres in a degree of latitude anywhere.
    const LEAST_METRES_A_DEGREE: f64 = 110_000.0;
    /// Room for what the two ways of measuring differ by, in metres.
    const ROOM_M: f64 = 1.0;
    let reach_m = f64::from(flight.width_m) * 0.5 + CHEEK_M.0 + ROOM_M;
    let north_deg = reach_m / LEAST_METRES_A_DEGREE;
    let corners = || flight.points.iter().map(|corner| corner.point);
    let is_between = |here: f64, of: fn(GeoPoint) -> f64, room: f64| {
        corners().any(|corner| of(corner) <= here + room)
            && corners().any(|corner| of(corner) >= here - room)
    };
    is_between(at.latitude_deg, |corner| corner.latitude_deg, north_deg) && {
        let narrow = at.latitude_deg.to_radians().cos().max(0.01);
        is_between(
            at.longitude_deg,
            |corner| corner.longitude_deg,
            north_deg / narrow,
        )
    }
}

/// How high the tread of a flight of steps is that somebody at a place stands on, in metres
/// above the ellipsoid, if it is no higher than `below_m`. `None` where no steps are.
pub fn step_height_m(tile: &BuiltTile, at: GeoPoint, below_m: f64) -> Option<f64> {
    tread_height_m(tile.roads.iter(), at, below_m)
}

/// The same of those of `roads` that are flights of steps.
pub fn tread_height_m<'a>(
    roads: impl Iterator<Item = &'a Road>,
    at: GeoPoint,
    below_m: f64,
) -> Option<f64> {
    let flights = roads.filter(|road| road.steps && may_be_on(road, at));
    flights
        .filter_map(|road| {
            let first = road.points.first()?;
            let site = Site::at(first.point, 0.0);
            let (east, north, _) = site.local(at, 0.0);
            let reach_m = f64::from(road.width_m) * 0.5 + CHEEK_M.0;
            let line = plan_of(&site, road);
            let (mut gone_m, mut nearest) = (0.0, (f64::INFINITY, 0.0));
            for pair in line.windows(2) {
                let [a, b] = pair else { continue };
                let way = (b.0 - a.0, b.1 - a.1);
                let long_m = hypot(way.0, way.1);
                let share =
                    ((east - a.0) * way.0 + (north - a.1) * way.1) / (long_m * long_m).max(1e-9);
                let share = share.clamp(0.0, 1.0);
                let off_m = hypot(a.0 + way.0 * share - east, a.1 + way.1 * share - north);
                if off_m < nearest.0 {
                    nearest = (off_m, gone_m + long_m * share);
                }
                gone_m += long_m;
            }
            if nearest.0 > reach_m {
                return None;
            }
            let treads = treads_of(&Laid::new(road, &line));
            let tread = treads.iter().find(|tread| nearest.1 <= tread.to_m)?;
            (tread.top_m <= below_m).then_some(tread.top_m)
        })
        .max_by(f64::total_cmp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::buildings_solid;
    use crate::streets_mesh;
    use crate::tile::RoadPoint;
    use ow_geo::{Geodetic, TileId};

    /// Steps that run north for 20 m from a street: up `climb_m` metres with a landing of 4 m in
    /// the middle.
    fn steps(climb_m: f32) -> BuiltTile {
        let first = GeoPoint::new(-118.49, 34.02);
        let id = TileId::containing(
            15,
            first.latitude_deg.to_radians(),
            first.longitude_deg.to_radians(),
        );
        let north = 1.0 / 110_900.0;
        let point = |along: f64, height_m: f32| RoadPoint {
            point: GeoPoint::new(first.longitude_deg, first.latitude_deg + along * north),
            height_m,
        };
        let mut tile = BuiltTile::empty(id);
        tile.roads.push(Road {
            points: vec![
                point(0.0, 20.0),
                point(8.0, 20.0 + climb_m * 0.5),
                point(12.0, 20.0 + climb_m * 0.5),
                point(20.0, 20.0 + climb_m),
            ],
            width_m: 2.0,
            kind: RoadKind::Path,
            steps: true,
            ..Road::default()
        });
        tile
    }

    #[test]
    fn treads_climb_with_the_ground_and_lie_over_it() {
        for climb_m in [4.0_f32, -4.0, 1.0] {
            let tile = steps(climb_m);
            let flight = Flight::of(&tile.roads[0]).unwrap();
            let count = (f64::from(climb_m.abs()) / RISE_M).ceil() as usize;
            assert!(
                (count..=count + 1).contains(&flight.treads.len()),
                "{} for {count}",
                flight.treads.len()
            );
            let mut before: Option<Tread> = None;
            for tread in &flight.treads {
                for share in [0.01, 0.5, 0.99] {
                    let along_m = tread.from_m + (tread.to_m - tread.from_m) * share;
                    let over_m = tread.top_m - flight.laid.at(along_m).unwrap().height_m;
                    assert!((-1e-6..RISE_M + 0.1).contains(&over_m), "{over_m}");
                }
                if let Some(before) = before {
                    assert!((tread.top_m - before.top_m).abs() < RISE_M + 1e-6);
                    assert!((tread.from_m - before.to_m).abs() < 1e-9);
                }
                before = Some(*tread);
            }
            // The landing is one tread.
            let longest = flight.treads.iter().map(|it| it.to_m - it.from_m);
            assert!(longest.fold(0.0, f64::max) > 3.9);
        }
        assert!(Flight::of(&steps(0.05).roads[0]).unwrap().treads.is_empty());
    }

    #[test]
    fn whoever_stands_on_steps_stands_on_a_tread() {
        let tile = steps(4.0);
        let place = |along: f64, aside: f64| {
            GeoPoint::new(-118.49 + aside / 92_400.0, 34.02 + along / 110_900.0)
        };
        let middle_m = step_height_m(&tile, place(10.0, 0.5), 30.0).unwrap();
        assert!((22.0..22.25).contains(&middle_m), "{middle_m}");
        assert!(step_height_m(&tile, place(19.9, 0.0), 30.0).unwrap() > 23.9);
        assert_eq!(step_height_m(&tile, place(10.0, 2.0), 30.0), None);
        assert_eq!(step_height_m(&tile, place(10.0, 0.0), 21.0), None);
    }

    #[test]
    fn steps_are_solid_have_rails_and_end_before_a_street() {
        let mut tile = steps(4.0);
        let highest = |mesh: &BuiltMesh| {
            let high = |at: &[f32; 3]| {
                let [x, y, z] = at.map(f64::from);
                let world = mesh.center + ow_math::DVec3::new(x, y, z);
                Geodetic::from_ecef(world).height_m
            };
            mesh.positions.iter().map(high).fold(f64::MIN, f64::max)
        };
        let solid = buildings_solid(&tile, &|_| 0);
        assert!((24.8..25.2).contains(&highest(&solid)));
        let drawn = streets_mesh(&tile, &[]);
        assert!(drawn.triangle_count() >= solid.triangle_count());
        // A street across the foot of them takes what is in it.
        let foot = tile.roads[0].points[0].point;
        tile.roads.push(Road {
            points: [-60.0, 60.0]
                .map(|aside| RoadPoint {
                    point: GeoPoint::new(foot.longitude_deg + aside / 92_400.0, foot.latitude_deg),
                    height_m: 20.0,
                })
                .to_vec(),
            width_m: 7.5,
            kind: RoadKind::Residential,
            ..Road::default()
        });
        let less = buildings_solid(&tile, &|_| 0);
        assert!(less.triangle_count() < solid.triangle_count());
    }
}
