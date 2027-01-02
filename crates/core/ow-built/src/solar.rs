//! Solar panels on the roofs of houses: a frame of dark panels in rows, a hand's breadth over
//! the slope that looks most to the south. Which houses have them follows from the house.

use crate::court::rings_of;
use crate::mesh::{BuiltMesh, Site, linear};
use crate::paint::Plan;
use crate::roof::{Slope, Wings};
use crate::{Building, Roof};
use ow_math::{DVec3, SeededRng};

/// The share of the houses with a roof for them that have panels.
const SHARE: f64 = 0.35;
/// Sets the draw apart from the others made from the same house.
const SALT: u64 = 0x736f_6c61_7200_0001;
/// A slope counts that looks at least so much to the south, as the cosine of the angle to it.
const SOUTH_COS: f64 = 0.25;
/// How wide a panel is and how long up the slope, and how far apart they are, in metres.
const PANEL_M: Plan = (1.05, 1.72);
const APART_M: f64 = 0.03;
/// How far the frame is over the roof, how far the panels are over that, and how far within it
/// their edges are, in metres.
const FRAME_UP_M: f64 = 0.13;
const PANEL_UP_M: f64 = 0.015;
const FRAME_M: f64 = 0.02;
/// How far they keep from the eaves, the ridge and the ends of the roof, in metres.
const KEEPS_M: f64 = 0.45;
/// The most rows, the fewest and the most panels in a row.
const ROWS: usize = 3;
const IN_A_ROW: (usize, usize) = (3, 9);
/// The colours of a panel, darker and bluer, and of the frame, as sRGB.
const PANELS: [[u8; 3]; 3] = [[17, 22, 38], [20, 26, 52], [14, 15, 20]];
const FRAME: [u8; 3] = [118, 122, 126];

/// Adds the panels of a house at `site` with an outline in metres east and north of it, if it
/// has any.
pub(crate) fn add_panels(
    mesh: &mut BuiltMesh,
    site: &Site,
    building: &Building,
    corners: &[Plan],
    seed: u64,
) {
    let mut rng = SeededRng::new(seed ^ SALT);
    let rise_m = f64::from(building.roof_height_m);
    if !rng.chance(SHARE) || rise_m <= 0.0 || !matches!(building.roof, Roof::Gabled | Roof::Hipped)
    {
        return;
    }
    let Some(wings) = Wings::of(&rings_of(building, corners)) else {
        return;
    };
    let slopes = wings.slopes(
        (f64::from(building.height_m), rise_m),
        building.roof == Roof::Hipped,
    );
    let color = PANELS[rng.index(PANELS.len())];
    let most = IN_A_ROW.0 + rng.index(IN_A_ROW.1 - IN_A_ROW.0 + 1);
    let laid = slopes
        .iter()
        .filter(|slope| -slope.looks.1 >= SOUTH_COS)
        .filter_map(|slope| Some((slope, Laid::on(slope, &wings, most)?)))
        // The one with the most sun on it: many panels, and well to the south.
        .max_by(|a, b| {
            let sun = |(slope, laid): &(&Slope, Laid)| -slope.looks.1 * laid.count() as f64;
            sun(a).total_cmp(&sun(b))
        });
    if let Some((slope, laid)) = laid {
        laid.add(mesh, site, slope, linear(color, 1.0));
    }
}

/// How the panels lie on a slope.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Laid {
    /// Where the frame begins along the ridge and up the slope, in metres.
    from: Plan,
    in_a_row: usize,
    rows: usize,
}

/// How much room a number of panels takes, so large each, in metres.
fn room_m(count: usize, each_m: f64) -> f64 {
    count as f64 * (each_m + APART_M) + APART_M
}

impl Laid {
    fn count(&self) -> usize {
        self.in_a_row * self.rows
    }

    /// How far its frame reaches along the ridge and up the slope, in metres.
    fn size_m(&self) -> Plan {
        (
            room_m(self.in_a_row, PANEL_M.0),
            room_m(self.rows, PANEL_M.1),
        )
    }

    /// The most panels that go on a slope, at most `most` in a row, with nothing of another
    /// wing's roof over them.
    fn on(slope: &Slope, wings: &Wings, most: usize) -> Option<Self> {
        let mut best: Option<Self> = None;
        for rows in 1..=ROWS {
            let high_m = room_m(rows, PANEL_M.1);
            // Nearer the ridge than the eaves, where the sun is longest.
            let up_m = slope.long_m - KEEPS_M - high_m;
            if up_m < KEEPS_M {
                break;
            }
            // A hipped roof grows narrower towards its ridge.
            let narrows = slope.narrows_m * (up_m + high_m) / slope.long_m;
            let (start, end) = (
                slope.ends.0 + narrows + KEEPS_M,
                slope.ends.1 - narrows - KEEPS_M,
            );
            let fit = ((end - start - APART_M) / (PANEL_M.0 + APART_M)).floor();
            if fit < IN_A_ROW.0 as f64 {
                break;
            }
            for in_a_row in (IN_A_ROW.0..=(fit as usize).min(most)).rev() {
                let wide_m = room_m(in_a_row, PANEL_M.0);
                let spare_m = end - start - wide_m;
                let laid = [0.5, 0.0, 1.0].iter().map(|share| Self {
                    from: (start + spare_m * share, up_m),
                    in_a_row,
                    rows,
                });
                let free = laid.into_iter().find(|laid| laid.is_free(slope, wings));
                if let Some(laid) = free {
                    if best.is_none_or(|best| laid.count() > best.count()) {
                        best = Some(laid);
                    }
                    break;
                }
            }
        }
        best
    }

