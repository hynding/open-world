//! More for pavements and squares, and what stands where roads are mended. Each stands on the
//! ground at zero, its front away from the hand.

use super::bits::{
    BRASS, CREAM, DARK, EARTH, LEAF, LINEN, PANE, RED, WALNUT, YELLOW, corners, each, gay, knob,
    label, legs, orb, patch, pull, screen, turned, turns, upright, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

const CONCRETE: Color = [0.5, 0.49, 0.46, 1.0];
const ORANGE: Color = [0.8, 0.2, 0.02, 1.0];
/// Light of a screen.
const LIT: Color = [0.12, 0.42, 0.55, 1.0];

/// A bench of cast stone with planks upon it.
pub(crate) fn plank_bench(it: &mut Solid, color: Color) {
    for x in [-0.62, 0.62] {
        it.bevelled(at(x, 0.2, 0.0), at(0.3, 0.4, 0.46), 0.03, CONCRETE);
    }
    it.bevelled(at(0.0, 0.3, 0.0), at(1.1, 0.12, 0.3), 0.012, CONCRETE);
    for (_, z, _) in each(1, 4) {
        it.bevelled(at(0.0, 0.43, z * 0.118), at(1.7, 0.05, 0.1), 0.008, WOOD);
    }
    for x in [-0.55, 0.55] {
        it.bar(at(x, 0.42, 0.21), at(x, 0.84, 0.28), 0.018, 7, IRON);
        it.pipe(
            &[
                at(x * 1.45, 0.45, 0.16),
                at(x * 1.45, 0.66, 0.16),
                at(x * 1.45, 0.66, -0.16),
                at(x * 1.45, 0.45, -0.16),
            ],
            0.014,
            7,
            IRON,
        );
    }
    for y in [0.6, 0.72, 0.84] {
        it.bevelled(
            at(0.0, y, 0.225 + (y - 0.6) * 0.17),
            at(1.7, 0.09, 0.035),
            0.008,
            WOOD,
        );
    }
    label(it, (0.0, 0.3), -0.1515, (0.3, 0.06), color);
}

/// A bin that presses what is thrown in, by the sun.
pub(crate) fn solar_bin(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.62, 0.0), at(0.62, 1.2, 0.6), 0.03, color);
    it.bevelled(at(0.0, 0.02, 0.0), at(0.56, 0.04, 0.54), 0.006, DARK);
    turned(it, at(0.0, 1.24, 0.0), (Vec3::X, -0.12), |it| {
        it.bevelled(Vec3::ZERO, at(0.6, 0.05, 0.58), 0.01, IRON);
        for (x, z, _) in each(3, 3) {
            patch(
                it,
                (x * 0.18, z * 0.17),
                0.0255,
                (0.165, 0.155),
                [0.02, 0.04, 0.14, 1.0],
            );
        }
    });
    it.bevelled(at(0.0, 1.0, -0.305), at(0.48, 0.24, 0.03), 0.01, IRON);
    pull(it, (-0.14, 0.93), (0.14, 0.93), -0.32, STEEL);
    label(it, (0.0, 0.48), -0.3015, (0.46, 0.62), shade(color, 1.5));
    for (x, tone) in [(-0.12, WHITE), (0.0, WHITE), (0.12, YELLOW)] {
        it.turned(
            (at(x, 0.6, -0.303), -Vec3::Z),
            &[(0.0, 0.045), (0.004, 0.044)],
            14,
            tone,
        );
    }
    label(it, (0.0, 0.36), -0.304, (0.34, 0.05), WHITE);
}

/// A round house for old bottles.
pub(crate) fn bottle_bank(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.06, 0.0), at(1.3, 0.12, 1.3), 0.02, IRON);
    lathe(
        it,
        &[
            (0.12, 0.6),
            (0.4, 0.66),
            (1.0, 0.66),
            (1.35, 0.52),
            (1.55, 0.26),
            (1.6, 0.06),
        ],
        26,
        color,
    );
    for (sin, cos, number) in turns(4) {
        let turn = (-sin).atan2(-cos);
        turned(it, Vec3::ZERO, (Vec3::Y, turn), |it| {
            turned(it, at(0.0, 1.16, -0.6), (Vec3::X, 0.38), |it| {
                it.turned(
                    (Vec3::ZERO, -Vec3::Z),
                    &[(0.0, 0.13), (0.05, 0.13), (0.05, 0.1), (0.02, 0.095)],
                    18,
                    DARK,
                );
            });
            if number % 2 == 0 {
                label(it, (0.0, 0.7), -0.6615, (0.34, 0.3), WHITE);
                it.turned(
                    (at(0.0, 0.6, -0.664), Vec3::Y),
                    &[(0.0, 0.04), (0.11, 0.04), (0.15, 0.015), (0.2, 0.015)],
                    12,
                    [0.04, 0.32, 0.1, 1.0],
                );
            }
        });
    }
    it.hoop(
        &round(at(0.0, 1.66, 0.0), Vec3::Z, (0.09, 0.08), 14),
        0.016,
        7,
        STEEL,
    );
}

