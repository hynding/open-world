//! What homes with babies and pets have.

use super::bits::{
    BLUE, COCOA, CREAM, CRUST, DARK, GREEN, LEAF, ORANGE, RED, YELLOW, cube, each, gay, orb,
    settle, turns, two_sided, upright,
};
use super::fits::{boxes, cans, orbs, rings, rods};
use super::parts::{PINK, VIOLET, star, words};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A small bath on a stand.
pub(crate) fn baby_bath(it: &mut Solid, color: Color) {
    rods(
        it,
        0.014,
        WHITE,
        &[
            [-0.3, 0.0, -0.22, 0.3, 0.78, -0.22],
            [0.3, 0.0, -0.22, -0.3, 0.78, -0.22],
            [-0.3, 0.0, 0.22, 0.3, 0.78, 0.22],
            [0.3, 0.0, 0.22, -0.3, 0.78, 0.22],
        ],
    );
    rods(
        it,
        0.014,
        WHITE,
        &[
            [0.3, 0.78, -0.22, 0.3, 0.78, 0.22],
            [-0.3, 0.78, -0.22, -0.3, 0.78, 0.22],
            [0.28, 0.03, -0.22, 0.28, 0.03, 0.22],
            [-0.28, 0.03, -0.22, -0.28, 0.03, 0.22],
        ],
    );
    it.bevelled(at(0.0, 0.74, 0.0), at(0.8, 0.07, 0.46), 0.03, color);
    boxes(
        it,
        color,
        &[
            [0.0, 0.74, 0.23, 0.84, 0.17, 0.04],
            [0.0, 0.74, -0.23, 0.84, 0.17, 0.04],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.41, 0.74, 0.0, 0.04, 0.17, 0.48],
            [-0.41, 0.74, 0.0, 0.04, 0.17, 0.48],
        ],
    );
    boxes(it, shade(BLUE, 4.0), &[[0.0, 0.83, 0.0, 0.78, 0.03, 0.42]]);
    orbs(
        it,
        YELLOW,
        &[
            [0.15, 0.89, 0.05, 0.1, 0.07, 0.07],
            [0.1, 0.93, 0.05, 0.05, 0.05, 0.05],
        ],
    );
    orbs(it, ORANGE, &[[0.07, 0.93, 0.05, 0.03, 0.015, 0.025]]);
    orbs(
        it,
        WHITE,
        &[
            [-0.2, 0.87, -0.08, 0.14, 0.07, 0.12],
            [-0.1, 0.87, 0.06, 0.12, 0.06, 0.1],
        ],
    );
    settle(it);
}

/// A soft seat a baby can bounce in.
pub(crate) fn baby_bouncer(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(-0.22, 0.02, -0.3),
            at(-0.2, 0.01, 0.1),
            at(-0.18, 0.02, 0.3),
            at(0.0, 0.02, 0.36),
            at(0.18, 0.02, 0.3),
            at(0.2, 0.01, 0.1),
            at(0.22, 0.02, -0.3),
        ],
        0.012,
        6,
        STEEL,
    );
    rods(
        it,
        0.012,
        STEEL,
        &[
            [-0.22, 0.02, -0.3, -0.2, 0.5, 0.36],
            [0.22, 0.02, -0.3, 0.2, 0.5, 0.36],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.2, 0.5, 0.36),
            at(0.2, 0.5, 0.36),
            at(0.2, 0.12, -0.02),
            at(-0.2, 0.12, -0.02),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.2, 0.12, -0.02),
            at(0.2, 0.12, -0.02),
            at(0.2, 0.16, -0.32),
            at(-0.2, 0.16, -0.32),
        ],
        shade(color, 0.9),
    );
    it.bevelled(at(0.0, 0.44, 0.27), at(0.26, 0.15, 0.06), 0.025, WHITE);
    it.pipe(
        &[
            at(-0.2, 0.3, 0.15),
            at(-0.18, 0.52, 0.0),
            at(0.0, 0.6, -0.05),
            at(0.18, 0.52, 0.0),
            at(0.2, 0.3, 0.15),
        ],
        0.01,
        6,
        WHITE,
    );
    for (x, tone) in [(-0.1_f32, RED), (0.0, YELLOW), (0.1, shade(BLUE, 2.0))] {
        rods(it, 0.003, DARK, &[[x, 0.58, -0.045, x, 0.5, -0.045]]);
        orbs(it, tone, &[[x, 0.48, -0.045, 0.06, 0.06, 0.06]]);
    }
}

