//! What is put out for days that are not like others: the tent and the litter of a beach
//! clean-up, a wedding on the sand, the floats of a parade, and a wallet somebody has dropped.

use crate::car_mesh::push_face;
use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// The width, height and length of the tent of a clean-up, with its table and bags, in metres.
pub(crate) const TENT_M: Vec3 = Vec3::new(3.2, 2.9, 3.2);
/// The same of a piece of litter and of a wallet.
pub(crate) const LITTER_M: Vec3 = Vec3::new(0.26, 0.12, 0.3);
pub(crate) const WALLET_M: Vec3 = Vec3::new(0.2, 0.06, 0.2);
/// The same of what is put out for a wedding: the arch is at the far end, and people come in
/// between the chairs from the near one.
pub(crate) const WEDDING_M: Vec3 = Vec3::new(6.2, 2.7, 9.0);
/// The same of a float.
pub(crate) const FLOAT_M: Vec3 = Vec3::new(2.5, 3.6, 6.4);

/// How many rows of chairs there are on each side of the aisle, and how many chairs in one.
pub(crate) const ROWS: usize = 4;
pub(crate) const CHAIRS: usize = 3;
/// How high the seat of a chair is, in metres.
pub(crate) const SEAT_UP_M: f32 = 0.45;
/// How far before the middle the arch stands, in metres.
pub(crate) const ARCH_AHEAD_M: f32 = 4.2;

const PIPE: [f32; 4] = [0.62, 0.62, 0.64, 1.0];
const CLOTH: [f32; 4] = [0.02, 0.24, 0.42, 1.0];
const WOOD: [f32; 4] = [0.36, 0.23, 0.12, 1.0];
const PALE: [f32; 4] = [0.8, 0.8, 0.78, 1.0];
const BAG: [f32; 4] = [0.025, 0.025, 0.03, 1.0];
const BUCKET: [f32; 4] = [0.75, 0.32, 0.02, 1.0];
const LEATHER: [f32; 4] = [0.13, 0.05, 0.02, 1.0];
const LEAF: [f32; 4] = [0.05, 0.16, 0.04, 1.0];
const ROSE: [f32; 4] = [0.75, 0.32, 0.38, 1.0];
const RED: [f32; 4] = [0.5, 0.01, 0.04, 1.0];
const BLUE: [f32; 4] = [0.015, 0.03, 0.2, 1.0];
const RUBBER: [f32; 4] = [0.02, 0.02, 0.02, 1.0];

/// Adds what a line of rings makes that is turned round an upright axis through `foot`: how
/// high over it each is and how wide from the middle, in metres, from the bottom up.
pub(crate) fn push_turned(
    mesh: &mut MeshData,
    foot: Vec3,
    rings: &[(f32, f32)],
    sides: usize,
    color: [f32; 4],
) {
    let at = |(up, out): (f32, f32), side: usize| {
        let (sin, cos) = (side as f32 / sides as f32 * TAU).sin_cos();
        foot + Vec3::new(cos * out, up, sin * out)
    };
    let caps = [rings.first(), rings.last()];
    for side in 0..sides {
        for pair in rings.windows(2) {
            let [low, high] = [pair[0], pair[1]];
            let corners = [
                at(low, side + 1),
                at(low, side),
                at(high, side),
                at(high, side + 1),
            ];
            push_face(mesh, corners, color);
        }
        for (ring, is_top) in caps.into_iter().zip([false, true]) {
            let Some(ring) = ring.copied().filter(|ring| ring.1 > 0.0) else {
                continue;
            };
            let middle = foot + Vec3::Y * ring.0;
            let (a, b) = (at(ring, side), at(ring, side + 1));
            let (a, b) = if is_top { (b, a) } else { (a, b) };
            push_face(mesh, [a, b, middle, middle], shade(color, 0.85));
        }
    }
}

/// Adds a flat face that is seen from both sides.
fn push_sheet(mesh: &mut MeshData, [a, b, c, d]: [Vec3; 4], color: [f32; 4]) {
    push_face(mesh, [a, b, c, d], color);
    push_face(mesh, [d, c, b, a], color);
}

