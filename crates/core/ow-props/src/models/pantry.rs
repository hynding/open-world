//! Food as it stands on the shelves and counters of shops and in kitchens. Each stands on what is
//! under it at zero, its label away from the hand.

use super::{STEEL, WHITE, WOOD, at, lathe, lying};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

const CRUST: Color = [0.5, 0.24, 0.07, 1.0];
const CRUMB: Color = [0.78, 0.56, 0.3, 1.0];
const LEAF: Color = [0.07, 0.24, 0.04, 1.0];
const STALK: Color = [0.13, 0.08, 0.03, 1.0];
const CREAM: Color = [0.86, 0.78, 0.62, 1.0];
const CHERRY: Color = [0.5, 0.02, 0.03, 1.0];
const CHOCOLATE: Color = [0.09, 0.035, 0.015, 1.0];

/// A box with a band, a picture and lines of print on its front.
pub(crate) fn cereal_box(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.15, 0.0), at(0.2, 0.3, 0.065), 0.003, color);
    it.block(at(0.0, 0.235, -0.033), at(0.16, 0.06, 0.002), WHITE);
    it.block(
        at(0.0, 0.235, -0.0345),
        at(0.13, 0.03, 0.001),
        shade(color, 0.4),
    );
    // A bowl with a heap in it.
    it.turned(
        (at(0.0, 0.1, -0.032), -Vec3::Z),
        &[(0.0, 0.062), (0.0025, 0.062)],
        14,
        CREAM,
    );
    it.turned(
        (at(0.0, 0.105, -0.034), -Vec3::Z),
        &[(0.0, 0.042), (0.004, 0.036)],
        10,
        CRUST,
    );
    it.block(
        at(0.0, 0.02, -0.033),
        at(0.18, 0.018, 0.002),
        shade(color, 0.5),
    );
    for x in [-0.1005, 0.1005] {
        it.block(at(x, 0.15, 0.0), at(0.001, 0.2, 0.045), shade(WHITE, 0.8));
    }
}

/// A tin with a paper label round it and a pull on its lid.
pub(crate) fn soup_tin(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.036), (0.004, 0.038), (0.008, 0.036)],
        14,
        STEEL,
    );
    lathe(it, &[(0.008, 0.0365), (0.102, 0.0365)], 14, color);
    lathe(it, &[(0.036, 0.0372), (0.072, 0.0372)], 14, WHITE);
    lathe(
        it,
        &[
            (0.102, 0.036),
            (0.106, 0.038),
            (0.11, 0.037),
            (0.11, 0.033),
            (0.107, 0.032),
        ],
        14,
        STEEL,
    );
    it.block(
        at(0.0, 0.054, -0.0368),
        at(0.03, 0.022, 0.003),
        shade(color, 0.6),
    );
}

pub(crate) fn soda_can(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.024), (0.004, 0.026), (0.012, 0.033)],
        14,
        STEEL,
    );
    lathe(
        it,
        &[(0.012, 0.033), (0.105, 0.033), (0.115, 0.027)],
        14,
        color,
    );
    lathe(
        it,
        &[
            (0.115, 0.027),
            (0.122, 0.0275),
            (0.122, 0.025),
            (0.118, 0.024),
        ],
        14,
        STEEL,
    );
    // A stripe that winds up its front, and the pull.
    let wound = |step: u8, up: f32| {
        let turn = -1.3 + 0.26 * f32::from(step);
        at(
            -turn.sin() * 0.0336,
            0.028 + 0.0045 * f32::from(step) + up,
            -turn.cos() * 0.0336,
        )
    };
    for step in 0..10_u8 {
        let ring = [
            wound(step, 0.0),
            wound(step + 1, 0.0),
            wound(step + 1, 0.026),
            wound(step, 0.026),
        ];
        it.face_from(at(0.0, 0.06, 0.0), &ring, WHITE);
    }
    it.bevelled(
        at(0.0, 0.1215, 0.006),
        at(0.012, 0.002, 0.022),
        0.0006,
        STEEL,
    );
}

/// A jar of something with a cloth-coloured lid.
pub(crate) fn jar(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.034),
            (0.006, 0.04),
            (0.078, 0.04),
            (0.092, 0.032),
            (0.096, 0.032),
        ],
        14,
        color,
    );
    lathe(
        it,
        &[(0.096, 0.036), (0.115, 0.036), (0.118, 0.034)],
        14,
        shade(color, 0.35),
    );
    lathe(it, &[(0.022, 0.0406), (0.066, 0.0406)], 14, CREAM);
    it.block(
        at(0.0, 0.044, -0.0398),
        at(0.036, 0.022, 0.003),
        shade(color, 0.55),
    );
}

