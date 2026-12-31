//! What is thrown, struck and won on a pier. Each stands on what is under it at zero, its
//! front away from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe, lying};
use crate::glow::FAIR_BULB;
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

/// A milk bottle of painted wood, as they are stacked at a fair, with a band in its colour.
pub(crate) fn milk_bottle(it: &mut Solid, color: Color) {
    let rims = [
        (0.0, 0.05),
        (0.012, 0.055),
        (0.135, 0.055),
        (0.175, 0.036),
        (0.195, 0.024),
        (0.226, 0.024),
        (0.23, 0.029),
        (0.25, 0.029),
    ];
    lathe(it, &rims, 14, WHITE);
    lathe(it, &[(0.05, 0.0562), (0.1, 0.0562)], 14, color);
}

/// A ring of rope to throw, bound with tape in four places.
pub(crate) fn rope_ring(it: &mut Solid, color: Color) {
    let path = round(at(0.0, 0.011, 0.0), Vec3::Y, (0.076, 0.076), 24);
    it.hoop(&path, 0.011, 7, color);
    for tape in 0..4_u8 {
        let turned = Quat::from_axis_angle(Vec3::Y, f32::from(tape) * TAU * 0.25);
        it.placed(at(0.0, 0.011, 0.0), turned, |it| {
            it.bar(
                at(0.076, 0.0, -0.012),
                at(0.076, 0.0, 0.012),
                0.0125,
                7,
                WHITE,
            );
        });
    }
}

/// A balloon with its knot below.
pub(crate) fn toy_balloon(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.012, 0.004),
            (0.03, 0.03),
            (0.07, 0.078),
            (0.12, 0.111),
            (0.17, 0.12),
            (0.215, 0.106),
            (0.25, 0.073),
            (0.27, 0.036),
            (0.276, 0.0),
        ],
        16,
        color,
    );
    lathe(it, &[(0.0, 0.012), (0.014, 0.004)], 8, shade(color, 0.6));
    // Where the light catches it.
    it.ball(
        at(-0.045, 0.215, -0.085),
        at(0.035, 0.045, 0.02),
        7,
        &|_| WHITE,
    );
}

/// A dart with its point away from the hand.
pub(crate) fn dart(it: &mut Solid, color: Color) {
    lying(
        it,
        at(0.0, 0.016, 0.02),
        &[
            (0.0, 0.003),
            (0.01, 0.0055),
            (0.045, 0.0055),
            (0.06, 0.002),
            (0.1, 0.0),
        ],
        8,
        STEEL,
    );
    lying(
        it,
        at(0.0, 0.016, 0.05),
        &[(0.0, 0.0025), (0.03, 0.0025)],
        6,
        IRON,
    );
    for quarter in 0..2_u8 {
        let turned = Quat::from_axis_angle(Vec3::Z, TAU * (0.125 + 0.25 * f32::from(quarter)));
        it.placed(at(0.0, 0.016, 0.058), turned, |it| {
            it.block(Vec3::ZERO, at(0.04, 0.0012, 0.034), color);
        });
    }
}

/// A gopher that looks out of its hole, with two teeth.
pub(crate) fn gopher(it: &mut Solid, color: Color) {
    let pale = shade(color, 1.8);
    lathe(
        it,
        &[
            (0.0, 0.062),
            (0.06, 0.066),
            (0.12, 0.064),
            (0.165, 0.05),
            (0.19, 0.0),
        ],
        14,
        color,
    );
    it.ball(at(0.0, 0.115, -0.052), at(0.075, 0.055, 0.045), 10, &|_| {
        pale
    });
    it.ball(at(0.0, 0.133, -0.073), at(0.022, 0.016, 0.014), 7, &|_| {
        RUBBER
    });
    it.block(at(0.0, 0.092, -0.068), at(0.02, 0.022, 0.006), WHITE);
    for x in [-1.0_f32, 1.0] {
        it.ball(at(x * 0.026, 0.15, -0.047), Vec3::ONE * 0.02, 7, &|_| {
            RUBBER
        });
        it.ball(
            at(x * 0.045, 0.178, 0.0),
            at(0.032, 0.03, 0.016),
            7,
            &|_| color,
        );
        it.ball(at(x * 0.05, 0.05, -0.05), at(0.03, 0.05, 0.034), 7, &|_| {
            pale
        });
    }
}

