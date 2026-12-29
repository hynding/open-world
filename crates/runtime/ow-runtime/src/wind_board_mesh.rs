//! How people look who stand on a board that the wind pulls along: a windsurfer, who holds on
//! to a sail, and a kitesurfer, who holds on to a kite.
//!
//! X is to the right of the way they go, Y up from the water, and they go towards -Z. The wind
//! goes to one side of them, and they lean out to the other.

use crate::body::{Fineness, Looks, Pose, body_mesh};
use crate::car_mesh::{push_face, push_line};
use crate::surfboard_mesh::push_paddleboard;
use ow_math::{Quat, Vec3};
use ow_port_render::MeshData;

type Color = [f32; 4];

/// The boards of the two, each as wide, thick and long, in metres, and how far one goes in the
/// water.
const SAIL_BOARD_M: Vec3 = Vec3::new(0.64, 0.12, 2.45);
const KITE_BOARD_M: Vec3 = Vec3::new(0.42, 0.05, 1.38);
const BOARD_IN_M: f32 = 0.04;
/// How long the mast is, how far it leans to the wind and how far back, as shares of its
/// length.
const MAST_M: f32 = 4.5;
const MAST_LEANS: (f32, f32) = (0.24, 0.14);
/// Where the mast stands along the board, in metres: ahead of its middle.
const MAST_AHEAD_M: f32 = -0.22;
/// The sail from its foot to its top: how far up the mast, as a share of it, and how far back
/// from there it reaches, in metres.
const SAIL: [(f32, f32); 7] = [
    (0.05, 0.75),
    (0.17, 1.45),
    (0.33, 1.95),
    (0.5, 1.65),
    (0.68, 1.2),
    (0.85, 0.7),
    (1.0, 0.12),
];
/// How far the sail is blown out in its middle, as a share of how far back it reaches.
const FULL: f32 = 0.11;
/// How high on the mast the boom is, as a share of it, and how thick both are drawn, in metres.
const BOOM_UP: f32 = 0.33;
const SPAR_M: f32 = 0.045;
/// How far from the mast along the boom whoever sails stands, how far to the wind of it, and
/// how far they lean out, in metres and radians.
const STANDS_M: (f32, f32) = (0.75, 0.62);
const LEANS_OUT_RAD: f32 = 0.3;
/// How far a kitesurfer leans out, in radians, and where the bar they hold is from their feet:
/// up and ahead, in metres.
const KITE_LEANS_RAD: f32 = 0.42;
const BAR_M: (f32, f32) = (1.2, 0.42);
const BAR_WIDE_M: f32 = 0.5;
/// How long the lines to a kite are, in metres, how steeply they go up, and how far ahead of
/// where the wind goes it flies, in radians.
const LINES_M: f32 = 22.0;
const LINES_UP_RAD: f32 = 0.85;
const KITE_AHEAD_RAD: f32 = 0.6;
/// How thick a line is drawn, in metres.
const LINE_M: f32 = 0.02;
/// The kite: the radius it is bent to, how far round it goes to each side, in radians, how deep
/// it is in its middle and at its tips, in metres, and of how many parts it is.
const KITE_ROUND_M: f32 = 3.3;
const KITE_HALF_RAD: f32 = 1.25;
const KITE_DEEP_M: (f32, f32) = (1.9, 0.7);
const KITE_PARTS: usize = 12;
/// How tall they are, in metres.
const TALL_M: f32 = 1.74;

const SPAR: Color = [0.03, 0.03, 0.035, 1.0];
const LINE: Color = [0.5, 0.5, 0.48, 1.0];
/// The colours of sails and kites, two for each.
pub(crate) const CLOTHS: [[Color; 2]; 5] = [
    [[0.75, 0.05, 0.03, 1.0], [0.85, 0.83, 0.78, 1.0]],
    [[0.02, 0.3, 0.6, 1.0], [0.85, 0.6, 0.03, 1.0]],
    [[0.05, 0.45, 0.2, 1.0], [0.85, 0.83, 0.78, 1.0]],
    [[0.85, 0.33, 0.02, 1.0], [0.05, 0.06, 0.09, 1.0]],
    [[0.42, 0.04, 0.4, 1.0], [0.1, 0.55, 0.6, 1.0]],
];

/// How somebody goes with the wind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Trim {
    /// How far out from straight back a sail is swung, in radians: more the farther from behind
    /// the wind comes.
    pub(crate) out_rad: f32,
    /// Whether the wind goes to the left.
    pub(crate) is_left: bool,
}

