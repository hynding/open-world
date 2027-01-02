//! Haircuts and beards of more than a shell over the skull: plaits, ropes, knots and crests.

use super::dress::push_strap;
use super::form::{eased, shade};
use super::head::{HAIR_ENDS, HAIR_FINE, HANGING_ENDS, SKULL, SKULL_M, curl, push_shell, strand};
use super::mesh::{WHITE, push_blob_of};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::{Beard, Hair};
use std::f32::consts::{PI, TAU};

/// Where a plait before a shoulder goes on the right, and where one down the back does, from the
/// neck, in metres.
const BEFORE: [Vec3; 6] = [
    Vec3::new(0.074, 0.135, 0.018),
    Vec3::new(0.084, 0.06, 0.012),
    Vec3::new(0.09, 0.0, -0.045),
    Vec3::new(0.09, -0.06, -0.1),
    Vec3::new(0.087, -0.13, -0.13),
    Vec3::new(0.084, -0.2, -0.138),
];
const BEHIND: [Vec3; 6] = [
    Vec3::new(0.0, 0.165, 0.098),
    Vec3::new(0.0, 0.08, 0.112),
    Vec3::new(0.0, 0.0, 0.115),
    Vec3::new(0.0, -0.09, 0.13),
    Vec3::new(0.0, -0.18, 0.138),
    Vec3::new(0.0, -0.26, 0.13),
];

/// The place a share of the way along a line through places.
fn along(places: &[Vec3], share: f32) -> Vec3 {
    let last = places.len().saturating_sub(1);
    let at = share.clamp(0.0, 1.0) * last as f32;
    let index = (at as usize).min(last.saturating_sub(1));
    let of = |index: usize| places.get(index.min(last)).copied().unwrap_or_default();
    of(index).lerp(of(index + 1), at - index as f32)
}

/// Adds a plait along places: so many plaits over one another, each half so wide in metres, and a
/// tuft after the band at its end.
fn push_plait(mesh: &mut MeshData, places: &[Vec3], knots: u8, half_m: f32) {
    for knot in 0..knots {
        let share = f32::from(knot) / f32::from(knots);
        let at = along(places, share);
        let side = if knot % 2 == 0 { 1.0 } else { -1.0 };
        let wide = half_m * (1.0 - 0.25 * share);
        let first_vertex = mesh.positions.len();
        let aside = Vec3::new(side * wide * 0.28, 0.0, 0.0);
        let size = Vec3::new(wide * 0.95, wide * 1.15, wide * 0.8);
        push_blob_of(mesh, (10, 6), (at + aside, size), WHITE, |_| 1.0);
        shade(mesh, first_vertex, |vertex| {
            let from = vertex - at;
            let lies = ((from.y * side * 0.8 + from.x) * 420.0).sin();
            0.95 + 0.25 * lies * 0.6 + 0.2 * (from.y / wide)
        });
    }
    let end = along(places, 1.0);
    let band = Vec3::new(half_m * 0.55, half_m * 0.35, half_m * 0.55);
    push_blob_of(mesh, (10, 6), (end, band), [0.4, 0.4, 0.4, 1.0], |_| 1.0);
    let tuft = Vec3::new(half_m * 0.6, half_m * 1.3, half_m * 0.55);
    push_blob_of(
        mesh,
        (12, 8),
        (end - Vec3::Y * half_m * 1.4, tuft),
        WHITE,
        |_| 1.0,
    );
}

/// A knot of wound hair.
fn push_knot(mesh: &mut MeshData, middle: Vec3, half: Vec3) {
    let first_vertex = mesh.positions.len();
    let wound = |way: Vec3| (way.y * 9.0 + way.x.atan2(way.z) * 2.0).sin();
    push_blob_of(mesh, (20, 12), (middle, half), WHITE, |way| {
        1.0 + 0.05 * wound(way)
    });
    shade(mesh, first_vertex, |at| {
        1.0 + 0.3 * wound((at - middle).normalize_or(Vec3::Y))
    });
}

