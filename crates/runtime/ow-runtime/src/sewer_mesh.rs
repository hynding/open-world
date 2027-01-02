//! Meshes of the sewers under the larger streets, seen from within: the brick main, the chamber
//! under a cover, and what sets hard in one and blocks it.

use crate::drain_mesh::{Paint, push_chamber, push_pipe, push_seen};
use crate::primitives::push_box;
use ow_built::CHAMBER_M;
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// A main of brick, with a course of darker ones at each metre and a half.
const BRICK: Paint = Paint {
    wet: [0.045, 0.045, 0.028, 1.0],
    floor: [0.1, 0.085, 0.06, 1.0],
    stain: [0.09, 0.075, 0.045, 1.0],
    wall: [0.2, 0.105, 0.07, 1.0],
    joint: [0.11, 0.085, 0.07, 1.0],
    every_m: 1.5,
};
/// What runs through it, and how wide and how deep that is, in metres.
const FOUL: [f32; 4] = [0.05, 0.055, 0.025, 1.0];
const FOUL_WIDE_M: f32 = 0.95;
const FOUL_DEEP_M: f32 = 0.05;
/// How long the stretches are that the water is laid in, in metres, and how wide the foam on it.
const STRETCH_M: f32 = 2.0;
const FOAM_M: f32 = 0.06;
const FOAM: [f32; 4] = [0.11, 0.11, 0.065, 1.0];
/// How far apart the pipes of the houses come out of the walls, in metres, how wide they are
/// and how high up, as a share of the height of the main.
const HOUSES_EVERY_M: f32 = 9.0;
const HOUSE_PIPE_M: f32 = 0.2;
/// How far they stand out of the wall, in metres.
const HOUSE_PIPE_OUT_M: f32 = 0.03;
const HOUSE_PIPE_UP: f32 = 0.42;
const CLAY: [f32; 4] = [0.24, 0.09, 0.05, 1.0];
/// What has run down the bricks under them.
const RUN_DOWN: [f32; 4] = [0.12, 0.075, 0.045, 1.0];
const DARK: [f32; 4] = [0.006, 0.006, 0.005, 1.0];
/// How many faces the lump of a blockage has round it and up it.
const LUMP: (u32, u32) = (14, 5);

/// A sewer main as long, high and wide as `size`, whose far end is `falls_m` metres lower.
pub(crate) fn push_sewer(mesh: &mut MeshData, size: Vec3, falls_m: f32) {
    push_pipe(mesh, size, falls_m, &BRICK);
    let chamber_m = CHAMBER_M as f32;
    let long_m = (size.z - chamber_m * 2.0).max(0.1);
    let at = |aside: f32, up: f32, share: f32| {
        Vec3::new(aside, up - falls_m * share, -(chamber_m + long_m * share))
    };
    let over = Vec3::Y * 50.0;
    let stretches = (long_m / STRETCH_M).ceil().max(1.0) as u32;
    let half = FOUL_WIDE_M * 0.5;
    for stretch in 0..stretches {
        let [from, to] = [stretch, stretch + 1].map(|it| it as f32 / stretches as f32);
        let mut strip = |near: f32, far: f32, wide: f32, up: f32, color: [f32; 4]| {
            push_seen(
                mesh,
                [
                    at(near, up, from),
                    at(near + wide, up, from),
                    at(far + wide, up, to),
                    at(far, up, to),
                ],
                over,
                color,
            );
        };
        strip(-half, -half, FOUL_WIDE_M, FOUL_DEEP_M, FOUL);
        // A line of foam winds along it.
        let aside = |stretch: u32| (stretch as f32 * 1.7).sin() * half * 0.6;
        let (near, far) = (aside(stretch), aside(stretch + 1));
        strip(near, far, FOAM_M, FOUL_DEEP_M + 0.004, FOAM);
    }
    let pipes = (long_m / HOUSES_EVERY_M) as u32;
    for pipe in 0..pipes {
        let share = (pipe as f32 + 0.5) / pipes as f32;
        let side = if pipe % 2 == 0 { 1.0 } else { -1.0 };
        let middle = at(side * size.x * 0.5, size.y * HOUSE_PIPE_UP, share);
        push_box(
            mesh,
            middle,
            Vec3::new(HOUSE_PIPE_OUT_M * 2.0, HOUSE_PIPE_M, HOUSE_PIPE_M),
            CLAY,
        );
        push_box(
            mesh,
            middle - Vec3::X * side * (HOUSE_PIPE_OUT_M + 0.001),
            Vec3::new(0.006, HOUSE_PIPE_M * 0.7, HOUSE_PIPE_M * 0.7),
            DARK,
        );
        // What has run down the wall under it.
        push_box(
            mesh,
            middle - Vec3::new(side * 0.012, size.y * HOUSE_PIPE_UP * 0.5, 0.0),
            Vec3::new(0.01, size.y * HOUSE_PIPE_UP, HOUSE_PIPE_M * 0.9),
            RUN_DOWN,
        );
    }
}