/// A carton whose top is folded to a ridge.
pub(crate) fn milk_carton(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.095, 0.0), at(0.09, 0.19, 0.09), 0.002, WHITE);
    let (low, high, half) = (0.189, 0.232, 0.044);
    let [a, b, c, d] =
        [(-half, -half), (half, -half), (half, half), (-half, half)].map(|(x, z)| at(x, low, z));
    let middle = at(0.0, 0.2, 0.0);
    let [left, right] = [-half, half].map(|x| at(x, high, 0.0));
    it.face_from(middle, &[b, a, left, right], shade(color, 1.1));
    it.face_from(middle, &[d, c, right, left], shade(color, 1.1));
    it.face_from(middle, &[a, d, left], WHITE);
    it.face_from(middle, &[c, b, right], WHITE);
    it.face_from(middle, &[a, b, c, d], WHITE);
    it.block(at(0.0, 0.24, 0.0), at(0.088, 0.02, 0.004), color);
    for (y, high) in [(0.03, 0.05), (0.165, 0.02)] {
        it.block(at(0.0, y, 0.0), at(0.0915, high, 0.0915), color);
    }
    it.ball(at(0.0, 0.105, -0.045), at(0.05, 0.05, 0.004), 10, &|_| {
        shade(color, 0.7)
    });
}

pub(crate) fn juice_bottle(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.034),
            (0.008, 0.042),
            (0.06, 0.042),
            (0.08, 0.036),
            (0.1, 0.042),
            (0.16, 0.042),
            (0.2, 0.018),
            (0.222, 0.017),
        ],
        12,
        color,
    );
    lathe(it, &[(0.222, 0.02), (0.244, 0.02)], 12, WHITE);
    lathe(it, &[(0.108, 0.0428), (0.152, 0.0428)], 12, WHITE);
    it.ball(at(0.0, 0.13, -0.0425), at(0.034, 0.034, 0.006), 8, &|_| {
        color
    });
}

pub(crate) fn wine_bottle(it: &mut Solid, color: Color) {
    let glass = [0.02, 0.05, 0.025, 1.0];
    lathe(
        it,
        &[
            (0.0, 0.034),
            (0.006, 0.038),
            (0.19, 0.038),
            (0.225, 0.016),
            (0.25, 0.0145),
        ],
        14,
        glass,
    );
    lathe(
        it,
        &[
            (0.25, 0.0152),
            (0.296, 0.0152),
            (0.3, 0.0165),
            (0.31, 0.016),
        ],
        12,
        color,
    );
    lathe(it, &[(0.06, 0.0386), (0.145, 0.0386)], 14, CREAM);
    it.block(at(0.0, 0.118, -0.0377), at(0.036, 0.022, 0.003), color);
    it.block(at(0.0, 0.082, -0.0377), at(0.04, 0.005, 0.003), STALK);
    it.block(at(0.0, 0.092, -0.0377), at(0.03, 0.004, 0.003), STALK);
}

/// Six eggs in a tray of paper with its lid up.
pub(crate) fn egg_box(it: &mut Solid, color: Color) {
    let paper = [0.4, 0.36, 0.3, 1.0];
    it.bevelled(at(0.0, 0.02, 0.0), at(0.16, 0.04, 0.11), 0.008, paper);
    for egg in 0..6_u8 {
        let (x, z) = (f32::from(egg % 3) - 1.0, f32::from(egg / 3) - 0.5);
        let shell = if egg.is_multiple_of(2) {
            CREAM
        } else {
            shade(CRUMB, 0.95)
        };
        it.ball(
            at(x * 0.05, 0.05, z * 0.05),
            at(0.043, 0.056, 0.043),
            8,
            &|_| shell,
        );
    }
    it.placed(
        at(0.0, 0.075, 0.066),
        Quat::from_axis_angle(Vec3::X, 0.25),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.16, 0.1, 0.02), 0.007, paper);
            it.block(at(0.0, 0.0, -0.0105), at(0.12, 0.06, 0.002), color);
        },
    );
}

/// A loaf with cuts across its top, on a paper of the main colour.
pub(crate) fn loaf(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.004, 0.0), at(0.27, 0.008, 0.15), 0.002, color);
    it.ball(at(0.0, 0.055, 0.0), at(0.24, 0.12, 0.12), 14, &|way| {
        shade(CRUST, 1.0 + 0.5 * (1.0 - way.y.abs()))
    });
    for x in [-0.06, 0.0, 0.06] {
        it.placed(
            at(x, 0.11 - 0.09 * x.abs(), 0.0),
            Quat::from_axis_angle(Vec3::Y, 0.5),
            |it| {
                it.ball(Vec3::ZERO, at(0.018, 0.016, 0.085), 6, &|_| CRUMB);
            },
        );
    }
}