/// Adds the tent of a clean-up with its open side towards -Z: a table with gloves and buckets
/// under it, and the bags that are full beside it.
pub(crate) fn push_clean_up(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let (half, edge) = (size.x * 0.42, floor + size.y * 0.76);
    let eaves = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, z)| Vec3::new(x * size.x * 0.5, edge, z * size.z * 0.5));
    let peak = Vec3::new(0.0, floor + size.y, 0.0);
    let hem = Vec3::Y * 0.2;
    for (number, a) in eaves.into_iter().enumerate() {
        let b = eaves[(number + 1) % eaves.len()];
        push_face(mesh, [b, a, peak, peak], color);
        push_face(mesh, [a, b, peak, peak], shade(color, 0.55));
        push_sheet(mesh, [a, b, b - hem, a - hem], shade(color, 0.85));
        let post = Vec3::new(
            a.x.signum() * half,
            floor + size.y * 0.38,
            a.z.signum() * half,
        );
        push_box(mesh, post, Vec3::new(0.05, size.y * 0.76, 0.05), PIPE);
    }
    // The table, with a cloth to the ground.
    let table = Vec3::new(0.0, floor + 0.38, -0.55);
    push_box(mesh, table, Vec3::new(1.9, 0.76, 0.7), CLOTH);
    for place in 0..4_u8 {
        let at = Vec3::new(f32::from(place) * 0.42 - 0.64, floor + 0.76, -0.55);
        let rings = [(0.0, 0.1), (0.26, 0.14)];
        let own = if place % 2 == 0 { BUCKET } else { PALE };
        push_turned(mesh, at, &rings, 9, own);
    }
    // Bags tied at the neck.
    for (number, (x, z)) in [(-1.0, 0.75), (-0.45, 1.05), (0.2, 0.9)]
        .into_iter()
        .enumerate()
    {
        let wide = 0.26 + number as f32 * 0.02;
        let rings = [
            (0.0, wide * 0.75),
            (0.22, wide),
            (0.48, wide * 0.6),
            (0.56, 0.05),
            (0.68, 0.1),
        ];
        push_turned(mesh, Vec3::new(x, floor, z), &rings, 9, BAG);
    }
}

/// Adds a piece of litter: a cup or a bottle with its label, by its colour, and a wrapper.
pub(crate) fn push_litter(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let across = size.x * 0.3;
    // It lies on its side: rings along X.
    let mut upright = MeshData::default();
    let rings = if color[0] > color[2] {
        // A cup without its lid.
        vec![(-0.09, across * 0.65), (0.09, across)]
    } else {
        vec![
            (-0.11, across * 0.8),
            (0.05, across * 0.8),
            (0.1, 0.02),
            (0.13, 0.02),
        ]
    };
    push_turned(&mut upright, Vec3::ZERO, &rings, 8, color);
    let low = upright.positions.iter().map(|at| -at[0]);
    let low = low.fold(f32::MAX, f32::min);
    let base = mesh.positions.len() as u32;
    // A quarter turn about Z keeps which side of a face is out.
    let turned = |[x, y, z]: [f32; 3]| [y, -x, z];
    mesh.positions.extend(upright.positions.iter().map(|at| {
        let [x, y, z] = turned(*at);
        [x, y - low + floor, z - 0.06]
    }));
    mesh.normals
        .extend(upright.normals.iter().map(|at| turned(*at)));
    mesh.colors.extend(&upright.colors);
    mesh.indices
        .extend(upright.indices.iter().map(|index| base + index));
    let wrapper = Vec3::new(0.02, floor + 0.012, size.z * 0.3);
    push_box(mesh, wrapper, Vec3::new(0.14, 0.02, 0.09), PALE);
    push_box(
        mesh,
        wrapper + Vec3::Y * 0.012,
        Vec3::new(0.07, 0.01, 0.05),
        shade(ROSE, 0.8),
    );
}

