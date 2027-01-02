//! Roofs of houses whose outline is not one rectangle.
//!
//! Most houses are a few rectangles run together. Their outline is cut into
//! the largest upright rectangles that fit in it, which overlap where the
//! wings meet, and each has a roof of its own of the same slope: where two
//! cross, the higher one shows, and the valley between them comes by itself.
//!
//! An outline that is no such thing has a roof that slopes up from all its
//! walls alike, as far as they go.

use crate::court::Ring;
use crate::covering::Skin;
use crate::mesh::{BuiltMesh, Site};
use crate::paint::Plan;
use ow_math::polygon::{holds_origin, signed_area_m2};
use ow_math::{DVec3, hypot};

/// The most corners an outline may have to be cut into wings.
const MOST_CORNERS: usize = 16;
/// The most a wall may run off square, as the sine of the angle.
const OFF_SQUARE: f64 = 0.12;
/// Walls this near to one line are taken to be on it, in metres.
const SAME_LINE_M: f64 = 0.4;
/// The narrowest wing with a pitched roof, in metres.
const NARROWEST_M: f64 = 0.8;
/// How far the ridge of a hipped roof ends from the end of its wing, of half
/// the wing's width, when the wing is long enough.
const LONGEST_HIP_SHARE: f64 = 0.45;

/// The rectangles an outline is made of.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Wings {
    /// One metre along the first direction of the walls.
    along: Plan,
    /// The least and the most of each rectangle along that direction and
    /// square to it, in metres.
    parts: Vec<(Plan, Plan)>,
}

/// How far from the roof of another wing a place has to be to be clear of it, in metres.
const CLEAR_OF_M: f64 = 0.3;

/// How wide a wing is across its ridge, in metres.
fn width((least, most): &(Plan, Plan)) -> f64 {
    (most.0 - least.0).min(most.1 - least.1)
}

/// One of the two long slopes of the roof of a wing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Slope {
    /// The number of its wing.
    part: usize,
    /// From where to where the walls under it go along the ridge, in metres.
    pub(crate) ends: Plan,
    /// How far across the ridge is, in metres.
    middle: f64,
    /// One metre along the ridge and across it, east and north.
    along: Plan,
    aside: Plan,
    /// Which side of the ridge it is on: 1 or -1.
    side: f64,
    /// How far the ridge is in from the wall, how high the wall is, in metres, and how much the
    /// roof rises for each metre in.
    half_m: f64,
    foot_m: f64,
    steep: f64,
    /// How much shorter the ridge is than the wall at each end, in metres.
    pub(crate) narrows_m: f64,
    /// The way it looks, east and north, of length 1.
    pub(crate) looks: Plan,
    /// How long it is from over the wall up to the ridge, in metres.
    pub(crate) long_m: f64,
}

impl Slope {
    /// The place so far along the ridge, up the slope from over the wall and out from it, all
    /// in metres: metres east, north and up.
    pub(crate) fn at(&self, ahead_m: f64, up_m: f64, over_m: f64) -> (f64, f64, f64) {
        let cos = 1.0 / hypot(1.0, self.steep);
        let sin = self.steep * cos;
        let out_m = self.half_m - up_m * cos + over_m * sin;
        let across = self.middle + self.side * out_m;
        (
            self.along.0 * ahead_m + self.aside.0 * across,
            self.along.1 * ahead_m + self.aside.1 * across,
            self.foot_m + up_m * sin + over_m * cos,
        )
    }
}

/// The lines that walls are on, sorted, with those near each other as one.
fn lines(mut values: Vec<f64>) -> Vec<f64> {
    values.sort_by(f64::total_cmp);
    let mut lines: Vec<f64> = Vec::new();
    for value in values {
        if lines.last().is_none_or(|last| value - last > SAME_LINE_M) {
            lines.push(value);
        }
    }
    lines
}

