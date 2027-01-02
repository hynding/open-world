//! Bags of more kinds than a backpack and a satchel, on the trunk as [`super::dress`] makes it.

use super::dress::{Trunk, ahead_m, push_shoulder_straps, push_strap};
use super::form::shade;
use super::mesh::{WHITE, push_blob_of, squared};
use crate::primitives::push_box;
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::Bag;
use std::f32::consts::TAU;

const STRAP: [f32; 4] = [0.6, 0.6, 0.6, 1.0];
const DARK: [f32; 4] = [0.28, 0.28, 0.28, 1.0];
/// A buckle or a clasp, as a share of the colour of a bag.
const METAL: [f32; 4] = [3.2, 2.6, 1.8, 1.0];

/// Adds a roll that lies across: its middle, half its length and its radius, in metres.
fn push_roll(mesh: &mut MeshData, middle: Vec3, (half_m, round_m): (f32, f32), color: [f32; 4]) {
    let first_vertex = mesh.positions.len();
    push_blob_of(
        mesh,
        (28, 22),
        (middle, Vec3::new(half_m, round_m, round_m)),
        color,
        |way| {
            // Straight along, and flat at its two ends.
            let aside = way.y.hypot(way.z).max(1e-3);
            (1.0 / aside).min(1.0 / way.x.abs().max(1e-3))
        },
    );
    shade(mesh, first_vertex, |at| {
        // The ends show how it is wound.
        let from = at - middle;
        let is_end = from.x.abs() > half_m * 0.995;
        let far = from.y.hypot(from.z) / round_m;
        if is_end && (far * 4.0 + from.y.atan2(from.z) / TAU).rem_euclid(1.0) < 0.5 {
            0.55
        } else {
            1.0
        }
    });
}

