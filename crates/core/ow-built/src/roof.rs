//! Roofs of houses whose outline is not one rectangle.
//!
//! Most houses are a few rectangles run together. Their outline is cut into
//! the largest upright rectangles that fit in it, which overlap where the
//! wings meet, and each has a roof of its own of the same slope: where two
//! cross, the higher one shows, and the valley between them comes by itself.

use crate::mesh::{BuiltMesh, Site};
use crate::paint::Plan;
use ow_math::DVec3;
use ow_math::polygon::{holds_origin, signed_area_m2};

/// The most corners an outline may have to be cut into wings.
const MOST_CORNERS: usize = 16;
/// The most a wall may run off square, as the sine of the angle.
const OFF_SQUARE: f64 = 0.12;
/// Walls this near to one line are taken to be on it, in metres.
const SAME_LINE_M: f64 = 0.4;
/// The narrowest wing with a pitched roof, in metres.
const NARROWEST_M: f64 = 0.8;
/// How far the eaves reach out from the walls, in metres. More than
/// `SAME_LINE_M`, so that no wall looks out from under its roof.
const EAVES_M: f64 = 0.5;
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
    /// Cuts an outline, its corners counter-clockwise in metres, into wings.
    /// `None` when its walls are not square to one another.
    pub(crate) fn of(corners: &[Plan]) -> Option<Self> {
        if !(4..=MOST_CORNERS).contains(&corners.len()) {
            return None;
        }
        let ways: Vec<(Plan, f64)> = corners
            .iter()
            .zip(corners.iter().cycle().skip(1))
            .map(|(a, b)| {
                let way = (b.0 - a.0, b.1 - a.1);
                (way, way.0.hypot(way.1))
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
        let turned: Vec<Plan> = corners
            .iter()
            .map(|c| (c.0 * along.0 + c.1 * along.1, c.1 * along.0 - c.0 * along.1))
            .collect();
        let columns = lines(turned.iter().map(|c| c.0).collect());
        let rows = lines(turned.iter().map(|c| c.1).collect());
        let is_in = |x: f64, y: f64| {
            let seen: Vec<Plan> = turned.iter().map(|c| (c.0 - x, c.1 - y)).collect();
            holds_origin(&seen)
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
        let area_m2 = signed_area_m2(corners).abs();
        let is_whole = (covered - area_m2).abs() <= MOST_ASTRAY * area_m2;
        (is_whole && !parts.is_empty()).then_some(Self { along, parts })
    }

    /// Adds the roofs of all wings, `foot_m` above the building's base, the
    /// widest rising `rise_m`, in metres.
    pub(crate) fn add_roofs(
        &self,
        mesh: &mut BuiltMesh,
        site: &Site,
        (foot_m, rise_m): (f64, f64),
        is_hipped: bool,
        (roof, wall): ([f32; 4], [f32; 4]),
    ) {
        let width = |(least, most): &(Plan, Plan)| (most.0 - least.0).min(most.1 - least.1);
        let widest = self.parts.iter().map(width).fold(0.0, f64::max);
        for part in &self.parts {
            let (least, most) = *part;
            // The slope is the same on all, out to the end of the eaves.
            let slope = rise_m / (widest / 2.0).max(NARROWEST_M / 2.0);
            let ridge_m = foot_m + slope * (width(part) / 2.0);
            let eaves_m = foot_m - slope * EAVES_M;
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
            // A gabled roof ends with its wall, a hipped one has eaves there.
            let out = if is_hipped { EAVES_M } else { 0.0 };
            let eaves = [
                at(start - out, right - EAVES_M, eaves_m),
                at(end + out, right - EAVES_M, eaves_m),
                at(end + out, left + EAVES_M, eaves_m),
                at(start - out, left + EAVES_M, eaves_m),
            ];
            let ridge = [
                at(start + hip, middle, ridge_m),
                at(end - hip, middle, ridge_m),
            ];
            mesh.quad([eaves[0], eaves[1], ridge[1], ridge[0]], roof);
            mesh.quad([eaves[2], eaves[3], ridge[0], ridge[1]], roof);
            // Under the eaves, for whoever looks up.
            mesh.quad([eaves[3], eaves[2], eaves[1], eaves[0]], roof);
            if is_hipped {
                mesh.triangle([eaves[1], eaves[2], ridge[1]], roof);
                mesh.triangle([eaves[3], eaves[0], ridge[0]], roof);
            } else {
                let foot = |ahead: f64, aside: f64| at(ahead, aside, foot_m);
                mesh.triangle([foot(end, right), foot(end, left), ridge[1]], wall);
                mesh.triangle([foot(start, left), foot(start, right), ridge[0]], wall);
            }
        }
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

#[cfg(test)]
mod tests {
    use super::*;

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
            let wings = Wings::of(&turned(&L, angle)).unwrap();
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
        assert_eq!(Wings::of(&jog).unwrap().parts.len(), 1);
        let slanted = [
            (0.0, 0.0),
            (10.0, 0.0),
            (14.0, 5.0),
            (10.0, 9.0),
            (0.0, 9.0),
        ];
        assert_eq!(Wings::of(&slanted), None);
        assert_eq!(Wings::of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]), None);
        assert_eq!(Wings::of(&[(f64::NAN, 0.0); 5]), None);
    }
}
