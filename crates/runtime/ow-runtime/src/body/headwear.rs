//! Hats, cloths and glasses of more kinds, for a head as [`super::head`] makes it.

use super::dress::push_strap;
use super::form::{Place, Ring, eased, push_form, push_form_of, shade};
use super::hair::CROWN_M;
use super::head::{EYES_M, HAIR_UNDER, RIM, SHADE, SKULL, SKULL_M};
use super::mesh::{WHITE, push_blob, push_blob_of};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::{Glasses, Hat};
use std::f32::consts::TAU;

/// How many corners and rings what lies close round a head has.
const CLOSE: (usize, usize) = (44, 24);
/// Wire of gold, and dark glass in it.
const WIRE: [f32; 4] = [0.55, 0.4, 0.16, 1.0];

/// Adds a hat of rings whose brim is bent: `bent_m` says how far up each place of the brim goes, in
/// metres, by how far to the side and behind it is.
fn push_brimmed(
    mesh: &mut MeshData,
    rings: &[Ring],
    brim: (f32, impl Fn(Vec3) -> f32),
    own: impl Fn(Place) -> f32,
) {
    const AROUND: usize = 48;
    let turned = |corner: usize| corner as f32 / AROUND as f32 * TAU;
    let (from_m, bent_m) = brim;
    push_form_of(mesh, (AROUND, 3), rings, turned, |at, place| {
        let is_brim = at.x.hypot(at.z * 0.8) > from_m;
        let up_m = if is_brim { bent_m(at) } else { 0.0 };
        let bright = own(place);
        (at + Vec3::Y * up_m, [bright, bright, bright, 1.0])
    });
}

/// Adds what lies close round a head: over the hair where `grows` says 1, as far out as `out`, and
/// under it where it says 0.
fn push_close(mesh: &mut MeshData, grows: impl Fn(Vec3) -> f32, out: impl Fn(Vec3) -> f32) {
    push_blob_of(mesh, CLOSE, (SKULL, SKULL_M), WHITE, |way| {
        HAIR_UNDER + (out(way) - HAIR_UNDER) * grows(way)
    });
}

/// Adds a band round the brow, so wide in metres, higher before than behind.
fn push_band(mesh: &mut MeshData, wide_m: f32) {
    const CORNERS: u8 = 28;
    let places: Vec<Vec3> = (0..=CORNERS)
        .map(|corner| {
            let (sin, cos) = (f32::from(corner) / f32::from(CORNERS) * TAU).sin_cos();
            Vec3::new(0.0815 * sin, 0.226 + 0.012 * cos, -0.1035 * cos)
        })
        .collect();
    push_strap(mesh, &places, Vec3::Y, (wide_m, 0.007), WHITE);
}

/// Adds the peak of a cap, ahead of its edge, so long in metres.
fn push_peak(mesh: &mut MeshData, middle: Vec3, half: Vec3) {
    let first_vertex = mesh.positions.len();
    push_blob_of(mesh, (24, 8), (middle, half), WHITE, |_| 1.0);
    for position in mesh.positions.iter_mut().skip(first_vertex) {
        position[1] -= 2.6 * position[0] * position[0];
    }
}

/// How cloth lies that is wound round a head, from -1 to 1.
fn wound(way: Vec3) -> f32 {
    let round = way.x.atan2(-way.z);
    (way.y * 15.0 + way.x * 3.4 + (round * 2.0).sin() * 0.7).sin()
}