/// Three long loaves in a paper sleeve.
pub(crate) fn baguettes(it: &mut Solid, color: Color) {
    for (x, z, lean) in [
        (-0.035, 0.0, 0.07),
        (0.035, 0.012, -0.05),
        (0.0, -0.03, 0.01),
    ] {
        it.placed(at(x, 0.0, z), Quat::from_axis_angle(Vec3::Z, lean), |it| {
            it.ball(at(0.0, 0.31, 0.0), at(0.065, 0.6, 0.06), 10, &|way| {
                let cut = (way.y * 22.0).sin() > 0.75;
                if cut { CRUMB } else { shade(CRUST, 1.25) }
            });
        });
    }
    let sleeve = [(0.0, 0.05), (0.02, 0.062), (0.34, 0.085), (0.34, 0.08)];
    lathe(it, &sleeve, 12, color);
}

pub(crate) fn croissant(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.002, 0.0), at(0.15, 0.004, 0.11), 0.0015, color);
    // Seven rolls of dough bent to a moon, thickest in the middle.
    for part in 0..7_u8 {
        let turn = (f32::from(part) - 3.0) * 0.38;
        let thick = 0.054 - 0.0035 * (f32::from(part) - 3.0).powi(2);
        let (sin, cos) = turn.sin_cos();
        it.placed(
            at(sin * 0.055, thick * 0.5 + 0.004, 0.032 - cos * 0.055),
            Quat::from_axis_angle(Vec3::Y, -turn),
            |it| {
                it.ball(Vec3::ZERO, at(0.031, thick, thick * 1.1), 8, &|way| {
                    shade(CRUST, 1.25 + 0.5 * way.y)
                });
            },
        );
    }
}

/// A small cake in a pleated cup with icing of the main colour.
pub(crate) fn cupcake(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.025), (0.04, 0.034)], 12, WHITE);
    lathe(
        it,
        &[
            (0.04, 0.036),
            (0.05, 0.037),
            (0.056, 0.029),
            (0.066, 0.029),
            (0.072, 0.02),
            (0.082, 0.004),
        ],
        12,
        color,
    );
    it.ball(at(0.0, 0.086, 0.0), Vec3::ONE * 0.016, 6, &|_| CHERRY);
}

/// A cake on a stand with a slice cut out of it.
pub(crate) fn cake(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.07),
            (0.01, 0.06),
            (0.02, 0.018),
            (0.07, 0.018),
            (0.08, 0.15),
            (0.088, 0.152),
        ],
        18,
        WHITE,
    );
    let (steps, radius) = (18_u8, 0.12_f32);
    let rim = |step: u8| {
        let (sin, cos) = (TAU * (0.07 + 0.86 * f32::from(step) / f32::from(steps))).sin_cos();
        (sin * radius, -cos * radius)
    };
    for (low, high, tone) in [
        (0.088, 0.122, color),
        (0.122, 0.132, CREAM),
        (0.132, 0.17, color),
    ] {
        let middle = at(0.0, f32::midpoint(low, high), 0.05);
        for step in 0..steps {
            let ((ax, az), (bx, bz)) = (rim(step), rim(step + 1));
            it.face_from(
                middle,
                &[
                    at(bx, low, bz),
                    at(ax, low, az),
                    at(ax, high, az),
                    at(bx, high, bz),
                ],
                tone,
            );
            if high > 0.16 {
                it.face_from(
                    middle,
                    &[at(0.0, high, 0.0), at(bx, high, bz), at(ax, high, az)],
                    shade(tone, 1.15),
                );
            }
            if low < 0.09 {
                it.face_from(
                    middle,
                    &[at(0.0, low, 0.0), at(ax, low, az), at(bx, low, bz)],
                    tone,
                );
            }
        }
        let inside = if tone == CREAM { CREAM } else { CRUMB };
        let ((ax, az), (bx, bz)) = (rim(0), rim(steps));
        it.face_from(
            middle,
            &[
                at(0.0, low, 0.0),
                at(0.0, high, 0.0),
                at(ax, high, az),
                at(ax, low, az),
            ],
            inside,
        );
        it.face_from(
            middle,
            &[
                at(0.0, low, 0.0),
                at(bx, low, bz),
                at(bx, high, bz),
                at(0.0, high, 0.0),
            ],
            inside,
        );
    }
    for step in 1..8_u8 {
        let (sin, cos) = (TAU * f32::from(step) / 8.0).sin_cos();
        it.ball(
            at(sin * 0.096, 0.176, -cos * 0.096),
            Vec3::ONE * 0.022,
            6,
            &|_| CHERRY,
        );
    }
}

