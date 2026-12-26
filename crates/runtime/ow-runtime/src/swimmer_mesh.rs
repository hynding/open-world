//! How animals that live in the sea are drawn: a smooth body of rings from the
//! nose to the tail, dark above and pale below, with thin fins.

use crate::car_mesh::push_face;
use crate::primitives::shade;
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::StandIn;
use std::f32::consts::TAU;

/// How many corners a ring of the body has.
const SIDES: usize = 16;
/// How much of the way from the back to the belly the skin is dark for.
const DARK_SHARE: f32 = 0.55;

/// A ring of a body: how far along it is from the nose at 0 to the end at 1,
/// half its width as a share of the whole width, and its underside and its back
/// as shares of the whole height.
type Ring = (f32, f32, f32, f32);

/// A fin: its two ends at the body and its tip, each across, up and along as
/// shares of the whole width, height and length. Across is given for the right
/// side, and one that is not in the middle has a twin on the left.
type Fin = [(f32, f32, f32); 4];

/// What an animal is made of.
struct Shape {
    rings: &'static [Ring],
    fins: &'static [Fin],
    /// The colour of its underside, as linear red, green, blue and alpha.
    belly: [f32; 4],
}

const DOLPHIN: Shape = Shape {
    rings: &[
        (0.0, 0.03, 0.3, 0.34),
        (0.05, 0.08, 0.26, 0.38),
        (0.08, 0.15, 0.2, 0.52),
        (0.16, 0.32, 0.08, 0.68),
        (0.35, 0.42, 0.0, 0.76),
        (0.52, 0.36, 0.02, 0.74),
        (0.75, 0.18, 0.18, 0.58),
        (0.93, 0.05, 0.34, 0.44),
    ],
    fins: &[
        [
            (0.0, 0.7, 0.46),
            (0.0, 0.7, 0.6),
            (0.0, 1.0, 0.62),
            (0.0, 1.0, 0.6),
        ],
        [
            (0.05, 0.4, 0.9),
            (0.05, 0.4, 0.95),
            (0.5, 0.4, 1.0),
            (0.5, 0.4, 0.98),
        ],
        [
            (0.3, 0.16, 0.26),
            (0.3, 0.16, 0.34),
            (0.5, 0.0, 0.42),
            (0.5, 0.0, 0.4),
        ],
    ],
    belly: [0.62, 0.62, 0.6, 1.0],
};

const WHALE: Shape = Shape {
    rings: &[
        (0.0, 0.08, 0.42, 0.55),
        (0.06, 0.2, 0.22, 0.7),
        (0.16, 0.32, 0.08, 0.86),
        (0.35, 0.4, 0.0, 0.99),
        (0.52, 0.36, 0.04, 0.97),
        (0.7, 0.24, 0.18, 0.84),
        (0.86, 0.1, 0.36, 0.7),
        (0.95, 0.04, 0.46, 0.58),
    ],
    // A gray whale has no fin on its back, only knuckles along the tail.
    fins: &[
        [
            (0.0, 0.84, 0.7),
            (0.0, 0.76, 0.8),
            (0.0, 0.84, 0.77),
            (0.0, 0.89, 0.72),
        ],
        [
            (0.03, 0.52, 0.91),
            (0.03, 0.52, 0.96),
            (0.5, 0.52, 1.0),
            (0.5, 0.52, 0.97),
        ],
        [
            (0.3, 0.2, 0.22),
            (0.3, 0.2, 0.3),
            (0.5, 0.02, 0.38),
            (0.5, 0.02, 0.34),
        ],
    ],
    belly: [0.2, 0.21, 0.22, 1.0],
};

const SEA_LION: Shape = Shape {
    rings: &[
        (0.0, 0.05, 0.7, 0.8),
        (0.05, 0.11, 0.66, 0.96),
        (0.12, 0.14, 0.58, 1.0),
        (0.22, 0.18, 0.34, 0.92),
        (0.34, 0.28, 0.1, 0.8),
        (0.5, 0.29, 0.02, 0.68),
        (0.72, 0.18, 0.08, 0.46),
        (0.9, 0.06, 0.16, 0.3),
    ],
    fins: &[
        [
            (0.22, 0.2, 0.34),
            (0.22, 0.2, 0.44),
            (0.5, 0.0, 0.56),
            (0.48, 0.0, 0.5),
        ],
        [
            (0.03, 0.22, 0.86),
            (0.03, 0.22, 0.92),
            (0.24, 0.2, 1.0),
            (0.12, 0.2, 1.0),
        ],
    ],
    belly: [0.2, 0.13, 0.08, 1.0],
};

