//! The arch at the start and finish of a race: two legs of cloth filled with air, a beam
//! over the path with a band of black and white squares, and a mat to run over.

use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

const BLACK: [f32; 4] = [0.02, 0.02, 0.022, 1.0];
const WHITE: [f32; 4] = [0.85, 0.85, 0.83, 1.0];
/// How wide a leg and how high the beam is, in metres.
const LEG_M: f32 = 0.8;
const BEAM_M: f32 = 0.95;
/// How many squares there are along the beam, and in how many rows.
const SQUARES: usize = 16;
const ROWS: usize = 2;
/// How thick the mat on the path is, and how far it reaches along it, in metres.
const MAT_M: f32 = 0.015;
const MAT_ALONG_M: f32 = 0.6;

/// The solid parts of an arch `size` metres large, as boxes: the middle of each from the
/// ground under the arch's, and its size, in metres. They are the two legs and the beam.
pub(crate) fn arch_solids(size: Vec3) -> [(Vec3, Vec3); 3] {
    let leg = |side: f32| {
        (
            Vec3::new(side * (size.x - LEG_M) * 0.5, size.y * 0.5, 0.0),
            Vec3::new(LEG_M, size.y, size.z),
        )
    };
    let beam = (
        Vec3::new(0.0, size.y - BEAM_M * 0.5, 0.0),
        Vec3::new(size.x, BEAM_M, size.z),
    );
    [leg(-1.0), leg(1.0), beam]
}

/// Adds an arch `size` metres large over a path along Z.
pub(crate) fn push_race_arch(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let up = Vec3::new(0.0, floor, 0.0);
    let [left, right, beam] = arch_solids(size);
    let mut put = |at: Vec3, size_m: Vec3, dyed: [f32; 4]| push_box(mesh, up + at, size_m, dyed);
    for (middle, leg_m) in [left, right] {
        // The seams between the parts that are blown up bulge a little.
        let parts = 5;
        let part_m = leg_m.y / parts as f32;
        for part in 0..parts {
            let at = Vec3::new(middle.x, part_m * (part as f32 + 0.5), middle.z);
            put(at, Vec3::new(leg_m.x, part_m * 0.94, leg_m.z), color);
            let seam = Vec3::new(leg_m.x * 0.94, part_m, leg_m.z * 0.94);
            put(at, seam, shade(color, 0.7));
        }
        // What holds it down.
        let bag = Vec3::new(leg_m.x * 1.25, 0.22, leg_m.z * 1.4);
        put(Vec3::new(middle.x, 0.11, middle.z), bag, BLACK);
    }
    let between_m = size.x - LEG_M * 2.0;
    put(beam.0, Vec3::new(between_m, beam.1.y, beam.1.z), color);
    let square_m = between_m / SQUARES as f32;
    for face in [-1.0, 1.0] {
        for column in 0..SQUARES {
            for row in 0..ROWS {
                let at = Vec3::new(
                    (column as f32 + 0.5) * square_m - between_m * 0.5,
                    beam.0.y + (row as f32 - 0.5) * square_m,
                    face * (size.z * 0.5 + 0.012),
                );
                let dyed = if (column + row).is_multiple_of(2) {
                    BLACK
                } else {
                    WHITE
                };
                put(at, Vec3::new(square_m, square_m, 0.02), dyed);
            }
        }
    }
    put(
        Vec3::new(0.0, MAT_M * 0.5, 0.0),
        Vec3::new(between_m, MAT_M, MAT_ALONG_M),
        BLACK,
    );
}
