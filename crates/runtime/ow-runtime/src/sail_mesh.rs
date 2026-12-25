//! The look of a sailing dinghy: an open hull with a pointed bow, a mast, and
//! a sail on its boom, which is drawn apart because the wind turns it.

use crate::car_mesh::{push_face, push_post};
use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

const CLOTH: [f32; 4] = [0.93, 0.93, 0.9, 1.0];
const SPAR: [f32; 4] = [0.62, 0.63, 0.65, 1.0];
const BAND: [f32; 4] = [0.08, 0.2, 0.42, 1.0];

/// The hull from the bow to the stern: how far behind the middle, as a share
/// of the length, half the width at the edge and at the bottom, as shares of
/// half the width, and how high the bottom is, as a share of the height.
const RINGS: [(f32, f32, f32, f32); 6] = [
    (-0.5, 0.03, 0.01, 0.35),
    (-0.38, 0.5, 0.2, 0.1),
    (-0.2, 0.86, 0.55, 0.0),
    (0.05, 1.0, 0.72, 0.0),
    (0.3, 0.96, 0.7, 0.03),
    (0.5, 0.82, 0.62, 0.1),
];
/// How high the floor of the well is, as a share of the height.
const WELL_SHARE: f32 = 0.42;
/// How far ahead of the middle the mast stands, as a share of the length.
const MAST_AHEAD_SHARE: f32 = 0.17;
/// The mast, the boom's length and its height over the foot of the mast, as
/// shares of the boat's length.
const MAST_SHARE: f32 = 1.4;
const BOOM_SHARE: f32 = 0.6;
const BOOM_UP_SHARE: f32 = 0.22;

/// Adds the hull of a dinghy of `size` with its lowest point at `floor`.
pub(crate) fn push_dinghy(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let (half, h, l) = (size.x * 0.5, size.y, size.z);
    let at = |ring: usize, side: f32, up: usize| {
        let (back, edge, bottom, low) = RINGS[ring];
        let (wide, high) = match up {
            0 => (bottom, low),
            1 => (edge, 1.0),
            // The well, a little in from the edge.
            _ => (edge * 0.86, 1.0),
        };
        Vec3::new(side * wide * half, floor + high * h, back * l)
    };
    let well = floor + WELL_SHARE * h;
    let down = |point: Vec3| Vec3::new(point.x, well.max(floor), point.z);
    for ring in 0..RINGS.len() - 1 {
        let next = ring + 1;
        // The bottom.
        push_face(
            mesh,
            [
                at(ring, -1.0, 0),
                at(ring, 1.0, 0),
                at(next, 1.0, 0),
                at(next, -1.0, 0),
            ],
            shade(color, 0.7),
        );
        for side in [-1.0_f32, 1.0] {
            let turned = |corners: [Vec3; 4]| {
                let [a, b, c, d] = corners;
                if side > 0.0 { corners } else { [d, c, b, a] }
            };
            let (low, edge) = (at(ring, side, 0), at(ring, side, 1));
            let (low_next, edge_next) = (at(next, side, 0), at(next, side, 1));
            push_face(mesh, turned([low, edge, edge_next, low_next]), color);
            let (rim, rim_next) = (at(ring, side, 2), at(next, side, 2));
            push_face(mesh, turned([edge, rim, rim_next, edge_next]), BAND);
            push_face(
                mesh,
                turned([rim, down(rim), down(rim_next), rim_next]),
                shade(color, 0.6),
            );
        }
        push_face(
            mesh,
            [
                down(at(ring, -1.0, 2)),
                down(at(next, -1.0, 2)),
                down(at(next, 1.0, 2)),
                down(at(ring, 1.0, 2)),
            ],
            shade(color, 0.75),
        );
    }
    let last = RINGS.len() - 1;
    push_face(
        mesh,
        [
            at(last, -1.0, 0),
            at(last, 1.0, 0),
            at(last, 1.0, 1),
            at(last, -1.0, 1),
        ],
        color,
    );
    push_face(
        mesh,
        [
            down(at(last, 1.0, 2)),
            down(at(last, -1.0, 2)),
            at(last, -1.0, 2),
            at(last, 1.0, 2),
        ],
        shade(color, 0.6),
    );
    // The thwart across it, which the sheet runs over.
    push_box(
        mesh,
        Vec3::new(0.0, floor + h * 0.75, l * 0.12),
        Vec3::new(size.x * 0.84, h * 0.08, l * 0.06),
        shade(color, 0.85),
    );
}

/// Where the foot of the mast is, from the origin of a dinghy of `size` whose
/// keel is `ground_drop` metres below it.
pub(crate) fn mast_foot(size: Vec3, ground_drop: f32) -> Vec3 {
    Vec3::new(
        0.0,
        size.y * WELL_SHARE - ground_drop,
        -size.z * MAST_AHEAD_SHARE,
    )
}

/// The mast, boom and sail of a dinghy `length_m` long. Its origin is the foot
/// of the mast, and the boom points straight back: turned to starboard about
/// Y, it is out on that side.
pub(crate) fn rig_mesh(length_m: f32) -> MeshData {
    let mut mesh = MeshData::default();
    let (top, boom) = (length_m * MAST_SHARE, length_m * BOOM_SHARE);
    let foot = length_m * BOOM_UP_SHARE;
    push_post(&mut mesh, Vec3::ZERO, Vec3::new(0.0, top, 0.0), SPAR);
    push_post(
        &mut mesh,
        Vec3::new(0.0, foot, 0.0),
        Vec3::new(0.0, foot, boom),
        SPAR,
    );
    // The leech runs out a little beyond the straight line to the head.
    let edge = |up: f32| {
        let out = (1.0 - up) * (1.0 + 0.55 * up);
        Vec3::new(
            0.0,
            foot + 0.06 + (top - foot - 0.1) * up,
            0.05 + (boom - 0.1) * out,
        )
    };
    let rows = 8;
    for row in 0..rows {
        let (low, high) = (row as f32 / rows as f32, (row + 1) as f32 / rows as f32);
        let luff = |up: f32| Vec3::new(0.0, edge(up).y, 0.03);
        let corners = [luff(low), edge(low), edge(high), luff(high)];
        let [a, b, c, d] = corners;
        let color = if row == 2 { BAND } else { CLOTH };
        push_face(&mut mesh, corners, color);
        push_face(&mut mesh, [d, c, b, a], color);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sail_hangs_behind_the_mast_and_is_seen_from_both_sides() {
        let mesh = rig_mesh(4.2);
        let high = mesh.positions.iter().map(|p| p[1]).fold(0.0, f32::max);
        assert!((5.5..6.2).contains(&high), "{high}");
        assert!(mesh.positions.iter().all(|p| p[2] > -0.1 && p[2] < 2.7));
        for side in [-1.0, 1.0] {
            assert!(
                mesh.normals
                    .iter()
                    .zip(&mesh.colors)
                    .any(|(normal, color)| *color == CLOTH && normal[0] * side > 0.9)
            );
        }
        let foot = mast_foot(Vec3::new(1.6, 0.65, 4.2), 0.2);
        assert!(foot.y > 0.0 && foot.z < 0.0);
    }
}