impl Wings {
    /// Cuts an outline, its corners counter-clockwise in metres, into wings, with the courts in
    /// it left open, whose corners run the other way. `None` when its walls are not square to
    /// one another.
    pub(crate) fn of(rings: &[Ring]) -> Option<Self> {
        let most = MOST_CORNERS * if rings.len() > 1 { 2 } else { 1 };
        let corners: Vec<Plan> = rings
            .iter()
            .flat_map(|ring| &ring.corners)
            .copied()
            .collect();
        if !(4..=most).contains(&corners.len()) {
            return None;
        }
        let pairs = rings.iter().flat_map(|ring| {
            let next = ring.corners.iter().cycle().skip(1);
            ring.corners.iter().zip(next)
        });
        let ways: Vec<(Plan, f64)> = pairs
            .map(|(a, b)| {
                let way = (b.0 - a.0, b.1 - a.1);
                (way, hypot(way.0, way.1))
            })
            .collect();
        let (way, length_m) = ways.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1))?;
        if length_m.is_nan() || length_m < NARROWEST_M {
            return None;
        }
        let along = (way.0 / length_m, way.1 / length_m);
        let is_square = |(way, length_m): &(Plan, f64)| {
            let dot = (way.0 * along.0 + way.1 * along.1).abs();
            let cross = (way.0 * along.1 - way.1 * along.0).abs();
            // A short jog may run any way at all.
            *length_m < SAME_LINE_M || dot.min(cross) <= OFF_SQUARE * length_m
        };
        if !ways.iter().all(is_square) {
            return None;
        }
        let turn = |c: &Plan| (c.0 * along.0 + c.1 * along.1, c.1 * along.0 - c.0 * along.1);
        let turned: Vec<Plan> = corners.iter().map(turn).collect();
        let columns = lines(turned.iter().map(|c| c.0).collect());
        let rows = lines(turned.iter().map(|c| c.1).collect());
        let is_in = |x: f64, y: f64| {
            let mut left = turned.as_slice();
            let holds = rings.iter().map(|ring| {
                let (own, rest) = left.split_at(ring.corners.len());
                left = rest;
                let seen: Vec<Plan> = own.iter().map(|c| (c.0 - x, c.1 - y)).collect();
                holds_origin(&seen)
            });
            // In the outline and in none of the courts.
            holds.filter(|holds| *holds).count() == 1
        };
        let middles = |lines: &[f64]| -> Vec<f64> {
            lines
                .windows(2)
                .filter_map(|pair| match pair {
                    [a, b] => Some(f64::midpoint(*a, *b)),
                    _ => None,
                })
                .collect()
        };
        let (across, up) = (middles(&columns), middles(&rows));
        let filled: Vec<Vec<bool>> = up
            .iter()
            .map(|y| across.iter().map(|x| is_in(*x, *y)).collect())
            .collect();
        let parts = cover(&columns, &rows, &filled);
        // Together they must cover what the outline does, or some wall was
        // not where the lines have it.
        let covered: f64 = rows
            .windows(2)
            .zip(&filled)
            .flat_map(|(row, cells)| {
                let height = row.last().zip(row.first()).map_or(0.0, |(b, a)| b - a);
                columns
                    .windows(2)
                    .zip(cells)
                    .filter(|(_, filled)| **filled)
                    .map(move |(column, _)| {
                        height
                            * column
                                .last()
                                .zip(column.first())
                                .map_or(0.0, |(b, a)| b - a)
                    })
            })
            .sum();
        let area_m2: f64 = rings.iter().map(|ring| signed_area_m2(&ring.corners)).sum();
        let is_whole = (covered - area_m2).abs() <= MOST_ASTRAY * area_m2;
        (is_whole && !parts.is_empty()).then_some(Self { along, parts })
    }

    /// How much the roofs rise for each metre in from the walls, with the widest rising `rise_m`.
    fn steepness(&self, rise_m: f64) -> f64 {
        let widest = self.parts.iter().map(width).fold(0.0, f64::max);
        rise_m / (widest / 2.0).max(NARROWEST_M / 2.0)
    }

    /// The two long slopes of the roof of each wing, over walls `foot_m` high, the widest
    /// rising `rise_m`, in metres.
    pub(crate) fn slopes(&self, (foot_m, rise_m): (f64, f64), is_hipped: bool) -> Vec<Slope> {
        let steep = self.steepness(rise_m);
        let (x, y) = self.along;
        let mut slopes = Vec::with_capacity(self.parts.len() * 2);
        for (part, (least, most)) in self.parts.iter().enumerate() {
            let half_m = width(&(*least, *most)) / 2.0;
            let is_long = most.0 - least.0 >= most.1 - least.1;
            let (ends, middle, along, aside) = if is_long {
                let middle = f64::midpoint(least.1, most.1);
                ((least.0, most.0), middle, (x, y), (-y, x))
            } else {
                let middle = f64::midpoint(least.0, most.0);
                ((least.1, most.1), middle, (-y, x), (x, y))
            };
            let narrows_m = if is_hipped {
                half_m.min((ends.1 - ends.0) * LONGEST_HIP_SHARE)
            } else {
                0.0
            };
            for side in [1.0, -1.0] {
                slopes.push(Slope {
                    part,
                    ends,
                    middle,
                    along,
                    aside,
                    side,
                    half_m,
                    foot_m,
                    steep,
                    narrows_m,
                    looks: (aside.0 * side, aside.1 * side),
                    long_m: half_m * hypot(1.0, steep),
                });
            }
        }
        slopes
    }

    /// Whether the roof of another wing is as high as a slope at a place of it, so far along
    /// its ridge and up from the wall, in metres, or nearly.
    pub(crate) fn is_over(&self, slope: &Slope, ahead_m: f64, up_m: f64) -> bool {
        let (east, north, up) = slope.at(ahead_m, up_m, 0.0);
        let x = east * self.along.0 + north * self.along.1;
        let y = north * self.along.0 - east * self.along.1;
        self.parts.iter().enumerate().any(|(part, (least, most))| {
            let in_m = if most.0 - least.0 >= most.1 - least.1 {
                (y - least.1).min(most.1 - y)
            } else {
                (x - least.0).min(most.0 - x)
            };
            let past_m = (least.0 - x)
                .max(x - most.0)
                .max(least.1 - y)
                .max(y - most.1);
            part != slope.part
                && past_m < CLEAR_OF_M
                && slope.foot_m + slope.steep * in_m > up - CLEAR_OF_M
        })
    }

    /// Adds the roofs of all wings, `foot_m` above the building's base, the
    /// widest rising `rise_m`, in metres.
    pub(crate) fn add_roofs(
        &self,
        mesh: &mut BuiltMesh,
        site: &Site,
        (foot_m, rise_m): (f64, f64),
        is_hipped: bool,
        (roof, wall): (&Skin, [f32; 4]),
    ) {
        // The slope is the same on all, out to the end of the eaves.
        let slope = self.steepness(rise_m);
        for part in &self.parts {
            let (least, most) = *part;
            let ridge_m = foot_m + slope * (width(part) / 2.0);
            let past = &roof.eaves;
            let eaves_m = foot_m - slope * past.out_m;
            // Turned so that the ridge runs along the first direction.
            let is_long = most.0 - least.0 >= most.1 - least.1;
            let at = |ahead: f64, aside: f64, up_m: f64| -> DVec3 {
                let (x, y) = if is_long {
                    (ahead, aside)
                } else {
                    (-aside, ahead)
                };
                site.world(
                    x * self.along.0 - y * self.along.1,
                    x * self.along.1 + y * self.along.0,
                    up_m,
                )
            };
            let (start, end, right, left) = if is_long {
                (least.0, most.0, least.1, most.1)
            } else {
                (least.1, most.1, -most.0, -least.0)
            };
            let half = (left - right) / 2.0;
            let middle = f64::midpoint(left, right);
            let hip = if is_hipped {
                half.min((end - start) * LONGEST_HIP_SHARE)
            } else {
                0.0
            };
            // A hipped roof has eaves at its ends as well.
            let out = if is_hipped { past.out_m } else { past.rake_m };
            let (low, high) = (right - past.out_m, left + past.out_m);
            let eaves = [
                at(start - out, low, eaves_m),
                at(end + out, low, eaves_m),
                at(end + out, high, eaves_m),
                at(start - out, high, eaves_m),
            ];
            // The ridge goes on as far as the roof does past a gable.
            let ends = if is_hipped { hip } else { -out };
            let ridge = [
                at(start + ends, middle, ridge_m),
                at(end - ends, middle, ridge_m),
            ];
            roof.face(mesh, &[eaves[0], eaves[1], ridge[1], ridge[0]]);
            roof.face(mesh, &[eaves[2], eaves[3], ridge[0], ridge[1]]);
            // Under the eaves, for whoever looks up: level, or as steep as the roof where it
            // goes on past a gable.
            if is_hipped || out <= 0.0 {
                mesh.quad([eaves[3], eaves[2], eaves[1], eaves[0]], roof.color);
            } else {
                mesh.quad([ridge[0], ridge[1], eaves[1], eaves[0]], roof.color);
                mesh.quad([ridge[1], ridge[0], eaves[3], eaves[2]], roof.color);
            }
            mesh.bare_from_here();
            let under = Under {
                at: &at,
                ends: (start - out, end + out),
                sides: (low, high),
                walls: (right, left),
                eaves_m,
                slope,
            };
            if let Some(color) = past.boards {
                under.add_boards(mesh, (middle, ridge_m), is_hipped, color);
            }
            if past.has_rafters {
                // None is seen where another wing of the house goes on.
                let is_inside = |ahead: f64, aside: f64| {
                    let (x, y) = if is_long {
                        (ahead, aside)
                    } else {
                        (-aside, ahead)
                    };
                    self.parts.iter().any(|(least, most)| {
                        (least.0..most.0).contains(&x) && (least.1..most.1).contains(&y)
                    })
                };
                under.add_rafters(mesh, (start, end), &is_inside, roof.color);
            }
            if is_hipped {
                roof.face(mesh, &[eaves[1], eaves[2], ridge[1]]);
                roof.face(mesh, &[eaves[3], eaves[0], ridge[0]]);
            } else {
                let foot = |ahead: f64, aside: f64| at(ahead, aside, foot_m);
                mesh.triangle([foot(end, right), foot(end, left), ridge[1]], wall);
                mesh.triangle([foot(start, left), foot(start, right), ridge[0]], wall);
            }
        }
    }
}