/// A pie with strips of dough laid across its filling.
pub(crate) fn pie(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.09), (0.035, 0.125), (0.038, 0.128)],
        20,
        STEEL,
    );
    lathe(it, &[(0.034, 0.116), (0.042, 0.112)], 20, color);
    let rim = round(at(0.0, 0.04, 0.0), Vec3::Y, (0.116, 0.116), 20);
    it.hoop(&rim, 0.011, 6, CRUST);
    for strip in 0..5_u8 {
        let aside = (f32::from(strip) - 2.0) * 0.042;
        let long = 2.0 * (0.113_f32.powi(2) - aside * aside).sqrt();
        it.block(at(aside, 0.045, 0.0), at(0.018, 0.006, long), CRUMB);
        it.block(
            at(0.0, 0.049, aside),
            at(long, 0.006, 0.018),
            shade(CRUMB, 0.9),
        );
    }
}

pub(crate) fn doughnut(it: &mut Solid, color: Color) {
    let ring = |y: f32| round(at(0.0, y, 0.0), Vec3::Y, (0.031, 0.031), 14);
    it.hoop(&ring(0.018), 0.018, 8, shade(CRUST, 1.4));
    it.hoop(&ring(0.0225), 0.0165, 8, color);
    for bit in 0..10_u8 {
        let turn = TAU * f32::from(bit) / 10.0;
        let out = 0.026 + 0.01 * f32::from(bit % 2);
        let tone = [WHITE, CHERRY, [0.8, 0.6, 0.1, 1.0]][usize::from(bit % 3)];
        it.placed(
            at(turn.sin() * out, 0.0392, turn.cos() * out),
            Quat::from_axis_angle(Vec3::Y, turn * 3.1),
            |it| it.block(Vec3::ZERO, at(0.009, 0.003, 0.003), tone),
        );
    }
}

/// A wheel of cheese in wax with a wedge taken out and lying before it.
pub(crate) fn cheese(it: &mut Solid, color: Color) {
    let inside = [0.8, 0.55, 0.16, 1.0];
    let (steps, radius, high) = (16_u8, 0.13_f32, 0.08_f32);
    let rim = |step: u8| {
        let (sin, cos) = (TAU * (0.08 + 0.84 * f32::from(step) / f32::from(steps))).sin_cos();
        (sin * radius, -cos * radius)
    };
    let middle = at(0.0, high * 0.5, 0.05);
    for step in 0..steps {
        let ((ax, az), (bx, bz)) = (rim(step), rim(step + 1));
        it.face_from(
            middle,
            &[
                at(bx, 0.0, bz),
                at(ax, 0.0, az),
                at(ax, high, az),
                at(bx, high, bz),
            ],
            color,
        );
        it.face_from(
            middle,
            &[at(0.0, high, 0.0), at(bx, high, bz), at(ax, high, az)],
            shade(color, 1.1),
        );
        it.face_from(
            middle,
            &[at(0.0, 0.0, 0.0), at(ax, 0.0, az), at(bx, 0.0, bz)],
            color,
        );
    }
    let ((ax, az), (bx, bz)) = (rim(0), rim(steps));
    it.face_from(
        middle,
        &[
            at(0.0, 0.0, 0.0),
            at(0.0, high, 0.0),
            at(ax, high, az),
            at(ax, 0.0, az),
        ],
        inside,
    );
    it.face_from(
        middle,
        &[
            at(0.0, 0.0, 0.0),
            at(bx, 0.0, bz),
            at(bx, high, bz),
            at(0.0, high, 0.0),
        ],
        inside,
    );
    it.placed(
        at(0.03, 0.0, -0.13),
        Quat::from_axis_angle(Vec3::Y, 2.3),
        |it| {
            let wedge = [(0.0, 0.05), (-0.03, -0.05), (0.03, -0.05)].map(|(x, z)| (x, z));
            let [a, b, c] = wedge.map(|(x, z)| at(x, 0.0, z));
            let [d, e, f] = wedge.map(|(x, z)| at(x, high, z));
            it.face_from(at(0.0, high * 0.5, 0.0), &[d, f, e], inside);
            it.face_from(at(0.0, high * 0.5, 0.0), &[a, b, c], inside);
            it.face_from(at(0.0, high * 0.5, 0.0), &[a, d, e, b], inside);
            it.face_from(at(0.0, high * 0.5, 0.0), &[c, f, d, a], inside);
            it.face_from(at(0.0, high * 0.5, 0.0), &[b, e, f, c], color);
        },
    );
}

/// A bag blown up with air between two pressed ends.
pub(crate) fn crisps(it: &mut Solid, color: Color) {
    pillow(it, at(0.0, 0.125, 0.0), at(0.18, 0.21, 0.075), &|_, up| {
        if up.abs() > 0.65 {
            shade(color, 0.6)
        } else {
            color
        }
    });
    for y in [0.0125, 0.2375] {
        it.block(at(0.0, y, 0.0), at(0.18, 0.025, 0.004), shade(color, 1.3));
    }
    it.ball(at(0.0, 0.15, -0.035), at(0.11, 0.045, 0.01), 10, &|_| WHITE);
    it.ball(at(0.0, 0.095, -0.034), at(0.07, 0.045, 0.014), 8, &|_| {
        [0.75, 0.5, 0.1, 1.0]
    });
}