const SHARK: Shape = Shape {
    rings: &[
        (0.0, 0.04, 0.34, 0.38),
        (0.07, 0.2, 0.18, 0.5),
        (0.2, 0.36, 0.04, 0.62),
        (0.38, 0.4, 0.0, 0.66),
        (0.55, 0.3, 0.06, 0.6),
        (0.75, 0.14, 0.2, 0.48),
        (0.9, 0.05, 0.3, 0.4),
    ],
    fins: &[
        [
            (0.0, 0.6, 0.34),
            (0.0, 0.58, 0.48),
            (0.0, 1.0, 0.5),
            (0.0, 1.0, 0.47),
        ],
        [
            (0.0, 0.36, 0.88),
            (0.0, 0.32, 0.93),
            (0.0, 0.86, 1.0),
            (0.0, 0.86, 0.98),
        ],
        [
            (0.0, 0.32, 0.93),
            (0.0, 0.36, 0.88),
            (0.0, 0.02, 0.95),
            (0.0, 0.02, 0.97),
        ],
        [
            (0.3, 0.18, 0.26),
            (0.3, 0.18, 0.36),
            (0.5, 0.08, 0.46),
            (0.5, 0.08, 0.44),
        ],
    ],
    belly: [0.7, 0.7, 0.68, 1.0],
};

/// Adds an animal of the sea in the box `size`, in metres, that stands on
/// `floor`, nose towards -Z. Anything that is not one is drawn as a dolphin.
pub(crate) fn push_swimmer(
    mesh: &mut MeshData,
    kind: StandIn,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
) {
    let shape = match kind {
        StandIn::Whale => WHALE,
        StandIn::SeaLion => SEA_LION,
        StandIn::Shark => SHARK,
        _ => DOLPHIN,
    };
    push_body(mesh, shape.rings, size, floor, (color, shape.belly));
    let place = |(across, up, along): (f32, f32, f32), side: f32| {
        Vec3::new(
            across * side * size.x,
            floor + up * size.y,
            (along - 0.5) * size.z,
        )
    };
    let dark = shade(color, 0.8);
    for fin in shape.fins {
        let in_middle = fin.iter().all(|(across, _, _)| *across == 0.0);
        let sides: &[f32] = if in_middle { &[1.0] } else { &[1.0, -1.0] };
        for side in sides {
            let [a, b, c, d] = fin.map(|corner| place(corner, *side));
            // Seen from both sides.
            push_face(mesh, [a, b, c, d], dark);
            push_face(mesh, [d, c, b, a], dark);
        }
    }
}

fn push_body(
    mesh: &mut MeshData,
    rings: &[Ring],
    size: Vec3,
    floor: f32,
    (back, belly): ([f32; 4], [f32; 4]),
) {
    let base = mesh.positions.len() as u32;
    let at = |(along, wide, low, high): Ring, corner: usize| {
        let (sin, cos) = (corner as f32 / SIDES as f32 * TAU).sin_cos();
        let middle = (low + high) * 0.5;
        Vec3::new(
            cos * wide * size.x,
            floor + (middle + sin * (high - low) * 0.5) * size.y,
            (along - 0.5) * size.z,
        )
    };
    for (index, ring) in rings.iter().enumerate() {
        let before = rings.get(index.wrapping_sub(1)).unwrap_or(ring);
        let after = rings.get(index + 1).unwrap_or(ring);
        for corner in 0..SIDES {
            let here = at(*ring, corner);
            // Square to the way along the skin and the way round it.
            let along = at(*after, corner) - at(*before, corner);
            let round = at(*ring, corner + 1) - at(*ring, corner + SIDES - 1);
            let normal = round.cross(along).normalize_or(Vec3::Y);
            mesh.positions.push(here.to_array());
            mesh.normals.push(normal.to_array());
            let up = (corner as f32 / SIDES as f32 * TAU).sin();
            let dark = up * 0.5 + 0.5 > 1.0 - DARK_SHARE;
            mesh.colors.push(if dark { back } else { belly });
        }
    }
    let sides = SIDES as u32;
    for ring in 0..rings.len().saturating_sub(1) as u32 {
        for corner in 0..sides {
            let next = (corner + 1) % sides;
            let (a, b) = (base + ring * sides + corner, base + ring * sides + next);
            let (c, d) = (a + sides, b + sides);
            mesh.indices.extend([a, b, d, a, d, c]);
        }
    }
    // The nose and the end of the tail are closed.
    let ends = [
        (rings.first(), 0, -Vec3::Z, false),
        (
            rings.last(),
            rings.len().saturating_sub(1) as u32,
            Vec3::Z,
            true,
        ),
    ];
    for (ring, number, normal, turned) in ends {
        let Some((along, _, low, high)) = ring else {
            continue;
        };
        let middle = mesh.positions.len() as u32;
        mesh.positions.push([
            0.0,
            floor + (low + high) * 0.5 * size.y,
            (along - 0.5) * size.z,
        ]);
        mesh.normals.push(normal.to_array());
        mesh.colors.push(back);
        for corner in 0..sides {
            let first = base + number * sides + corner;
            let second = base + number * sides + (corner + 1) % sides;
            mesh.indices.extend(if turned {
                [middle, first, second]
            } else {
                [middle, second, first]
            });
        }
    }
}