/// How high the boards along the edges of a roof are, in metres.
const EDGE_BOARD_M: f64 = 0.17;
/// How far apart rafters are, how wide and high the end of one is, how far under the roof its
/// top is and how far short of the edge it ends, in metres.
const RAFTERS_APART_M: f64 = 1.0;
const RAFTER_M: Plan = (0.12, 0.15);
const RAFTER_UNDER_M: f64 = 0.01;
const RAFTER_SHORT_M: f64 = 0.08;
/// How much of the colour of the roof its rafters keep, which lie in its shade.
const RAFTER_KEEPS: f32 = 0.7;

/// What is under the edges of the roof over one wing. Places are given by how far along the
/// ridge and across it they are and by how high, in metres.
struct Under<'a> {
    at: &'a dyn Fn(f64, f64, f64) -> DVec3,
    /// Where the roof ends along the ridge, and where across it.
    ends: Plan,
    sides: Plan,
    /// Where the walls are across the ridge.
    walls: Plan,
    eaves_m: f64,
    slope: f64,
}

impl Under<'_> {
    /// Adds the boards along the eaves, and up to the ridge at both ends of a gabled roof.
    fn add_boards(
        &self,
        mesh: &mut BuiltMesh,
        (middle, ridge_m): Plan,
        is_hipped: bool,
        color: [f32; 4],
    ) {
        let (start, end) = self.ends;
        let (low, high) = self.sides;
        let ring = [(start, low), (end, low), (end, high), (start, high)];
        for (index, (from, to)) in ring.iter().zip(ring.iter().cycle().skip(1)).enumerate() {
            let is_end = index % 2 == 1;
            // An end under a gable goes up to the ridge and down again.
            let halves = if is_end && !is_hipped {
                let top = (from.0, middle, ridge_m);
                [
                    Some(((from.0, from.1, self.eaves_m), top)),
                    Some((top, (to.0, to.1, self.eaves_m))),
                ]
            } else {
                let at = |corner: &Plan| (corner.0, corner.1, self.eaves_m);
                [Some((at(from), at(to))), None]
            };
            for (from, to) in halves.into_iter().flatten() {
                let place = |(ahead, aside, up_m): (f64, f64, f64), under_m: f64| {
                    (self.at)(ahead, aside, up_m - under_m)
                };
                let under = EDGE_BOARD_M;
                let face = [
                    place(from, under),
                    place(to, under),
                    place(to, 0.0),
                    place(from, 0.0),
                ];
                let [a, b, c, d] = face;
                mesh.quad(face, color);
                if is_end && !is_hipped {
                    mesh.quad([b, a, d, c], color);
                }
            }
        }
        mesh.bare_from_here();
    }

    /// Adds the ends of the rafters under both eaves, from the walls outward, but where the
    /// house goes on there.
    fn add_rafters(
        &self,
        mesh: &mut BuiltMesh,
        (start, end): Plan,
        is_inside: &dyn Fn(f64, f64) -> bool,
        color: [f32; 4],
    ) {
        let [red, green, blue, alpha] = color;
        let color = [
            red * RAFTER_KEEPS,
            green * RAFTER_KEEPS,
            blue * RAFTER_KEEPS,
            alpha,
        ];
        let count = ((end - start) / RAFTERS_APART_M).floor().max(1.0);
        let apart = (end - start) / count;
        let (wide, high) = RAFTER_M;
        let origin = (self.at)(0.0, 0.0, 0.0);
        let (ahead, up) = (
            (self.at)(1.0, 0.0, 0.0) - origin,
            (self.at)(0.0, 0.0, 1.0) - origin,
        );
        for (wall, edge) in [
            (self.walls.0, self.sides.0 + RAFTER_SHORT_M),
            (self.walls.1, self.sides.1 - RAFTER_SHORT_M),
        ] {
            let out_m = |aside: f64| (aside - self.sides.0).min(self.sides.1 - aside);
            let top = |aside: f64| self.eaves_m + self.slope * out_m(aside) - RAFTER_UNDER_M;
            for step in 0..count as u32 {
                let middle = start + (f64::from(step) + 0.5) * apart;
                if is_inside(middle, f64::midpoint(wall, edge)) {
                    continue;
                }
                // It ends in an edge below: two faces that share it are enough.
                let lines = [(-0.5, 0.0), (0.0, high), (0.5, 0.0)].map(|(aside, under)| {
                    let place = |at: f64| {
                        let ahead = middle + wide * aside;
                        (self.at)(ahead, at, top(at) - under)
                    };
                    (place(wall), place(edge))
                });
                let looks = |line: usize| [-ahead, -up, ahead].get(line).copied().unwrap_or(-up);
                mesh.ribbon(lines.into_iter(), &looks, color, &[]);
            }
        }
        mesh.bare_from_here();
    }
}