/// A machine that sells tickets for parking or the bus.
pub(crate) fn ticket_machine(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.03, 0.0), at(0.4, 0.06, 0.34), 0.008, CONCRETE);
    it.bevelled(at(0.0, 0.78, 0.0), at(0.32, 1.46, 0.26), 0.02, color);
    turned(it, at(0.0, 1.56, 0.0), (Vec3::X, -0.5), |it| {
        it.bevelled(
            Vec3::ZERO,
            at(0.36, 0.02, 0.32),
            0.004,
            [0.02, 0.04, 0.14, 1.0],
        );
    });
    it.bar(at(0.0, 1.55, 0.0), at(0.0, 1.85, 0.0), 0.016, 7, STEEL);
    it.bevelled(
        at(0.0, 1.95, 0.0),
        at(0.24, 0.24, 0.03),
        0.008,
        [0.04, 0.14, 0.42, 1.0],
    );
    let y = 1.95;
    // The letter P.
    label(it, (0.03, y), -0.0165, (0.035, 0.16), WHITE);
    label(it, (-0.01, y + 0.065), -0.0165, (0.05, 0.03), WHITE);
    label(it, (-0.01, y - 0.005), -0.0165, (0.05, 0.03), WHITE);
    label(it, (-0.045, y + 0.03), -0.0165, (0.03, 0.1), WHITE);
    screen(it, at(0.0, 1.32, -0.13), (0.22, 0.14), LIT);
    for (x, y, number) in each(3, 4) {
        it.block(
            at(0.04 + x * 0.035, 1.12 + y * 0.035, -0.13),
            at(0.027, 0.027, 0.012),
            if number == 2 {
                [0.05, 0.6, 0.15, 1.0]
            } else {
                STEEL
            },
        );
    }
    it.block(at(-0.09, 1.16, -0.13), at(0.05, 0.012, 0.012), DARK);
    it.block(at(-0.09, 1.1, -0.13), at(0.012, 0.04, 0.012), DARK);
    it.bevelled(at(0.0, 0.88, -0.13), at(0.16, 0.12, 0.02), 0.006, STEEL);
    label(it, (0.0, 0.88), -0.1415, (0.12, 0.07), DARK);
    label(it, (0.0, 0.58), -0.1315, (0.22, 0.3), WHITE);
    for (_, y, _) in each(1, 5) {
        label(it, (0.0, 0.58 + y * 0.05), -0.133, (0.17, 0.016), IRON);
    }
}

/// A glazed booth with a telephone.
pub(crate) fn phone_booth(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.05, 0.0),
        at(0.92, 0.1, 0.92),
        0.01,
        shade(color, 0.6),
    );
    for (x, z) in corners(0.41, 0.41) {
        it.bevelled(at(x, 1.15, z), at(0.08, 2.1, 0.08), 0.01, color);
    }
    it.bevelled(at(0.0, 2.26, 0.0), at(0.92, 0.22, 0.92), 0.02, color);
    it.bevelled(at(0.0, 2.4, 0.0), at(0.76, 0.08, 0.76), 0.03, color);
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| {
                label(it, (0.0, 2.26), -0.4615, (0.6, 0.12), CREAM);
                label(it, (0.0, 2.26), -0.463, (0.42, 0.04), DARK);
                // Its front stands open.
                if side > 0 {
                    it.block(at(0.0, 0.2, -0.41), at(0.76, 0.2, 0.03), color);
                    for y in [0.62, 0.94, 1.26, 1.58, 1.9] {
                        it.block(at(0.0, y, -0.41), at(0.76, 0.025, 0.025), color);
                    }
                    for x in [-0.13, 0.13] {
                        it.block(at(x, 1.2, -0.41), at(0.022, 1.86, 0.022), color);
                    }
                }
            },
        );
    }
    it.bevelled(at(0.0, 1.3, 0.35), at(0.3, 0.42, 0.1), 0.01, IRON);
    for (x, y, _) in each(3, 4) {
        it.block(
            at(-0.03 + x * 0.04, 1.32 + y * 0.04, 0.297),
            at(0.03, 0.03, 0.01),
            STEEL,
        );
    }
    it.bar(at(0.11, 1.2, 0.28), at(0.11, 1.4, 0.28), 0.014, 8, DARK);
    for y in [1.2, 1.4] {
        it.turned(
            (at(0.11, y, 0.3), -Vec3::Z),
            &[(0.0, 0.026), (0.03, 0.03)],
            12,
            DARK,
        );
    }
    it.pipe(
        &[
            at(0.11, 1.18, 0.29),
            at(0.13, 0.98, 0.24),
            at(0.05, 0.95, 0.25),
            at(0.0, 1.1, 0.31),
        ],
        0.006,
        5,
        STEEL,
    );
    it.bevelled(at(0.0, 0.92, 0.32), at(0.6, 0.03, 0.2), 0.005, STEEL);
}

