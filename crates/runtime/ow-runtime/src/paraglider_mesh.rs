//! What somebody looks like who soars under a paraglider: a long bent wing of cloth, the lines
//! from it, and whoever sits in the harness below.
//!
//! X is to the right of the way they go, Y up, and they go towards -Z, from where they sit.

use crate::body::{Fineness, Looks};
use crate::car_mesh::push_line;
use crate::wind_board_mesh::{CLOTHS, push_cloth, push_rider};
use ow_math::Vec3;
use ow_port_render::MeshData;

/// How far over whoever sits below it the wing is, in metres, and how far ahead of them.
const LINES_M: f32 = 7.2;
const AHEAD_M: f32 = 0.5;
/// The radius it is bent to, in metres, and how far round that it goes to each side, in radians.
const ROUND_M: f32 = 5.6;
const HALF_RAD: f32 = 0.98;
/// How deep it is from front to back in its middle and at its tips, in metres, and how thick.
const DEEP_M: (f32, f32) = (2.7, 0.9);
const THICK_M: f32 = 0.38;
/// Of how many cells it is drawn, and how many have a colour before the other comes.
const CELLS: usize = 14;
const BAND: usize = 3;
/// How many cells there are from one line to the next, and how thick a line is, in metres.
const LINE_EVERY: usize = 2;
const LINE_M: f32 = 0.018;
/// How far to each side of the middle the lines are held, and how high over the feet, in metres.
const HELD_M: (f32, f32) = (0.24, 1.3);
/// How far whoever flies leans back in the harness, in radians.
const LEANS_RAD: f32 = 0.95;
/// Where the feet of whoever hangs there are, in metres up and back.
const FEET_M: (f32, f32) = (-0.35, -0.9);
/// The harness, and the lines.
const HARNESS: [f32; 4] = [0.03, 0.035, 0.05, 1.0];
const LINE: [f32; 4] = [0.45, 0.45, 0.43, 1.0];

/// Somebody under a wing, whose looks and colours follow from a number.
pub(crate) fn paraglider_mesh(number: u64) -> MeshData {
    let mut mesh = MeshData::default();
    let [cloth, panel] = CLOTHS[number as usize % CLOTHS.len()];
    let feet = Vec3::new(0.0, FEET_M.0, FEET_M.1);
    let looks = Looks::of(number * 29 + 11);
    push_rider(
        &mut mesh,
        (feet, Vec3::Z * -1.0, LEANS_RAD),
        (cloth, looks),
        Fineness::Middle,
    );
    let held = |side: f32| Vec3::new(side * HELD_M.0, HELD_M.1 * 0.5, -0.35);
    push_line(
        &mut mesh,
        0.3,
        (Vec3::Y * 0.05, Vec3::new(0.0, 0.35, 0.3)),
        HARNESS,
    );
    // Its front and back edge, and the top of it between, so far along the span.
    let across = |cell: usize| {
        let round_rad = (cell as f32 / CELLS as f32 * 2.0 - 1.0) * HALF_RAD;
        let (sin, cos) = round_rad.sin_cos();
        let out = Vec3::new(sin, cos, 0.0);
        let middle = Vec3::new(0.0, LINES_M - ROUND_M, -AHEAD_M) + out * ROUND_M;
        let share = (round_rad / HALF_RAD).abs();
        let narrows = share.powi(3);
        let deep_m = DEEP_M.0 + (DEEP_M.1 - DEEP_M.0) * narrows;
        let thick = out * (THICK_M * (1.0 - 0.6 * narrows));
        (
            middle - Vec3::Z * (deep_m * 0.4),
            middle - Vec3::Z * (deep_m * 0.12) + thick,
            middle + Vec3::Z * (deep_m * 0.6),
        )
    };
    for cell in 0..CELLS {
        let ((front, top, back), (front_on, top_on, back_on)) = (across(cell), across(cell + 1));
        // The same from both ends.
        let from_tip = cell.min(CELLS - 1 - cell);
        let color = if (from_tip / BAND).is_multiple_of(2) {
            panel
        } else {
            cloth
        };
        push_cloth(&mut mesh, [front, front_on, top_on, top], color);
        push_cloth(&mut mesh, [top, top_on, back_on, back], color);
        push_cloth(&mut mesh, [front, front_on, back_on, back], color);
    }
    for cell in (0..=CELLS).step_by(LINE_EVERY) {
        let (front, _, back) = across(cell);
        let side = if cell * 2 < CELLS { -1.0 } else { 1.0 };
        push_line(&mut mesh, LINE_M, (held(side), front), LINE);
        push_line(&mut mesh, LINE_M, (held(side), back), LINE);
    }
    mesh.uvs.clear();
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_wing_is_over_whoever_flies_it() {
        let mesh = paraglider_mesh(3);
        let reach = |axis: usize| {
            let along = mesh.positions.iter().map(|at| at[axis]);
            along.fold((f32::MAX, f32::MIN), |(least, most), at| {
                (least.min(at), most.max(at))
            })
        };
        let ((left, right), (low, high)) = (reach(0), reach(1));
        assert!((8.5..10.5).contains(&(right - left)), "{left} to {right}");
        assert!((left + right).abs() < 0.3, "{left} to {right}");
        assert!(low > -1.6 && (6.5..8.5).contains(&high), "{low} to {high}");
        assert_eq!(mesh.positions.len(), mesh.colors.len());
        assert_eq!(mesh.positions.len(), mesh.normals.len());
        assert_ne!(mesh.colors, paraglider_mesh(4).colors);
    }
}