/// A mat with toys over it for a baby.
pub(crate) fn baby_play_arch(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.0, 0.0, 0.5, 0.02]]);
    for (sin, cos, number) in turns(8) {
        orbs(
            it,
            gay(number),
            &[[sin * 0.4, 0.025, cos * 0.4, 0.14, 0.02, 0.14]],
        );
    }
    it.pipe(
        &[
            at(-0.36, 0.02, -0.36),
            at(-0.2, 0.46, -0.2),
            at(0.0, 0.56, 0.0),
            at(0.2, 0.46, 0.2),
            at(0.36, 0.02, 0.36),
        ],
        0.014,
        6,
        WHITE,
    );
    it.pipe(
        &[
            at(0.36, 0.02, -0.36),
            at(0.2, 0.46, -0.2),
            at(0.0, 0.58, 0.0),
            at(-0.2, 0.46, 0.2),
            at(-0.36, 0.02, 0.36),
        ],
        0.014,
        6,
        YELLOW,
    );
    for (x, z, tone) in [
        (-0.2_f32, -0.2_f32, RED),
        (0.2, 0.2, shade(BLUE, 2.0)),
        (0.2, -0.2, shade(GREEN, 2.0)),
        (-0.2, 0.2, ORANGE),
        (0.0, 0.0, shade(PINK, 1.4)),
    ] {
        rods(it, 0.003, DARK, &[[x, 0.46, z, x, 0.3, z]]);
        orbs(it, tone, &[[x, 0.27, z, 0.08, 0.08, 0.08]]);
        orbs(it, WHITE, &[[x, 0.32, z, 0.05, 0.05, 0.05]]);
    }
}

/// A low table with a wooden railway.
pub(crate) fn train_table(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.55, 0.0, 0.35, 0.06, 0.4, 0.06],
            [-0.55, 0.0, 0.35, 0.06, 0.4, 0.06],
            [0.55, 0.0, -0.35, 0.06, 0.4, 0.06],
            [-0.55, 0.0, -0.35, 0.06, 0.4, 0.06],
        ],
    );
    boxes(it, color, &[[0.0, 0.4, 0.0, 1.3, 0.05, 0.9]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.45, 0.43, 1.3, 0.06, 0.04],
            [0.0, 0.45, -0.43, 1.3, 0.06, 0.04],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.63, 0.45, 0.0, 0.04, 0.06, 0.9],
            [-0.63, 0.45, 0.0, 0.04, 0.06, 0.9],
        ],
    );
    boxes(
        it,
        shade(GREEN, 1.3),
        &[[0.0, 0.45, 0.0, 1.24, 0.005, 0.84]],
    );
    for (from, to, x) in [(0.0_f32, 1.0_f32, 0.0_f32)] {
        for step in 0..20_u8 {
            let angle = |s: u8| (from + to * f32::from(s) / 20.0) * std::f32::consts::TAU;
            let place = |s: u8| at(x + angle(s).cos() * 0.46, 0.463, angle(s).sin() * 0.28);
            it.bar(place(step), place(step + 1), 0.022, 4, shade(WOOD, 1.3));
        }
    }
    boxes(
        it,
        shade(BLUE, 2.0),
        &[[0.05, 0.456, 0.05, 0.3, 0.003, 0.2]],
    );
    boxes(it, RED, &[[0.0, 0.455, 0.0, 0.1, 0.14, 0.1]]);
    for (x, z, tone) in [
        (-0.15_f32, -0.27_f32, RED),
        (-0.02, -0.285, shade(BLUE, 1.5)),
        (0.11, -0.275, YELLOW),
    ] {
        boxes(it, tone, &[[x, 0.485, z, 0.1, 0.05, 0.045]]);
        orbs(
            it,
            DARK,
            &[
                [x - 0.03, 0.485, z - 0.024, 0.03, 0.03, 0.012],
                [x + 0.03, 0.485, z - 0.024, 0.03, 0.03, 0.012],
            ],
        );
    }
    cans(it, RED, &[[-0.17, 0.535, -0.27, 0.014, 0.03]]);
    for (x, z) in [(-0.3_f32, 0.05_f32), (0.35, -0.05), (-0.25, -0.08)] {
        upright(
            it,
            at(x, 0.455, z),
            &[(0.0, 0.05), (0.14, 0.0)],
            8,
            shade(LEAF, 1.6),
        );
    }
}

