//! The look of a helicopter: a rounded cabin with a glass front, a thin tail
//! with its fins and small rotor, a mast and two skids, and the main rotor,
//! which is drawn apart because it turns.

use crate::apart::Marks;
use crate::car_mesh::{push_face, push_post};
use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_vehicles::helicopter_part;

const GLASS: [f32; 4] = [0.06, 0.09, 0.12, 1.0];
const METAL: [f32; 4] = [0.3, 0.31, 0.33, 1.0];
const BLADE: [f32; 4] = [0.09, 0.09, 0.1, 1.0];
const TIP: [f32; 4] = [0.85, 0.7, 0.1, 1.0];
const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];

/// How far ahead of the balance point the nose is, as a share of the length.
const NOSE_SHARE: f32 = 0.235;
/// The cabin's greatest width, as a share of the length.
const CABIN_SHARE: f32 = 0.165;
/// How far below the top of the mast the rotor turns, in metres.
const HUB_BELOW_TOP_M: f32 = 0.09;

/// The outline of the body at one place along it. Heights are shares of the
/// height from the skids to the rotor.
struct Ring {
    /// Behind the balance point, as a share of the length.
    back: f32,
    /// Half the width, as a share of half the cabin's.
    wide: f32,
    low: f32,
    high: f32,
}

const fn ring(back: f32, wide: f32, low: f32, high: f32) -> Ring {
    Ring {
        back,
        wide,
        low,
        high,
    }
}

/// The body from the nose to the end of the tail.
const RINGS: [Ring; 11] = [
    ring(-NOSE_SHARE, 0.22, 0.27, 0.36),
    ring(-0.215, 0.6, 0.2, 0.46),
    ring(-0.165, 0.88, 0.16, 0.6),
    ring(-0.1, 1.0, 0.145, 0.73),
    ring(-0.02, 1.0, 0.145, 0.76),
    ring(0.06, 0.96, 0.16, 0.75),
    ring(0.12, 0.7, 0.26, 0.7),
    ring(0.17, 0.3, 0.44, 0.63),
    ring(0.22, 0.16, 0.5, 0.605),
    ring(0.68, 0.09, 0.555, 0.615),
    ring(0.7, 0.05, 0.57, 0.6),
];
/// The pieces of the body, from the nose, whose sides and top are glass.
const GLAZED: usize = 4;

/// The eight corners of a ring, counter-clockwise seen from behind, from the
/// lower right.
fn corners(ring: &Ring, size: Vec3, floor: f32) -> [Vec3; 8] {
    let half = ring.wide * size.z * CABIN_SHARE * 0.5;
    let (low, high) = (floor + ring.low * size.y, floor + ring.high * size.y);
    let tall = high - low;
    let z = ring.back * size.z;
    let at = |x: f32, up: f32| Vec3::new(half * x, low + tall * up, z);
    [
        at(0.55, 0.0),
        at(1.0, 0.24),
        at(0.94, 0.68),
        at(0.5, 1.0),
        at(-0.5, 1.0),
        at(-0.94, 0.68),
        at(-1.0, 0.24),
        at(-0.55, 0.0),
    ]
}