/// A stand with small scooters to hire.
pub(crate) fn scooter_rack(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.03, -0.32), at(1.7, 0.06, 0.12), 0.01, IRON);
    for (x, _, number) in each(4, 1) {
        let x = x * 0.42;
        it.bar(
            at(x + 0.09, 0.05, -0.32),
            at(x + 0.09, 0.4, -0.32),
            0.016,
            7,
            IRON,
        );
        turned(
            it,
            at(x, 0.0, 0.05),
            (Vec3::Y, 0.06 * f32::from(number % 2)),
            |it| {
                wheel(it, at(0.0, 0.1, -0.42), (0.1, 0.045), STEEL);
                wheel(it, at(0.0, 0.1, 0.45), (0.1, 0.045), STEEL);
                it.bevelled(at(0.0, 0.14, 0.05), at(0.13, 0.05, 0.62), 0.012, DARK);
                it.bar(at(0.0, 0.15, -0.24), at(0.0, 0.32, -0.37), 0.025, 7, color);
                it.bar(at(0.0, 0.13, -0.42), at(0.0, 1.05, -0.32), 0.022, 8, color);
                it.bar(
                    at(-0.21, 1.05, -0.32),
                    at(0.21, 1.05, -0.32),
                    0.012,
                    7,
                    DARK,
                );
                for side in [-1.0_f32, 1.0] {
                    it.bar(
                        at(side * 0.13, 1.05, -0.32),
                        at(side * 0.22, 1.05, -0.32),
                        0.017,
                        8,
                        RUBBER,
                    );
                }
                it.bevelled(at(0.0, 0.93, -0.36), at(0.05, 0.06, 0.03), 0.006, WHITE);
            },
        );
    }
}

/// A post with tools and a pump for bicycles.
pub(crate) fn repair_post(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.01, 0.0), at(0.5, 0.02, 0.42), 0.004, IRON);
    it.bevelled(at(0.0, 0.7, 0.0), at(0.2, 1.38, 0.13), 0.02, color);
    it.bar(at(-0.36, 1.28, 0.0), at(0.36, 1.28, 0.0), 0.02, 8, STEEL);
    for x in [-0.34, 0.34] {
        it.bar(at(x, 1.28, -0.02), at(x, 1.33, -0.08), 0.015, 7, RUBBER);
    }
    label(it, (0.0, 0.92), -0.0665, (0.14, 0.4), DARK);
    for (x, _, number) in each(5, 1) {
        let x = x * 0.026;
        it.bar(
            at(x, 1.0, -0.075),
            at(x, 1.09, -0.075),
            0.009,
            6,
            gay(number),
        );
        it.bar(at(x, 0.9, -0.075), at(x, 1.0, -0.075), 0.004, 5, STEEL);
        it.bar(at(x, 0.76, -0.07), at(x, 0.9, -0.07), 0.002, 4, STEEL);
    }
    it.bevelled(at(0.0, 0.5, -0.068), at(0.12, 0.2, 0.012), 0.003, WHITE);
    it.bar(at(0.18, 0.02, 0.0), at(0.18, 0.62, 0.0), 0.024, 10, STEEL);
    it.bar(at(0.18, 0.62, 0.0), at(0.18, 0.75, 0.0), 0.008, 6, STEEL);
    it.bar(at(0.11, 0.75, 0.0), at(0.25, 0.75, 0.0), 0.014, 8, DARK);
    it.pipe(
        &[
            at(0.18, 0.08, -0.02),
            at(0.22, 0.05, -0.12),
            at(0.15, 0.3, -0.12),
            at(0.12, 0.52, -0.08),
        ],
        0.007,
        5,
        RUBBER,
    );
}

