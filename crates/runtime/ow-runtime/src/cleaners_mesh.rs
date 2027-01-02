//! What those who clean the windows of tall buildings hang from: ropes from two beams on the
//! roof, and the platform they stand on.

use crate::primitives::push_box;
use ow_math::Vec3;
use ow_port_render::MeshData;

/// The width, height and depth of the platform, along the wall and out from it, in metres.
pub(crate) const PLATFORM_M: Vec3 = Vec3::new(5.6, 1.15, 0.75);
/// How far out from the wall its middle hangs, in metres.
pub(crate) const HANGS_OUT_M: f32 = 0.85;
/// How far from the middle its ropes are, in metres.
const ROPES_AT_M: f32 = 2.45;
/// How thick a rope is, its beams and its rails, in metres.
const ROPE_M: f32 = 0.035;
const BEAM_M: f32 = 0.16;
const RAIL_M: f32 = 0.05;
/// How thick its floor is, and how high the boards at its edges are, in metres.
const FLOOR_M: f32 = 0.08;
const EDGE_M: f32 = 0.2;
/// How far over the roof the beams are, and how far they go in from the wall, in metres.
const OVER_ROOF_M: f32 = 1.35;
const BEAM_IN_M: f32 = 2.2;

const STEEL: [f32; 4] = [0.4, 0.42, 0.44, 1.0];
const ROPE: [f32; 4] = [0.12, 0.12, 0.13, 1.0];
const MOTOR: [f32; 4] = [0.7, 0.34, 0.03, 1.0];
const BUCKET: [f32; 4] = [0.04, 0.16, 0.42, 1.0];

/// The box that the platform is solid with: its floor, by its middle and its size.
pub(crate) fn platform_floor() -> (Vec3, Vec3) {
    let size = Vec3::new(PLATFORM_M.x, FLOOR_M, PLATFORM_M.z);
    (Vec3::Y * (FLOOR_M * 0.5), size)
}

/// Adds a platform whose floor is on the `floor`, with the wall before it on its -Z side.
pub(crate) fn push_platform(mesh: &mut MeshData, floor: f32, color: [f32; 4]) {
    let half = PLATFORM_M * 0.5;
    let mut part = |middle: Vec3, size: Vec3, color: [f32; 4]| {
        push_box(mesh, middle + Vec3::Y * floor, size, color);
    };
    let (middle, size) = platform_floor();
    part(middle, size, STEEL);
    for (z, high_m) in [(-half.z, 0.75), (half.z, PLATFORM_M.y)] {
        let long = |up_m: f32, thick_m: f32| {
            (
                Vec3::new(0.0, up_m, z),
                Vec3::new(PLATFORM_M.x, thick_m, RAIL_M),
            )
        };
        let (at, size) = long(FLOOR_M + EDGE_M * 0.5, EDGE_M);
        part(at, size, color);
        for up_m in [high_m * 0.6, high_m - RAIL_M * 0.5] {
            let (at, size) = long(up_m, RAIL_M);
            part(at, size, STEEL);
        }
        for post in [-1.0_f32, -0.34, 0.34, 1.0] {
            let x = post * (half.x - RAIL_M * 0.5);
            part(
                Vec3::new(x, high_m * 0.5, z),
                Vec3::new(RAIL_M, high_m, RAIL_M),
                STEEL,
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        // The motors that climb the ropes, in their frames at both ends.
        let x = side * ROPES_AT_M;
        part(Vec3::new(x, 0.62, 0.0), Vec3::new(0.24, 0.4, 0.26), MOTOR);
        part(
            Vec3::new(x, PLATFORM_M.y - 0.03, 0.0),
            Vec3::new(0.08, 0.06, PLATFORM_M.z),
            STEEL,
        );
        // Rollers that keep it off the wall.
        part(
            Vec3::new(x, 0.35, -half.z - 0.05),
            Vec3::new(0.3, 0.14, 0.12),
            ROPE,
        );
    }
    part(
        Vec3::new(0.15, 0.24, 0.1),
        Vec3::new(0.3, 0.32, 0.3),
        BUCKET,
    );
}

/// Adds the ropes, which hang `size.y` metres from the beams down to the `floor`, with the
/// beams at their top and the wall on their -Z side.
pub(crate) fn push_ropes(mesh: &mut MeshData, size: Vec3, floor: f32) {
    let top = floor + size.y;
    for side in [-1.0_f32, 1.0] {
        let x = side * ROPES_AT_M;
        push_box(
            mesh,
            Vec3::new(x, (floor + top) * 0.5, 0.0),
            Vec3::new(ROPE_M, size.y, ROPE_M),
            ROPE,
        );
        let long_m = HANGS_OUT_M + BEAM_IN_M;
        push_box(
            mesh,
            Vec3::new(x, top - BEAM_M * 0.5, 0.1 - long_m * 0.5),
            Vec3::new(BEAM_M, BEAM_M, long_m + 0.2),
            STEEL,
        );
        for back_m in [HANGS_OUT_M + 0.45, long_m - 0.1] {
            push_box(
                mesh,
                Vec3::new(x, top - OVER_ROOF_M * 0.5, -back_m),
                Vec3::new(BEAM_M * 0.7, OVER_ROOF_M, BEAM_M * 0.7),
                STEEL,
            );
        }
        // The weight that holds the beam down.
        push_box(
            mesh,
            Vec3::new(x, top - OVER_ROOF_M + 0.25, 0.1 - long_m),
            Vec3::new(0.7, 0.5, 0.5),
            ROPE,
        );
    }
}

/// How high the ropes of a platform are whose lowest place is `lowest_m` over the foot of a
/// wall with its roof at `roof_m`, in metres.
pub(crate) fn ropes_high_m(lowest_m: f64, roof_m: f64) -> f32 {
    (roof_m - lowest_m) as f32 + OVER_ROOF_M
}