/// A bag full of something: flat at its edges and round between them. The
/// colour is asked for by how far across and how far up a piece is, from -1
/// to 1.
fn pillow(it: &mut Solid, middle: Vec3, size: Vec3, color: &dyn Fn(f32, f32) -> Color) {
    const ACROSS: u8 = 6;
    const UP: u8 = 8;
    let along = |step: u8, steps: u8| 2.0 * f32::from(step) / f32::from(steps) - 1.0;
    let spot = |i: u8, j: u8, side: f32| {
        let (x, y) = (along(i, ACROSS), along(j, UP));
        let deep = ((1.0 - x * x) * (1.0 - y * y)).max(0.0).sqrt();
        middle + at(x * size.x, y * size.y, side * deep * size.z) * 0.5
    };
    for side in [-1.0, 1.0] {
        for i in 0..ACROSS {
            for j in 0..UP {
                let look = color(along(2 * i + 1, 2 * ACROSS), along(2 * j + 1, 2 * UP));
                let ring = [
                    spot(i, j, side),
                    spot(i + 1, j, side),
                    spot(i + 1, j + 1, side),
                    spot(i, j + 1, side),
                ];
                it.face_from(middle - Vec3::Z * (side * size.z), &ring, look);
            }
        }
    }
}

/// A bag of coffee with a folded top and a clip.
pub(crate) fn coffee_bag(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.1, 0.0), at(0.12, 0.2, 0.07), 0.012, color);
    it.placed(
        at(0.0, 0.21, 0.0),
        Quat::from_axis_angle(Vec3::X, -0.35),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.118, 0.05, 0.02), 0.004, shade(color, 0.8));
            it.block(
                at(0.0, 0.006, 0.0),
                at(0.124, 0.007, 0.024),
                [0.6, 0.42, 0.12, 1.0],
            );
        },
    );
    it.block(at(0.0, 0.1, -0.0355), at(0.08, 0.09, 0.002), CREAM);
    it.ball(at(0.0, 0.115, -0.0365), at(0.026, 0.036, 0.004), 8, &|_| {
        CHOCOLATE
    });
    it.block(at(0.0, 0.074, -0.037), at(0.056, 0.008, 0.002), CHOCOLATE);
}

pub(crate) fn apple(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.006, 0.0),
            (0.0, 0.014),
            (0.012, 0.03),
            (0.036, 0.039),
            (0.056, 0.035),
            (0.068, 0.02),
            (0.066, 0.01),
            (0.057, 0.0),
        ],
        12,
        color,
    );
    it.bar(at(0.0, 0.058, 0.0), at(0.004, 0.082, 0.0), 0.0018, 5, STALK);
    it.ball(at(0.013, 0.076, 0.0), at(0.024, 0.004, 0.012), 6, &|_| LEAF);
}

pub(crate) fn orange(it: &mut Solid, color: Color) {
    it.ball(at(0.0, 0.039, 0.0), Vec3::ONE * 0.078, 12, &|_| color);
    lathe(it, &[(0.076, 0.004), (0.08, 0.003)], 6, LEAF);
}

pub(crate) fn bananas(it: &mut Solid, color: Color) {
    for fruit in 0..5_u8 {
        let turn = (f32::from(fruit) - 2.0) * 0.28;
        it.placed(
            at(0.0, 0.0, 0.07),
            Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                let places: Vec<Vec3> = (0..6_u8)
                    .map(|step| {
                        let share = f32::from(step) / 5.0;
                        at(
                            0.0,
                            0.074 - 0.21 * share * (1.0 - share),
                            0.02 - 0.17 * share,
                        )
                    })
                    .collect();
                it.pipe(&places, 0.0165, 6, color);
                for (place, back) in [(places[0], 0.012), (places[5], -0.008)] {
                    it.bar(place, place + at(0.0, 0.006, back), 0.007, 5, STALK);
                }
            },
        );
    }
}

pub(crate) fn pineapple(it: &mut Solid, color: Color) {
    it.ball(at(0.0, 0.085, 0.0), at(0.115, 0.17, 0.115), 14, &|way| {
        let turn = way.x.atan2(way.z);
        let eye = ((turn * 4.0 + way.y * 7.0).sin() * (turn * 4.0 - way.y * 7.0).sin()).abs();
        shade(color, if eye > 0.4 { 1.0 } else { 0.55 })
    });
    for (ring, (count, out, top)) in [(7_u8, 0.055, 0.2), (6, 0.035, 0.25), (4, 0.012, 0.29)]
        .into_iter()
        .enumerate()
    {
        for leaf in 0..count {
            let (sin, cos) =
                (TAU * (f32::from(leaf) + 0.4 * ring as f32) / f32::from(count)).sin_cos();
            let from = at(sin * 0.012, 0.155, cos * 0.012);
            let to = at(sin * out, top, cos * out);
            it.turned(
                (from, to - from),
                &[(0.0, 0.009), ((to - from).length(), 0.001)],
                4,
                shade(LEAF, 0.8 + 0.3 * ring as f32),
            );
        }
    }
}