/// The chamber under a cover that is `size` wide and high, with sewers that go off as those of
/// a storm drain do.
pub(crate) fn push_sewer_chamber(mesh: &mut MeshData, size: Vec3, sewers: [f32; 4]) {
    push_chamber(mesh, size, sewers, &BRICK);
    // The channels meet in its middle.
    let over = Vec3::Y * 50.0;
    let (reach, half) = (size.x * 0.5, FOUL_WIDE_M * 0.5);
    for way in sewers[..3].iter().filter(|it| **it > 0.0) {
        let angle = way * TAU;
        let ahead = Vec3::new(-angle.sin(), 0.0, -angle.cos());
        let aside = Vec3::new(-ahead.z, 0.0, ahead.x) * half;
        let up = Vec3::Y * FOUL_DEEP_M;
        push_seen(
            mesh,
            [
                up + aside,
                up - aside,
                up - aside + ahead * reach,
                up + aside + ahead * reach,
            ],
            over,
            FOUL,
        );
    }
}

/// What blocks a sewer as wide and high as `size`: a grey lump of fat and rags, up to its vault.
pub(crate) fn push_blockage(mesh: &mut MeshData, size: Vec3, color: [f32; 4]) {
    let (round, up) = LUMP;
    let at = |step: u32, row: u32| {
        let angle = (step % round) as f32 / round as f32 * TAU;
        let high = row as f32 / up as f32;
        // No two sides of it are alike.
        let rough = 0.86 + 0.14 * ((step % round) as f32 * 2.3 + high * 5.0).sin();
        let wide = (1.0 - high * high * high * 0.72) * rough;
        Vec3::new(
            angle.cos() * size.x * 0.5 * wide,
            high * size.y * 0.94,
            angle.sin() * size.z * 0.5 * wide,
        )
    };
    let middle = Vec3::Y * size.y * 0.4;
    for row in 0..up {
        for step in 0..round {
            let corners = [
                at(step, row),
                at(step + 1, row),
                at(step + 1, row + 1),
                at(step, row + 1),
            ];
            let centre = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
            let shade = 0.75 + 0.25 * ((step * 7 + row * 5) as f32).sin();
            let [r, g, b, a] = color;
            push_seen(
                mesh,
                corners,
                centre * 2.0 - middle,
                [r * shade, g * shade, b * shade, a],
            );
        }
    }
    for step in 0..round {
        let top = Vec3::Y * size.y * 0.96;
        let (a, b) = (at(step, up), at(step + 1, up));
        push_seen(mesh, [top, a, (a + b) * 0.5, b], top + Vec3::Y, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sewer_and_its_chamber_and_what_blocks_it_are_whole_meshes() {
        let mut main = MeshData::default();
        push_sewer(&mut main, Vec3::new(1.8, 2.15, 60.0), 1.2);
        let mut chamber = MeshData::default();
        push_sewer_chamber(
            &mut chamber,
            Vec3::new(3.0, 6.6, 3.0),
            [0.25, 0.75, 0.0, 1.0],
        );
        let mut lump = MeshData::default();
        push_blockage(&mut lump, Vec3::new(1.7, 1.9, 1.4), [0.4, 0.38, 0.3, 1.0]);
        for mesh in [main, chamber, lump] {
            assert_eq!(mesh.validate(), Ok(()));
            assert!((100..20_000).contains(&mesh.positions.len()));
        }
    }
}