impl Trim {
    /// 1 where the wind goes to the right and -1 where it goes to the left.
    fn lee(self) -> f32 {
        if self.is_left { -1.0 } else { 1.0 }
    }
}

/// Adds a face seen from both sides.
pub(crate) fn push_cloth(mesh: &mut MeshData, corners: [Vec3; 4], color: Color) {
    let [a, b, c, d] = corners;
    push_face(mesh, corners, color);
    push_face(mesh, [d, c, b, a], color);
}

/// Adds somebody who holds on to something in front of them, who stands at `feet`, looks
/// `toward` a level way and leans back from there.
pub(crate) fn push_rider(
    mesh: &mut MeshData,
    (feet, toward, leans_rad): (Vec3, Vec3, f32),
    who: ([f32; 4], Looks),
    fineness: Fineness,
) {
    let first = mesh.positions.len();
    let pose = Pose::hanging_on();
    body_mesh(mesh, TALL_M, 0.0, who, &pose, fineness);
    let turned = Quat::from_rotation_y((-toward.x).atan2(-toward.z));
    let leaned = turned * Quat::from_rotation_x(leans_rad);
    for position in mesh.positions.iter_mut().skip(first) {
        *position = (feet + leaned.rotate(Vec3::from_array(*position))).to_array();
    }
    for normal in mesh.normals.iter_mut().skip(first) {
        *normal = leaned.rotate(Vec3::from_array(*normal)).to_array();
    }
}

/// How somebody on a board is dressed: against the cold water.
fn dressed(number: u64) -> ([f32; 4], Looks) {
    let looks = Looks::of(number * 17 + 5).for_the_beach().in_suit();
    ([0.03, 0.03, 0.04, 1.0], looks)
}

/// A windsurfer of a look with the sail set to the wind.
pub(crate) fn windsurfer_mesh(number: u64, trim: Trim, fineness: Fineness) -> MeshData {
    let mut mesh = MeshData::default();
    let [cloth, panel] = CLOTHS[number as usize % CLOTHS.len()];
    push_paddleboard(&mut mesh, SAIL_BOARD_M, -BOARD_IN_M, cloth);
    let lee = trim.lee();
    let deck_m = SAIL_BOARD_M.y - BOARD_IN_M;
    let foot = Vec3::new(0.0, deck_m, MAST_AHEAD_M);
    let (to_wind, back) = MAST_LEANS;
    let mast = Vec3::new(-lee * to_wind, 1.0, back).normalize_or(Vec3::Y) * MAST_M;
    let (sin, cos) = trim.out_rad.sin_cos();
    // Along the boom, and the way the sail is blown out.
    let along = Vec3::new(lee * sin, 0.0, cos);
    let blown = Vec3::new(lee * cos, 0.0, -sin);
    push_line(&mut mesh, SPAR_M, (foot, foot + mast), SPAR);
    let row = |(up, reach_m): (f32, f32)| {
        let luff = foot + mast * up;
        let belly = luff + along * (reach_m * 0.45) + blown * (reach_m * FULL);
        [luff, belly, luff + along * reach_m]
    };
    for (number, pair) in SAIL.windows(2).enumerate() {
        let [low, high] = pair else { continue };
        let (low, high) = (row(*low), row(*high));
        let color = if number % 3 == 1 { panel } else { cloth };
        for part in 0..2 {
            let corners = [low[part], low[part + 1], high[part + 1], high[part]];
            push_cloth(&mut mesh, corners, color);
        }
    }
    let boom = foot + mast * BOOM_UP;
    let end = boom + along * 2.0;
    for side in [-1.0_f32, 1.0] {
        let bend = boom + along * 0.8 + blown * (side * 0.3);
        push_line(&mut mesh, SPAR_M, (boom, bend), SPAR);
        push_line(&mut mesh, SPAR_M, (bend, end), SPAR);
    }
    let (along_m, aside_m) = STANDS_M;
    let mut feet = foot + along * along_m - blown * aside_m;
    let edge_m = SAIL_BOARD_M.x * 0.32;
    feet = Vec3::new(feet.x.clamp(-edge_m, edge_m), deck_m, feet.z.min(0.95));
    push_rider(
        &mut mesh,
        (feet, blown, LEANS_OUT_RAD),
        dressed(number),
        fineness,
    );
    mesh.uvs.clear();
    mesh
}