/// A small stage for puppets.
pub(crate) fn puppet_theatre(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.0, 0.75, 0.04]]);
    boxes(
        it,
        color,
        &[
            [0.47, 0.75, 0.0, 0.08, 0.8, 0.04],
            [-0.47, 0.75, 0.0, 0.08, 0.8, 0.04],
        ],
    );
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.5, 0.0, 0.2, 0.03, 1.5, 0.4],
            [-0.5, 0.0, 0.2, 0.03, 1.5, 0.4],
        ],
    );
    boxes(it, shade(YELLOW, 0.9), &[[0.0, 1.5, 0.0, 1.02, 0.22, 0.05]]);
    words(it, at(0.0, 1.61, -0.03), 0.13, "SHOW", DARK);
    boxes(it, YELLOW, &[[0.0, 0.74, -0.08, 0.94, 0.03, 0.16]]);
    for fold in 0..4_u8 {
        cans(
            it,
            shade(VIOLET, 1.5),
            &[
                [0.41 - f32::from(fold) * 0.05, 0.77, 0.05, 0.028, 0.73],
                [-(0.41 - f32::from(fold) * 0.05), 0.77, 0.05, 0.028, 0.73],
            ],
        );
    }
    for (x, tone, hair) in [
        (-0.14_f32, shade(BLUE, 1.6), YELLOW),
        (0.14, shade(GREEN, 1.6), COCOA),
    ] {
        upright(
            it,
            at(x, 0.77, 0.0),
            &[(0.0, 0.07), (0.15, 0.06), (0.2, 0.03)],
            10,
            tone,
        );
        orbs(
            it,
            [0.62, 0.38, 0.26, 1.0],
            &[[x, 1.03, 0.0, 0.13, 0.14, 0.13]],
        );
        orbs(it, hair, &[[x, 1.08, 0.02, 0.14, 0.1, 0.13]]);
        orbs(
            it,
            DARK,
            &[
                [x - 0.03, 1.04, -0.06, 0.018, 0.018, 0.018],
                [x + 0.03, 1.04, -0.06, 0.018, 0.018, 0.018],
            ],
        );
        rods(
            it,
            0.022,
            tone,
            &[
                [x - 0.05, 0.92, 0.0, x - 0.11, 0.97, -0.03],
                [x + 0.05, 0.92, 0.0, x + 0.11, 0.97, -0.03],
            ],
        );
    }
    star(it, at(0.0, 0.4, -0.03), 0.14, YELLOW);
}

/// A soft ring filled with balls.
pub(crate) fn ball_pit(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.62),
            (0.3, 0.62),
            (0.32, 0.6),
            (0.32, 0.5),
            (0.05, 0.48),
        ],
        18,
        color,
    );
    upright(
        it,
        at(0.0, 0.22, 0.0),
        &[(0.0, 0.48), (0.01, 0.48)],
        18,
        BLUE,
    );
    for ring in 0..4_u8 {
        let count = 1 + ring * 6;
        for (sin, cos, number) in turns(count) {
            let far = f32::from(ring) * 0.125;
            orb(
                it,
                at(sin * far, 0.27 + f32::from(number % 3) * 0.02, cos * far),
                cube(0.11),
                6,
                gay(number + ring),
            );
        }
    }
    orb(it, at(0.75, 0.055, -0.25), cube(0.11), 6, RED);
    orb(it, at(-0.6, 0.055, -0.45), cube(0.11), 6, YELLOW);
}

/// Two bowls for a dog on a mat.
pub(crate) fn pet_bowls(it: &mut Solid, color: Color) {
    boxes(it, BLUE, &[[0.0, 0.0, 0.0, 0.62, 0.012, 0.36]]);
    for x in [-0.15_f32, 0.15] {
        upright(
            it,
            at(x, 0.012, 0.0),
            &[(0.0, 0.13), (0.07, 0.11), (0.07, 0.095), (0.03, 0.08)],
            16,
            color,
        );
        if x > 0.0 {
            cans(it, shade(BLUE, 3.5), &[[x, 0.04, 0.0, 0.092, 0.012]]);
        } else {
            for (a, b, number) in each(5, 5) {
                if number % 2 == 0 && number % 24 != 0 {
                    orbs(
                        it,
                        shade(CRUST, 0.6),
                        &[[a * 0.03 + x, 0.065, b * 0.03, 0.03, 0.025, 0.03]],
                    );
                }
            }
        }
    }
}