/// The hats that [`super::head::push_hat`] leaves to here.
pub(super) fn push_other_hat(mesh: &mut MeshData, hat: Hat) {
    match hat {
        Hat::Felt => {
            let rings = [
                (0.308, 0.006, 0.016, 0.05),
                (0.324, 0.004, 0.05, 0.082),
                (0.32, 0.004, 0.074, 0.1),
                (0.29, 0.004, 0.087, 0.109),
                (0.236, 0.002, 0.0925, 0.1145),
                (0.231, 0.0, 0.105, 0.128),
                (0.227, 0.0, 0.14, 0.164),
                (0.2225, 0.0, 0.141, 0.165),
                (0.2235, 0.0, 0.11, 0.13),
                (0.226, 0.0, 0.09, 0.11),
            ];
            let bent = |at: Vec3| 0.9 * (at.x.abs() - 0.09).max(0.0) * 0.35 + 0.05 * at.z;
            push_brimmed(mesh, &rings, (0.115, bent), |place| {
                if (0.238..0.262).contains(&place.up_m) {
                    0.3
                } else {
                    1.0
                }
            });
        }
        Hat::Cowboy => {
            let rings = [
                (0.316, 0.006, 0.014, 0.052),
                (0.34, 0.006, 0.05, 0.086),
                (0.334, 0.004, 0.072, 0.1),
                (0.298, 0.002, 0.084, 0.106),
                (0.238, 0.0, 0.094, 0.1155),
                (0.232, 0.0, 0.11, 0.132),
                (0.226, 0.0, 0.178, 0.196),
                (0.221, 0.0, 0.179, 0.197),
                (0.223, 0.0, 0.12, 0.14),
                (0.226, 0.0, 0.09, 0.11),
            ];
            // Up at the sides, down before and behind.
            let bent = |at: Vec3| {
                let aside = ((at.x.abs() - 0.095) / 0.085).max(0.0);
                let ahead = ((at.z.abs() - 0.12) / 0.08).max(0.0);
                0.062 * aside * aside - 0.022 * ahead * ahead
            };
            push_brimmed(mesh, &rings, (0.118, bent), |place| {
                if (0.24..0.254).contains(&place.up_m) {
                    0.4
                } else {
                    1.0
                }
            });
        }
        Hat::Bucket => {
            let rings = [
                (0.314, 0.004, 0.06, 0.08),
                (0.31, 0.004, 0.078, 0.1),
                (0.296, 0.004, 0.086, 0.107),
                (0.242, 0.002, 0.0925, 0.1145),
                (0.235, 0.0, 0.0965, 0.119),
                (0.206, 0.0, 0.128, 0.15),
                (0.2, 0.0, 0.129, 0.151),
                (0.205, 0.0, 0.118, 0.14),
                (0.23, 0.0, 0.0905, 0.1105),
            ];
            push_form(mesh, (40, 3), &rings, WHITE, |place| {
                // Rows of stitches round the brim.
                let is_sewn = place.up_m < 0.235 && (place.up_m / 0.0075).rem_euclid(1.0) < 0.28;
                (0.0, if is_sewn { 0.72 } else { 1.0 })
            });
        }
        Hat::Beret => {
            push_close(
                mesh,
                |way| eased((way.y - 0.42) / 0.12),
                |way| 1.13 + 0.01 * (way.x.atan2(way.z) * 30.0).sin(),
            );
            let first_vertex = mesh.positions.len();
            let middle = Vec3::new(0.02, 0.263, 0.012);
            push_blob_of(
                mesh,
                (40, 16),
                (middle, Vec3::new(0.112, 0.036, 0.122)),
                WHITE,
                |way| 1.0 + 0.02 * (way.x.atan2(way.z) * 5.0).sin() * (1.0 - way.y.abs()),
            );
            // It hangs over to the right.
            for position in mesh.positions.iter_mut().skip(first_vertex) {
                position[1] -= 0.27 * (position[0] - middle.x);
            }
            let stalk = middle + Vec3::Y * 0.039;
            push_blob(mesh, stalk, Vec3::new(0.0035, 0.009, 0.0035), WHITE, |_| {
                1.0
            });
        }
        Hat::Visor => {
            push_band(mesh, 0.036);
            let peak = SKULL + Vec3::new(0.0, 0.05, -0.128);
            push_peak(mesh, peak, Vec3::new(0.074, 0.006, 0.08));
        }
        Hat::CapTurned => {
            push_close(mesh, |way| if way.y > 0.42 { 1.0 } else { 0.0 }, |_| 1.15);
            let first_vertex = mesh.positions.len();
            let peak = SKULL + Vec3::new(0.0, 0.043, 0.122);
            push_peak(mesh, peak, Vec3::new(0.072, 0.006, 0.075));
            for position in mesh.positions.iter_mut().skip(first_vertex) {
                position[1] -= 0.18 * (position[2] - 0.05).max(0.0);
            }
            let button = Vec3::Y * (SKULL.y + SKULL_M.y * 1.15);
            push_blob(mesh, button, Vec3::new(0.007, 0.004, 0.007), WHITE, |_| 1.0);
        }
        Hat::Headband => push_band(mesh, 0.032),
        Hat::Bandana => {
            let first_vertex = mesh.positions.len();
            push_close(
                mesh,
                |way| {
                    eased(
                        (way.y
                            - if way.z < 0.0 {
                                0.42
                            } else {
                                0.42 - 0.45 * way.z
                            })
                            / 0.08,
                    )
                },
                |way| 1.125 + 0.012 * (way.z * 16.0 + way.x * 5.0).sin() * way.z.max(0.0),
            );
            shade(mesh, first_vertex, |at| {
                let way = (at - SKULL).normalize_or(Vec3::Y);
                let spot = (way.x * 15.0).sin() * (way.z * 15.0 + way.y * 6.0).sin();
                if spot > 0.72 { 2.4 } else { 1.0 }
            });
            let knot = Vec3::new(0.0, 0.178, 0.112);
            push_blob(mesh, knot, Vec3::new(0.017, 0.014, 0.012), WHITE, |_| 1.0);
            for side in [-1.0_f32, 1.0] {
                let places = [
                    knot,
                    knot + Vec3::new(side * 0.014, -0.03, 0.006),
                    knot + Vec3::new(side * 0.026, -0.075, 0.003),
                ];
                push_strap(mesh, &places, Vec3::X, (0.024, 0.005), WHITE);
            }
        }
        Hat::FlatCap => {
            push_close(mesh, |way| eased((way.y - 0.4) / 0.1), |_| 1.12);
            let first_vertex = mesh.positions.len();
            let middle = Vec3::new(0.0, 0.268, -0.012);
            push_blob_of(
                mesh,
                (36, 14),
                (middle, Vec3::new(0.098, 0.036, 0.128)),
                WHITE,
                |_| 1.0,
            );
            // It comes down to the peak.
            for position in mesh.positions.iter_mut().skip(first_vertex) {
                position[1] -= 1.9 * (-position[2] - 0.02).max(0.0).powi(2) * 1.4;
            }
            push_peak(
                mesh,
                Vec3::new(0.0, 0.2345, -0.122),
                Vec3::new(0.07, 0.006, 0.046),
            );
            shade(mesh, first_vertex, |at| {
                // Woven in small bones.
                1.0 + 0.1 * (at.x * 900.0 + (at.z * 420.0).sin() * 2.0).sin()
            });
        }
        Hat::Turban => {
            let first_vertex = mesh.positions.len();
            push_close(
                mesh,
                |way| {
                    let ends = if way.z < 0.0 {
                        0.38 + 0.12 * (1.0 - way.x.abs()) - 0.38 * way.x.abs()
                    } else {
                        0.0 - 0.1 * way.z
                    };
                    eased((way.y - ends) / 0.14)
                },
                |way| {
                    let round = 1.0 - way.y.clamp(0.0, 1.0);
                    1.2 + 0.24 * round + 0.035 * wound(way)
                },
            );
            shade(mesh, first_vertex, |at| {
                0.95 + 0.17 * wound((at - SKULL).normalize_or(Vec3::Y))
            });
        }
        Hat::Headscarf => {
            let first_vertex = mesh.positions.len();
            push_close(
                mesh,
                |way| {
                    // Free is the face, as an oval before the head.
                    let oval = (way.x / 0.74).hypot((way.y + 0.25) / 0.82);
                    if way.z < 0.0 {
                        eased((oval - 0.93) / 0.16)
                    } else {
                        1.0
                    }
                },
                |way| 1.14 + 0.02 * eased(-way.y) + 0.012 * (way.z * 9.0 + way.y * 7.0).sin(),
            );
            push_form(
                mesh,
                (40, 3),
                &[
                    (0.122, 0.03, 0.072, 0.07),
                    (0.088, 0.02, 0.079, 0.088),
                    (0.05, 0.012, 0.08, 0.09),
                    (0.01, 0.012, 0.097, 0.095),
                    (-0.035, 0.012, 0.135, 0.108),
                    (-0.06, 0.012, 0.15, 0.114),
                    (-0.068, 0.012, 0.14, 0.104),
                ],
                WHITE,
                |place| {
                    let fold = (place.turned_rad() * 3.0 + place.up_m * 70.0).sin();
                    (0.003 * fold, 1.0 + 0.13 * fold)
                },
            );
            shade(mesh, first_vertex, |at| {
                1.0 + 0.05 * (at.y / CROWN_M * 24.0 + at.z * 30.0).sin()
            });
        }
        _ => {}
    }
}

