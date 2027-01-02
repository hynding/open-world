//! What finishes the rooms of a home for whoever sees them: skirting boards, the boards round
//! doors and windows, white risers under wooden treads, and a banister.
//!
//! Nobody is stopped by any of it.

use crate::home::{Placed, add_box, add_leaning_box};
use crate::mesh::{BuiltMesh, Hole, Site, WALL_THICKNESS_M, linear, wall_pieces};

/// A place in metres east and north, or a range in metres.
type Plan = (f64, f64);

/// The colour of all painted wood, as sRGB.
const PAINTED: [u8; 3] = [240, 238, 232];
/// How high and how thick a skirting board is, in metres.
const SKIRTING_M: Plan = (0.1, 0.016);
/// How wide and how thick the boards round a hole are, and how far the sill under a window
/// stands out, in metres.
const ARCHITRAVE_M: Plan = (0.07, 0.02);
const SILL_M: f64 = 0.07;
/// A hole that begins this near over the floor is a door, in metres.
const DOOR_BELOW_M: f64 = 0.2;
/// The least of a wall between two holes that is given a board, in metres.
const LEAST_M: f64 = 0.03;

/// How thick a tread is, how far it stands out over the riser, and how far to the side, in
/// metres.
const TREAD_M: (f64, f64, f64) = (0.03, 0.025, 0.02);
/// How high a banister is over the steps, how thick its rail and its posts are, and how far in
/// from the side of the stairs they stand, in metres.
const BANISTER_M: f64 = 0.86;
const RAIL_M: Plan = (0.055, 0.045);
const POST_M: f64 = 0.03;
const POST_IN_M: f64 = 0.05;

/// Adds the boards along the foot of the wall of a room and round the holes in it. The wall is
/// `length_m` long and goes from `foot` along; its inside is one thickness of a wall in from there.
pub(crate) fn add_boards(
    mesh: &mut BuiltMesh,
    site: &Site,
    placed: &Placed,
    length_m: f64,
    (floor_m, ceiling_m): Plan,
    holes: &[Hole],
) {
    let color = linear(PAINTED, 1.0);
    let ends = (WALL_THICKNESS_M, length_m - WALL_THICKNESS_M);
    let inside = |by_m: f64| (WALL_THICKNESS_M, WALL_THICKNESS_M + by_m);
    let round = ARCHITRAVE_M.0;
    let here: Vec<Hole> = holes
        .iter()
        .copied()
        .filter(|(.., low, high)| *low < ceiling_m && *high > floor_m)
        .collect();
    // The boards round a door go down to the floor, and the skirting ends at them.
    let wider: Vec<Hole> = here
        .iter()
        .map(|(start, end, low, high)| (start - round, end + round, *low, *high))
        .collect();
    let top_m = floor_m + SKIRTING_M.0;
    for (start, end, low, high) in wall_pieces(length_m, floor_m, top_m, &wider) {
        let along = (start.max(ends.0), end.min(ends.1));
        if along.1 - along.0 > LEAST_M {
            let sizes = (along, inside(SKIRTING_M.1), (low, high));
            add_box(mesh, site, placed, sizes, color);
        }
    }
    for (start, end, low, high) in here {
        let is_door = low < floor_m + DOOR_BELOW_M;
        let (low, high) = (low.max(floor_m), high.min(ceiling_m - round));
        if end - start < LEAST_M || high - low < LEAST_M {
            continue;
        }
        let (left, right) = (
            ((start - round).max(ends.0), start.max(ends.0)),
            (end.min(ends.1), (end + round).min(ends.1)),
        );
        let mut board = |along: Plan, out_m: f64, up: Plan| {
            if along.1 - along.0 > LEAST_M {
                add_box(mesh, site, placed, (along, inside(out_m), up), color);
            }
        };
        let out_m = ARCHITRAVE_M.1;
        board(left, out_m, (low, high));
        board(right, out_m, (low, high));
        board((left.0, right.1), out_m, (high, high + round));
        if !is_door && low - round > floor_m {
            board((left.0, right.1), SILL_M, (low - round * 0.5, low));
        }
    }
}

/// Adds one step of stairs as it looks: a wooden tread that stands out over a white riser.
pub(crate) fn add_step(
    mesh: &mut BuiltMesh,
    site: &Site,
    placed: &Placed,
    (along, across, up): (Plan, Plan, Plan),
    wood: [f32; 4],
) {
    let (thick_m, out_m, aside_m) = TREAD_M;
    let under = (up.0, up.1 - thick_m);
    add_box(
        mesh,
        site,
        placed,
        (along, across, under),
        linear(PAINTED, 1.0),
    );
    let tread = (
        (along.0 - out_m, along.1),
        (across.0, across.1 + aside_m),
        (up.1 - thick_m, up.1),
    );
    add_box(mesh, site, placed, tread, wood);
}

/// Adds the banister of a flight of `count` steps that goes up from `from_m` to `to_m` over
/// `run_m`, on its open side `wide_m` from the wall.
pub(crate) fn add_banister(
    mesh: &mut BuiltMesh,
    site: &Site,
    placed: &Placed,
    (count, run_m, wide_m): (u32, f64, f64),
    (from_m, to_m): Plan,
    rail: [f32; 4],
) {
    let painted = linear(PAINTED, 1.0);
    let steps = f64::from(count.max(1));
    let (tread_m, riser_m) = (run_m / steps, (to_m - from_m) / steps);
    let slope = riser_m / tread_m;
    let middle = wide_m - POST_IN_M;
    let about = |at: f64, wide: f64| (at - wide * 0.5, at + wide * 0.5);
    // How high the rail's underside is over the foot of the stairs, where they begin.
    let low_m = from_m + riser_m * 0.5 + BANISTER_M;
    for step in 0..count {
        let x = tread_m * (f64::from(step) + 0.5);
        let up = (from_m + riser_m * f64::from(step + 1), low_m + slope * x);
        let sizes = (about(x, POST_M), about(middle, POST_M), up);
        add_box(mesh, site, placed, sizes, painted);
    }
    let sizes = (
        (0.0, run_m),
        about(middle, RAIL_M.0),
        (low_m, low_m + RAIL_M.1),
    );
    add_leaning_box(mesh, site, placed, sizes, slope, rail);
}