/// The bags that [`super::dress::push_bag`] leaves to here. `over` moves the place of a strap out
/// of what is under it.
pub(super) fn push_other_bag(
    mesh: &mut MeshData,
    bag: Bag,
    trunk: Trunk,
    over: impl Fn(Vec3) -> Vec3,
) {
    // The strap of a bag that hangs from a shoulder on the same side, from before it to behind.
    let on_shoulder = |side: f32, top_m: f32| {
        [
            Vec3::new(side * 0.215, top_m, -0.065),
            Vec3::new(side * 0.2, 0.43, -0.068),
            Vec3::new(side * 0.158, 0.535, -0.052),
            Vec3::new(side * 0.142, 0.578, 0.005),
            Vec3::new(side * 0.158, 0.535, 0.062),
            Vec3::new(side * 0.2, 0.43, 0.085),
            Vec3::new(side * 0.215, top_m, 0.085),
        ]
    };
    match bag {
        Bag::Tote => {
            let sack = (Vec3::new(0.225, 0.03, 0.012), Vec3::new(0.032, 0.175, 0.16));
            push_blob_of(mesh, (28, 18), sack, [1.5, 1.45, 1.3, 1.0], squared);
            // A mark on the side that is seen, and something that looks out at the top.
            let mark = (
                Vec3::new(0.2545, 0.03, 0.012),
                Vec3::new(0.006, 0.055, 0.055),
            );
            push_blob_of(mesh, (18, 8), mark, DARK, |_| 1.0);
            let green = (Vec3::new(0.225, 0.2, 0.06), Vec3::new(0.02, 0.055, 0.045));
            push_blob_of(mesh, (12, 8), green, [0.9, 2.2, 0.6, 1.0], |way| {
                1.0 + 0.18 * (way.x * 9.0 + way.z * 7.0).sin()
            });
            let strap = on_shoulder(1.0, 0.17).map(&over);
            push_strap(mesh, &strap, Vec3::Z, (0.03, 0.008), STRAP);
        }
        Bag::Handbag => {
            let sack = (
                Vec3::new(-0.222, 0.12, 0.015),
                Vec3::new(0.042, 0.085, 0.125),
            );
            push_blob_of(mesh, (26, 16), sack, WHITE, |way| {
                // Narrower at the top.
                squared(way) * (1.0 - 0.1 * way.y)
            });
            let flap = (
                Vec3::new(-0.259, 0.155, 0.015),
                Vec3::new(0.012, 0.045, 0.108),
            );
            push_blob_of(mesh, (18, 10), flap, [0.82, 0.82, 0.82, 1.0], squared);
            let clasp = (
                Vec3::new(-0.272, 0.122, 0.015),
                Vec3::new(0.005, 0.01, 0.014),
            );
            push_blob_of(mesh, (10, 6), clasp, METAL, squared);
            let strap = on_shoulder(-1.0, 0.18).map(&over);
            push_strap(mesh, &strap, Vec3::Z, (0.016, 0.01), WHITE);
        }
        Bag::WaistBag => {
            const CORNERS: u8 = 28;
            let belt: Vec<Vec3> = (0..=CORNERS)
                .map(|corner| {
                    let (sin, cos) = (f32::from(corner) / f32::from(CORNERS) * TAU).sin_cos();
                    over(Vec3::new(0.1 * sin, 0.085, 0.006 - 0.07 * cos))
                })
                .collect();
            push_strap(mesh, &belt, Vec3::Y, (0.032, 0.007), STRAP);
            let front = ahead_m(trunk, 0.075) - 0.034;
            let sack = (Vec3::new(0.025, 0.072, front), Vec3::new(0.1, 0.055, 0.036));
            push_blob_of(mesh, (26, 14), sack, WHITE, |way| {
                squared(way) * (1.0 - 0.13 * way.x.abs() * (1.0 - way.y))
            });
            let zip = Vec3::new(0.025, 0.092, front - 0.034);
            push_box(mesh, zip, Vec3::new(0.12, 0.005, 0.006), DARK);
        }
        Bag::RolledMat => {
            push_roll(mesh, Vec3::new(0.0, 0.3, 0.19), (0.3, 0.066), WHITE);
            for x in [-0.17_f32, 0.17] {
                let round: Vec<Vec3> = (0..=14_u8)
                    .map(|corner| {
                        let (sin, cos) = (f32::from(corner) / 14.0 * TAU).sin_cos();
                        Vec3::new(x, 0.3 + 0.069 * sin, 0.19 + 0.069 * cos)
                    })
                    .collect();
                push_strap(mesh, &round, Vec3::X, (0.022, 0.006), DARK);
            }
            // One strap from end to end, over a shoulder and across the chest.
            let strap = [
                Vec3::new(-0.17, 0.3, 0.126),
                Vec3::new(-0.17, 0.24, 0.0),
                Vec3::new(-0.12, 0.27, -0.118),
                Vec3::new(-0.03, 0.38, -0.14),
                Vec3::new(0.05, 0.49, -0.125),
                Vec3::new(0.1, 0.56, -0.07),
                Vec3::new(0.112, 0.588, 0.0),
                Vec3::new(0.12, 0.54, 0.085),
                Vec3::new(0.15, 0.42, 0.125),
                Vec3::new(0.17, 0.35, 0.145),
            ]
            .map(&over);
            push_strap(mesh, &strap, Vec3::new(0.6, 0.0, 0.8), (0.03, 0.008), STRAP);
        }
        Bag::Camera => {
            let up_m = 0.27;
            let front = ahead_m(trunk, up_m) - 0.034;
            let middle = Vec3::new(0.0, up_m, front);
            push_box(mesh, middle, Vec3::new(0.136, 0.08, 0.046), DARK);
            push_box(
                mesh,
                middle + Vec3::new(0.0, 0.05, -0.002),
                Vec3::new(0.05, 0.026, 0.044),
                DARK,
            );
            for (out, round, color) in [
                (0.032, 0.033, DARK),
                (0.058, 0.03, STRAP),
                (0.071, 0.023, [0.06, 0.07, 0.12, 1.0]),
            ] {
                let lens = (
                    middle + Vec3::new(0.0, -0.002, -out),
                    Vec3::new(round, round, 0.02),
                );
                push_blob_of(mesh, (18, 8), lens, color, |way| {
                    // A flat can, as far as its ends go.
                    (1.0 / way.x.hypot(way.y).max(1e-3)).min(1.0 / way.z.abs().max(1e-3))
                });
            }
            let strap = [
                Vec3::new(-0.066, 0.3, -0.13),
                Vec3::new(-0.08, 0.4, -0.13),
                Vec3::new(-0.086, 0.5, -0.11),
                Vec3::new(-0.085, 0.578, -0.045),
                Vec3::new(-0.066, 0.606, 0.045),
                Vec3::new(0.0, 0.612, 0.09),
                Vec3::new(0.066, 0.606, 0.045),
                Vec3::new(0.085, 0.578, -0.045),
                Vec3::new(0.086, 0.5, -0.11),
                Vec3::new(0.08, 0.4, -0.13),
                Vec3::new(0.066, 0.3, -0.13),
            ]
            .map(&over);
            push_strap(mesh, &strap, Vec3::X, (0.026, 0.006), STRAP);
        }
        Bag::HikingPack => {
            let sack = (Vec3::new(0.0, 0.34, 0.21), Vec3::new(0.155, 0.28, 0.1));
            push_blob_of(mesh, (28, 20), sack, WHITE, squared);
            let lid = (Vec3::new(0.0, 0.645, 0.2), Vec3::new(0.15, 0.05, 0.1));
            push_blob_of(mesh, (24, 12), lid, [0.8, 0.8, 0.8, 1.0], squared);
            push_roll(
                mesh,
                Vec3::new(0.0, 0.025, 0.215),
                (0.21, 0.052),
                [2.0, 1.3, 0.7, 1.0],
            );
            for x in [-0.08_f32, 0.08] {
                let down = [
                    Vec3::new(x, 0.68, 0.28),
                    Vec3::new(x, 0.58, 0.312),
                    Vec3::new(x, 0.34, 0.322),
                    Vec3::new(x, 0.1, 0.308),
                    Vec3::new(x, 0.0, 0.272),
                ];
                push_strap(mesh, &down, Vec3::X, (0.022, 0.008), DARK);
            }
            let pocket = (Vec3::new(0.0, 0.3, 0.32), Vec3::new(0.06, 0.085, 0.025));
            push_blob_of(mesh, (18, 10), pocket, [0.86, 0.86, 0.86, 1.0], squared);
            // A bottle in a net at the side.
            let bottle = (Vec3::new(0.178, 0.23, 0.2), Vec3::new(0.034, 0.105, 0.034));
            push_blob_of(mesh, (14, 12), bottle, [1.6, 2.6, 3.4, 1.0], squared);
            push_shoulder_straps(mesh, &over, STRAP);
            // And a belt over the hips, closed before them.
            const CORNERS: u8 = 28;
            let belt: Vec<Vec3> = (0..=CORNERS)
                .map(|corner| {
                    let (sin, cos) = (f32::from(corner) / f32::from(CORNERS) * TAU).sin_cos();
                    over(Vec3::new(0.1 * sin, 0.1, 0.006 - 0.07 * cos))
                })
                .collect();
            push_strap(mesh, &belt, Vec3::Y, (0.04, 0.01), STRAP);
        }
        Bag::Bare | Bag::Backpack | Bag::Satchel => {}
    }
}
