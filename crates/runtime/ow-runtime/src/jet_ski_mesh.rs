//! The look of a jet ski: a flat hull with a raked bow, a deck that rises to
//! the bars, and a long saddle.

use crate::car_mesh::push_face;
use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

const DARK: [f32; 4] = [0.07, 0.07, 0.08, 1.0];
const TRIM: [f32; 4] = [0.92, 0.92, 0.9, 1.0];

/// The hull from the bow to the stern: how far behind the middle, as a share
/// of the length, half the width at the deck, as a share of half the width,
/// and how high the keel and the deck are, as shares of the height.
const RINGS: [(f32, f32, f32, f32); 5] = [
    (-0.5, 0.1, 0.5, 0.62),
    (-0.34, 0.7, 0.16, 0.66),
    (-0.1, 1.0, 0.0, 0.6),
    (0.3, 1.0, 0.0, 0.5),
    (0.5, 0.9, 0.04, 0.46),
];
/// Half the width at the keel, as a share of that at the deck.
const KEEL_SHARE: f32 = 0.55;
/// How high the bars are over the saddle, as a share of the height.
const BARS_UP_SHARE: f32 = 0.22;

/// Adds a jet ski of `size` with its keel at `floor`. The height is that of
/// the saddle; the bars stand over it.
pub(crate) fn push_jet_ski(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let (half, h, l) = (size.x * 0.5, size.y, size.z);
    let at = |ring: usize, side: f32, deck: bool| {
        let (back, wide, low, high) = RINGS[ring];
        let (wide, up) = if deck {
            (wide, high)
        } else {
            (wide * KEEL_SHARE, low)
        };
        Vec3::new(side * wide * half, floor + up * h, back * l)
    };
    for ring in 0..RINGS.len() - 1 {
        let next = ring + 1;
        push_face(
            mesh,
            [
                at(ring, -1.0, false),
                at(ring, 1.0, false),
                at(next, 1.0, false),
                at(next, -1.0, false),
            ],
            shade(TRIM, 0.7),
        );
        push_face(
            mesh,
            [
                at(ring, 1.0, true),
                at(ring, -1.0, true),
                at(next, -1.0, true),
                at(next, 1.0, true),
            ],
            color,
        );
        push_face(
            mesh,
            [
                at(ring, 1.0, false),
                at(ring, 1.0, true),
                at(next, 1.0, true),
                at(next, 1.0, false),
            ],
            TRIM,
        );
        push_face(
            mesh,
            [
                at(next, -1.0, false),
                at(next, -1.0, true),
                at(ring, -1.0, true),
                at(ring, -1.0, false),
            ],
            TRIM,
        );
    }
    let last = RINGS.len() - 1;
    for (ring, side) in [(0, -1.0), (last, 1.0)] {
        push_face(
            mesh,
            [
                at(ring, -side, false),
                at(ring, side, false),
                at(ring, side, true),
                at(ring, -side, true),
            ],
            shade(color, 0.7),
        );
    }
    // The saddle, the column ahead of it and the bars.
    push_box(
        mesh,
        Vec3::new(0.0, floor + h * 0.75, l * 0.15),
        Vec3::new(size.x * 0.34, h * 0.5, l * 0.42),
        DARK,
    );
    push_box(
        mesh,
        Vec3::new(0.0, floor + h * 0.82, -l * 0.14),
        Vec3::new(size.x * 0.4, h * 0.6, l * 0.16),
        color,
    );
    push_box(
        mesh,
        Vec3::new(0.0, floor + h * (1.0 + BARS_UP_SHARE), -l * 0.12),
        Vec3::new(size.x * 0.66, h * 0.06, h * 0.06),
        DARK,
    );
}