/// A blue-topped post to call for help.
pub(crate) fn emergency_phone(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.04, 0.0), at(0.44, 0.08, 0.44), 0.01, CONCRETE);
    it.bevelled(at(0.0, 1.35, 0.0), at(0.26, 2.55, 0.26), 0.02, color);
    upright(
        it,
        at(0.0, 2.62, 0.0),
        &[(0.0, 0.1), (0.02, 0.1), (0.16, 0.085), (0.2, 0.04)],
        16,
        [0.1, 0.35, 0.95, 1.0],
    );
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| {
                for y in 0..6_u8 {
                    label(
                        it,
                        (0.0, 2.35 - 0.1 * f32::from(y)),
                        -0.1315,
                        (0.07 - 0.01 * f32::from(y % 2), 0.07),
                        WHITE,
                    );
                }
            },
        );
    }
    it.bevelled(at(0.0, 1.3, -0.13), at(0.2, 0.34, 0.02), 0.006, STEEL);
    for (x, y, _) in each(4, 3) {
        label(
            it,
            (x * 0.028, 1.4 + y * 0.022),
            -0.1405,
            (0.014, 0.01),
            DARK,
        );
    }
    it.turned(
        (at(0.0, 1.27, -0.139), -Vec3::Z),
        &[(0.0, 0.04), (0.012, 0.038), (0.018, 0.02)],
        18,
        RED,
    );
    label(it, (0.0, 1.18), -0.1415, (0.15, 0.03), DARK);
}

/// Bags for whoever walks a dog, with a bin.
pub(crate) fn dog_station(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.9, 0.05), at(0.06, 1.8, 0.06), 0.006, IRON);
    it.bevelled(at(0.0, 1.62, 0.0), at(0.32, 0.36, 0.02), 0.006, color);
    // A dog, drawn in white.
    let dog = [
        (-0.09, 0.0),
        (-0.06, 0.0),
        (-0.055, 0.05),
        (0.04, 0.05),
        (0.045, 0.0),
        (0.07, 0.0),
        (0.075, 0.09),
        (0.11, 0.13),
        (0.1, 0.16),
        (0.06, 0.17),
        (0.04, 0.11),
        (-0.07, 0.11),
        (-0.1, 0.16),
        (-0.11, 0.15),
        (-0.09, 0.09),
    ];
    it.plate(at(0.0, 1.55, -0.0115), &dog, 0.004, (WHITE, WHITE));
    it.bevelled(at(0.0, 1.25, -0.02), at(0.24, 0.26, 0.11), 0.01, color);
    label(it, (0.0, 1.2), -0.0765, (0.08, 0.02), DARK);
    it.block(
        at(0.0, 1.15, -0.082),
        at(0.06, 0.09, 0.004),
        [0.1, 0.4, 0.12, 1.0],
    );
    let bin = [
        (0.0, 0.13),
        (0.02, 0.15),
        (0.42, 0.17),
        (0.43, 0.18),
        (0.46, 0.18),
        (0.48, 0.1),
    ];
    upright(it, at(0.0, 0.42, -0.14), &bin, 18, shade(color, 0.5));
    upright(
        it,
        at(0.0, 0.9, -0.14),
        &[(0.0, 0.03), (0.02, 0.025)],
        10,
        STEEL,
    );
}

/// Boxes with mail that others have still to fetch, on one post.
pub(crate) fn parcel_lockers(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 1.05, 0.0),
        at(1.8, 1.96, 0.5),
        0.012,
        shade(color, 0.6),
    );
    it.bevelled(at(0.0, 0.04, 0.0), at(1.84, 0.08, 0.54), 0.008, CONCRETE);
    it.bevelled(at(0.0, 2.08, -0.06), at(1.9, 0.06, 0.7), 0.01, color);
    for (x, _, column) in each(5, 1) {
        let x = x * 0.35;
        if column == 2 {
            screen(it, at(x, 1.45, -0.25), (0.28, 0.2), LIT);
            it.block(at(x, 1.24, -0.253), at(0.1, 0.012, 0.01), DARK);
            label(it, (x, 0.62), -0.2515, (0.3, 0.9), color);
            it.turned(
                (at(x, 1.8, -0.25), -Vec3::Z),
                &[(0.0, 0.06), (0.006, 0.058)],
                16,
                WHITE,
            );
            continue;
        }
        let mut y = 0.12;
        for high in if column % 2 == 0 {
            [0.25, 0.25, 0.4, 0.5, 0.48]
        } else {
            [0.5, 0.4, 0.25, 0.25, 0.48]
        } {
            it.bevelled(
                at(x, y + high * 0.5, -0.253),
                at(0.335, high - 0.015, 0.014),
                0.004,
                color,
            );
            label(it, (x, y + high - 0.06), -0.2615, (0.06, 0.03), WHITE);
            it.block(
                at(x + 0.13, y + high * 0.5, -0.262),
                at(0.014, 0.05, 0.008),
                DARK,
            );
            y += high;
        }
    }
}

