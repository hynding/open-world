//! A coin telescope: two wide barrels on a post, which anybody may look at the view through.

use crate::car_mesh::push_face;
use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// How wide, high and long a telescope is, in metres.
pub(crate) const TELESCOPE_M: Vec3 = Vec3::new(0.46, 1.5, 0.52);
/// How high the eyes of whoever looks through are over the ground, and how far ahead of
/// their feet the view is from, in metres.
pub(crate) const LOOKS_FROM_M: (f64, f64) = (1.4, 0.85);
/// The post from the ground: how high each ring is and how thick, in metres.
const POST: [(f32, f32); 6] = [
    (0.0, 0.17),
    (0.04, 0.17),
    (0.08, 0.075),
    (0.95, 0.06),
    (1.08, 0.1),
    (1.16, 0.1),
];
/// The barrels from their back to their front: how far back each ring is and how thick, in
/// metres.
const BARREL: [(f32, f32); 6] = [
    (0.26, 0.03),
    (0.2, 0.045),
    (0.12, 0.085),
    (-0.08, 0.1),
    (-0.24, 0.115),
    (-0.26, 0.095),
];
/// How far to each side of the middle a barrel is and how high, in metres.
const BARREL_AT_M: (f32, f32) = (0.105, 1.36);
const SIDES: usize = 14;
const STEEL: [f32; 4] = [0.33, 0.36, 0.38, 1.0];
const GLASS: [f32; 4] = [0.02, 0.035, 0.05, 1.0];
const PLATE: [f32; 4] = [0.6, 0.42, 0.06, 1.0];

/// The solid part of a telescope: its middle from the ground and its size, in metres.
pub(crate) fn telescope_solids() -> [(Vec3, Vec3); 1] {
    [(
        Vec3::Y * (TELESCOPE_M.y * 0.5),
        Vec3::new(0.34, TELESCOPE_M.y, 0.4),
    )]
}

/// Adds a round thing through rings, each given by its middle and how thick it is. `out` says
/// which way from the middle a turn of so many radians is.
fn push_round(mesh: &mut MeshData, rings: &[(Vec3, f32)], out: impl Fn(f32) -> Vec3) {
    let corner = |(middle, thick): (Vec3, f32), side: usize| {
        middle + out(side as f32 / SIDES as f32 * TAU) * thick
    };
    for pair in rings.windows(2) {
        let &[from, to] = pair else { continue };
        for side in 0..SIDES {
            let next = side + 1;
            let corners = [
                corner(from, side),
                corner(to, side),
                corner(to, next),
                corner(from, next),
            ];
            push_face(mesh, corners, STEEL);
        }
    }
}

/// Adds a telescope that looks towards -Z, whose foot is at `floor`.
pub(crate) fn push_telescope(mesh: &mut MeshData, floor: f32) {
    let post = POST.map(|(up, thick)| (Vec3::Y * (floor + up), thick));
    push_round(mesh, &post, |turn| Vec3::new(turn.cos(), 0.0, turn.sin()));
    let (aside_m, up_m) = BARREL_AT_M;
    push_box(
        mesh,
        Vec3::new(0.0, floor + up_m - 0.1, 0.0),
        Vec3::new(0.24, 0.22, 0.26),
        shade(STEEL, 0.85),
    );
    // Where the coin goes in.
    push_box(
        mesh,
        Vec3::new(0.0, floor + up_m - 0.13, 0.135),
        Vec3::new(0.13, 0.09, 0.012),
        PLATE,
    );
    for side in [-1.0_f32, 1.0] {
        let middle = Vec3::new(side * aside_m, floor + up_m, 0.0);
        let rings = BARREL.map(|(back, thick)| (middle + Vec3::Z * back, thick));
        push_round(mesh, &rings, |turn| Vec3::new(turn.cos(), turn.sin(), 0.0));
        for (back, thick, way) in [(-0.245, 0.1, -1.0), (0.255, 0.032, 1.0)] {
            for part in 0..SIDES {
                let at = |side: usize| {
                    let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
                    middle + Vec3::new(cos * thick * way, sin * thick, back)
                };
                let centre = middle + Vec3::Z * back;
                push_face(mesh, [centre, at(part), at(part + 1), centre], GLASS);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_telescope_is_as_large_as_it_says_and_is_seen_from_outside() {
        let mut mesh = MeshData::default();
        push_telescope(&mut mesh, 0.0);
        for at in &mesh.positions {
            let size = TELESCOPE_M * 0.5;
            assert!(at[0].abs() <= size.x && at[2].abs() <= size.z + 0.001);
            assert!((-0.001..=TELESCOPE_M.y).contains(&at[1]), "{at:?}");
        }
        // The post looks out from its middle.
        let low = mesh.positions.iter().zip(&mesh.normals);
        for (at, normal) in low.filter(|(at, _)| (0.05..0.9).contains(&at[1])) {
            assert!(at[0] * normal[0] + at[2] * normal[2] > -0.001);
        }
    }
}