pub(crate) fn watermelon(it: &mut Solid, color: Color) {
    it.ball(at(0.0, 0.11, 0.0), at(0.3, 0.22, 0.22), 24, &|way| {
        let turn = way.y.atan2(way.z);
        shade(color, if (turn * 6.0).sin() > 0.0 { 1.0 } else { 0.4 })
    });
    it.bar(at(0.146, 0.11, 0.0), at(0.162, 0.118, 0.0), 0.004, 5, STALK);
}

pub(crate) fn pumpkin(it: &mut Solid, color: Color) {
    for rib in 0..9_u8 {
        let (sin, cos) = (TAU * f32::from(rib) / 9.0).sin_cos();
        it.ball(
            at(sin * 0.07, 0.095, cos * 0.07),
            at(0.14, 0.19, 0.14),
            10,
            &|_| shade(color, 0.92 + 0.08 * f32::from(rib % 2)),
        );
    }
    it.pipe(
        &[
            at(0.0, 0.17, 0.0),
            at(0.005, 0.21, 0.0),
            at(0.025, 0.235, 0.01),
        ],
        0.012,
        6,
        LEAF,
    );
}

pub(crate) fn lettuce(it: &mut Solid, color: Color) {
    it.ball(at(0.0, 0.06, 0.0), at(0.12, 0.12, 0.12), 10, &|_| {
        shade(color, 1.5)
    });
    for (count, out, high) in [(7_u8, 0.062, 0.1), (6, 0.048, 0.125)] {
        for leaf in 0..count {
            let turn = TAU * (f32::from(leaf) + out * 6.0) / f32::from(count);
            it.placed(Vec3::ZERO, Quat::from_axis_angle(Vec3::Y, turn), |it| {
                it.placed(
                    at(0.0, high * 0.5, -out),
                    Quat::from_axis_angle(Vec3::X, 0.3),
                    |it| {
                        it.ball(Vec3::ZERO, at(0.085, high, 0.02), 7, &|way| {
                            shade(color, if way.y > 0.4 { 1.25 } else { 0.9 })
                        });
                    },
                );
            });
        }
    }
}

/// Carrots in a bunch with their green on.
pub(crate) fn carrots(it: &mut Solid, color: Color) {
    for (number, (x, y, turn)) in [
        (-0.03, 0.016, 0.12),
        (0.0, 0.016, 0.0),
        (0.03, 0.016, -0.12),
        (-0.014, 0.041, 0.05),
        (0.016, 0.041, -0.06),
    ]
    .into_iter()
    .enumerate()
    {
        it.placed(at(x, y, 0.0), Quat::from_axis_angle(Vec3::Y, turn), |it| {
            it.turned(
                (at(0.0, 0.0, 0.03), -Vec3::Z),
                &[(0.0, 0.01), (0.008, 0.016), (0.1, 0.011), (0.16, 0.001)],
                8,
                color,
            );
            for blade in 0..3_u8 {
                let aside = (f32::from(blade) - 1.0) * 0.022;
                let up = 0.01 + 0.01 * (number % 3) as f32;
                let to = at(aside, up, 0.15);
                it.turned(
                    (at(0.0, 0.0, 0.028), to - at(0.0, 0.0, 0.028)),
                    &[(0.0, 0.003), (0.06, 0.007), (0.123, 0.001)],
                    4,
                    shade(LEAF, 1.2),
                );
            }
        });
    }
}

/// A slatted crate, tipped to its front, for what `fill` heaps up in it.
fn crate_for(it: &mut Solid, fill: &dyn Fn(&mut Solid)) {
    for z in [-0.14, 0.14] {
        for y in [0.03, 0.09] {
            it.bevelled(at(0.0, y, z), at(0.42, 0.046, 0.01), 0.002, WOOD);
        }
    }
    for x in [-0.205, 0.205] {
        for y in [0.03, 0.09] {
            it.bevelled(
                at(x, y, 0.0),
                at(0.01, 0.046, 0.28),
                0.002,
                shade(WOOD, 0.9),
            );
        }
        for z in [-0.128, 0.128] {
            it.block(
                at(x * 0.94, 0.06, z),
                at(0.018, 0.12, 0.018),
                shade(WOOD, 0.8),
            );
        }
    }
    it.block(at(0.0, 0.006, 0.0), at(0.4, 0.008, 0.27), shade(WOOD, 0.6));
    fill(it);
}

