//! What is worn round the neck and the wrists.

use super::dress::{Trunk, ahead_m, off_the_trunk, push_ribbon, push_strap};
use super::form::push_form;
use super::mesh::{WHITE, push_blob_of, squared};
use crate::primitives::push_box;
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::{Neckwear, Wristwear};
use std::f32::consts::TAU;

const GOLD: [f32; 4] = [0.6, 0.42, 0.14, 1.0];
const LEATHER: [f32; 4] = [0.05, 0.03, 0.022, 1.0];
/// How far the knot of a tie is over the hips, and its point, in metres.
const KNOT_M: f32 = 0.57;
const POINT_M: f32 = 0.11;

/// A place on something that hangs round the neck and down to a height over the chest, in metres,
/// so far along it as a share from the nape round to the nape.
fn hung(share: f32, low_m: f32, half_m: f32) -> Vec3 {
    let turn = share * TAU;
    let ahead = (1.0 - turn.cos()) * 0.5;
    // It lies close to the neck behind, and hangs down to a point before.
    let down = ahead.powf(1.6);
    Vec3::new(
        -half_m * turn.sin(),
        0.612 - (0.612 - low_m) * down,
        0.084 - 0.2 * ahead.powf(0.7),
    )
}

/// What is round the neck of somebody, on a trunk, with a jacket over it or without.
pub(super) fn push_neckwear(
    mesh: &mut MeshData,
    worn: Neckwear,
    trunk: Trunk,
    is_over_jacket: bool,
) {
    let over = |at: Vec3| off_the_trunk(trunk, is_over_jacket, at);
    // What is under a jacket lies on the shirt.
    let on_shirt = |at: Vec3| off_the_trunk(trunk, false, at);
    match worn {
        Neckwear::Bare => {}
        Neckwear::Scarf => {
            push_form(
                mesh,
                (36, 3),
                &[
                    (0.668, 0.012, 0.058, 0.06),
                    (0.66, 0.011, 0.078, 0.08),
                    (0.636, 0.01, 0.094, 0.097),
                    (0.6, 0.01, 0.103, 0.103),
                    (0.58, 0.01, 0.094, 0.092),
                ],
                WHITE,
                |place| {
                    let fold = (place.up_m * 190.0 + place.turned_rad().sin() * 2.0).sin();
                    (0.004 * fold, 1.0 + 0.16 * fold)
                },
            );
            for (side, low_m, out_m) in [(0.05_f32, 0.24_f32, 0.006), (-0.035, 0.34, 0.0)] {
                let down: Vec<Vec3> = (0..8_u8)
                    .map(|step| {
                        let up_m = 0.6 + (low_m - 0.6) * f32::from(step) / 7.0;
                        let front = ahead_m(trunk, up_m.min(0.57));
                        over(Vec3::new(side * 1.1, up_m, front)) - Vec3::Z * (0.014 + out_m)
                    })
                    .collect();
                push_strap(mesh, &down, Vec3::X, (0.082, 0.018), WHITE);
                // Its ends are striped.
                for stripe in 0..2_u8 {
                    let up_m = low_m + 0.035 + 0.04 * f32::from(stripe);
                    let front = over(Vec3::new(side * 1.1, up_m, ahead_m(trunk, up_m)));
                    let at = front - Vec3::Z * (0.0235 + out_m);
                    push_box(
                        mesh,
                        at,
                        Vec3::new(0.078, 0.014, 0.004),
                        [0.35, 0.35, 0.35, 1.0],
                    );
                }
            }
        }
        Neckwear::Tie => {
            let steps = 9_u8;
            let down: Vec<Vec3> = (0..=steps)
                .map(|step| {
                    let share = f32::from(step) / f32::from(steps);
                    let up_m = KNOT_M - 0.01 + (POINT_M - KNOT_M) * share;
                    on_shirt(Vec3::new(0.0, up_m, ahead_m(trunk, up_m))) - Vec3::Z * 0.003
                })
                .collect();
            let last = usize::from(steps);
            let wide = move |index: usize| match index {
                last_one if last_one == last => 0.004,
                other => 0.032 + 0.046 * other as f32 / last as f32,
            };
            push_ribbon(mesh, &down, Vec3::X, (wide, 0.007), WHITE);
            let knot = Vec3::new(0.0, KNOT_M, ahead_m(trunk, KNOT_M) - 0.014);
            push_blob_of(
                mesh,
                (12, 8),
                (knot, Vec3::new(0.018, 0.018, 0.012)),
                [0.85, 0.85, 0.85, 1.0],
                |way| squared(way) * (1.0 + 0.2 * way.y),
            );
        }
        Neckwear::BowTie => {
            let knot = Vec3::new(0.0, KNOT_M + 0.008, ahead_m(trunk, KNOT_M) - 0.017);
            for side in [-1.0_f32, 1.0] {
                let wing = knot + Vec3::X * (side * 0.029);
                push_blob_of(
                    mesh,
                    (16, 10),
                    (wing, Vec3::new(0.029, 0.021, 0.009)),
                    WHITE,
                    |way| squared(way) * (0.82 + 0.25 * way.x * side),
                );
            }
            push_blob_of(
                mesh,
                (10, 8),
                (knot, Vec3::new(0.008, 0.011, 0.011)),
                [0.7, 0.7, 0.7, 1.0],
                |_| 1.0,
            );
        }
        Neckwear::Headphones => {
            // The bow goes round behind, and the two cups lie on the collar bones.
            let bow: Vec<Vec3> = (0..=14_u8)
                .map(|step| {
                    let turn = (f32::from(step) / 14.0 - 0.5) * 3.5;
                    Vec3::new(
                        0.094 * turn.sin(),
                        0.603 - 0.022 * (1.0 - turn.cos()),
                        0.018 + 0.095 * turn.cos(),
                    )
                })
                .collect();
            push_strap(mesh, &bow, Vec3::Y, (0.026, 0.012), WHITE);
            for side in [-1.0_f32, 1.0] {
                let cup = Vec3::new(side * 0.082, 0.573, -0.048);
                let half = Vec3::new(0.024, 0.036, 0.034);
                push_blob_of(mesh, (18, 10), (cup, half), WHITE, squared);
                let pad = cup - Vec3::new(side * 0.02, 0.0, 0.0);
                let half = Vec3::new(0.014, 0.033, 0.031);
                push_blob_of(mesh, (16, 8), (pad, half), [0.15, 0.15, 0.15, 1.0], |_| 1.0);
            }
        }
        Neckwear::Beads => {
            const BEADS: u8 = 30;
            for bead in 0..BEADS {
                let share = f32::from(bead) / f32::from(BEADS);
                let at = over(hung(share, 0.44, 0.082)) + Vec3::Y * 0.002;
                let size = Vec3::splat(0.0085 + 0.003 * (share * TAU * 0.5).sin());
                let bright = if bead % 3 == 0 { 1.9 } else { 1.0 };
                let color = [bright, bright, bright, 1.0];
                push_blob_of(mesh, (8, 6), (at, size), color, |_| 1.0);
            }
        }
        Neckwear::Chain => {
            let line: Vec<Vec3> = (0..=30_u8)
                .map(|step| over(hung(f32::from(step) / 30.0, 0.465, 0.08)))
                .collect();
            push_strap(mesh, &line, Vec3::Y, (0.005, 0.004), GOLD);
            let end = over(hung(0.5, 0.465, 0.08)) - Vec3::new(0.0, 0.012, 0.002);
            push_blob_of(
                mesh,
                (14, 8),
                (end, Vec3::new(0.012, 0.014, 0.004)),
                GOLD,
                |_| 1.0,
            );
        }
        Neckwear::Lanyard => {
            let line: Vec<Vec3> = (0..=30_u8)
                .map(|step| over(hung(f32::from(step) / 30.0, 0.34, 0.085)))
                .collect();
            push_strap(
                mesh,
                &line,
                Vec3::X,
                (0.015, 0.003),
                [0.04, 0.16, 0.42, 1.0],
            );
            let front = over(Vec3::new(0.0, 0.285, ahead_m(trunk, 0.285)));
            let card = front - Vec3::Z * 0.006;
            push_box(
                mesh,
                card,
                Vec3::new(0.062, 0.088, 0.004),
                [0.8, 0.8, 0.78, 1.0],
            );
            push_box(
                mesh,
                card + Vec3::new(0.0, 0.03, -0.0025),
                Vec3::new(0.056, 0.018, 0.002),
                [0.04, 0.16, 0.42, 1.0],
            );
            push_box(
                mesh,
                card + Vec3::new(-0.013, -0.008, -0.0025),
                Vec3::new(0.024, 0.03, 0.002),
                [0.25, 0.2, 0.17, 1.0],
            );
        }
    }
    mesh.uvs.resize(mesh.positions.len(), [0.0, 0.0]);
}

