//! An ice cream in its cone, as somebody holds it.

use crate::car_mesh::push_face;
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// How many sides it has.
const SIDES: u8 = 8;
/// Its rings from the tip of the cone up, each by how high it is and how far it reaches out,
/// in shares of its height and its width.
const RINGS: [(f32, f32); 7] = [
    (-0.5, 0.0),
    (0.08, 0.42),
    (0.1, 0.5),
    (0.24, 0.48),
    (0.38, 0.36),
    (0.47, 0.18),
    (0.5, 0.0),
];
/// Up to which ring it is wafer.
const WAFER_TO: usize = 2;
const WAFER: [f32; 4] = [0.55, 0.3, 0.1, 1.0];

/// One that is one unit wide and high and stands upright, with its middle at the origin. The
/// ice cream is white, for the material to colour.
pub(crate) fn ice_cream_mesh() -> MeshData {
    let mut mesh = MeshData::default();
    let at = |side: u8, (up, out): (f32, f32)| {
        let (sin, cos) = (f32::from(side) / f32::from(SIDES) * TAU).sin_cos();
        Vec3::new(cos * out, up, sin * out)
    };
    for (ring, pair) in RINGS.windows(2).enumerate() {
        let [low, high] = pair else {
            continue;
        };
        let color = if ring < WAFER_TO { WAFER } else { [1.0; 4] };
        for side in 0..SIDES {
            let next = side + 1;
            let corners = [
                at(side, *low),
                at(side, *high),
                at(next, *high),
                at(next, *low),
            ];
            push_face(&mut mesh, corners, color);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ice_cream_fills_its_box_and_faces_outwards() {
        let mesh = ice_cream_mesh();
        assert!(mesh.validate().is_ok());
        let highest = mesh.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        assert!((highest - 0.5).abs() < 1e-6);
        for (at, normal) in mesh.positions.iter().zip(&mesh.normals) {
            let out = at[0] * normal[0] + at[2] * normal[2];
            assert!(out >= -1e-6, "{at:?} {normal:?}");
        }
    }
}