/// A round pillar with posters.
pub(crate) fn poster_pillar(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.66), (0.2, 0.66), (0.24, 0.58)], 26, IRON);
    lathe(it, &[(0.2, 0.55), (2.7, 0.55)], 26, CREAM);
    lathe(
        it,
        &[
            (2.66, 0.62),
            (2.74, 0.68),
            (2.8, 0.66),
            (2.98, 0.4),
            (3.1, 0.1),
            (3.2, 0.03),
            (3.26, 0.0),
        ],
        26,
        color,
    );
    for (sin, cos, number) in turns(7) {
        let turn = (-sin).atan2(-cos);
        turned(it, Vec3::ZERO, (Vec3::Y, turn), |it| {
            let tone = gay(number);
            let y = 1.45 + 0.1 * f32::from(number % 3);
            it.block(
                at(0.0, y, -0.5495),
                at(0.4, 1.2 - 0.2 * f32::from(number % 2), 0.02),
                tone,
            );
            let spot = gay(number + 2);
            it.turned(
                (at(0.0, y + 0.18, -0.559), -Vec3::Z),
                &[(0.0, 0.13), (0.004, 0.128)],
                14,
                spot,
            );
            label(it, (0.0, y - 0.2), -0.5595, (0.32, 0.08), WHITE);
            label(it, (0.0, y - 0.32), -0.5595, (0.24, 0.04), WHITE);
        });
    }
}

/// A square planter with a seat round a small tree.
pub(crate) fn tree_seat(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.3, 0.0), at(0.9, 0.6, 0.9), 0.02, color);
    it.block(at(0.0, 0.595, 0.0), at(0.8, 0.02, 0.8), EARTH);
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| {
                for (_, z, _) in each(1, 3) {
                    it.bevelled(
                        at(0.0, 0.42, -0.63 + z * 0.12),
                        at(1.5, 0.045, 0.1),
                        0.008,
                        WOOD,
                    );
                }
                it.bevelled(at(0.6, 0.2, -0.6), at(0.08, 0.4, 0.08), 0.008, IRON);
            },
        );
    }
    it.pipe(
        &[at(0.0, 0.58, 0.0), at(0.03, 1.2, 0.02), at(-0.02, 1.9, 0.0)],
        0.05,
        9,
        WALNUT,
    );
    for (x, y, z, size) in [
        (0.0, 2.35, 0.0, 1.1),
        (0.34, 2.1, 0.2, 0.75),
        (-0.34, 2.15, -0.12, 0.8),
        (0.05, 2.1, -0.36, 0.7),
        (-0.05, 2.75, 0.05, 0.7),
    ] {
        orb(
            it,
            at(x, y, z),
            at(size, size * 0.85, size),
            10,
            shade(LEAF, 0.8 + size * 0.5),
        );
    }
}

/// A cabin with a toilet for those who work outside.
pub(crate) fn portable_toilet(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.07, 0.0), at(1.12, 0.14, 1.12), 0.012, IRON);
    it.bevelled(at(0.0, 1.13, 0.0), at(1.06, 2.0, 1.06), 0.03, color);
    it.bevelled(
        at(0.0, 1.13, -0.53),
        at(0.8, 1.86, 0.03),
        0.012,
        shade(color, 1.5),
    );
    for y in [0.5, 1.1] {
        it.bevelled(at(0.0, y, -0.548), at(0.6, 0.46, 0.012), 0.004, color);
    }
    let roof = [
        (-0.56, 0.0),
        (0.56, 0.0),
        (0.56, 0.05),
        (0.3, 0.2),
        (-0.3, 0.2),
        (-0.56, 0.05),
    ];
    it.plate(at(0.0, 2.12, 0.0), &roof, 1.12, (WHITE, WHITE));
    it.bar(at(0.35, 2.2, 0.35), at(0.35, 2.5, 0.35), 0.04, 10, DARK);
    label(it, (0.0, 1.75), -0.548, (0.24, 0.24), WHITE);
    for x in [-0.055, 0.055] {
        knob(it, (x, 1.82), -0.55, 0.02, DARK);
        label(it, (x, 1.74), -0.551, (0.05, 0.1), DARK);
    }
    pull(it, (-0.32, 1.02), (-0.32, 1.2), -0.545, STEEL);
    label(
        it,
        (-0.32, 1.28),
        -0.547,
        (0.05, 0.03),
        [0.05, 0.6, 0.15, 1.0],
    );
    for side in [-1.0_f32, 1.0] {
        for (_, y, _) in each(1, 5) {
            it.block(
                at(side * 0.531, 1.85 + y * 0.05, 0.0),
                at(0.006, 0.02, 0.6),
                DARK,
            );
        }
    }
}

