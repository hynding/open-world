//! A stage for a band: a deck under a roof on four posts, with a cloth behind,
//! loudspeakers at the sides and drums.

use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

/// How high the deck is above the ground, and how thick a post and the roof
/// are, in metres.
pub(crate) const DECK_UP_M: f32 = 0.9;
const POST_M: f32 = 0.22;
const ROOF_M: f32 = 0.35;
/// The size of a stack of loudspeakers, in metres.
const SPEAKERS_M: Vec3 = Vec3::new(0.75, 1.9, 0.7);
const DECK: [f32; 4] = [0.1, 0.09, 0.08, 1.0];
const SKIRT: [f32; 4] = [0.03, 0.03, 0.035, 1.0];
const METAL: [f32; 4] = [0.5, 0.5, 0.53, 1.0];
const BLACK: [f32; 4] = [0.025, 0.025, 0.03, 1.0];
const CONE: [f32; 4] = [0.1, 0.1, 0.11, 1.0];
/// The colours of the lamps along the front of the roof.
const LAMPS: [[f32; 4]; 4] = [
    [0.95, 0.25, 0.1, 1.0],
    [0.95, 0.75, 0.2, 1.0],
    [0.2, 0.5, 0.95, 1.0],
    [0.75, 0.2, 0.85, 1.0],
];

/// Where a stack of loudspeakers stands on one side, as its middle from the
/// ground under the stage's: `side` is -1 or 1.
fn speakers(size: Vec3, side: f32) -> Vec3 {
    Vec3::new(
        side * (size.x * 0.5 - POST_M - SPEAKERS_M.x * 0.5),
        DECK_UP_M + SPEAKERS_M.y * 0.5,
        -(size.z * 0.5 - SPEAKERS_M.z * 0.5 - 0.1),
    )
}

/// The solid parts of a stage `size` metres large, as boxes: the middle of
/// each from the ground under the stage's, and its size, in metres.
pub(crate) fn stage_solids(size: Vec3) -> [(Vec3, Vec3); 8] {
    let (half_w, half_l) = ((size.x - POST_M) * 0.5, (size.z - POST_M) * 0.5);
    let post = |x: f32, z: f32| {
        (
            Vec3::new(x, size.y * 0.5, z),
            Vec3::new(POST_M, size.y, POST_M),
        )
    };
    [
        (
            Vec3::new(0.0, DECK_UP_M * 0.5, 0.0),
            Vec3::new(size.x, DECK_UP_M, size.z),
        ),
        (
            Vec3::new(0.0, size.y - ROOF_M * 0.5, 0.0),
            Vec3::new(size.x, ROOF_M, size.z),
        ),
        post(-half_w, -half_l),
        post(half_w, -half_l),
        post(half_w, half_l),
        post(-half_w, half_l),
        (speakers(size, -1.0), SPEAKERS_M),
        (speakers(size, 1.0), SPEAKERS_M),
    ]
}

/// Adds a stage `size` metres large with its open side towards -Z. Its cloths
/// have the colour.
pub(crate) fn push_stage(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let up = Vec3::new(0.0, floor, 0.0);
    let [_, roof, posts @ .., left, right] = stage_solids(size);
    let deck_m = 0.12;
    push_box(
        mesh,
        up + Vec3::new(0.0, DECK_UP_M - deck_m * 0.5, 0.0),
        Vec3::new(size.x, deck_m, size.z),
        DECK,
    );
    push_box(
        mesh,
        up + Vec3::new(0.0, (DECK_UP_M - deck_m) * 0.5, 0.0),
        Vec3::new(size.x - 0.1, DECK_UP_M - deck_m, size.z - 0.1),
        SKIRT,
    );
    push_box(mesh, up + roof.0, roof.1, color);
    for (at, size_m) in posts {
        push_box(mesh, up + at, size_m, METAL);
    }
    // The cloth behind the band.
    let tall_m = size.y - ROOF_M - DECK_UP_M;
    push_box(
        mesh,
        up + Vec3::new(0.0, DECK_UP_M + tall_m * 0.5, size.z * 0.5 - POST_M * 0.5),
        Vec3::new(size.x - POST_M * 2.0, tall_m, 0.04),
        shade(color, 0.35),
    );
    for (at, size_m) in [left, right] {
        push_box(mesh, up + at, size_m, BLACK);
        for (share, wide_m) in [(-0.28, 0.56), (0.12, 0.56), (0.4, 0.3)] {
            let ahead = Vec3::new(0.0, size_m.y * share, -size_m.z * 0.5);
            push_box(
                mesh,
                up + at + ahead,
                Vec3::new(wide_m, wide_m.min(0.4), 0.03),
                CONE,
            );
        }
    }
    let lamps = LAMPS.len() as f32 * 2.0;
    for (number, lamp) in LAMPS.iter().chain(&LAMPS).enumerate() {
        let across = (number as f32 + 0.5) / lamps - 0.5;
        let at = Vec3::new(
            across * (size.x - 1.0),
            size.y - ROOF_M - 0.12,
            -size.z * 0.5 + 0.3,
        );
        push_box(mesh, up + at, Vec3::new(0.24, 0.24, 0.24), *lamp);
    }
    // Drums at the back: the large one, two on it, one on the floor and two
    // cymbals.
    let drums = up + Vec3::new(0.0, DECK_UP_M, size.z * 0.5 - 1.3);
    for (x, y, z, wide_m, tall_m, dyed) in [
        (0.0, 0.3, -0.1, 0.6, 0.6, color),
        (-0.24, 0.78, -0.1, 0.34, 0.24, color),
        (0.24, 0.78, -0.1, 0.34, 0.24, color),
        (0.65, 0.3, 0.2, 0.42, 0.5, color),
        (-0.6, 0.34, 0.2, 0.38, 0.18, METAL),
        (-0.75, 1.1, 0.0, 0.46, 0.02, [0.6, 0.45, 0.12, 1.0]),
        (0.75, 1.15, 0.0, 0.5, 0.02, [0.6, 0.45, 0.12, 1.0]),
    ] {
        push_box(
            mesh,
            drums + Vec3::new(x, y, z),
            Vec3::new(wide_m, tall_m, wide_m),
            dyed,
        );
    }
    // Whoever sings has a microphone on a stand.
    let front = up + Vec3::new(0.0, DECK_UP_M, -size.z * 0.5 + 0.75);
    push_box(
        mesh,
        front + Vec3::new(0.0, 0.76, 0.0),
        Vec3::new(0.03, 1.52, 0.03),
        METAL,
    );
    push_box(
        mesh,
        front + Vec3::new(0.0, 1.54, 0.04),
        Vec3::new(0.06, 0.06, 0.14),
        BLACK,
    );
}