/// The most the wings together may differ from the outline, of its area.
const MOST_ASTRAY: f64 = 0.06;

/// The fewest of the largest rectangles between the lines that cover all that
/// is filled, the largest first.
fn cover(columns: &[f64], rows: &[f64], filled: &[Vec<bool>]) -> Vec<(Plan, Plan)> {
    let is_filled = |row: usize, column: usize| {
        filled
            .get(row)
            .and_then(|cells| cells.get(column))
            .copied()
            .unwrap_or(false)
    };
    // All rectangles that are filled, each by its lines.
    let mut found: Vec<([usize; 4], (Plan, Plan), f64)> = Vec::new();
    for (left, x0) in columns.iter().enumerate() {
        for (right, x1) in columns.iter().enumerate().skip(left + 1) {
            for (foot, y0) in rows.iter().enumerate() {
                for (top, y1) in rows.iter().enumerate().skip(foot + 1) {
                    if (foot..top).all(|row| (left..right).all(|column| is_filled(row, column))) {
                        let area = (x1 - x0) * (y1 - y0);
                        found.push(([left, right, foot, top], ((*x0, *y0), (*x1, *y1)), area));
                    }
                }
            }
        }
    }
    found.sort_by(|a, b| b.2.total_cmp(&a.2));
    let mut left_over: Vec<(usize, usize)> = (0..rows.len())
        .flat_map(|row| (0..columns.len()).map(move |column| (row, column)))
        .filter(|(row, column)| is_filled(*row, *column))
        .collect();
    let mut parts = Vec::new();
    for ([left, right, foot, top], part, _) in found {
        let before = left_over.len();
        left_over
            .retain(|(row, column)| !((foot..top).contains(row) && (left..right).contains(column)));
        if left_over.len() < before {
            parts.push(part);
        }
        if left_over.is_empty() {
            break;
        }
    }
    parts
}