/// A soft mallet: its head across, away from the hand, and its handle toward it.
pub(crate) fn soft_mallet(it: &mut Solid, color: Color) {
    let head = at(0.0, 0.05, -0.17);
    it.turned(
        (head - Vec3::X * 0.07, Vec3::X),
        &[(0.0, 0.042), (0.012, 0.05), (0.128, 0.05), (0.14, 0.042)],
        14,
        color,
    );
    it.turned(
        (head - Vec3::X * 0.014, Vec3::X),
        &[(0.0, 0.0515), (0.028, 0.0515)],
        14,
        WHITE,
    );
    it.bar(at(0.0, 0.05, -0.13), at(0.0, 0.05, 0.22), 0.012, 8, WOOD);
    it.bar(at(0.0, 0.05, 0.12), at(0.0, 0.05, 0.215), 0.0145, 8, RUBBER);
}

/// The claw of a crane for toys, open, on the rod it hangs from. Its tips are at zero.
pub(crate) fn crane_claw(it: &mut Solid, color: Color) {
    it.bar(at(0.0, 0.2, 0.0), at(0.0, 0.8, 0.0), 0.007, 6, STEEL);
    lathe(
        it,
        &[(0.13, 0.03), (0.145, 0.04), (0.2, 0.04), (0.215, 0.02)],
        12,
        color,
    );
    for finger in 0..3_u8 {
        let turned = Quat::from_axis_angle(Vec3::Y, f32::from(finger) * TAU / 3.0);
        it.placed(Vec3::ZERO, turned, |it| {
            it.pipe(
                &[
                    at(0.0, 0.15, -0.028),
                    at(0.0, 0.125, -0.075),
                    at(0.0, 0.05, -0.082),
                    at(0.0, 0.006, -0.05),
                ],
                0.006,
                6,
                STEEL,
            );
        });
    }
}

/// A dolphin of plush in the middle of a leap.
pub(crate) fn plush_dolphin(it: &mut Solid, color: Color) {
    let pale = |way: Vec3| if way.y < -0.35 { WHITE } else { color };
    it.ball(at(0.0, 0.1, 0.0), at(0.12, 0.13, 0.25), 14, &pale);
    it.ball(at(0.0, 0.115, -0.105), at(0.1, 0.1, 0.11), 12, &pale);
    it.ball(at(0.0, 0.1, -0.165), at(0.045, 0.034, 0.075), 9, &pale);
    it.bar(at(0.0, 0.095, 0.08), at(0.0, 0.06, 0.155), 0.026, 9, color);
    // Its tail lies flat, and its fins stand out.
    it.ball(at(0.0, 0.055, 0.17), at(0.15, 0.018, 0.055), 9, &|_| color);
    it.placed(
        at(0.0, 0.175, 0.02),
        Quat::from_axis_angle(Vec3::X, 0.5),
        |it| it.ball(Vec3::ZERO, at(0.018, 0.075, 0.05), 8, &|_| color),
    );
    for x in [-1.0_f32, 1.0] {
        it.placed(
            at(x * 0.062, 0.06, -0.035),
            Quat::from_axis_angle(Vec3::Z, x * 0.7),
            |it| it.ball(Vec3::ZERO, at(0.018, 0.08, 0.045), 8, &|_| color),
        );
        it.ball(at(x * 0.044, 0.128, -0.125), Vec3::ONE * 0.015, 6, &|_| {
            RUBBER
        });
    }
}

/// An octopus of plush that sits on its eight arms.
pub(crate) fn plush_octopus(it: &mut Solid, color: Color) {
    let pale = shade(color, 1.7);
    it.ball(at(0.0, 0.155, 0.0), at(0.17, 0.17, 0.16), 16, &|_| color);
    it.ball(at(0.0, 0.07, 0.0), at(0.15, 0.09, 0.15), 12, &|_| color);
    for arm in 0..8_u8 {
        let turned = Quat::from_axis_angle(Vec3::Y, (f32::from(arm) + 0.5) * TAU / 8.0);
        it.placed(Vec3::ZERO, turned, |it| {
            it.pipe(
                &[
                    at(0.0, 0.07, -0.045),
                    at(0.0, 0.026, -0.09),
                    at(0.012, 0.022, -0.125),
                ],
                0.02,
                7,
                color,
            );
            it.ball(at(0.013, 0.022, -0.126), Vec3::ONE * 0.041, 7, &|_| pale);
        });
    }
    for x in [-1.0_f32, 1.0] {
        it.ball(at(x * 0.032, 0.17, -0.073), Vec3::ONE * 0.032, 8, &|_| {
            WHITE
        });
        it.ball(at(x * 0.031, 0.168, -0.088), Vec3::ONE * 0.017, 6, &|_| {
            RUBBER
        });
    }
    it.pipe(
        &[
            at(-0.018, 0.137, -0.077),
            at(0.0, 0.13, -0.079),
            at(0.018, 0.137, -0.077),
        ],
        0.003,
        5,
        RUBBER,
    );
}