    /// Whether no other wing of the house comes through the roof there.
    fn is_free(&self, slope: &Slope, wings: &Wings) -> bool {
        let (wide_m, high_m) = self.size_m();
        let steps = |size_m: f64| (size_m / 0.5).ceil() as usize;
        (0..=steps(wide_m)).all(|along| {
            (0..=steps(high_m)).all(|up| {
                let share = |step: usize, size_m: f64| size_m * step as f64 / steps(size_m) as f64;
                let ahead_m = self.from.0 + share(along, wide_m);
                let up_m = self.from.1 + share(up, high_m);
                !wings.is_over(slope, ahead_m, up_m)
            })
        })
    }

    fn add(&self, mesh: &mut BuiltMesh, site: &Site, slope: &Slope, color: [f32; 4]) {
        let at = |ahead_m: f64, up_m: f64, over_m: f64| -> DVec3 {
            let (east, north, up) = slope.at(ahead_m, up_m, over_m);
            site.world(east, north, up)
        };
        // A face between two places along the ridge and two up the slope, seen from over it.
        let flat = |(left, right): Plan, (low, high): Plan, over_m: f64| {
            let corners = [(left, low), (right, low), (right, high), (left, high)];
            corners.map(|(ahead_m, up_m)| at(ahead_m, up_m, over_m))
        };
        let (wide_m, high_m) = self.size_m();
        let (left, low) = self.from;
        let (right, high) = (left + wide_m, low + high_m);
        let frame = linear(FRAME, 1.0);
        let middle = at(left + wide_m * 0.5, low + high_m * 0.5, 0.0);
        // Each face is seen from outside, whichever way the slope runs.
        let mut face = |mut corners: [DVec3; 4], color: [f32; 4]| {
            let [a, b, c, d] = corners;
            let faces = (b - a).cross(c - a);
            if faces.dot((a + b + c + d) * 0.25 - middle) < 0.0 {
                corners.reverse();
            }
            mesh.quad(corners, color);
        };
        face(flat((left, right), (low, high), FRAME_UP_M), frame);
        // Its four edges, down to the roof.
        let ring = [(left, low), (right, low), (right, high), (left, high)];
        for (from, to) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            let place = |(ahead_m, up_m): Plan, over_m: f64| at(ahead_m, up_m, over_m);
            let edge = [
                place(*from, 0.0),
                place(*to, 0.0),
                place(*to, FRAME_UP_M),
                place(*from, FRAME_UP_M),
            ];
            face(edge, frame);
        }
        for row in 0..self.rows {
            for number in 0..self.in_a_row {
                let left = left + room_m(number, PANEL_M.0) + FRAME_M;
                let low = low + room_m(row, PANEL_M.1) + FRAME_M;
                let sides = (left, left + PANEL_M.0 - FRAME_M * 2.0);
                let ends = (low, low + PANEL_M.1 - FRAME_M * 2.0);
                face(flat(sides, ends, FRAME_UP_M + PANEL_UP_M), color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::court::Ring;

    /// A house 14 m by 9 m, its long side turned so far from east, in radians.
    fn corners(turn: f64) -> Vec<Plan> {
        let (sin, cos) = turn.sin_cos();
        [(0.0, 0.0), (14.0, 0.0), (14.0, 9.0), (0.0, 9.0)]
            .map(|(x, y): Plan| (x * cos - y * sin, x * sin + y * cos))
            .to_vec()
    }

    #[test]
    fn panels_lie_on_the_slope_that_looks_south_and_within_it() {
        for turn in [0.0, 0.6, 1.3, 2.9, -2.0] {
            for is_hipped in [false, true] {
                let wings = Wings::of(&[Ring::plain(&corners(turn))]).unwrap();
                let slopes = wings.slopes((3.0, 1.8), is_hipped);
                assert_eq!(slopes.len(), 2);
                // The two look away from each other, and out from the ridge.
                let [one, other] = [slopes[0].looks, slopes[1].looks];
                assert!((one.0 + other.0).abs() + (one.1 + other.1).abs() < 1e-9);
                for slope in &slopes {
                    let laid = Laid::on(slope, &wings, 9).unwrap();
                    assert!(laid.count() >= 6, "{laid:?}");
                    let (foot, ridge) = (slope.at(5.0, 0.0, 0.0), slope.at(5.0, slope.long_m, 0.0));
                    assert!((foot.2 - 3.0).abs() < 1e-9 && (ridge.2 - 4.8).abs() < 1e-9);
                    let down = (foot.0 - ridge.0, foot.1 - ridge.1);
                    assert!(down.0 * slope.looks.0 + down.1 * slope.looks.1 > 4.0);
                    // What is over the roof is over it and not under.
                    assert!(slope.at(5.0, 1.0, 0.1).2 > slope.at(5.0, 1.0, 0.0).2);
                    let (wide_m, high_m) = laid.size_m();
                    assert!(laid.from.1 >= KEEPS_M - 1e-9);
                    assert!(laid.from.1 + high_m <= slope.long_m - KEEPS_M + 1e-9);
                    assert!(laid.from.0 + wide_m <= slope.ends.1);
                }
            }
        }
    }

    #[test]
    fn a_wing_that_comes_through_the_roof_keeps_its_place() {
        let crossed = [
            (0.0, 0.0),
            (18.0, 0.0),
            (18.0, 8.0),
            (6.0, 8.0),
            (6.0, 15.0),
            (0.0, 15.0),
        ];
        let wings = Wings::of(&[Ring::plain(&crossed)]).unwrap();
        let mut found = 0;
        for slope in wings.slopes((3.0, 1.6), false) {
            let Some(laid) = Laid::on(&slope, &wings, 9) else {
                continue;
            };
            found += 1;
            assert!(laid.is_free(&slope, &wings));
        }
        assert!(found >= 2);
    }
}