/// Adds a loop of wire round a place before an eye, half so wide and high in metres, with its
/// lower half wider by a share.
fn push_loop(mesh: &mut MeshData, middle: Vec3, half: (f32, f32), fuller: f32) {
    const CORNERS: u8 = 14;
    let places: Vec<Vec3> = (0..=CORNERS)
        .map(|corner| {
            let (sin, cos) = (f32::from(corner) / f32::from(CORNERS) * TAU).sin_cos();
            let wide = half.0 * (1.0 - fuller * sin);
            let x = middle.x + cos * wide;
            // Bent round the face.
            let bent = 4.0 * (x * x - middle.x * middle.x);
            Vec3::new(x, middle.y + sin * half.1, middle.z + bent)
        })
        .collect();
    push_strap(mesh, &places, Vec3::Z, (0.0026, 0.0026), WIRE);
}

/// Adds the two arms of glasses that go back over the ears.
fn push_arms(mesh: &mut MeshData, up_m: f32, color: [f32; 4]) {
    for side in [-1.0_f32, 1.0] {
        let arm = Vec3::new(side * 0.0735, up_m, -0.04);
        push_blob_of(
            mesh,
            (8, 6),
            (arm, Vec3::new(0.003, 0.003, 0.056)),
            color,
            |_| 1.0,
        );
    }
}