/// A kitesurfer of a look with the kite over the water where the wind holds it.
pub(crate) fn kitesurfer_mesh(number: u64, trim: Trim, fineness: Fineness) -> MeshData {
    let mut mesh = MeshData::default();
    let [cloth, panel] = CLOTHS[(number as usize + 2) % CLOTHS.len()];
    push_paddleboard(&mut mesh, KITE_BOARD_M, -BOARD_IN_M, cloth);
    let lee = trim.lee();
    let deck_m = KITE_BOARD_M.y - BOARD_IN_M;
    // A kite flies between where the wind goes and the way they go.
    let ahead_rad = (trim.out_rad * 0.5 + KITE_AHEAD_RAD).min(1.35);
    let (sin, cos) = ahead_rad.sin_cos();
    let level = Vec3::new(lee * cos, 0.0, -sin);
    let feet = Vec3::new(0.0, deck_m, 0.0);
    push_rider(
        &mut mesh,
        (feet, level, KITE_LEANS_RAD),
        dressed(number + 3),
        fineness,
    );
    let (up_m, ahead_m) = BAR_M;
    let bar = feet + Vec3::Y * up_m + level * ahead_m;
    let up = level * LINES_UP_RAD.cos() + Vec3::Y * LINES_UP_RAD.sin();
    let across = up.cross(Vec3::Y).normalize_or(Vec3::X);
    // The way its front edge looks.
    let front = across.cross(up).normalize_or(Vec3::Y);
    let bar_end = |side: f32| bar + across * (side * BAR_WIDE_M * 0.5);
    push_line(&mut mesh, SPAR_M, (bar_end(-1.0), bar_end(1.0)), SPAR);
    let top = bar + up * LINES_M;
    let place = |part: usize| {
        let round_rad = (part as f32 / KITE_PARTS as f32 * 2.0 - 1.0) * KITE_HALF_RAD;
        let (sin, cos) = round_rad.sin_cos();
        let middle = top + across * (KITE_ROUND_M * sin) + up * (KITE_ROUND_M * (cos - 1.0));
        let share = (round_rad / KITE_HALF_RAD).abs();
        let deep_m = KITE_DEEP_M.0 + (KITE_DEEP_M.1 - KITE_DEEP_M.0) * share * share;
        (
            middle + front * (deep_m * 0.45),
            middle - front * (deep_m * 0.55),
        )
    };
    for part in 0..KITE_PARTS {
        let ((a, b), (c, d)) = (place(part), place(part + 1));
        let color = if (part / 2).is_multiple_of(2) {
            cloth
        } else {
            panel
        };
        push_cloth(&mut mesh, [a, b, d, c], color);
        push_line(&mut mesh, 0.16, (a, c), panel);
    }
    for (side, part) in [(-1.0, 0), (1.0, KITE_PARTS)] {
        let (edge, _) = place(part);
        push_line(&mut mesh, LINE_M, (bar_end(side), edge), LINE);
    }
    mesh.uvs.clear();
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trim(out_rad: f32, is_left: bool) -> Trim {
        Trim { out_rad, is_left }
    }

    /// How far along X the parts of a mesh over a height are in the middle, in metres.
    fn aside_m(mesh: &MeshData, above_m: f32) -> f32 {
        let high = mesh.positions.iter().filter(|at| at[1] > above_m);
        let (sum, count) = high.fold((0.0, 0), |(sum, count), at| (sum + at[0], count + 1));
        sum / count.max(1) as f32
    }

    #[test]
    fn a_kite_flies_to_the_lee_and_ahead_over_the_water() {
        for (is_left, side) in [(true, -1.0), (false, 1.0)] {
            let mesh = kitesurfer_mesh(1, trim(0.75, is_left), Fineness::Far);
            assert!(aside_m(&mesh, 10.0) * side > 3.0);
            let kite: Vec<_> = mesh.positions.iter().filter(|at| at[1] > 10.0).collect();
            assert!(kite.iter().all(|at| at[2] < -3.0 && at[1] < 25.0));
            assert!(mesh.positions.iter().all(|at| at[1] > -0.2));
        }
    }

    #[test]
    fn a_windsurfer_leans_to_the_wind_and_the_sail_is_out_to_the_lee() {
        for (is_left, side) in [(true, -1.0), (false, 1.0)] {
            for out_rad in [0.3, 0.75, 1.3] {
                let mesh = windsurfer_mesh(2, trim(out_rad, is_left), Fineness::Middle);
                let top = mesh.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
                assert!((4.2..4.8).contains(&top), "{top}");
                // The top of the mast is to the wind.
                assert!(aside_m(&mesh, 4.2) * side < -0.5);
            }
        }
    }
}
