//! A market stall: a tent on four posts over crates of what is sold.
//!
//! The table is a box of its own and is not part of the mesh.

use crate::car_mesh::push_face;
use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

const POST: [f32; 4] = [0.6, 0.6, 0.62, 1.0];
const CRATE: [f32; 4] = [0.34, 0.2, 0.09, 1.0];
/// What the crates hold, by its colour: lemons, oranges, greens, berries,
/// plums and bread.
const GOODS: [[f32; 4]; 6] = [
    [0.8, 0.62, 0.05, 1.0],
    [0.8, 0.27, 0.02, 1.0],
    [0.1, 0.32, 0.05, 1.0],
    [0.5, 0.02, 0.05, 1.0],
    [0.14, 0.03, 0.16, 1.0],
    [0.5, 0.3, 0.12, 1.0],
];
/// How thick a post is, and how far the cloth hangs down at its edge, in
/// metres.
const POST_M: f32 = 0.05;
const HEM_M: f32 = 0.22;
/// How much of the height the peak takes over the edge.
const PEAK_SHARE: f32 = 0.24;
/// The top of the table and how far ahead of the middle it is, in metres.
pub(crate) const TABLE_UP_M: f32 = 0.82;
pub(crate) const TABLE_AHEAD_M: f32 = 0.95;
/// A crate: its width, height and length, in metres.
const CRATE_M: Vec3 = Vec3::new(0.52, 0.13, 0.42);

/// The table's width, height and depth, in metres.
pub(crate) const TABLE_M: Vec3 = Vec3::new(2.4, TABLE_UP_M, 0.6);

/// The solid parts of a stall `size` metres large, as boxes: the middle of
/// each from the ground under the stall's, and its size, in metres. They are
/// the table, the posts and the cloth.
pub(crate) fn stall_solids(size: Vec3) -> [(Vec3, Vec3); 6] {
    let (half_w, half_l) = ((size.x - POST_M) * 0.5, (size.z - POST_M) * 0.5);
    let edge = size.y * (1.0 - PEAK_SHARE);
    let post = |x: f32, z: f32| {
        let middle = Vec3::new(x, edge * 0.5, z);
        (middle, Vec3::new(POST_M, edge, POST_M))
    };
    // The cloth is a flat box up to half way to the peak.
    let cloth_m = HEM_M + (size.y - edge) * 0.5;
    [
        (Vec3::new(0.0, TABLE_UP_M * 0.5, -TABLE_AHEAD_M), TABLE_M),
        post(-half_w, -half_l),
        post(half_w, -half_l),
        post(half_w, half_l),
        post(-half_w, half_l),
        (
            Vec3::new(0.0, edge - HEM_M + cloth_m * 0.5, 0.0),
            Vec3::new(size.x, cloth_m, size.z),
        ),
    ]
}

/// Adds a stall `size` metres large with its open side towards -Z.
pub(crate) fn push_stall(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let (half_w, half_l) = (size.x * 0.5, size.z * 0.5);
    let top = floor + size.y;
    let edge = top - size.y * PEAK_SHARE;
    let corners = [
        Vec3::new(-half_w, edge, -half_l),
        Vec3::new(half_w, edge, -half_l),
        Vec3::new(half_w, edge, half_l),
        Vec3::new(-half_w, edge, half_l),
    ];
    let peak = Vec3::new(0.0, top, 0.0);
    let hem = Vec3::new(0.0, HEM_M, 0.0);
    let lining = shade(color, 0.55);
    for index in 0..corners.len() {
        let (a, b) = (corners[index], corners[(index + 1) % corners.len()]);
        // The cloth from outside and from under it.
        push_face(mesh, [b, a, peak, peak], color);
        push_face(mesh, [a, b, peak, peak], lining);
        push_face(mesh, [a, b, b - hem, a - hem], color);
        push_face(mesh, [b, a, a - hem, b - hem], lining);
        let inside = Vec3::new(a.x.signum(), 0.0, a.z.signum()) * (POST_M * 0.5);
        let tall = edge - floor;
        let middle = Vec3::new(a.x, floor + tall * 0.5, a.z) - inside;
        push_box(mesh, middle, Vec3::new(POST_M, tall, POST_M), POST);
    }
    // Which goods it has goes with its colour, so that stalls differ.
    let first = (color[0] * 40.0 + color[1] * 90.0 + color[2] * 170.0) as usize;
    let up = floor + TABLE_UP_M + CRATE_M.y * 0.5;
    for place in 0..4_usize {
        let along = (place as f32 - 1.5) * (CRATE_M.x + 0.06);
        let at = Vec3::new(along, up, -TABLE_AHEAD_M);
        push_box(mesh, at, CRATE_M, CRATE);
        let goods = GOODS[(first + place * 5) % GOODS.len()];
        for (row, column) in (0..3).flat_map(|row| (0..4).map(move |column| (row, column))) {
            let over = Vec3::new(
                (column as f32 - 1.5) * 0.115,
                CRATE_M.y * 0.5 + 0.02 + 0.015 * ((row + column) % 2) as f32,
                (row as f32 - 1.0) * 0.12,
            );
            let shaded = shade(goods, 0.85 + 0.15 * ((row * 2 + column) % 3) as f32);
            push_box(mesh, at + over, Vec3::new(0.09, 0.075, 0.095), shaded);
        }
    }
}