/// A ring round a forearm at a height from the elbow, half so wide and deep, in metres.
fn push_ring(mesh: &mut MeshData, up_m: f32, half: (f32, f32), size: (f32, f32), color: [f32; 4]) {
    let places: Vec<Vec3> = (0..=18_u8)
        .map(|corner| {
            let (sin, cos) = (f32::from(corner) / 18.0 * TAU).sin_cos();
            Vec3::new(half.0 * cos, up_m, half.1 * sin)
        })
        .collect();
    push_strap(mesh, &places, Vec3::Y, size, color);
}

/// What is round a wrist, on a forearm that hangs from its elbow.
pub(super) fn push_wristwear(mesh: &mut MeshData, worn: Wristwear, is_left: bool) {
    match worn {
        Wristwear::Bare => {}
        Wristwear::Watch => {
            push_ring(mesh, -0.212, (0.0285, 0.0315), (0.02, 0.004), LEATHER);
            // Its face is on the back of the hand's side, away from the body.
            let out = if is_left { -1.0 } else { 1.0 };
            for (far, round, color) in [
                (0.03, 0.0185, GOLD),
                (0.0335, 0.0155, [0.75, 0.75, 0.72, 1.0]),
            ] {
                let middle = Vec3::new(out * far, -0.212, 0.0);
                push_blob_of(
                    mesh,
                    (16, 8),
                    (middle, Vec3::new(0.005, round, round)),
                    color,
                    |way| {
                        let flat = way.y.hypot(way.z).max(1e-3);
                        (1.0 / flat).min(1.0 / way.x.abs().max(1e-3))
                    },
                );
            }
            for (size, aside) in [
                (Vec3::new(0.0015, 0.011, 0.0022), Vec3::Y * 0.005),
                (Vec3::new(0.0015, 0.0022, 0.008), Vec3::Z * 0.0035),
            ] {
                let hand = Vec3::new(out * 0.0388, -0.212, 0.0) + aside;
                push_box(mesh, hand, size, LEATHER);
            }
        }
        Wristwear::Bangles => {
            for (ring, up_m) in [-0.194, -0.206, -0.219].into_iter().enumerate() {
                let color = if ring == 1 {
                    [0.5, 0.5, 0.52, 1.0]
                } else {
                    GOLD
                };
                push_ring(mesh, up_m, (0.0325, 0.036), (0.005, 0.005), color);
            }
        }
        Wristwear::Sweatbands => {
            let band = [0.72, 0.72, 0.72, 1.0];
            push_ring(mesh, -0.205, (0.0295, 0.0325), (0.05, 0.008), band);
            let stripe = [0.45, 0.06, 0.06, 1.0];
            push_ring(mesh, -0.205, (0.0305, 0.0335), (0.009, 0.0085), stripe);
        }
    }
    mesh.uvs.resize(mesh.positions.len(), [0.0, 0.0]);
}