/// The glasses that [`super::head::push_glasses`] leaves to here.
pub(super) fn push_other_glasses(mesh: &mut MeshData, glasses: Glasses) {
    match glasses {
        Glasses::Round => {
            for side in [-1.0_f32, 1.0] {
                let middle = Vec3::new(side * 0.0325, EYES_M.1, -0.1);
                push_loop(mesh, middle, (0.0205, 0.0205), 0.0);
            }
            let bridge = Vec3::new(0.0, EYES_M.1 + 0.006, -0.104);
            push_blob(
                mesh,
                bridge,
                Vec3::new(0.0125, 0.0016, 0.0016),
                WIRE,
                |_| 1.0,
            );
            push_arms(mesh, EYES_M.1 + 0.006, WIRE);
        }
        Glasses::Large => {
            for side in [-1.0_f32, 1.0] {
                let rim = Vec3::new(side * 0.034, 0.1725, -0.076);
                push_blob_of(
                    mesh,
                    (24, 14),
                    (rim, Vec3::new(0.0355, 0.0295, 0.0285)),
                    RIM,
                    |_| 1.0,
                );
                let glass = rim - Vec3::Z * 0.0035;
                let half = Vec3::new(0.0305, 0.0245, 0.0275);
                push_blob_of(mesh, (20, 12), (glass, half), SHADE, |_| 1.0);
            }
            push_arms(mesh, 0.184, RIM);
        }
        Glasses::Aviators => {
            for side in [-1.0_f32, 1.0] {
                let middle = Vec3::new(side * 0.0325, EYES_M.1 - 0.003, -0.099);
                push_loop(mesh, middle, (0.0235, 0.0215), 0.16);
                let glass = Vec3::new(side * 0.0315, EYES_M.1 - 0.003, -0.0815);
                push_blob_of(
                    mesh,
                    (18, 12),
                    (glass, Vec3::new(0.0235, 0.0205, 0.0195)),
                    [0.05, 0.035, 0.014, 1.0],
                    |way| 1.0 - 0.1 * way.y * (1.0 - way.z.abs()),
                );
            }
            for up in [0.005, 0.0155] {
                let bar = Vec3::new(0.0, EYES_M.1 + up, -0.103);
                push_blob(mesh, bar, Vec3::new(0.017, 0.0014, 0.0014), WIRE, |_| 1.0);
            }
            push_arms(mesh, EYES_M.1 + 0.008, WIRE);
        }
        Glasses::PushedUp => {
            for side in [-1.0_f32, 1.0] {
                let glass = Vec3::new(side * 0.031, 0.248, -0.078);
                push_blob_of(
                    mesh,
                    (18, 12),
                    (glass, Vec3::new(0.028, 0.019, 0.022)),
                    SHADE,
                    |_| 1.0,
                );
                let places = [
                    Vec3::new(side * 0.055, 0.25, -0.07),
                    Vec3::new(side * 0.0795, 0.222, -0.03),
                    Vec3::new(side * 0.0865, 0.19, 0.012),
                ];
                push_strap(mesh, &places, Vec3::Y, (0.007, 0.004), RIM);
            }
            let bridge = Vec3::new(0.0, 0.251, -0.0945);
            push_blob(mesh, bridge, Vec3::new(0.013, 0.004, 0.005), SHADE, |_| 1.0);
        }
        _ => {}
    }
}