/// Puts together a thing people stand before: `make` sees it as they do, with -Z away from them
/// and zero under its front edge, and the middle of it is then moved from `middle_z` to zero
/// and its front turned towards -Z, as that of every model is.
fn before(it: &mut Solid, middle_z: f32, make: impl FnOnce(&mut Solid)) {
    let turned = Quat::from_axis_angle(Vec3::Y, TAU * 0.5);
    it.placed(at(0.0, 0.0, middle_z), turned, make);
}

/// The front of a stall is so wide on each side of its middle, and its back so far away.
const STALL_HALF_M: f32 = 1.5;
const STALL_BACK_M: f32 = 3.25;

/// A stall that is open in front: a counter, three walls, a striped awning with bulbs along
/// its edge, and prizes on the walls.
pub(crate) fn fair_stall(it: &mut Solid, color: Color) {
    before(it, STALL_MIDDLE_Z, |it| stall(it, color));
}

fn stall(it: &mut Solid, color: Color) {
    let cream = [0.86, 0.8, 0.66, 1.0];
    let dark = shade(color, 0.45);
    let deep_m = STALL_BACK_M;
    // The counter, in panels of two colours.
    for panel in 0..6_u8 {
        let x = -STALL_HALF_M + 0.25 + 0.5 * f32::from(panel);
        let tone = if panel % 2 == 0 { color } else { cream };
        it.block(at(x, 0.455, -0.22), at(0.5, 0.91, 0.36), tone);
    }
    it.bevelled(at(0.0, 0.93, -0.25), at(3.0, 0.04, 0.5), 0.008, WOOD);
    for x in [-1.0_f32, 1.0] {
        let wall = at(x * (STALL_HALF_M - 0.025), 1.35, -deep_m * 0.5 - 0.2);
        it.block(wall, at(0.05, 2.7, deep_m - 0.4), cream);
        it.block(
            at(x * (STALL_HALF_M - 0.04), 1.35, -0.4),
            at(0.09, 2.7, 0.09),
            dark,
        );
    }
    it.block(at(0.0, 1.35, -deep_m + 0.03), at(2.9, 2.7, 0.06), dark);
    it.block(
        at(0.0, 2.72, -deep_m * 0.5 - 0.2),
        at(3.0, 0.06, deep_m - 0.4),
        cream,
    );
    // The awning, striped, with a scalloped edge.
    for stripe in 0..10_u8 {
        let x = -STALL_HALF_M + 0.15 + 0.3 * f32::from(stripe);
        let tone = if stripe % 2 == 0 { color } else { WHITE };
        it.placed(
            at(x, 2.62, 0.02),
            Quat::from_axis_angle(Vec3::X, 0.24),
            |it| it.block(Vec3::ZERO, at(0.3, 0.03, 1.0), tone),
        );
        it.plate(
            at(x, 2.5, 0.5),
            &[
                (-0.15, 0.05),
                (-0.15, -0.1),
                (0.0, -0.17),
                (0.15, -0.1),
                (0.15, 0.05),
            ],
            0.02,
            (tone, tone),
        );
        it.ball(at(x, 2.58, 0.5), Vec3::ONE * 0.06, 5, &|_| FAIR_BULB);
    }
    // Prizes on pegs, from the smallest to the largest.
    const FURS: [Color; 5] = [
        [0.62, 0.3, 0.1, 1.0],
        [0.85, 0.3, 0.45, 1.0],
        [0.15, 0.4, 0.75, 1.0],
        [0.9, 0.62, 0.08, 1.0],
        [0.35, 0.6, 0.2, 1.0],
    ];
    for side in [-1.0_f32, 1.0] {
        for (row, size) in [0.17_f32, 0.23, 0.34].into_iter().enumerate() {
            for along in 0..4_usize {
                let fur = FURS[(along * 2 + row) % FURS.len()];
                let foot = at(
                    side * (STALL_HALF_M - 0.07 - size * 0.4),
                    1.02 + 0.44 * row as f32,
                    -0.85 - 0.6 * along as f32,
                );
                plush_shape(it, foot, size, -side, fur);
            }
        }
    }
}