pub(crate) fn cement_mixer(it: &mut Solid, color: Color) {
    for x in [-0.32, 0.32] {
        wheel(it, at(x, 0.2, 0.35), (0.2, 0.07), YELLOW);
        it.bar(at(x, 0.2, 0.35), at(x, 0.9, 0.0), 0.022, 8, color);
        it.bar(at(x, 0.014, -0.4), at(x, 0.9, 0.0), 0.022, 8, color);
        it.bar(at(x, 0.24, 0.32), at(x, 0.1, -0.34), 0.016, 7, color);
    }
    for (y, z) in [(0.2, 0.35), (0.06, -0.38)] {
        it.bar(at(-0.32, y, z), at(0.32, y, z), 0.018, 7, IRON);
    }
    turned(it, at(0.0, 0.95, 0.0), (Vec3::X, -0.7), |it| {
        let drum = [
            (-0.42, 0.14),
            (-0.36, 0.24),
            (-0.1, 0.34),
            (0.08, 0.34),
            (0.42, 0.2),
            (0.43, 0.215),
            (0.45, 0.215),
            (0.45, 0.185),
            (0.1, 0.3),
        ];
        it.turned((Vec3::ZERO, Vec3::Y), &drum, 22, ORANGE);
        it.turned(
            (Vec3::ZERO, Vec3::Y),
            &[(-0.05, 0.355), (0.0, 0.355)],
            22,
            IRON,
        );
        it.turned(
            (Vec3::ZERO, Vec3::Y),
            &[(0.1, 0.28), (0.2, 0.26)],
            18,
            CONCRETE,
        );
    });
    it.bevelled(at(0.4, 0.88, 0.02), at(0.18, 0.3, 0.26), 0.02, color);
    it.hoop(
        &round(at(-0.44, 0.92, 0.0), Vec3::X, (0.2, 0.2), 20),
        0.013,
        6,
        IRON,
    );
    for (sin, cos, _) in turns(3) {
        it.bar(
            at(-0.44, 0.92, 0.0),
            at(-0.44, 0.92 + cos * 0.2, sin * 0.2),
            0.009,
            5,
            IRON,
        );
    }
    it.bar(at(-0.46, 0.92, 0.0), at(-0.3, 0.92, 0.0), 0.018, 7, IRON);
}

/// A wall of concrete that keeps cars on their side.
pub(crate) fn jersey_barrier(it: &mut Solid, color: Color) {
    turned(it, Vec3::ZERO, (Vec3::Y, FRAC_PI_2), |it| {
        let side = [
            (-0.3, 0.0),
            (0.3, 0.0),
            (0.3, 0.08),
            (0.14, 0.33),
            (0.08, 0.81),
            (-0.08, 0.81),
            (-0.14, 0.33),
            (-0.3, 0.08),
        ];
        it.plate(Vec3::ZERO, &side, 2.4, (CONCRETE, shade(CONCRETE, 0.9)));
    });
    for (x, _, _) in each(3, 1) {
        for z in [-1.0_f32, 1.0] {
            it.bevelled(
                at(x * 0.8, 0.6, z * 0.115),
                at(0.12, 0.07, 0.03),
                0.006,
                color,
            );
        }
        it.bar(
            at(x * 0.9, 0.8, 0.0),
            at(x * 0.9, 0.87, 0.0),
            0.013,
            6,
            IRON,
        );
    }
    for (x, z) in corners(0.7, 0.29) {
        it.block(at(x, 0.05, z), at(0.4, 0.08, 0.026), DARK);
    }
}

/// A trestle with a lamp, striped.
pub(crate) fn sawhorse(it: &mut Solid, color: Color) {
    for x in [-0.55, 0.55] {
        for z in [-1.0_f32, 1.0] {
            it.bar(
                at(x, 0.006, z * 0.28),
                at(x, 0.98, z * 0.02),
                0.022,
                7,
                WHITE,
            );
        }
        it.bar(at(x, 0.3, -0.21), at(x, 0.3, 0.21), 0.014, 6, WHITE);
    }
    for (y, z) in [(0.86_f32, -0.075_f32), (0.5, -0.18)] {
        it.bevelled(at(0.0, y, z), at(1.4, 0.18, 0.024), 0.003, WHITE);
        for (x, _, _) in each(6, 1) {
            let left = x * 0.23 - 0.09;
            it.plate(
                at(left, y - 0.089, z - 0.0125),
                &[(0.0, 0.0), (0.09, 0.0), (0.17, 0.178), (0.08, 0.178)],
                0.004,
                (ORANGE, ORANGE),
            );
        }
    }
    it.bevelled(at(0.45, 1.02, -0.03), at(0.13, 0.08, 0.07), 0.01, color);
    it.turned(
        (at(0.45, 1.14, -0.055), Vec3::Z),
        &[(0.0, 0.06), (0.01, 0.075), (0.04, 0.075), (0.05, 0.06)],
        16,
        YELLOW,
    );
}

