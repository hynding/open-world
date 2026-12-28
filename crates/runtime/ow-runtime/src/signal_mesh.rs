//! How a traffic light is drawn: a steel pole beside the road, an arm that reaches over the
//! lanes, and two heads of three lenses, one at the end of the arm and one on the pole.
//!
//! It faces -Z, toward the drivers, so the lanes they come on are to its +X.

use crate::car_mesh::push_line;
use crate::primitives::push_box;
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// Galvanised steel, the heads and the plates behind them, and the box with the button for
/// people on foot, as linear red, green, blue and alpha.
const STEEL: [f32; 4] = [0.3, 0.32, 0.32, 1.0];
const HOUSING: [f32; 4] = [0.018, 0.02, 0.018, 1.0];
const PLATE: [f32; 4] = [0.028, 0.03, 0.028, 1.0];
const BUTTON_BOX: [f32; 4] = [0.75, 0.5, 0.03, 1.0];
/// The lenses from the top: red, yellow and green, lit.
const LENSES: [[f32; 4]; 3] = [
    [1.0, 0.06, 0.03, 1.0],
    [1.0, 0.6, 0.03, 1.0],
    [0.05, 1.0, 0.4, 1.0],
];
/// How bright a lens is that is not lit, as a share of one that is.
const UNLIT: f32 = 0.07;
/// The radius of the pole at its foot and at its top, and how thick the arm is, in metres.
const POLE_M: (f32, f32) = (0.12, 0.08);
const ARM_THICK_M: f32 = 0.11;
/// The side and the height of the plate the pole stands on, in metres.
const FOOT_M: (f32, f32) = (0.42, 0.07);
/// How far the arm reaches over the road and how much it rises, and how far under the top of
/// the pole it begins, in metres.
const ARM_M: (f32, f32) = (4.3, 0.25);
const ARM_UNDER_TOP_M: f32 = 0.35;
/// The middle of the head on the arm, as metres from the end of the arm; and the height of the
/// middle of the one on the pole.
const FROM_END_M: f32 = 0.35;
const LOW_HEAD_M: f32 = 3.0;
/// The width, height and depth of a head, and how far the plate behind it goes past it, in
/// metres.
const HEAD_M: Vec3 = Vec3::new(0.34, 1.02, 0.2);
const PLATE_PAST_M: f32 = 0.11;
/// The radius of a lens, and how far its hood stands out over it, in metres.
const LENS_M: f32 = 0.125;
const HOOD_M: f32 = 0.2;
/// The number of sides of the pole, of a lens and of a hood.
const POLE_SIDES: usize = 8;
const LENS_SIDES: usize = 14;
const HOOD_SIDES: usize = 6;
/// How far before a lens the light of it is drawn, in metres.
const LIT_BEFORE_M: f32 = 0.006;
/// The height of the button for people on foot, and the width, height and depth of its box, in
/// metres.
const BUTTON_M: f32 = 1.05;
const BUTTON_BOX_M: Vec3 = Vec3::new(0.13, 0.26, 0.09);

/// Where the middles of the two heads are, over a floor, for a pole of a height.
fn heads(high_m: f32, floor: f32) -> [Vec3; 2] {
    let arm_y = floor + high_m - ARM_UNDER_TOP_M + ARM_M.1;
    [
        Vec3::new(
            ARM_M.0 - FROM_END_M,
            arm_y - 0.1,
            -ARM_THICK_M - HEAD_M.z * 0.5,
        ),
        Vec3::new(0.0, floor + LOW_HEAD_M, -POLE_M.0 - HEAD_M.z * 0.5),
    ]
}

/// The middle of a lens of a head, counted from the top.
fn lens_at(head: Vec3, index: usize) -> Vec3 {
    let third = HEAD_M.y / 3.0;
    head + Vec3::new(0.0, third * (1.0 - index as f32), -HEAD_M.z * 0.5 - 0.004)
}

fn corner(mesh: &mut MeshData, at: Vec3, normal: Vec3, color: [f32; 4]) -> u32 {
    mesh.positions.push(at.to_array());
    mesh.normals.push(normal.to_array());
    mesh.colors.push(color);
    mesh.positions.len() as u32 - 1
}

/// Adds a round lens that faces -Z.
fn push_lens(mesh: &mut MeshData, middle: Vec3, color: [f32; 4]) {
    let hub = corner(mesh, middle, -Vec3::Z, color);
    let rim: Vec<u32> = (0..LENS_SIDES)
        .map(|side| {
            let around = TAU * side as f32 / LENS_SIDES as f32;
            let at = middle + Vec3::new(around.cos(), around.sin(), 0.0) * LENS_M;
            corner(mesh, at, -Vec3::Z, color)
        })
        .collect();
    for (side, &a) in rim.iter().enumerate() {
        let b = rim[(side + 1) % LENS_SIDES];
        // Anticlockwise as the drivers see it, who look the other way.
        mesh.indices.extend([hub, b, a]);
    }
}

/// Adds the hood over a lens: the upper part of a tube, seen from both sides.
fn push_hood(mesh: &mut MeshData, middle: Vec3) {
    let radius = LENS_M * 1.12;
    for side in 0..HOOD_SIDES {
        let at = |step: usize| {
            let around = -0.35 + (std::f32::consts::PI + 0.7) * step as f32 / HOOD_SIDES as f32;
            Vec3::new(around.cos(), around.sin(), 0.0)
        };
        let (a, b) = (at(side), at(side + 1));
        // Shorter at its two sides than on top.
        let out = |way: Vec3| -Vec3::Z * HOOD_M * (0.45 + 0.55 * way.y.max(0.0));
        let quad = [
            middle + a * radius,
            middle + b * radius,
            middle + b * radius + out(b),
            middle + a * radius + out(a),
        ];
        for sign in [1.0_f32, -1.0] {
            let normal = (a + b).normalize_or(Vec3::Y) * sign;
            let [p, q, r, s] = quad.map(|at| corner(mesh, at, normal, HOUSING));
            if sign > 0.0 {
                mesh.indices.extend([p, r, q, p, s, r]);
            } else {
                mesh.indices.extend([p, q, r, p, r, s]);
            }
        }
    }
}