/// A cage with a wheel for a hamster.
pub(crate) fn hamster_cage(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.6, 0.12, 0.36]]);
    boxes(it, shade(CREAM, 0.8), &[[0.0, 0.12, 0.0, 0.56, 0.02, 0.32]]);
    for (x, _, _) in each(15, 1) {
        rods(
            it,
            0.003,
            WHITE,
            &[
                [x * 0.04, 0.12, 0.17, x * 0.04, 0.42, 0.17],
                [x * 0.04, 0.12, -0.17, x * 0.04, 0.42, -0.17],
            ],
        );
    }
    for (_, z, _) in each(1, 8) {
        rods(
            it,
            0.003,
            WHITE,
            &[
                [0.285, 0.12, z * 0.046, 0.285, 0.42, z * 0.046],
                [-0.285, 0.12, z * 0.046, -0.285, 0.42, z * 0.046],
            ],
        );
    }
    boxes(it, color, &[[0.0, 0.42, 0.0, 0.6, 0.02, 0.36]]);
    it.pipe(
        &[
            at(-0.08, 0.44, 0.0),
            at(-0.06, 0.48, 0.0),
            at(0.06, 0.48, 0.0),
            at(0.08, 0.44, 0.0),
        ],
        0.008,
        6,
        STEEL,
    );
    rings(
        it,
        Vec3::X,
        (0.09, 0.008),
        YELLOW,
        &[[-0.02, 0.26, 0.02], [0.02, 0.26, 0.02]],
    );
    rods(
        it,
        0.004,
        YELLOW,
        &[
            [-0.03, 0.17, 0.02, 0.03, 0.17, 0.02],
            [-0.03, 0.35, 0.02, 0.03, 0.35, 0.02],
            [-0.03, 0.26, -0.07, 0.03, 0.26, -0.07],
            [-0.03, 0.26, 0.11, 0.03, 0.26, 0.11],
        ],
    );
    orbs(
        it,
        shade(CRUST, 1.3),
        &[
            [0.1, 0.175, 0.02, 0.12, 0.08, 0.08],
            [0.17, 0.185, 0.02, 0.06, 0.06, 0.06],
        ],
    );
    orbs(it, DARK, &[[0.2, 0.19, 0.0, 0.012, 0.012, 0.012]]);
    boxes(
        it,
        shade(GREEN, 1.5),
        &[[-0.2, 0.14, 0.05, 0.13, 0.1, 0.12]],
    );
}

/// A covered box for a cat.
pub(crate) fn cat_litter_box(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.5, 0.16, 0.6]]);
    it.bevelled(
        at(0.0, 0.3, 0.02),
        at(0.48, 0.3, 0.56),
        0.07,
        shade(color, 1.35),
    );
    it.turned(
        (at(0.0, 0.28, -0.255), -Vec3::Z),
        &[(0.0, 0.13), (0.015, 0.13)],
        16,
        DARK,
    );
    boxes(
        it,
        shade(CREAM, 0.7),
        &[[0.0, 0.16, -0.28, 0.24, 0.02, 0.05]],
    );
    it.pipe(
        &[
            at(-0.08, 0.44, 0.0),
            at(-0.07, 0.49, 0.0),
            at(0.07, 0.49, 0.0),
            at(0.08, 0.44, 0.0),
        ],
        0.012,
        6,
        shade(color, 0.8),
    );
    boxes(it, shade(BLUE, 1.5), &[[0.32, 0.0, 0.1, 0.08, 0.04, 0.1]]);
    rods(
        it,
        0.012,
        shade(BLUE, 1.5),
        &[[0.32, 0.03, 0.12, 0.3, 0.3, 0.24]],
    );
    for (x, z, number) in each(4, 2) {
        orbs(
            it,
            shade(CREAM, 0.7),
            &[[
                x * 0.07,
                0.01,
                -0.38 + z * 0.06 + f32::from(number % 2) * 0.02,
                0.03,
                0.02,
                0.03,
            ]],
        );
    }
}

/// A wire crate with a cushion for a dog.
pub(crate) fn dog_crate(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.7, 0.03, 1.0]]);
    it.bevelled(at(0.0, 0.08, 0.0), at(0.62, 0.1, 0.9), 0.04, RED);
    for (x, _, _) in each(8, 1) {
        rods(
            it,
            0.005,
            color,
            &[
                [x * 0.097, 0.03, 0.5, x * 0.097, 0.72, 0.5],
                [x * 0.097, 0.03, -0.5, x * 0.097, 0.72, -0.5],
            ],
        );
    }
    for (_, z, _) in each(1, 10) {
        rods(
            it,
            0.005,
            color,
            &[
                [0.34, 0.03, z * 0.11, 0.34, 0.72, z * 0.11],
                [-0.34, 0.03, z * 0.11, -0.34, 0.72, z * 0.11],
            ],
        );
        rods(
            it,
            0.005,
            color,
            &[[-0.34, 0.72, z * 0.11, 0.34, 0.72, z * 0.11]],
        );
    }
    for y in [0.26_f32, 0.49, 0.72] {
        rods(
            it,
            0.006,
            color,
            &[
                [-0.34, y, 0.5, 0.34, y, 0.5],
                [-0.34, y, -0.5, 0.34, y, -0.5],
            ],
        );
        rods(
            it,
            0.006,
            color,
            &[
                [0.34, y, -0.5, 0.34, y, 0.5],
                [-0.34, y, -0.5, -0.34, y, 0.5],
            ],
        );
    }
    boxes(it, STEEL, &[[0.2, 0.36, -0.51, 0.03, 0.06, 0.02]]);
    orbs(it, CREAM, &[[0.0, 0.16, 0.2, 0.22, 0.06, 0.06]]);
}