/// Something of plush that looks sideways, seen from a few steps off.
fn plush_shape(it: &mut Solid, foot: Vec3, size: f32, way: f32, color: Color) {
    let up = |share: f32| foot + Vec3::Y * (size * share);
    it.ball(up(0.32), at(0.6, 0.64, 0.62) * size, 6, &|_| color);
    it.ball(up(0.78), at(0.5, 0.46, 0.5) * size, 6, &|_| color);
    for z in [-1.0_f32, 1.0] {
        it.ball(
            up(1.0) + Vec3::Z * (z * size * 0.2),
            Vec3::ONE * (size * 0.17),
            4,
            &|_| color,
        );
        it.ball(
            up(0.12) + at(way * 0.27, 0.0, z * 0.2) * size,
            Vec3::ONE * (size * 0.22),
            4,
            &|_| shade(color, 1.4),
        );
    }
}

/// A shelf at the back of a stall for bottles to throw balls at, before a dark cloth.
pub(crate) fn bottle_shelf(it: &mut Solid, color: Color) {
    before(it, -0.135, |it| {
        it.block(at(0.0, 0.98, 0.0), at(1.5, 0.04, 0.4), WOOD);
        it.block(at(0.0, 0.48, 0.0), at(1.4, 0.96, 0.3), color);
        it.block(at(0.0, 1.5, -0.45), at(2.3, 1.9, 0.03), RUBBER);
    });
}

/// A table with rows of bottles to throw rings over.
pub(crate) fn bottle_table(it: &mut Solid, color: Color) {
    it.block(at(0.0, 0.36, 0.0), at(1.56, 0.72, 1.36), color);
    it.block(at(0.0, 0.735, 0.0), at(1.6, 0.03, 1.4), WOOD);
    for row in 0..6_u8 {
        for across in 0..7_u8 {
            let glass = if (row + across) % 2 == 0 {
                [0.03, 0.22, 0.08, 1.0]
            } else {
                [0.2, 0.09, 0.02, 1.0]
            };
            let foot = at(
                0.2 * (f32::from(across) - 3.0),
                0.75,
                0.2 * (f32::from(row) - 2.5),
            );
            it.turned(
                (foot, Vec3::Y),
                &[(0.0, 0.036), (0.15, 0.036), (0.21, 0.014), (0.27, 0.014)],
                6,
                glass,
            );
        }
    }
}

/// A board of cork in a frame, for balloons to throw darts at. It stands on the ground.
pub(crate) fn dart_board(it: &mut Solid, color: Color) {
    it.block(at(0.0, 1.6, 0.0), at(2.1, 1.5, 0.05), [0.5, 0.36, 0.2, 1.0]);
    for y in [0.83, 2.37] {
        it.block(at(0.0, y, -0.01), at(2.2, 0.06, 0.09), color);
    }
    for x in [-1.08, 1.08] {
        it.block(at(x, 1.2, -0.01), at(0.06, 2.4, 0.09), color);
    }
}

/// The middle of a stall lies so far behind its counter's front, seen from there.
const STALL_MIDDLE_Z: f32 = -1.38;