/// How much a roof with slopes all round rises for each metre it goes in.
const SLOPE: f64 = 0.45;
/// The most corners an outline may have for such a roof.
const MOST_SLOPES: usize = 64;
/// Corners this near to one another are one, in metres.
const ONE_CORNER_M: f64 = 0.01;
/// The sharpest turn that slopes still meet at, as one more than the cosine
/// between the walls.
const SHARPEST: f64 = 0.1;
/// How often the way in to where two slopes meet is halved to find it.
const HALVINGS: usize = 10;

/// A ring of corners that goes in from all its walls alike.
struct Slopes {
    /// The corners as they are now, counter-clockwise, in metres.
    ring: Vec<Plan>,
}

impl Slopes {
    /// How far each corner goes for each metre the walls go in. `None` when
    /// two walls meet too sharply, or run on from one another backwards.
    fn ways(&self) -> Option<Vec<Plan>> {
        let ahead = self.ring.iter().skip(1).chain(self.ring.first());
        let mut inward = Vec::with_capacity(self.ring.len());
        for (from, to) in self.ring.iter().zip(ahead) {
            let way = (to.0 - from.0, to.1 - from.1);
            let length = hypot(way.0, way.1);
            if length.is_nan() || length <= 0.0 {
                return None;
            }
            inward.push((-way.1 / length, way.0 / length));
        }
        let before = inward.last().into_iter().chain(&inward);
        before
            .zip(&inward)
            .map(|(a, b)| {
                let open = 1.0 + a.0 * b.0 + a.1 * b.1;
                (open >= SHARPEST).then(|| ((a.0 + b.0) / open, (a.1 + b.1) / open))
            })
            .collect()
    }