/// Adds the pole, round and thinner toward its top.
fn push_pole(mesh: &mut MeshData, high_m: f32, floor: f32) {
    let ring = |mesh: &mut MeshData, up: f32, radius: f32| -> Vec<u32> {
        (0..=POLE_SIDES)
            .map(|side| {
                let around = TAU * side as f32 / POLE_SIDES as f32;
                let out = Vec3::new(around.cos(), 0.0, around.sin());
                corner(mesh, out * radius + Vec3::Y * (floor + up), out, STEEL)
            })
            .collect()
    };
    let (low, high) = (ring(mesh, 0.0, POLE_M.0), ring(mesh, high_m, POLE_M.1));
    for (low, high) in low.windows(2).zip(high.windows(2)) {
        if let (&[a, b], &[c, d]) = (low, high) {
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    let lid = Vec3::new(0.0, floor + high_m, 0.0);
    push_box(mesh, lid, Vec3::splat(POLE_M.1 * 1.5), STEEL);
    push_box(
        mesh,
        Vec3::new(0.0, floor + FOOT_M.1 * 0.5, 0.0),
        Vec3::new(FOOT_M.0, FOOT_M.1, FOOT_M.0),
        STEEL,
    );
}

/// Adds a traffic light `high_m` metres high that stands on `floor`, with the lens `lit`
/// counted from the top alight, if any is.
pub(crate) fn push_signal(mesh: &mut MeshData, high_m: f32, floor: f32, lit: Option<usize>) {
    push_pole(mesh, high_m, floor);
    let from = Vec3::new(0.0, floor + high_m - ARM_UNDER_TOP_M, 0.0);
    let to = from + Vec3::new(ARM_M.0, ARM_M.1, 0.0);
    push_line(mesh, ARM_THICK_M, (from, to), STEEL);
    push_box(
        mesh,
        Vec3::new(0.0, floor + BUTTON_M, -POLE_M.0 - BUTTON_BOX_M.z * 0.4),
        BUTTON_BOX_M,
        BUTTON_BOX,
    );
    push_box(
        mesh,
        Vec3::new(0.0, floor + BUTTON_M, -POLE_M.0 - BUTTON_BOX_M.z * 0.95),
        Vec3::new(0.05, 0.05, 0.02),
        STEEL,
    );
    for head in heads(high_m, floor) {
        let past = Vec3::new(PLATE_PAST_M, PLATE_PAST_M, 0.0) * 2.0;
        push_box(
            mesh,
            head + Vec3::Z * HEAD_M.z * 0.3,
            Vec3::new(HEAD_M.x, HEAD_M.y, 0.02) + past,
            PLATE,
        );
        push_box(mesh, head, HEAD_M, HOUSING);
        for (index, lens) in LENSES.iter().enumerate() {
            let bright = if Some(index) == lit { 1.0 } else { UNLIT };
            let [r, g, b, a] = *lens;
            let color = [r * bright, g * bright, b * bright, a];
            let at = lens_at(head, index);
            push_lens(mesh, at, color);
            push_hood(mesh, at);
        }
    }
}

/// The light of the lit lenses alone, to be drawn over them, for a traffic light `high_m`
/// metres high that stands on `floor`.
pub(crate) fn signal_light_mesh(high_m: f32, floor: f32, lit: usize) -> MeshData {
    let mut mesh = MeshData::default();
    let color = LENSES.get(lit).copied().unwrap_or(LENSES[0]);
    for head in heads(high_m, floor) {
        let at = lens_at(head, lit) - Vec3::Z * LIT_BEFORE_M;
        push_lens(&mut mesh, at, color);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_traffic_light_reaches_over_the_lanes_high_enough_for_a_bus() {
        let mut mesh = MeshData::default();
        push_signal(&mut mesh, 5.6, -2.8, Some(0));
        mesh.validate().unwrap();
        let over_road = |at: &&[f32; 3]| at[0] > 0.5;
        let lowest = mesh.positions.iter().filter(over_road).map(|at| at[1]);
        assert!(lowest.fold(f32::MAX, f32::min) + 2.8 > 4.4);
        let farthest = mesh.positions.iter().map(|at| at[0]).fold(0.0, f32::max);
        assert!((3.8..5.0).contains(&farthest), "{farthest}");
        assert!(mesh.indices.len() / 3 < 900, "{}", mesh.indices.len() / 3);
    }

    #[test]
    fn faces_look_the_way_their_light_says() {
        let mut mesh = MeshData::default();
        push_signal(&mut mesh, 5.6, 0.0, None);
        for lit in 0..3 {
            let light = signal_light_mesh(5.6, 0.0, lit);
            light.validate().unwrap();
            assert!(light.normals.iter().all(|normal| normal[2] < -0.9));
            let from = mesh.positions.len() as u32;
            mesh.positions.extend(&light.positions);
            mesh.normals.extend(&light.normals);
            mesh.colors.extend(&light.colors);
            mesh.indices.extend(light.indices.iter().map(|i| i + from));
        }
        for face in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[face[i] as usize]));
            let normal = Vec3::from_array(mesh.normals[face[0] as usize]);
            assert!((b - a).cross(c - a).dot(normal) >= 0.0, "{a:?} {b:?} {c:?}");
        }
    }
}