/// Sandbags laid in a small wall.
pub(crate) fn sandbags(it: &mut Solid, color: Color) {
    let jute = shade(color, 0.6);
    for (row, count) in [5_u8, 4, 5, 4].into_iter().enumerate() {
        for (x, _, number) in each(count, 1) {
            let place = at(
                x * 0.36,
                0.07 + 0.125 * row as f32,
                0.02 * f32::from(number % 2),
            );
            let tone = shade(
                [0.5, 0.38, 0.2, 1.0],
                0.8 + 0.13 * f32::from((number * 2 + row as u8) % 4),
            );
            turned(
                it,
                place,
                (Vec3::Y, 0.06 * (f32::from(number % 3) - 1.0)),
                |it| {
                    it.bevelled(Vec3::ZERO, at(0.37, 0.14, 0.32), 0.055, tone);
                    it.bevelled(
                        at(0.0, 0.0, -0.158),
                        at(0.1, 0.05, 0.03),
                        0.01,
                        if number == 1 { jute } else { shade(tone, 0.7) },
                    );
                },
            );
        }
    }
}

/// A huge reel of cable.
pub(crate) fn cable_drum(it: &mut Solid, color: Color) {
    for x in [-0.42_f32, 0.38] {
        it.turned(
            (at(x, 0.7, 0.0), Vec3::X),
            &[(0.0, 0.7), (0.04, 0.7)],
            28,
            WOOD,
        );
        let out = if x < 0.0 { -0.424 } else { 0.42 };
        for (_, z, _) in each(1, 5) {
            let long = (0.44 - (z * 0.24).powi(2)).max(0.05).sqrt() * 2.0;
            it.block(
                at(out, 0.7, z * 0.24),
                at(0.012, long, 0.015),
                shade(WOOD, 0.5),
            );
        }
        it.turned(
            (at(out - 0.01, 0.7, 0.0), Vec3::X),
            &[(0.0, 0.09), (0.024, 0.09)],
            14,
            IRON,
        );
    }
    for ring in 0..10_u8 {
        let x = -0.342 + 0.076 * f32::from(ring);
        it.hoop(
            &round(at(x, 0.7, 0.0), Vec3::X, (0.5, 0.5), 22),
            0.038,
            5,
            color,
        );
    }
    it.bar(
        at(-0.4, 0.7, 0.0),
        at(0.4, 0.7, 0.0),
        0.47,
        16,
        shade(color, 0.6),
    );
    for z in [-0.42, 0.42] {
        it.bevelled(at(0.0, 0.035, z), at(0.95, 0.07, 0.1), 0.01, WOOD);
    }
}

/// A machine on a frame that makes current.
pub(crate) fn generator(it: &mut Solid, color: Color) {
    for z in [-0.26, 0.26] {
        it.hoop(
            &[
                at(-0.4, 0.09, z),
                at(0.4, 0.09, z),
                at(0.4, 0.6, z),
                at(-0.4, 0.6, z),
            ],
            0.018,
            7,
            IRON,
        );
    }
    for (x, y) in [(-0.4, 0.09), (0.4, 0.09), (-0.4, 0.6), (0.4, 0.6)] {
        it.bar(at(x, y, -0.26), at(x, y, 0.26), 0.018, 7, IRON);
    }
    it.bevelled(at(0.0, 0.52, 0.0), at(0.66, 0.16, 0.44), 0.03, color);
    upright(
        it,
        at(-0.18, 0.59, 0.0),
        &[(0.0, 0.05), (0.035, 0.05), (0.04, 0.04)],
        14,
        DARK,
    );
    it.bevelled(at(-0.17, 0.27, 0.0), at(0.32, 0.32, 0.36), 0.02, IRON);
    it.turned(
        (at(0.0, 0.26, 0.0), Vec3::X),
        &[(0.0, 0.15), (0.28, 0.15), (0.32, 0.11)],
        18,
        STEEL,
    );
    it.bevelled(
        at(0.16, 0.28, -0.22),
        at(0.36, 0.26, 0.05),
        0.008,
        shade(color, 0.6),
    );
    for x in [0.08, 0.19] {
        it.turned(
            (at(x, 0.25, -0.243), -Vec3::Z),
            &[(0.0, 0.036), (0.012, 0.034)],
            14,
            WHITE,
        );
        label(it, (x, 0.25), -0.256, (0.03, 0.01), DARK);
    }
    knob(it, (0.29, 0.25), -0.244, 0.024, RED);
    screen(it, at(0.14, 0.36, -0.24), (0.14, 0.04), LIT);
    it.bar(at(-0.34, 0.3, 0.1), at(-0.42, 0.3, 0.1), 0.035, 10, STEEL);
    for z in [-0.23, 0.23] {
        wheel(it, at(-0.36, 0.09, z), (0.09, 0.05), STEEL);
    }
    legs(it, (0.0, 0.2), (0.0, 0.09), 0.02, RUBBER);
}

