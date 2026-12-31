//! Meshes made of the pieces of an assembly.

use ow_assembly::{Piece, PieceShape};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_props::Prop;
use std::f32::consts::{FRAC_PI_2, TAU};

/// How many sides a drum is drawn with.
const DRUM_SIDES: u32 = 14;
/// How many sides a dome is drawn with, and how many bands up to its top.
const DOME_SIDES: u32 = 14;
const DOME_BANDS: u32 = 5;

/// One mesh of many pieces, coloured per vertex.
pub(crate) fn pieces_mesh<'a>(pieces: impl IntoIterator<Item = &'a Piece>) -> MeshData {
    mesh_of(pieces, None)
}

/// The mesh of what gives light of some pieces that are lit, with true, or of what does not of
/// any: of a model of the library only its lamps do.
pub(crate) fn shining_mesh<'a>(
    pieces: impl IntoIterator<Item = &'a Piece>,
    shines: bool,
) -> MeshData {
    mesh_of(pieces, Some(shines))
}

fn mesh_of<'a>(pieces: impl IntoIterator<Item = &'a Piece>, shines: Option<bool>) -> MeshData {
    let mut mesh = MeshData::default();
    for piece in pieces {
        let is_prop = matches!(piece.shape, PieceShape::Prop(_));
        if !is_prop && shines.is_some_and(|shines| shines != piece.light.is_some()) {
            continue;
        }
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
            PieceShape::Prism { sides, top } => push_prism(&mut mesh, piece, sides, top),
            PieceShape::Gable { ridge } => push_gable(&mut mesh, piece, ridge),
            PieceShape::Dome => push_dome(&mut mesh, piece),
            PieceShape::Prop(prop) => push_prop(&mut mesh, piece, prop, shines),
        }
    }
    mesh
}

/// Adds a model of the library, stretched to the size of the piece: all of it, or only the
/// faces that give light or those that do not.
fn push_prop(mesh: &mut MeshData, piece: &Piece, prop: Prop, shines: Option<bool>) {
    let solid = prop.solid(piece.color);
    let it = prop.measure();
    let (middle, made) = ((it.low + it.high) * 0.5, it.high - it.low);
    let times = |size: f32, made: f32| size / made.max(1e-6);
    let times = Vec3::new(
        times(piece.size.x, made.x),
        times(piece.size.y, made.y),
        times(piece.size.z, made.z),
    );
    let is_lit = |color: [f32; 4]| piece.light.is_some() && prop.shines(color, piece.color);
    // Where each corner went, for those that are wanted.
    let mut kept: Vec<Option<u32>> = Vec::with_capacity(solid.positions.len());
    let corners = solid
        .positions
        .iter()
        .zip(&solid.normals)
        .zip(&solid.colors);
    for ((position, normal), color) in corners {
        if shines.is_some_and(|shines| shines != is_lit(*color)) {
            kept.push(None);
            continue;
        }
        kept.push(Some(mesh.positions.len() as u32));
        let at = (Vec3::from_array(*position) - middle).mul_elements(times);
        let out = piece.rotation.rotate(Vec3::from_array(*normal));
        mesh.positions
            .push((piece.center + piece.rotation.rotate(at)).to_array());
        mesh.normals.push(out.to_array());
        mesh.colors.push(*color);
    }
    for triangle in solid.indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|corner| kept.get(corner as usize).copied().flatten());
        if let (Some(a), Some(b), Some(c)) = (a, b, c) {
            mesh.indices.extend([a, b, c]);
        }
    }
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

/// Adds faces given as flat polygons of a solid one metre each way, each
/// with its corners in order round it as seen from outside.
fn push_faces(mesh: &mut MeshData, piece: &Piece, faces: &[Vec<Vec3>]) {
    let mut corners: Vec<([f32; 3], [f32; 3])> = Vec::new();
    let mut indices = Vec::new();
    for face in faces {
        let [a, b, c, ..] = face.as_slice() else {
            continue;
        };
        // The light falls on the face as it is once stretched to size.
        let grown = |at: &Vec3| at.mul_elements(piece.size);
        let normal = (grown(b) - grown(a))
            .cross(grown(c) - grown(a))
            .normalize_or(Vec3::Y)
            .to_array();
        let first = corners.len() as u32;
        corners.extend(face.iter().map(|corner| (corner.to_array(), normal)));
        for next in 1..face.len() as u32 - 1 {
            indices.extend([first, first + next, first + next + 1]);
        }
    }
    push(
        mesh,
        piece,
        corners.iter().map(|(position, normal)| (position, normal)),
        &indices,
    );
}

fn push_prism(mesh: &mut MeshData, piece: &Piece, sides: u8, top: f32) {
    let sides = usize::from(sides.max(3));
    let step = TAU / sides as f32;
    // From the middle to a corner, for a solid a metre from side to side.
    let out = 0.5 / (step * 0.5).cos();
    let rim = |corner: usize, share: f32, up: f32| {
        let angle = (corner as f32 + 0.5) * step;
        Vec3::new(angle.sin() * out * share, up, angle.cos() * out * share)
    };
    let mut faces = vec![
        (0..sides)
            .rev()
            .map(|corner| rim(corner, 1.0, -0.5))
            .collect(),
    ];
    let pointed = top < 1e-3;
    if !pointed {
        faces.push((0..sides).map(|corner| rim(corner, top, 0.5)).collect());
    }
    for side in 0..sides {
        let mut face = vec![rim(side, 1.0, -0.5), rim(side + 1, 1.0, -0.5)];
        if pointed {
            face.push(Vec3::Y * 0.5);
        } else {
            face.extend([rim(side + 1, top, 0.5), rim(side, top, 0.5)]);
        }
        faces.push(face);
    }
    push_faces(mesh, piece, &faces);
}