/// Round fruit, each of nearly the same colour, in a crate.
pub(crate) fn fruit_crate(it: &mut Solid, color: Color) {
    crate_for(it, &|it| {
        it.block(
            at(0.0, 0.055, 0.0),
            at(0.39, 0.06, 0.26),
            shade(color, 0.35),
        );
        for (layer, (columns, rows)) in [(5_u8, 3_u8), (4, 2)].into_iter().enumerate() {
            for fruit in 0..columns * rows {
                let (column, row) = (f32::from(fruit % columns), f32::from(fruit / columns));
                let x = (column - f32::from(columns - 1) * 0.5) * 0.076;
                let z = (row - f32::from(rows - 1) * 0.5) * 0.084;
                let tone = shade(
                    color,
                    0.82 + 0.12 * f32::from((fruit * 7 + layer as u8) % 4),
                );
                it.ball(
                    at(x, 0.105 + 0.052 * layer as f32, z),
                    Vec3::ONE * 0.078,
                    7,
                    &|_| tone,
                );
            }
        }
    });
}

/// Heads of something green in a crate.
pub(crate) fn greens_crate(it: &mut Solid, color: Color) {
    crate_for(it, &|it| {
        it.block(
            at(0.0, 0.055, 0.0),
            at(0.39, 0.06, 0.26),
            shade(color, 0.35),
        );
        for head in 0..6_u8 {
            let (x, z) = (f32::from(head % 3) - 1.0, f32::from(head / 3) - 0.5);
            it.placed(
                at(x * 0.128, 0.12, z * 0.13),
                Quat::from_axis_angle(Vec3::Y, f32::from(head)),
                |it| {
                    it.ball(Vec3::ZERO, at(0.12, 0.1, 0.12), 8, &|way| {
                        let turn = way.x.atan2(way.z);
                        shade(color, 1.0 + 0.45 * (turn * 5.0 + way.y * 4.0).sin())
                    });
                    it.ball(at(0.0, 0.03, 0.0), at(0.07, 0.06, 0.07), 6, &|_| {
                        shade(color, 1.8)
                    });
                },
            );
        }
    });
}

pub(crate) fn ice_cream_tub(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.046), (0.085, 0.054)], 14, color);
    lathe(
        it,
        &[(0.085, 0.057), (0.098, 0.057), (0.1, 0.054)],
        14,
        WHITE,
    );
    for (x, y) in [(-0.012, 0.05), (0.012, 0.05), (0.0, 0.066)] {
        it.ball(at(x, y, -0.05), at(0.03, 0.028, 0.012), 7, &|_| CREAM);
    }
    it.block(at(0.0, 0.022, -0.049), at(0.05, 0.014, 0.004), WHITE);
}

pub(crate) fn pizza(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.18), (0.006, 0.182)], 22, WOOD);
    lathe(it, &[(0.006, 0.158), (0.016, 0.158)], 22, color);
    it.hoop(
        &round(at(0.0, 0.02, 0.0), Vec3::Y, (0.155, 0.155), 22),
        0.013,
        6,
        shade(CRUST, 1.3),
    );
    lathe(
        it,
        &[(0.016, 0.14), (0.02, 0.134)],
        18,
        [0.8, 0.6, 0.25, 1.0],
    );
    for bit in 0..11_u8 {
        let (turn, out) = (f32::from(bit) * 2.4, 0.034 * f32::from(bit).sqrt());
        let place = at(turn.sin() * out, 0.019, turn.cos() * out);
        let (tone, radius) = if bit % 3 == 2 {
            (LEAF, 0.01)
        } else {
            (CHERRY, 0.018)
        };
        it.turned((place, Vec3::Y), &[(0.0, radius), (0.005, radius)], 8, tone);
    }
}

pub(crate) fn burger(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.002, 0.0), at(0.15, 0.004, 0.15), 0.0015, color);
    lathe(
        it,
        &[(0.004, 0.044), (0.012, 0.051), (0.024, 0.051)],
        14,
        shade(CRUST, 1.4),
    );
    lathe(it, &[(0.024, 0.053), (0.038, 0.053)], 14, CHOCOLATE);
    it.placed(
        at(0.0, 0.0395, 0.0),
        Quat::from_axis_angle(Vec3::Y, 0.4),
        |it| {
            it.block(Vec3::ZERO, at(0.092, 0.003, 0.092), [0.85, 0.5, 0.06, 1.0]);
        },
    );
    lathe(
        it,
        &[(0.041, 0.057), (0.045, 0.06), (0.047, 0.054)],
        14,
        [0.2, 0.42, 0.08, 1.0],
    );
    lathe(it, &[(0.047, 0.048), (0.053, 0.048)], 14, CHERRY);
    lathe(
        it,
        &[
            (0.053, 0.053),
            (0.066, 0.052),
            (0.08, 0.038),
            (0.087, 0.015),
        ],
        14,
        shade(CRUST, 1.4),
    );
    for seed in 0..9_u8 {
        let (sin, cos) = (f32::from(seed) * 2.4).sin_cos();
        let out = 0.011 * f32::from(seed).sqrt();
        it.ball(
            at(sin * out, 0.0865 - out * out * 6.0, cos * out),
            at(0.005, 0.003, 0.007),
            4,
            &|_| CREAM,
        );
    }
}

