//! Big wheels put down in the world.
//!
//! The server turns them and the viewer draws them, so both are given the
//! same list. Where the map has a plain block standing in for the wheel,
//! both leave the block out.

use ow_assembly::{Piece, PieceShape, WheelShape};
use ow_built::{BuiltTile, GeoPoint};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, Quat, Transform, Vec3};
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// A building that covers more than this is not a block standing in for a
/// wheel, in square metres.
const BLOCK_MOST_M2: f64 = 400.0;
/// How many sides a drum is drawn with.
const DRUM_SIDES: u32 = 14;

/// A big wheel and where it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedWheel {
    /// What it is called.
    pub name: String,
    /// The ground under the middle of its axle.
    pub foot: Geodetic,
    /// The compass direction its axle points, in radians.
    pub facing_rad: f64,
    /// Its size and colours.
    pub shape: WheelShape,
}

impl PlacedWheel {
    /// Where something is in the world, given where it is from the foot of
    /// the wheel in metres (X along the wheel, Y up, Z along the axle) and
    /// how it is turned there.
    pub fn place(&self, at: Vec3, rotation: Quat) -> Transform {
        let frame = LocalFrame::at(self.foot);
        let turn = frame.orientation() * DQuat::from_rotation_y(-self.facing_rad);
        Transform::from_translation(frame.origin + turn.rotate(at.as_dvec3()))
            .with_rotation(turn.as_quat() * rotation)
    }
}

/// Leaves out of a tile the blocks that stand where the wheels do.
pub(crate) fn make_room(tile: &mut BuiltTile, wheels: &[PlacedWheel]) {
    for wheel in wheels {
        let at = GeoPoint::new(
            wheel.foot.longitude_rad.to_degrees(),
            wheel.foot.latitude_rad.to_degrees(),
        );
        tile.leave_out_building(at, BLOCK_MOST_M2);
    }
}

/// One mesh of many pieces, coloured per vertex.
pub(crate) fn pieces_mesh<'a>(pieces: impl IntoIterator<Item = &'a Piece>) -> MeshData {
    let mut mesh = MeshData::default();
    for piece in pieces {
        match piece.shape {
            PieceShape::Box => {
                let unit = crate::cuboid_mesh();
                push(
                    &mut mesh,
                    piece,
                    unit.positions.iter().zip(&unit.normals),
                    &unit.indices,
                );
            }
            PieceShape::Drum { top } => push_drum(&mut mesh, piece, top),
        }
    }
    mesh
}

/// Adds corners given for a solid one metre each way.
fn push<'a>(
    mesh: &mut MeshData,
    piece: &Piece,
    corners: impl Iterator<Item = (&'a [f32; 3], &'a [f32; 3])>,
    indices: &[u32],
) {
    let base = mesh.positions.len() as u32;
    for (position, normal) in corners {
        let at = Vec3::new(
            position[0] * piece.size.x,
            position[1] * piece.size.y,
            position[2] * piece.size.z,
        );
        let out = piece
            .rotation
            .rotate(Vec3::new(normal[0], normal[1], normal[2]));
        mesh.positions
            .push((piece.center + piece.rotation.rotate(at)).to_array());
        mesh.normals.push(out.to_array());
        mesh.colors.push(piece.color);
    }
    mesh.indices
        .extend(indices.iter().map(|index| base + index));
}

fn push_drum(mesh: &mut MeshData, piece: &Piece, top: f32) {
    // The wall leans in by this much for each metre up, which tilts the
    // light on it.
    let lean = piece.size.x * 0.5 * (1.0 - top) / piece.size.y.max(1e-3);
    let mut corners: Vec<([f32; 3], [f32; 3])> = Vec::new();
    let mut indices = Vec::new();
    for side in 0..DRUM_SIDES {
        let (a, b) = (
            side as f32 / DRUM_SIDES as f32 * TAU,
            (side + 1) as f32 / DRUM_SIDES as f32 * TAU,
        );
        let rim = |angle: f32, up: f32| {
            let radius = if up > 0.0 { top * 0.5 } else { 0.5 };
            [angle.cos() * radius, up, angle.sin() * radius]
        };
        let out = |angle: f32| {
            Vec3::new(angle.cos(), lean, angle.sin())
                .normalize_or(Vec3::Y)
                .to_array()
        };
        let first = corners.len() as u32;
        for (angle, up) in [(a, -0.5), (b, -0.5), (b, 0.5), (a, 0.5)] {
            corners.push((rim(angle, up), out(angle)));
        }
        indices.extend([0, 2, 1, 0, 3, 2].map(|corner| first + corner));
        for (up, normal) in [(0.5, [0.0, 1.0, 0.0]), (-0.5, [0.0, -1.0, 0.0])] {
            let first = corners.len() as u32;
            corners.push(([0.0, up, 0.0], normal));
            corners.push((rim(a, up), normal));
            corners.push((rim(b, up), normal));
            indices.extend(if up > 0.0 {
                [first, first + 2, first + 1]
            } else {
                [first, first + 1, first + 2]
            });
        }
    }
    push(
        mesh,
        piece,
        corners.iter().map(|(position, normal)| (position, normal)),
        &indices,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_assembly::BigWheel;

    fn placed() -> PlacedWheel {
        PlacedWheel {
            name: "Test wheel".to_owned(),
            foot: Geodetic::from_degrees(34.0, -118.5, 7.0),
            facing_rad: std::f64::consts::FRAC_PI_2,
            shape: WheelShape::default(),
        }
    }

    #[test]
    fn a_wheel_whose_axle_points_east_stands_north_and_south() {
        let wheel = placed();
        let frame = LocalFrame::at(wheel.foot);
        let along = wheel.place(Vec3::X * 3.0, Quat::IDENTITY);
        let local = frame.to_local(along.translation);
        assert!((local.z.abs() - 3.0).abs() < 1e-5, "{local:?}");
        let up = wheel.place(Vec3::Y * 5.0, Quat::IDENTITY);
        assert!((Geodetic::from_ecef(up.translation).height_m - 12.0).abs() < 1e-3);
    }

    #[test]
    fn every_face_of_a_wheel_is_lit_from_outside() {
        let machine = BigWheel::new(WheelShape::default()).assembly();
        for part in machine.parts() {
            for piece in &part.pieces {
                let mesh = pieces_mesh([piece]);
                for corners in mesh.indices.as_chunks::<3>().0 {
                    let at = |index: u32| {
                        let p = mesh.positions[index as usize];
                        Vec3::new(p[0], p[1], p[2])
                    };
                    let (a, b, c) = (at(corners[0]), at(corners[1]), at(corners[2]));
                    let face = (b - a).cross(c - a);
                    if face.length() < 1e-7 {
                        continue;
                    }
                    let middle = (a + b + c) / 3.0 - piece.center;
                    assert!(face.dot(middle) > 0.0, "{} is inside out", part.name);
                    let n = mesh.normals[corners[0] as usize];
                    assert!(face.dot(Vec3::new(n[0], n[1], n[2])) > 0.0);
                }
            }
        }
    }
}