/// Adds a helicopter without its main rotor. `size` is the rotor's width, the
/// height from the skids to the rotor and the length, in metres. Its parts are marked.
pub(crate) fn push_helicopter(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    marks: &mut Marks,
) {
    let (h, l) = (size.y, size.z);
    let rings = RINGS.map(|ring| corners(&ring, size, floor));
    for (piece, pair) in rings.windows(2).enumerate() {
        let [front, back] = pair else { continue };
        for side in 0..8 {
            let next = (side + 1) % 8;
            // Side 0 and 6 are the lower flanks, 7 the belly.
            let glass = piece < GLAZED && (1..=5).contains(&side) && !(piece == 3 && side == 3);
            let paint = match side {
                _ if glass => GLASS,
                7 => shade(color, 0.7),
                0 | 6 => shade(color, 0.9),
                _ => color,
            };
            push_face(
                mesh,
                [front[side], front[next], back[next], back[side]],
                paint,
            );
        }
    }
    // The ends of the nose and the tail.
    for (ends, ahead) in [(&rings[0], true), (&rings[RINGS.len() - 1], false)] {
        for step in [1, 3, 5] {
            let (a, b, c, d) = (ends[0], ends[step], ends[step + 1], ends[(step + 2) % 8]);
            let face = if ahead { [d, c, b, a] } else { [a, b, c, d] };
            push_face(mesh, face, if ahead { LAMP } else { color });
        }
    }
    // Frames between the panes, and the doors' edge.
    let half = l * CABIN_SHARE * 0.5;
    for piece in [2, 3, 4] {
        for side in [2_usize, 5] {
            let ring = &rings[piece];
            let (from, to) = if side == 2 {
                (ring[1], ring[2])
            } else {
                (ring[6], ring[5])
            };
            push_post(mesh, from, to, color);
        }
        push_post(mesh, rings[piece][2], rings[piece][3], color);
        push_post(mesh, rings[piece][5], rings[piece][4], color);
    }
    push_post(mesh, rings[1][3], rings[3][3], color);
    push_post(mesh, rings[1][4], rings[3][4], color);

    // The mast in its cowl, up to the rotor's hub.
    let up = |share: f32| floor + share * h;
    push_box(
        mesh,
        Vec3::new(0.0, (up(0.72) + up(0.86)) * 0.5, l * 0.02),
        Vec3::new(half * 0.7, up(0.86) - up(0.72), l * 0.1),
        shade(color, 0.85),
    );
    push_box(
        mesh,
        Vec3::new(0.0, (up(0.8) + up(1.0)) * 0.5, 0.0),
        Vec3::new(0.12, up(1.0) - up(0.8), 0.12),
        METAL,
    );

    // The fins, and the small rotor on the left of the tail.
    let tail = l * 0.7;
    let from = mesh.positions.len();
    push_box(
        mesh,
        Vec3::new(0.0, up(0.62), tail),
        Vec3::new(0.06, h * 0.34, l * 0.055),
        color,
    );
    push_box(
        mesh,
        Vec3::new(0.0, up(0.6), l * 0.56),
        Vec3::new(l * 0.13, 0.05, l * 0.045),
        color,
    );
    marks.mark(helicopter_part::FINS, from, mesh);
    let from = mesh.positions.len();
    push_box(
        mesh,
        Vec3::new(-0.13, up(0.6), tail),
        Vec3::new(0.2, 0.06, 0.06),
        METAL,
    );
    push_box(
        mesh,
        Vec3::new(-0.22, up(0.6), tail),
        Vec3::new(0.03, l * 0.14, 0.12),
        BLADE,
    );
    marks.mark(helicopter_part::TAIL_ROTOR, from, mesh);

    // Two skids, turned up in front, on four legs.
    let skid_top = floor + 0.07;
    for side in [-1.0_f32, 1.0] {
        let x = side * half * 1.25;
        let from = mesh.positions.len();
        push_box(
            mesh,
            Vec3::new(x, floor + 0.035, -l * 0.02),
            Vec3::new(0.07, 0.07, l * 0.3),
            METAL,
        );
        push_post(
            mesh,
            Vec3::new(x, skid_top - 0.02, -l * 0.17),
            Vec3::new(x, skid_top + 0.13, -l * 0.2),
            METAL,
        );
        for z in [-l * 0.1, l * 0.06] {
            push_post(
                mesh,
                Vec3::new(x, skid_top - 0.02, z),
                Vec3::new(side * half * 0.5, up(0.19), z),
                METAL,
            );
        }
        let skid = helicopter_part::LEFT_SKID + usize::from(side > 0.0);
        marks.mark(skid, from, mesh);
    }
}

/// The main rotor: two blades and their hub, turning about its origin.
/// `width_m` is from tip to tip.
pub(crate) fn rotor_mesh(width_m: f32) -> MeshData {
    let mut mesh = MeshData::default();
    push_box(&mut mesh, Vec3::ZERO, Vec3::new(0.7, 0.1, 0.16), METAL);
    let chord = width_m * 0.026;
    for side in [-1.0_f32, 1.0] {
        let tip = width_m * 0.03;
        let blade = width_m * 0.5 - tip - 0.3;
        push_box(
            &mut mesh,
            Vec3::new(side * (0.3 + blade * 0.5), 0.0, 0.0),
            Vec3::new(blade, 0.035, chord),
            BLADE,
        );
        push_box(
            &mut mesh,
            Vec3::new(side * (width_m * 0.5 - tip * 0.5), 0.0, 0.0),
            Vec3::new(tip, 0.035, chord),
            TIP,
        );
    }
    mesh
}

/// Where the main rotor turns, from the balance point, for a helicopter of
/// `size` whose skids are `ground_drop` metres below it.
pub(crate) fn hub(size: Vec3, ground_drop: f32) -> Vec3 {
    Vec3::new(0.0, size.y - ground_drop - HUB_BELOW_TOP_M, 0.0)
}
