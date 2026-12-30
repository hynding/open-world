//! A row of rings on chains under a beam, as on the beach by the pier.

use crate::car_mesh::push_line;
use crate::primitives::push_box;
use ow_games::{RING_HANGS_M, RINGS, RINGS_APART_M};
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// How high over the feet of whoever hangs by one hand that hand is, in metres.
pub(crate) const HAND_UP_M: f64 = 2.06;
/// How high over the ground the feet of whoever has just taken hold of a ring are, in metres.
const FEET_UP_M: f64 = 0.12;
/// How high over the ground the chains hang from, in metres.
pub(crate) const BEAM_UP_M: f64 = RING_HANGS_M + HAND_UP_M + FEET_UP_M;
/// How far beyond the last ring at each end the posts are, in metres.
const POSTS_BEYOND_M: f64 = 1.5;
/// How far along the row the posts are from its middle, in metres.
const POSTS_AT_M: f64 = (RINGS - 1) as f64 * RINGS_APART_M * 0.5 + POSTS_BEYOND_M;
/// How far apart the feet of two posts are, in metres.
const FEET_APART_M: f32 = 1.9;
/// How thick the posts and the beam are, in metres.
const THICK_M: f32 = 0.11;
/// How thick the plate under a post is, in metres.
const PLATE_M: f32 = 0.05;
/// How far from the middle of the hand the ring goes round, how thick it is, and how many
/// corners it has.
const RING_RADIUS_M: f32 = 0.09;
const RING_THICK_M: f32 = 0.022;
const CORNERS: usize = 12;
const CHAIN_M: f32 = 0.014;
/// How wide, high and long the frame is, in metres.
pub(crate) const RING_FRAME_M: Vec3 = Vec3::new(
    FEET_APART_M + THICK_M * 1.8,
    BEAM_UP_M as f32 + THICK_M,
    2.0 * POSTS_AT_M as f32 + THICK_M * 1.8,
);
/// How wide, high and long a ring with its chain is, in metres.
pub(crate) const HAND_RING_M: Vec3 = Vec3::new(
    2.0 * RING_RADIUS_M,
    RING_HANGS_M as f32 + RING_RADIUS_M,
    RING_THICK_M,
);
const STEEL: [f32; 4] = [0.16, 0.27, 0.42, 1.0];
const CHAIN: [f32; 4] = [0.36, 0.37, 0.38, 1.0];

/// The solid parts of a frame, which are its posts: the middle of each from the ground and
/// its size, in metres.
pub(crate) fn ring_frame_solids() -> [(Vec3, Vec3); 2] {
    [-1.0, 1.0].map(|end| {
        (
            Vec3::new(0.0, BEAM_UP_M as f32 * 0.5, end * POSTS_AT_M as f32),
            Vec3::new(FEET_APART_M * 0.6, BEAM_UP_M as f32, THICK_M),
        )
    })
}

/// Adds the posts and the beam of a row along -Z whose middle is over the origin.
pub(crate) fn push_ring_frame(mesh: &mut MeshData, floor: f32) {
    let beam_m = floor + BEAM_UP_M as f32;
    push_box(
        mesh,
        Vec3::new(0.0, beam_m + THICK_M * 0.5, 0.0),
        Vec3::new(THICK_M, THICK_M, RING_FRAME_M.z),
        STEEL,
    );
    for end in [-1.0, 1.0] {
        let z = end * POSTS_AT_M as f32;
        for side in [-0.5, 0.5] {
            // On a plate, which hides the slanted end of the post.
            let foot = Vec3::new(side * FEET_APART_M, floor + PLATE_M * 0.5, z);
            push_box(
                mesh,
                foot,
                Vec3::new(THICK_M * 1.8, PLATE_M, THICK_M * 1.8),
                STEEL,
            );
            push_line(mesh, THICK_M, (foot, Vec3::new(0.0, beam_m, z)), STEEL);
        }
        let brace = floor + BEAM_UP_M as f32 * 0.35;
        let half_m = FEET_APART_M * 0.5 * 0.65;
        push_line(
            mesh,
            THICK_M * 0.6,
            (Vec3::new(-half_m, brace, z), Vec3::new(half_m, brace, z)),
            STEEL,
        );
    }
}

/// Adds a ring whose lowest point is at `floor`, with its chain up to the beam.
pub(crate) fn push_hand_ring(mesh: &mut MeshData, floor: f32) {
    let round_m = RING_RADIUS_M - RING_THICK_M * 0.5;
    // The lowest corner is where two slanted sides meet.
    let slant_rad = std::f32::consts::PI / CORNERS as f32;
    let middle = floor + round_m + RING_THICK_M * 0.5 * slant_rad.cos();
    let at = |corner: usize| {
        let (sin, cos) = (corner as f32 / CORNERS as f32 * TAU).sin_cos();
        Vec3::new(sin * round_m, middle + cos * round_m, 0.0)
    };
    for corner in 0..CORNERS {
        push_line(mesh, RING_THICK_M, (at(corner), at(corner + 1)), CHAIN);
    }
    let top = Vec3::Y * (floor + HAND_RING_M.y - RING_RADIUS_M + RING_THICK_M);
    push_line(mesh, CHAIN_M, (at(0), top), CHAIN);
}