    /// Where the corners are when the walls have gone `in_m` metres in.
    fn moved(&self, ways: &[Plan], in_m: f64) -> Vec<Plan> {
        self.ring
            .iter()
            .zip(ways)
            .map(|(c, way)| (c.0 + way.0 * in_m, c.1 + way.1 * in_m))
            .collect()
    }

    /// How far in the first wall is gone, in metres.
    fn first_gone_m(&self, ways: &[Plan]) -> f64 {
        let corners = self.ring.iter().zip(ways);
        let next = corners.clone().skip(1).chain(corners.clone().take(1));
        corners
            .zip(next)
            .map(|((from, from_way), (to, to_way))| {
                let wall = (to.0 - from.0, to.1 - from.1);
                let grows = (to_way.0 - from_way.0, to_way.1 - from_way.1);
                let length = hypot(wall.0, wall.1);
                let shrinks = -(wall.0 * grows.0 + wall.1 * grows.1) / length;
                if shrinks > 1e-9 {
                    length / shrinks
                } else {
                    f64::INFINITY
                }
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// Takes the corners as they are, those that have met as one.
    fn settle(&mut self, corners: Vec<Plan>) {
        let is_one = |a: &Plan, b: &Plan| hypot(a.0 - b.0, a.1 - b.1) < ONE_CORNER_M;
        self.ring.clear();
        for corner in corners {
            if self.ring.last().is_none_or(|last| !is_one(last, &corner)) {
                self.ring.push(corner);
            }
        }
        while self.ring.len() > 1
            && let (Some(first), Some(last)) = (self.ring.first(), self.ring.last())
            && is_one(first, last)
        {
            self.ring.pop();
        }
    }
}

/// Whether no two walls of an outline cross, and it runs counter-clockwise.
fn is_simple(ring: &[Plan]) -> bool {
    let side = |a: &Plan, b: &Plan, c: &Plan| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let walls: Vec<(&Plan, &Plan)> = ring
        .iter()
        .zip(ring.iter().skip(1).chain(ring.first()))
        .collect();
    let crosses = |(a, b): &(&Plan, &Plan), (c, d): &(&Plan, &Plan)| {
        side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
    };
    signed_area_m2(ring) > 0.0
        && walls.iter().enumerate().all(|(index, wall)| {
            let others = walls.iter().skip(index + 2);
            others.clone().all(|other| !crosses(wall, other))
        })
}

/// Adds a roof that slopes up from every wall of an outline of any form, its
/// corners counter-clockwise in metres, `foot_m` above the building's base.
/// It is flat on top where it would rise more than `rise_m`, or where slopes
/// from two sides meet in the middle of a wall. Gives whether it could.
pub(crate) fn add_slopes(
    mesh: &mut BuiltMesh,
    site: &Site,
    corners: &[Plan],
    (foot_m, rise_m): (f64, f64),
    roof: &Skin,
) -> bool {
    if !(3..=MOST_SLOPES).contains(&corners.len()) || !is_simple(corners) {
        return false;
    }
    let mut slopes = Slopes { ring: Vec::new() };
    slopes.settle(corners.to_vec());
    let Some(ways) = slopes.ways() else {
        return false;
    };
    let mut in_m = 0.0;
    // Eaves, but where they would run into one another.
    let eaves = slopes.moved(&ways, -roof.eaves.out_m);
    if !turns_round(&slopes.ring, &eaves) && is_simple(&eaves) {
        in_m = -roof.eaves.out_m;
        // Under them, for whoever looks up.
        let low = |(east, north)| site.world(east, north, foot_m - SLOPE * roof.eaves.out_m);
        mesh.level(&eaves, -roof.up, &low, roof.color);
        slopes.ring = eaves;
    }
    let most_in_m = rise_m / SLOPE;
    let up = |in_m: f64| foot_m + SLOPE * in_m;
    // Each turn at least one wall is gone, or it is the last.
    for _ in 0..=MOST_SLOPES {
        if slopes.ring.len() < 3 || in_m >= most_in_m {
            break;
        }
        let Some(ways) = slopes.ways() else {
            break;
        };
        let mut step_m = slopes.first_gone_m(&ways).min(most_in_m - in_m);
        // A hair before the walls are gone, when all is still apart.
        let is_open = |step_m: f64| is_simple(&slopes.moved(&ways, step_m * 0.999));
        let is_last = !is_open(step_m);
        if is_last {
            let (mut open_m, mut shut_m) = (0.0, step_m);
            for _ in 0..HALVINGS {
                let middle = f64::midpoint(open_m, shut_m);
                if is_open(middle) {
                    open_m = middle;
                } else {
                    shut_m = middle;
                }
            }
            step_m = open_m * 0.999;
        }
        let next = slopes.moved(&ways, step_m);
        let (low_m, high_m) = (up(in_m), up(in_m + step_m));
        let pairs = slopes.ring.iter().zip(&next);
        let ahead = pairs.clone().skip(1).chain(pairs.clone().take(1));
        for ((from, over_from), (to, over_to)) in pairs.zip(ahead) {
            let face = [
                site.world(from.0, from.1, low_m),
                site.world(to.0, to.1, low_m),
                site.world(over_to.0, over_to.1, high_m),
                site.world(over_from.0, over_from.1, high_m),
            ];
            roof.face(mesh, &face);
        }
        slopes.settle(next);
        in_m += step_m;
        if is_last {
            break;
        }
    }
    if slopes.ring.len() >= 3 && signed_area_m2(&slopes.ring) > ONE_CORNER_M {
        let flat = |(east, north)| site.world(east, north, up(in_m));
        mesh.level(&slopes.ring, roof.up, &flat, roof.color);
    }
    true
}

/// Whether any wall of a moved outline runs the other way than it did.
fn turns_round(before: &[Plan], after: &[Plan]) -> bool {
    let walls = |ring: &[Plan]| -> Vec<Plan> {
        ring.iter()
            .zip(ring.iter().skip(1).chain(ring.first()))
            .map(|(a, b)| (b.0 - a.0, b.1 - a.1))
            .collect()
    };
    walls(before)
        .iter()
        .zip(&walls(after))
        .any(|(a, b)| a.0 * b.0 + a.1 * b.1 <= 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::covering::Eaves;

    const L: [Plan; 6] = [
        (0.0, 0.0),
        (16.0, 0.0),
        (16.0, 7.0),
        (6.0, 7.0),
        (6.0, 15.0),
        (0.0, 15.0),
    ];

    fn turned(corners: &[Plan], angle: f64) -> Vec<Plan> {
        let (sin, cos) = angle.sin_cos();
        corners
            .iter()
            .map(|c| (c.0 * cos - c.1 * sin, c.0 * sin + c.1 * cos))
            .collect()
    }

    #[test]
    fn a_house_round_a_corner_has_two_wings_that_cross() {
        for angle in [0.0, 0.4, 1.7, 3.0, -2.2] {
            let wings = Wings::of(&[Ring::plain(&turned(&L, angle))]).unwrap();
            let mut areas: Vec<f64> = wings
                .parts
                .iter()
                .map(|(least, most)| (most.0 - least.0) * (most.1 - least.1))
                .collect();
            areas.sort_by(f64::total_cmp);
            assert_eq!(areas.len(), 2, "{wings:?}");
            assert!((areas[0] - 90.0).abs() < 1e-6 && (areas[1] - 112.0).abs() < 1e-6);
        }
    }

    #[test]
    fn a_small_jog_makes_no_wing_and_a_slanted_wall_no_wings_at_all() {
        let jog = [
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 5.0),
            (9.8, 5.0),
            (9.8, 9.0),
            (0.0, 9.0),
        ];
        assert_eq!(Wings::of(&[Ring::plain(&jog)]).unwrap().parts.len(), 1);
        let slanted = [
            (0.0, 0.0),
            (10.0, 0.0),
            (14.0, 5.0),
            (10.0, 9.0),
            (0.0, 9.0),
        ];
        assert_eq!(Wings::of(&[Ring::plain(&slanted)]), None);
        assert_eq!(
            Wings::of(&[Ring::plain(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)])]),
            None
        );
        assert_eq!(Wings::of(&[Ring::plain(&[(f64::NAN, 0.0); 5])]), None);
    }

    /// The mesh of a sloped roof, and the way up there.
    fn sloped(corners: &[Plan], rise_m: f64) -> (BuiltMesh, ow_math::Vec3) {
        let tile = crate::tile::tests::sample();
        let mut mesh = BuiltMesh::new(&tile);
        let site = Site::at(tile.buildings[0].footprint[0], 0.0);
        let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
        let skin = Skin {
            color: [1.0; 4],
            covering: Some(crate::covering::Covering::Shingles),
            from: site.world(0.0, 0.0, 0.0),
            up,
            eaves: Eaves::PLAIN,
        };
        assert!(add_slopes(&mut mesh, &site, corners, (5.0, rise_m), &skin));
        (mesh, up.as_vec3())
    }

    /// The least and most height, and what the faces up and down cover from
    /// above, in metres and square metres.
    fn covers(mesh: &BuiltMesh, up: ow_math::Vec3) -> ((f32, f32), f32, f32) {
        let site = |index: u32| ow_math::Vec3::from_array(mesh.positions[index as usize]);
        let high: Vec<f32> = mesh
            .positions
            .iter()
            .map(|p| ow_math::Vec3::from_array(*p).dot(up))
            .collect();
        let (mut above, mut below) = (0.0, 0.0);
        for corners in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = corners.map(site);
            let area = (b - a).cross(c - a).dot(up) / 2.0;
            if area > 0.0 {
                above += area;
            } else {
                below -= area;
            }
        }
        let most = high.iter().copied().fold(f32::MIN, f32::max);
        let least = high.iter().copied().fold(f32::MAX, f32::min);
        ((least, most), above, below)
    }