fn push_gable(mesh: &mut MeshData, piece: &Piece, ridge: f32) {
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * 0.5;
    let ridge = ridge.clamp(0.0, 1.0);
    let (west, east) = (at(-ridge, 1.0, 0.0), at(ridge, 1.0, 0.0));
    let (nw, ne) = (at(-1.0, -1.0, -1.0), at(1.0, -1.0, -1.0));
    let (sw, se) = (at(-1.0, -1.0, 1.0), at(1.0, -1.0, 1.0));
    let mut faces = vec![
        vec![nw, ne, se, sw],
        vec![ne, se, east].into_iter().rev().collect(),
        vec![sw, nw, west].into_iter().rev().collect(),
    ];
    if ridge > 1e-3 {
        faces.push(vec![sw, se, east, west]);
        faces.push(vec![ne, nw, west, east]);
    } else {
        faces.push(vec![sw, se, east]);
        faces.push(vec![ne, nw, west]);
    }
    push_faces(mesh, piece, &faces);
}

fn push_dome(mesh: &mut MeshData, piece: &Piece) {
    let mut corners: Vec<([f32; 3], [f32; 3])> = Vec::new();
    let mut indices = Vec::new();
    // How far out and up each band is, on a ball a metre across whose
    // upper half is stretched to a metre high.
    for band in 0..=DOME_BANDS {
        let up = band as f32 / DOME_BANDS as f32 * FRAC_PI_2;
        for side in 0..=DOME_SIDES {
            let round = side as f32 / DOME_SIDES as f32 * TAU;
            let at = Vec3::new(
                round.sin() * up.cos() * 0.5,
                up.sin() - 0.5,
                round.cos() * up.cos() * 0.5,
            );
            let size = piece.size.max(Vec3::splat(1e-3));
            let normal = Vec3::new(
                round.sin() * up.cos() / (size.x * 0.5),
                up.sin() / size.y,
                round.cos() * up.cos() / (size.z * 0.5),
            )
            .normalize_or(Vec3::Y);
            corners.push((at.to_array(), normal.to_array()));
        }
    }
    let row = DOME_SIDES + 1;
    for band in 0..DOME_BANDS {
        for side in 0..DOME_SIDES {
            let a = band * row + side;
            indices.extend([a, a + 1, a + row + 1]);
            // The last band comes to a point.
            if band + 1 < DOME_BANDS {
                indices.extend([a, a + row + 1, a + row]);
            }
        }
    }
    push(
        mesh,
        piece,
        corners.iter().map(|(position, normal)| (position, normal)),
        &indices,
    );
    let floor = (0..DOME_SIDES)
        .rev()
        .map(|side| {
            let round = side as f32 / DOME_SIDES as f32 * TAU;
            Vec3::new(round.sin() * 0.5, -0.5, round.cos() * 0.5)
        })
        .collect();
    push_faces(mesh, piece, &[floor]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_assembly::{BigWheel, WheelShape};
    use ow_math::Quat;

    /// Checks that every triangle of a piece faces away from its middle and
    /// is lit from the side it faces.
    fn faces_out(piece: &Piece, name: &str) {
        let mesh = pieces_mesh([piece]);
        for corners in mesh.indices.as_chunks::<3>().0 {
            let at = |index: u32| Vec3::from_array(mesh.positions[index as usize]);
            let (a, b, c) = (at(corners[0]), at(corners[1]), at(corners[2]));
            let face = (b - a).cross(c - a);
            if face.length() < 1e-7 {
                continue;
            }
            let middle = (a + b + c) / 3.0 - piece.center;
            assert!(face.dot(middle) > 0.0, "{name} is inside out");
            let normal = Vec3::from_array(mesh.normals[corners[0] as usize]);
            assert!(face.dot(normal) > 0.0, "{name} is lit from inside");
            assert!((normal.length() - 1.0).abs() < 1e-4);
        }
    }

    #[test]
    fn every_face_of_a_wheel_is_lit_from_outside() {
        let machine = BigWheel::new(WheelShape::default()).assembly();
        for part in machine.parts() {
            for piece in &part.pieces {
                faces_out(piece, &part.name);
            }
        }
    }

    #[test]
    fn every_shape_faces_out_and_is_the_size_asked() {
        let size = Vec3::new(4.0, 3.0, 2.0);
        for shape in [
            PieceShape::Box,
            PieceShape::Drum { top: 0.4 },
            PieceShape::Prism { sides: 4, top: 1.0 },
            PieceShape::Prism { sides: 4, top: 0.0 },
            PieceShape::Prism { sides: 8, top: 0.6 },
            PieceShape::Gable { ridge: 1.0 },
            PieceShape::Gable { ridge: 0.4 },
            PieceShape::Gable { ridge: 0.0 },
            PieceShape::Dome,
        ] {
            let name = format!("{shape:?}");
            let piece = Piece::new(shape, Vec3::new(1.0, 2.0, 3.0), size, [1.0; 4]);
            faces_out(&piece, &name);
            faces_out(&piece.turned(Quat::from_rotation_y(0.7)), &name);
            let mesh = pieces_mesh([&piece]);
            let most = mesh
                .positions
                .iter()
                .map(|at| (Vec3::from_array(*at) - piece.center).abs())
                .fold(Vec3::ZERO, Vec3::max);
            assert!((most.y - 1.5).abs() < 1e-4, "{name}: {most:?}");
            // An octagon's corners reach a little past its sides.
            assert!(most.x > 1.9 && most.x < 2.2, "{name}: {most:?}");
            assert!(most.z > 0.95 && most.z < 1.1, "{name}: {most:?}");
        }
    }
}