/// Adds a wallet that has fallen open, with the end of a note out of it.
pub(crate) fn push_wallet(mesh: &mut MeshData, size: Vec3, floor: f32) {
    let half = Vec3::new(size.x * 0.48, size.y * 0.4, size.z * 0.55);
    for side in [-1.0_f32, 1.0] {
        let at = Vec3::new(side * size.x * 0.25, floor + half.y * 0.5, 0.0);
        push_box(mesh, at, half, LEATHER);
    }
    let note = Vec3::new(size.x * 0.2, floor + half.y + 0.004, -0.02);
    push_box(
        mesh,
        note,
        Vec3::new(size.x * 0.36, 0.008, size.z * 0.62),
        shade(LEAF, 2.6),
    );
    push_box(
        mesh,
        Vec3::new(-size.x * 0.24, floor + half.y + 0.005, 0.0),
        Vec3::new(size.x * 0.32, 0.01, size.z * 0.28),
        PALE,
    );
}

/// Where the chairs of a wedding are, from its middle on the ground, in metres: those of the
/// row next to the arch first.
pub(crate) fn chairs() -> impl Iterator<Item = Vec3> {
    (0..ROWS).flat_map(|row| {
        [-1.0, 1.0].into_iter().flat_map(move |side: f32| {
            (0..CHAIRS).map(move |place| {
                let aside = side * (0.95 + place as f32 * 0.62);
                Vec3::new(aside, 0.0, -1.6 + row as f32 * 1.15)
            })
        })
    })
}

/// Adds what is put out for a wedding, with the arch towards -Z.
pub(crate) fn push_wedding(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    // The way between the chairs, a strip of cloth with petals beside it.
    let long = size.z * 0.5 + ARCH_AHEAD_M - 0.6;
    let middle = size.z * 0.5 - long * 0.5;
    push_box(
        mesh,
        Vec3::new(0.0, floor + 0.01, middle),
        Vec3::new(1.05, 0.02, long),
        PALE,
    );
    for petal in 0..44_u16 {
        let along = f32::from(petal) / 44.0;
        let side = if petal % 2 == 0 { -1.0 } else { 1.0 };
        let aside = side * (0.42 + 0.09 * f32::from(petal * 7 % 5) / 4.0);
        let at = Vec3::new(aside, floor + 0.027, size.z * 0.5 - along * long);
        push_box(mesh, at, Vec3::new(0.05, 0.014, 0.06), ROSE);
    }
    for at in chairs() {
        let at = at + Vec3::Y * floor;
        let seat = Vec3::new(0.42, 0.035, 0.42);
        push_box(mesh, at + Vec3::Y * (SEAT_UP_M - 0.018), seat, PALE);
        // The back is behind whoever looks at the arch.
        for (up, high) in [(0.66, 0.1), (0.84, 0.1)] {
            push_box(
                mesh,
                at + Vec3::new(0.0, up, 0.2),
                Vec3::new(0.42, high, 0.025),
                PALE,
            );
        }
        for (x, z, high) in [
            (-0.19, -0.19, SEAT_UP_M),
            (0.19, -0.19, SEAT_UP_M),
            (-0.19, 0.2, 0.9),
            (0.19, 0.2, 0.9),
        ] {
            push_box(
                mesh,
                at + Vec3::new(x, high * 0.5, z),
                Vec3::new(0.03, high, 0.03),
                shade(PALE, 0.9),
            );
        }
    }
    // The arch: two posts and a beam with cloth and flowers over them.
    let (half, high) = (1.25, size.y - 0.14);
    let ahead = -ARCH_AHEAD_M;
    for side in [-1.0_f32, 1.0] {
        let post = Vec3::new(side * half, floor + high * 0.5, ahead);
        push_box(mesh, post, Vec3::new(0.09, high, 0.09), WOOD);
        let at = |out: f32, up: f32| Vec3::new(side * (half + out), floor + up, ahead - 0.08);
        let falls = [at(0.1, 0.3), at(-0.12, 0.3), at(-0.42, high), at(0.1, high)];
        push_sheet(mesh, falls, color);
    }
    let beam = Vec3::new(0.0, floor + high, ahead);
    push_box(mesh, beam, Vec3::new(half * 2.0 + 0.4, 0.09, 0.09), WOOD);
    for flower in 0..26_u16 {
        let along = f32::from(flower) / 25.0;
        let wide = 0.12 + 0.05 * f32::from(flower * 5 % 4) / 3.0;
        let over = 0.03 * f32::from(flower % 3);
        let at = Vec3::new(
            (along - 0.5) * (half * 2.0 + 0.3),
            floor + high - 0.02 + over - wide * 0.5,
            ahead + 0.07 - 0.14 * f32::from(flower % 2),
        );
        let own = [ROSE, LEAF, PALE][usize::from(flower % 3)];
        let rings = [(0.0, 0.02), (wide * 0.5, wide * 0.55), (wide, 0.02)];
        push_turned(mesh, at, &rings, 6, own);
    }
}