    #[test]
    fn slopes_on_a_plain_house_meet_in_a_ridge() {
        let plain = [(0.0, 0.0), (14.0, 0.0), (14.0, 8.0), (0.0, 8.0)];
        let (mesh, up) = sloped(&plain, 9.0);
        let ((least, most), above, below) = covers(&mesh, up);
        let rises = (4.0 + Eaves::PLAIN.out_m) * SLOPE;
        assert!((f64::from(most - least) - rises).abs() < 0.02);
        assert!((above - 15.0 * 9.0).abs() < 0.1 && (below - 15.0 * 9.0).abs() < 0.1);
        // Held lower it is flat on top, and covers as much.
        let (mesh, up) = sloped(&plain, 1.0);
        let ((least, most), above, _) = covers(&mesh, up);
        assert!((f64::from(most - least) - 1.0 - Eaves::PLAIN.out_m * SLOPE).abs() < 0.02);
        assert!((above - 15.0 * 9.0).abs() < 0.1);
    }

    #[test]
    fn slopes_cover_outlines_of_any_form_once() {
        let mut rng = ow_math::SeededRng::new(5);
        let mut forms: Vec<Vec<Plan>> = vec![
            L.to_vec(),
            vec![
                (0.0, 0.0),
                (10.0, 0.0),
                (14.0, 5.0),
                (10.0, 9.0),
                (0.0, 9.0),
            ],
        ];
        for count in 5..40_u32 {
            let at = |index: u32, far: f64| {
                let (sin, cos) =
                    (std::f64::consts::TAU * f64::from(index) / f64::from(count)).sin_cos();
                (cos * far * 1.6, sin * far)
            };
            forms.push((0..count).map(|i| at(i, rng.range(7.0, 11.0))).collect());
        }
        for form in forms {
            for rise_m in [1.2, 3.0, 20.0] {
                let (mesh, up) = sloped(&form, rise_m);
                let ((least, most), above, below) = covers(&mesh, up);
                let area = signed_area_m2(&form) as f32;
                let covered = if below > 0.0 { below } else { area };
                assert!(
                    (above - covered).abs() < covered * 0.01 && covered >= area * 0.999,
                    "{above} {below} {area} {form:?}"
                );
                assert!(f64::from(most - least) < rise_m + Eaves::PLAIN.out_m * SLOPE + 0.02);
                assert!(most - least > 0.5, "{}", form.len());
            }
        }
    }

    #[test]
    fn an_outline_that_crosses_itself_has_no_slopes() {
        let mut mesh = BuiltMesh::new(&crate::tile::tests::sample());
        let site = Site::at(crate::GeoPoint::new(0.0, 0.0), 0.0);
        let skin = Skin {
            color: [1.0; 4],
            covering: None,
            from: DVec3::ZERO,
            up: DVec3::Y,
            eaves: Eaves::PLAIN,
        };
        let bow = [(0.0, 0.0), (9.0, 9.0), (9.0, 0.0), (0.0, 8.0)];
        for ring in [&bow[..], &[(f64::NAN, 0.0); 5], &bow[..2]] {
            assert!(!add_slopes(&mut mesh, &site, ring, (3.0, 2.0), &skin));
        }
        assert_eq!(mesh.triangle_count(), 0);
    }
}