/// The lane balls are rolled up, with its board of cups and a dark screen for the score.
pub(crate) fn ball_lane(it: &mut Solid, color: Color) {
    let cream = [0.86, 0.8, 0.66, 1.0];
    before(it, -1.52, |it| {
        it.block(at(0.0, 0.38, -1.05), at(0.78, 0.76, 2.1), color);
        it.block(at(0.0, 0.78, -1.05), at(0.78, 0.04, 2.1), WOOD);
        for x in [-0.42, 0.42] {
            it.block(at(x, 0.44, -1.05), at(0.06, 0.88, 2.1), cream);
            it.block(at(x, 1.05, -2.57), at(0.06, 2.1, 0.94), color);
        }
        // The leap at the end of the lane.
        it.placed(
            at(0.0, 0.85, -1.9),
            Quat::from_axis_angle(Vec3::X, 0.3),
            |it| it.block(Vec3::ZERO, at(0.78, 0.03, 0.42), WOOD),
        );
        it.block(at(0.0, 1.05, -3.0), at(0.78, 2.1, 0.06), RUBBER);
        it.block(at(0.0, 0.45, -2.6), at(0.78, 0.9, 0.7), RUBBER);
        // The board, which leans away.
        let lean = (0.85_f32).atan2(0.62);
        it.placed(
            at(0.0, 0.93, -2.31),
            Quat::from_axis_angle(Vec3::X, lean),
            |it| {
                it.block(at(0.0, -0.02, -0.52), at(0.78, 0.03, 1.08), color);
                for (x, up, radius) in [
                    (-0.27, 0.94, 0.06),
                    (0.27, 0.94, 0.06),
                    (0.0, 0.88, 0.07),
                    (0.0, 0.68, 0.075),
                    (0.0, 0.49, 0.085),
                    (0.0, 0.28, 0.1),
                ] {
                    let mouth = at(x, 0.0, -up);
                    it.turned(
                        (mouth - Vec3::Y * 0.008, Vec3::Y),
                        &[(0.0, radius), (0.006, radius)],
                        16,
                        RUBBER,
                    );
                    let path = round(mouth + Vec3::Y * 0.012, Vec3::Y, (radius, radius), 18);
                    it.hoop(&path, 0.012, 6, WHITE);
                }
            },
        );
        it.block(at(0.0, 2.12, -2.62), at(0.9, 0.5, 0.82), color);
        it.block(at(0.0, 2.12, -2.2), at(0.66, 0.46, 0.03), RUBBER);
        for bulb in 0..6_u8 {
            let x = -0.4 + 0.16 * f32::from(bulb);
            it.ball(at(x, 2.39, -2.24), Vec3::ONE * 0.05, 6, &|_| FAIR_BULB);
        }
    });
}

/// The case a claw takes toys out of, open on its sides, with a chute at the left in front.
pub(crate) fn claw_case(it: &mut Solid, color: Color) {
    let bright = shade(color, 1.8);
    before(it, -0.42, |it| {
        it.block(at(0.0, 0.41, -0.48), at(0.96, 0.82, 0.96), color);
        it.block(
            at(0.0, 0.84, -0.48),
            at(0.96, 0.04, 0.96),
            [0.02, 0.1, 0.3, 1.0],
        );
        for x in [-0.46, 0.46] {
            for z in [-0.02, -0.94] {
                it.block(at(x, 1.3, z), at(0.04, 0.9, 0.04), STEEL);
            }
        }
        it.block(
            at(0.0, 1.3, -0.95),
            at(0.9, 0.9, 0.02),
            [0.35, 0.5, 0.62, 1.0],
        );
        it.block(at(0.0, 2.04, -0.48), at(0.98, 0.64, 0.98), color);
        it.block(at(0.0, 2.05, 0.015), at(0.84, 0.44, 0.02), bright);
        // Under the roof it is light.
        it.block(at(0.0, 1.712, -0.48), at(0.7, 0.02, 0.1), FAIR_BULB);
        for bulb in 0..6_u8 {
            let x = -0.4 + 0.16 * f32::from(bulb);
            it.ball(at(x, 2.3, 0.02), Vec3::ONE * 0.04, 6, &|_| FAIR_BULB);
        }
        // The chute, the hatch below it, and the shelf with the stick and the button.
        it.block(at(-0.3, 0.862, -0.16), at(0.24, 0.006, 0.22), RUBBER);
        it.block(at(-0.24, 0.32, 0.005), at(0.3, 0.26, 0.02), RUBBER);
        it.block(at(0.05, 0.8, 0.06), at(0.6, 0.05, 0.12), IRON);
        it.bar(at(0.0, 0.82, 0.06), at(0.0, 0.9, 0.06), 0.007, 6, STEEL);
        it.ball(at(0.0, 0.91, 0.06), Vec3::ONE * 0.04, 8, &|_| {
            [0.75, 0.03, 0.02, 1.0]
        });
        it.turned(
            (at(0.18, 0.82, 0.06), Vec3::Y),
            &[(0.0, 0.025), (0.016, 0.021)],
            10,
            [0.9, 0.62, 0.05, 1.0],
        );
    });
}