/// The cuts that [`super::head::push_hair`] leaves to here.
pub(super) fn push_other_hair(mesh: &mut MeshData, hair: Hair) {
    let tied = |way: Vec3| 1.055 + strand(way) * 0.01;
    match hair {
        Hair::Plaits => {
            push_shell(mesh, &HAIR_ENDS, tied, strand, 0.4);
            let other = BEFORE.map(|at| Vec3::new(-at.x, at.y, at.z));
            for places in [BEFORE, other] {
                push_plait(mesh, &places, 11, 0.021);
            }
        }
        Hair::Plait => {
            push_shell(mesh, &HAIR_ENDS, tied, strand, 0.4);
            push_plait(mesh, &BEHIND, 13, 0.027);
        }
        Hair::TwoBuns => {
            push_shell(mesh, &HAIR_ENDS, tied, strand, 0.4);
            for side in [-1.0_f32, 1.0] {
                let middle = Vec3::new(side * 0.056, 0.276, 0.02);
                push_knot(mesh, middle, Vec3::new(0.034, 0.032, 0.034));
            }
        }
        Hair::Locks => {
            push_shell(
                mesh,
                &HANGING_ENDS,
                |way| 1.06 + strand(way * 1.3) * 0.022,
                strand,
                0.4,
            );
            // Ropes from before one ear round the back to the other, in two rows.
            const ROPES: u8 = 34;
            for rope in 0..ROPES {
                let share = (f32::from(rope) + 0.5) / f32::from(ROPES);
                let round = 1.22 + share * (TAU - 2.44);
                let is_outer = rope % 2 == 0;
                let (out, top) = if is_outer { (1.13, 0.232) } else { (1.06, 0.2) };
                let (sin, cos) = round.sin_cos();
                let behind = (1.0 - cos) * 0.5;
                let low = -0.055 - 0.075 * behind - 0.02 * (f32::from(rope) * 2.4).sin();
                let place = |up: f32, far: f32| {
                    Vec3::new(
                        sin * SKULL_M.x * far,
                        up,
                        -cos * SKULL_M.z * far + 0.03 * eased((0.1 - up) / 0.15) * behind,
                    )
                };
                let places = [
                    place(top + 0.028, out * 0.66),
                    place(0.185, out),
                    place(0.1, out * 1.04),
                    place(0.02, out * 1.1),
                    place(low, out * 1.16),
                ];
                let bright = 0.8 + 0.35 * (f32::from(rope) * 1.9).sin().abs();
                let color = [bright, bright, bright, 1.0];
                push_strap(mesh, &places, Vec3::X, (0.0155, 0.0135), color);
            }
        }
        Hair::FlatTop => push_shell(
            mesh,
            &HAIR_ENDS,
            |way| {
                // Level on top, and close at the sides.
                let level = 1.27 / way.y.max(0.2);
                let stands = 1.04 + 0.42 * eased((way.y - 0.3) / 0.4);
                stands.min(level) + curl(way * 1.6) * 0.008
            },
            |way| curl(way * 1.6) * 0.8,
            0.22,
        ),
        Hair::Crest => push_shell(
            mesh,
            &HAIR_ENDS,
            |way| {
                let crest = (-(way.x / 0.17).powi(2)).exp() * eased((way.y + 0.25) / 0.6);
                let spikes = 1.0 + 0.1 * (way.z.atan2(way.y) * 17.0).sin();
                1.02 + curl(way * 2.0) * 0.003 + 0.62 * crest * spikes
            },
            |way| (way.z.atan2(way.y) * 17.0).sin() * eased(1.0 - way.x.abs() * 4.0),
            0.25,
        ),
        _ => {}
    }
}

/// Adds what of a beard goes past the jaw: a long one over the chest, and the ends of a
/// moustache that turn up.
pub(super) fn push_past_jaw(mesh: &mut MeshData, beard: Beard) {
    match beard {
        Beard::Long => {
            let middle = Vec3::new(0.0, 0.03, -0.083);
            let first_vertex = mesh.positions.len();
            let lies = |way: Vec3| (way.x * 11.0 + (way.y * 4.0).sin() * 0.8).sin();
            push_blob_of(
                mesh,
                (HAIR_FINE.0 / 2, HAIR_FINE.1),
                (middle, Vec3::new(0.05, 0.096, 0.032)),
                WHITE,
                |way| (1.0 + 0.05 * lies(way)) * (1.0 - 0.22 * eased(-way.y)),
            );
            shade(mesh, first_vertex, |at| {
                1.0 + 0.26 * lies((at - middle).normalize_or(Vec3::Y))
            });
        }
        Beard::Handlebar => {
            for side in [-1.0_f32, 1.0] {
                // Out from over the lip, then up and round.
                let places = [0.0_f32, 0.25, 0.5, 0.75, 1.0].map(|share| {
                    let turn = share * PI * 0.95;
                    Vec3::new(
                        side * (0.022 + 0.02 * turn.sin() + 0.006 * share),
                        0.1235 - 0.003 * turn.sin() + 0.017 * share * share,
                        -0.0935 + 0.0155 * turn.sin(),
                    )
                });
                let wide = [0.007, 0.007, 0.006, 0.0045, 0.0025];
                for (pair, wide) in places.windows(2).zip(wide) {
                    let middle = (pair[0] + pair[1]) * 0.5;
                    let long = pair[0].distance(pair[1]) * 0.5 + 0.0025;
                    let size = Vec3::new(long.max(wide), wide, wide);
                    push_blob_of(mesh, (10, 6), (middle, size), WHITE, |_| 1.0);
                }
            }
        }
        _ => {}
    }
}

/// The height of the crown over the neck, in metres, which what stands on the hair goes by.
pub(super) const CROWN_M: f32 = SKULL.y + SKULL_M.y;