/// Adds a float that faces -Z: a low wagon with cloth to the ground, and on it a tall hat with
/// stars or a cake with candles, by its colour.
pub(crate) fn push_float(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let (half_w, half_l) = (size.x * 0.5, size.z * 0.5);
    let deck = floor + 0.85;
    let bed = Vec3::new(size.x, 0.12, size.z);
    push_box(mesh, Vec3::new(0.0, deck - 0.06, 0.0), bed, WOOD);
    for (side, z) in [(-1.0_f32, -0.32), (1.0, -0.32), (-1.0, 0.34), (1.0, 0.34)] {
        let at = Vec3::new(side * (half_w - 0.25), floor + 0.3, z * size.z);
        crate::primitives::push_wheel(mesh, at, 0.3, 0.2, RUBBER);
    }
    // Cloth in folds all round, in three bands.
    let round = [
        (
            Vec3::new(-half_w, 0.0, half_l),
            Vec3::new(half_w, 0.0, half_l),
        ),
        (
            Vec3::new(half_w, 0.0, half_l),
            Vec3::new(half_w, 0.0, -half_l),
        ),
        (
            Vec3::new(half_w, 0.0, -half_l),
            Vec3::new(-half_w, 0.0, -half_l),
        ),
        (
            Vec3::new(-half_w, 0.0, -half_l),
            Vec3::new(-half_w, 0.0, half_l),
        ),
    ];
    for (from, to) in round {
        let out = (to - from).cross(Vec3::Y).normalize_or(Vec3::X) * 0.045;
        let folds = ((to - from).length() / 0.32).round().max(1.0) as usize;
        for fold in 0..folds {
            let place = |number: usize, up: f32| {
                let folded = if number.is_multiple_of(2) { 0.0 } else { 1.0 };
                let along = from + (to - from) * (number as f32 / folds as f32);
                along + out * (0.2 + folded) + Vec3::Y * (floor + up)
            };
            for (low, high, own) in [(0.12, 0.32, RED), (0.32, 0.52, PALE), (0.52, 0.85, BLUE)] {
                push_sheet(
                    mesh,
                    [
                        place(fold, low),
                        place(fold + 1, low),
                        place(fold + 1, high),
                        place(fold, high),
                    ],
                    own,
                );
            }
        }
    }
    let tall = floor + size.y - deck;
    let foot = Vec3::new(0.0, deck, 0.35);
    if color[0] > color[2] {
        // A tall hat: its brim, its band and its striped crown.
        push_turned(mesh, foot, &[(0.0, 1.05), (0.1, 1.1)], 18, PALE);
        push_turned(
            mesh,
            foot + Vec3::Y * 0.1,
            &[(0.0, 0.72), (0.5, 0.74)],
            18,
            BLUE,
        );
        let crown = [(0.6, 0.72), (tall, 0.84)];
        let sides = 18;
        for side in 0..sides {
            let at = |(up, out): (f32, f32), side: usize| {
                let (sin, cos) = (side as f32 / sides as f32 * TAU).sin_cos();
                foot + Vec3::new(cos * out, up, sin * out)
            };
            let own = if side % 2 == 0 { RED } else { PALE };
            push_face(
                mesh,
                [
                    at(crown[0], side + 1),
                    at(crown[0], side),
                    at(crown[1], side),
                    at(crown[1], side + 1),
                ],
                own,
            );
            let top = foot + Vec3::Y * tall;
            push_face(
                mesh,
                [at(crown[1], side + 1), at(crown[1], side), top, top],
                PALE,
            );
        }
        for star in 0..6_u8 {
            let (sin, cos) = (f32::from(star) / 6.0 * TAU).sin_cos();
            let at = foot + Vec3::new(cos * 0.74, 0.36, sin * 0.74);
            push_box(mesh, at, Vec3::splat(0.14), PALE);
        }
    } else {
        // A cake of three layers with candles.
        let mut up = 0.0;
        for (wide, high, own) in [(1.05, 0.62, PALE), (0.75, 0.55, RED), (0.46, 0.5, PALE)] {
            let rings = [(0.0, wide), (high - 0.06, wide), (high, wide - 0.05)];
            push_turned(mesh, foot + Vec3::Y * up, &rings, 18, own);
            let edge = [(0.0, wide + 0.03), (0.1, wide + 0.03)];
            push_turned(mesh, foot + Vec3::Y * up, &edge, 18, BLUE);
            up += high;
        }
        for candle in 0..5_u8 {
            let (sin, cos) = (f32::from(candle) / 5.0 * TAU).sin_cos();
            let at = foot + Vec3::new(cos * 0.28, up, sin * 0.28);
            let high = tall - up - 0.14;
            push_turned(mesh, at, &[(0.0, 0.04), (high, 0.04)], 6, RED);
            let flame = [(high, 0.02), (high + 0.06, 0.05), (high + 0.14, 0.004)];
            push_turned(mesh, at, &flame, 6, BUCKET);
        }
    }
    // Balloons at the corners.
    for (number, (x, z)) in [(-0.4, -0.42), (0.4, -0.42), (-0.4, 0.44), (0.4, 0.44)]
        .into_iter()
        .enumerate()
    {
        let foot = Vec3::new(x * size.x, deck, z * size.z);
        push_box(mesh, foot + Vec3::Y * 0.6, Vec3::new(0.02, 1.2, 0.02), PIPE);
        for (part, own) in [RED, PALE, BLUE].into_iter().enumerate() {
            let (sin, cos) = ((part + number) as f32 / 3.0 * TAU).sin_cos();
            let at = foot + Vec3::new(cos * 0.15, 1.1 + 0.12 * part as f32, sin * 0.15);
            let rings = [
                (0.0, 0.03),
                (0.1, 0.14),
                (0.2, 0.16),
                (0.32, 0.1),
                (0.36, 0.01),
            ];
            push_turned(mesh, at, &rings, 8, own);
        }
    }
}