pub(crate) fn hot_dog(it: &mut Solid, color: Color) {
    // A paper tray, a bun of two halves, the sausage and a line of mustard.
    it.bevelled(at(0.0, 0.004, 0.0), at(0.075, 0.008, 0.19), 0.002, color);
    for x in [-0.036, 0.036] {
        it.block(at(x, 0.014, 0.0), at(0.003, 0.028, 0.19), color);
    }
    for x in [-0.017, 0.017] {
        it.ball(at(x, 0.028, 0.0), at(0.036, 0.042, 0.17), 10, &|_| {
            shade(CRUST, 1.5)
        });
    }
    it.ball(at(0.0, 0.043, 0.0), at(0.026, 0.026, 0.186), 8, &|_| {
        [0.35, 0.07, 0.03, 1.0]
    });
    let line: Vec<Vec3> = (0..9_u8)
        .map(|step| {
            let aside = if step.is_multiple_of(2) {
                -0.006
            } else {
                0.006
            };
            at(aside, 0.056, -0.064 + 0.016 * f32::from(step))
        })
        .collect();
    it.pipe(&line, 0.0025, 4, [0.8, 0.5, 0.02, 1.0]);
}

/// A squeezed bottle of sauce standing on its cap.
pub(crate) fn sauce_bottle(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.026), (0.022, 0.024)], 12, WHITE);
    lathe(
        it,
        &[
            (0.022, 0.026),
            (0.045, 0.033),
            (0.14, 0.031),
            (0.165, 0.024),
            (0.17, 0.014),
        ],
        12,
        color,
    );
    lathe(it, &[(0.065, 0.0335), (0.125, 0.0325)], 12, CREAM);
    it.ball(at(0.0, 0.096, -0.0325), at(0.03, 0.03, 0.005), 8, &|_| {
        shade(color, 0.8)
    });
}

pub(crate) fn rice_sack(it: &mut Solid, color: Color) {
    pillow(it, at(0.0, 0.165, 0.0), at(0.26, 0.31, 0.16), &|_, up| {
        if up.abs() < 0.12 { color } else { CREAM }
    });
    it.bevelled(at(0.0, 0.035, 0.0), at(0.24, 0.07, 0.12), 0.025, CREAM);
    it.block(
        at(0.0, 0.3275, 0.0),
        at(0.26, 0.025, 0.008),
        shade(CREAM, 0.8),
    );
    it.ball(at(0.0, 0.165, -0.073), at(0.13, 0.13, 0.02), 12, &|_| color);
    it.ball(at(0.0, 0.165, -0.082), at(0.07, 0.04, 0.008), 8, &|_| WHITE);
}

/// A stack of cups from a coffee shop beside each other on a tray.
pub(crate) fn cup_stack(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.006, 0.0), at(0.24, 0.012, 0.11), 0.003, STALK);
    for (x, count) in [(-0.06, 6_u8), (0.06, 4)] {
        for cup in 0..count {
            let y = 0.012 + 0.022 * f32::from(cup);
            let tone = if cup % 2 == 0 { color } else { WHITE };
            it.turned(
                (at(x, y, 0.0), Vec3::Y),
                &[(0.0, 0.03), (0.075, 0.041), (0.08, 0.043)],
                10,
                tone,
            );
        }
    }
}

/// Bottles of wine lying in a rack of wood.
pub(crate) fn wine_rack(it: &mut Solid, color: Color) {
    for x in [-0.24, 0.24] {
        it.bevelled(at(x, 0.25, 0.0), at(0.025, 0.5, 0.24), 0.004, WOOD);
    }
    for row in 0..4_u8 {
        let y = 0.03 + 0.13 * f32::from(row);
        for z in [-0.1, 0.1] {
            it.bevelled(at(0.0, y, z), at(0.46, 0.022, 0.022), 0.003, WOOD);
        }
        for column in 0..4_u8 {
            if (row * 3 + column) % 5 == 3 {
                continue;
            }
            let x = -0.165 + 0.11 * f32::from(column);
            lying(
                it,
                at(x, y + 0.05, 0.13),
                &[(0.0, 0.036), (0.19, 0.036), (0.22, 0.015), (0.245, 0.014)],
                9,
                [0.025, 0.055, 0.03, 1.0],
            );
            let foil = if (row + column) % 2 == 0 {
                color
            } else {
                shade(color, 0.45)
            };
            lying(
                it,
                at(x, y + 0.05, -0.11),
                &[(0.0, 0.016), (0.042, 0.016)],
                8,
                foil,
            );
        }
    }
}