/// A lawn with nine holes for gophers to come up out of, and a dark screen for the score.
pub(crate) fn gopher_garden(it: &mut Solid, color: Color) {
    let earth = [0.09, 0.05, 0.02, 1.0];
    before(it, -0.52, |it| {
        it.block(at(0.0, 0.42, -0.46), at(0.92, 0.84, 0.92), color);
        it.block(
            at(0.0, 0.87, -0.46),
            at(0.96, 0.06, 0.96),
            [0.06, 0.28, 0.05, 1.0],
        );
        for hole in 0..9_u8 {
            let x = 0.25 * (f32::from(hole % 3) - 1.0);
            let z = -0.46 + 0.25 * (f32::from(hole / 3) - 1.0);
            it.turned(
                (at(x, 0.898, z), Vec3::Y),
                &[(0.0, 0.088), (0.008, 0.08)],
                14,
                earth,
            );
        }
        for x in [-0.44, 0.44] {
            it.block(at(x, 1.42, -1.0), at(0.08, 1.1, 0.08), color);
        }
        it.block(
            at(0.0, 1.05, -1.0),
            at(0.84, 0.36, 0.05),
            [0.3, 0.55, 0.75, 1.0],
        );
        it.block(at(0.0, 1.55, -1.0), at(0.84, 0.62, 0.05), color);
        it.block(at(0.0, 1.55, -0.972), at(0.66, 0.46, 0.012), RUBBER);
        it.block(at(0.0, 2.0, -0.98), at(1.0, 0.26, 0.12), shade(color, 1.6));
        for bulb in 0..6_u8 {
            let x = -0.4 + 0.16 * f32::from(bulb);
            it.ball(at(x, 2.13, -0.95), Vec3::ONE * 0.05, 6, &|_| FAIR_BULB);
        }
    });
}

/// The cabinet of a video game with a dark screen, for a picture to be put on.
pub(crate) fn game_cabinet(it: &mut Solid, color: Color) {
    /// Its side from the front, which is at the left, as places toward the hand and up.
    const SIDE: [(f32, f32); 9] = [
        (-0.38, 0.0),
        (0.36, 0.0),
        (0.36, 1.78),
        (-0.3, 1.85),
        (-0.3, 1.62),
        (-0.06, 1.5),
        (0.03, 1.06),
        (-0.37, 0.95),
        (-0.31, 0.82),
    ];
    for x in [-0.36, 0.36] {
        let turned = Quat::from_axis_angle(Vec3::Y, -TAU * 0.25);
        it.placed(at(x, 0.0, 0.0), turned, |it| {
            it.plate(Vec3::ZERO, &SIDE, 0.03, (color, shade(color, 0.4)));
        });
    }
    it.block(at(0.0, 0.43, 0.02), at(0.69, 0.82, 0.62), RUBBER);
    it.block(at(0.0, 1.3, 0.2), at(0.69, 0.98, 0.3), RUBBER);
    // The coin slots, lit red.
    for x in [-0.07, 0.07] {
        it.block(at(x, 0.5, -0.295), at(0.09, 0.13, 0.012), STEEL);
        it.block(
            at(x, 0.52, -0.302),
            at(0.03, 0.045, 0.004),
            [0.8, 0.04, 0.02, 1.0],
        );
    }
    // The shelf with its stick and its buttons.
    it.placed(
        at(0.0, 1.0, -0.17),
        Quat::from_axis_angle(Vec3::X, -0.27),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.69, 0.04, 0.38), 0.006, IRON);
            it.bar(at(0.17, 0.02, 0.0), at(0.17, 0.1, 0.0), 0.007, 6, STEEL);
            it.ball(at(0.17, 0.11, 0.0), Vec3::ONE * 0.042, 9, &|_| {
                [0.75, 0.03, 0.02, 1.0]
            });
            for (button, tone) in [
                [0.85, 0.6, 0.04, 1.0],
                [0.04, 0.3, 0.75, 1.0],
                [0.05, 0.5, 0.12, 1.0],
            ]
            .into_iter()
            .enumerate()
            {
                let x = -0.02 - 0.075 * button as f32;
                it.turned(
                    (at(x, 0.018, 0.0), Vec3::Y),
                    &[(0.0, 0.024), (0.014, 0.02)],
                    9,
                    tone,
                );
            }
        },
    );
    // The frame round the screen, which leans back.
    it.placed(
        at(0.0, 1.3, 0.02),
        Quat::from_axis_angle(Vec3::X, 0.2),
        |it| {
            it.block(at(0.0, 0.0, 0.01), at(0.69, 0.5, 0.02), RUBBER);
            it.block(
                at(0.0, 0.0, -0.002),
                at(0.58, 0.42, 0.006),
                [0.004, 0.005, 0.01, 1.0],
            );
        },
    );
    it.block(at(0.0, 1.73, 0.03), at(0.69, 0.22, 0.6), RUBBER);
    it.block(
        at(0.0, 1.735, -0.282),
        at(0.66, 0.19, 0.02),
        shade(color, 1.9),
    );
}