/// Lamps on a mast over a trailer.
pub(crate) fn light_tower(it: &mut Solid, color: Color) {
    for x in [-0.62, 0.62] {
        wheel(it, at(x, 0.28, 0.1), (0.28, 0.16), STEEL);
        it.bevelled(at(x, 0.6, 0.1), at(0.2, 0.04, 0.68), 0.01, IRON);
    }
    it.bevelled(at(0.0, 0.38, 0.1), at(1.0, 0.1, 1.6), 0.012, IRON);
    it.bevelled(at(0.0, 0.8, 0.2), at(0.96, 0.76, 1.1), 0.03, color);
    for (_, y, _) in each(1, 6) {
        label(it, (0.0, 0.8 + y * 0.07), -0.3515, (0.6, 0.03), DARK);
    }
    it.bar(at(0.0, 0.38, -0.6), at(0.0, 0.38, -1.35), 0.035, 8, IRON);
    it.bar(at(0.0, 0.0, -1.1), at(0.0, 0.45, -1.1), 0.025, 8, STEEL);
    for (x, z) in corners(0.75, 0.62) {
        it.bar(
            at(x * 0.6, 0.38, z + 0.1),
            at(x, 0.38, z + 0.1),
            0.025,
            7,
            IRON,
        );
        it.bar(at(x, 0.0, z + 0.1), at(x, 0.45, z + 0.1), 0.02, 7, STEEL);
        it.bevelled(at(x, 0.01, z + 0.1), at(0.14, 0.02, 0.14), 0.004, STEEL);
    }
    it.bevelled(at(0.0, 1.7, -0.45), at(0.13, 2.6, 0.13), 0.01, STEEL);
    it.bevelled(at(0.0, 3.7, -0.45), at(0.09, 2.6, 0.09), 0.008, STEEL);
    it.bevelled(at(0.0, 5.0, -0.45), at(1.4, 0.08, 0.08), 0.01, IRON);
    for (x, _, _) in each(4, 1) {
        turned(it, at(x * 0.38, 4.86, -0.52), (Vec3::X, -0.45), |it| {
            it.bevelled(Vec3::ZERO, at(0.33, 0.24, 0.12), 0.015, IRON);
            it.block(at(0.0, 0.0, -0.0615), at(0.29, 0.2, 0.006), GLOW);
        });
    }
}

/// A great bag of gravel.
pub(crate) fn gravel_bag(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.4, 0.0), at(0.95, 0.8, 0.95), 0.08, LINEN);
    label(it, (0.0, 0.42), -0.4765, (0.4, 0.22), color);
    for (x, z) in corners(0.36, 0.36) {
        it.pipe(
            &[
                at(x * 1.24, 0.6, z),
                at(x * 1.15, 0.98, z * 0.9),
                at(x, 1.0, z * 0.6),
                at(x * 1.24, 0.6, z * 0.4),
            ],
            0.014,
            5,
            color,
        );
    }
    orb(it, at(0.0, 0.79, 0.0), at(0.84, 0.24, 0.84), 16, CONCRETE);
    for (sin, cos, number) in turns(16) {
        let out = 0.12 + 0.05 * f32::from(number * 5 % 5) + 0.013 * f32::from(number);
        orb(
            it,
            at(sin * out, 0.905 - out * out * 0.42, cos * out),
            at(0.08, 0.05, 0.065),
            6,
            shade(CONCRETE, 0.6 + 0.14 * f32::from(number % 5)),
        );
    }
}

/// Bricks laid on a pallet, some gone.
pub(crate) fn brick_stack(it: &mut Solid, color: Color) {
    for (_, z, _) in each(1, 3) {
        it.block(at(0.0, 0.05, z * 0.36), at(0.95, 0.08, 0.09), WOOD);
    }
    for (x, _, _) in each(6, 1) {
        it.block(at(x * 0.165, 0.1, 0.0), at(0.12, 0.02, 0.82), WOOD);
    }
    for (x, _, _) in each(6, 1) {
        it.block(at(x * 0.165, 0.005, 0.0), at(0.12, 0.01, 0.82), WOOD);
    }
    let brick = [0.4, 0.12, 0.06, 1.0];
    for layer in 0..7_u8 {
        let y = 0.146 + 0.071 * f32::from(layer);
        for (x, z, number) in each(4, 4) {
            if layer == 6 && number % 4 < 2 + number / 8 {
                continue;
            }
            let tone = shade(brick, 0.75 + 0.12 * f32::from((number * 3 + layer * 5) % 5));
            it.block(at(x * 0.222, y, z * 0.196), at(0.215, 0.066, 0.188), tone);
        }
    }
    for x in [-0.2, 0.25] {
        it.block(at(x, 0.36, 0.0), at(0.03, 0.51, 0.79), color);
    }
    label(it, (0.05, 0.3), -0.4, (0.2, 0.14), BRASS);
    it.block(at(0.05, 0.3, -0.3925), at(0.18, 0.12, 0.012), PANE);
}