/// The solid parts of the tent of a clean-up, as boxes: the middle of each from the ground
/// under the middle of it, and its size, in metres.
pub(crate) fn clean_up_solids(size: Vec3) -> [(Vec3, Vec3); 5] {
    let half = size.x * 0.42;
    let post = |x: f32, z: f32| {
        let tall = size.y * 0.76;
        (
            Vec3::new(x * half, tall * 0.5, z * half),
            Vec3::new(0.06, tall, 0.06),
        )
    };
    [
        (Vec3::new(0.0, 0.38, -0.55), Vec3::new(1.9, 0.76, 0.7)),
        post(-1.0, -1.0),
        post(1.0, -1.0),
        post(1.0, 1.0),
        post(-1.0, 1.0),
    ]
}

/// The solid parts of what is put out for a wedding, given in the same way: the chairs and the
/// posts of the arch.
pub(crate) fn wedding_solids(size: Vec3) -> Vec<(Vec3, Vec3)> {
    let seat = Vec3::new(0.42, SEAT_UP_M, 0.42);
    let post = |side: f32| {
        (
            Vec3::new(side * 1.25, size.y * 0.5, -ARCH_AHEAD_M),
            Vec3::new(0.1, size.y, 0.1),
        )
    };
    chairs()
        .map(|at| (at + Vec3::Y * (SEAT_UP_M * 0.5), seat))
        .chain([post(-1.0), post(1.0)])
        .collect()
}
