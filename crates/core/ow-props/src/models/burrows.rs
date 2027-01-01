//! Where animals live.

use super::bits::{
    CRUST, DARK, RED, WALNUT, YELLOW, corners, cube, drum, each, gable, knob, orb, rod, settle,
    slab, stone, turned, turns, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// Two bee hives.
pub(crate) fn bee_hives(it: &mut Solid, color: Color) {
    for (x, boxes, tone) in [(-0.36, 3_u8, color), (0.36, 2, [0.4, 0.55, 0.6, 1.0])] {
        for (sx, z) in corners(0.18, 0.18) {
            slab(it, at(x + sx, 0.1, z), at(0.06, 0.2, 0.06), WOOD);
        }
        slab(it, at(x, 0.22, -0.03), at(0.5, 0.04, 0.58), WOOD);
        for level in 0..boxes {
            let y = 0.36 + 0.245 * f32::from(level);
            slab(
                it,
                at(x, y, 0.0),
                at(0.46, 0.235, 0.46),
                shade(tone, 1.0 - 0.07 * f32::from(level)),
            );
            it.block(at(x, y + 0.04, -0.232), at(0.12, 0.03, 0.01), DARK);
        }
        it.block(at(x, 0.26, -0.232), at(0.3, 0.02, 0.01), DARK);
        slab(
            it,
            at(x, 0.27 + 0.245 * f32::from(boxes), 0.0),
            at(0.5, 0.07, 0.5),
            STEEL,
        );
    }
    for (x, y, z) in [
        (-0.3, 0.35, -0.36),
        (-0.45, 0.5, -0.33),
        (0.3, 0.38, -0.38),
        (0.44, 0.3, -0.33),
    ] {
        orb(it, at(x, y, z), at(0.012, 0.012, 0.02), 5, YELLOW);
    }
    settle(it);
}

/// A nest with blue eggs.
pub(crate) fn bird_nest(it: &mut Solid, color: Color) {
    for turn in 0..11_u8 {
        let lift = 0.02 + 0.006 * f32::from(turn);
        let (sin, cos) = (f32::from(turn) * 1.1).sin_cos();
        it.hoop(
            &round(
                at(sin * 0.006, lift, cos * 0.006),
                at(sin * 0.15, 1.0, cos * 0.15),
                (0.07 + 0.002 * f32::from(turn), 0.068),
                14,
            ),
            0.008,
            4,
            shade(color, 0.7 + 0.13 * f32::from(turn % 5)),
        );
    }
    upright(
        it,
        Vec3::ZERO,
        &[(0.006, 0.05), (0.03, 0.065)],
        12,
        shade(color, 0.6),
    );
    for (x, z) in [(-0.022, 0.01), (0.02, 0.018), (0.0, -0.024)] {
        orb(
            it,
            at(x, 0.045, z),
            at(0.032, 0.03, 0.04),
            9,
            [0.2, 0.55, 0.6, 1.0],
        );
    }
    settle(it);
}

/// A house for doves on a post.
pub(crate) fn dove_house(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 1.0, 0.0), at(0.12, 2.0, 0.12), WOOD);
    drum(it, at(0.0, 1.98, 0.0), (0.52, 0.05), WOOD);
    for level in 0..2_u8 {
        let y = 2.03 + 0.42 * f32::from(level);
        upright(it, at(0.0, y, 0.0), &[(0.0, 0.34), (0.38, 0.34)], 8, color);
        drum(it, at(0.0, y + 0.37, 0.0), (0.46, 0.04), WOOD);
        for (sin, cos, _) in turns(8) {
            let way = at((sin + cos) * 0.0 + sin, 0.0, cos);
            it.turned(
                (way * 0.3 + at(0.0, y + 0.15, 0.0), way),
                &[(0.0, 0.07), (0.05, 0.07)],
                9,
                DARK,
            );
        }
    }
    upright(
        it,
        at(0.0, 2.85, 0.0),
        &[(0.0, 0.52), (0.04, 0.52), (0.5, 0.03), (0.56, 0.02)],
        8,
        [0.3, 0.12, 0.08, 1.0],
    );
    orb(it, at(0.0, 3.43, 0.0), cube(0.07), 7, color);
    for (x, z) in [(0.4, -0.2), (-0.42, 0.1)] {
        orb(it, at(x, 2.1, z), at(0.1, 0.1, 0.2), 8, WHITE);
        orb(it, at(x, 2.17, z - 0.09), cube(0.065), 7, WHITE);
    }
    settle(it);
}

/// A table to feed birds.
pub(crate) fn bird_feeder(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 1.35, 0.0), 0.03, color);
    for (sin, cos, _) in turns(3) {
        rod(
            it,
            at(sin * 0.3, 0.0, cos * 0.3),
            at(0.0, 0.3, 0.0),
            0.018,
            color,
        );
    }
    slab(it, at(0.0, 1.36, 0.0), at(0.5, 0.03, 0.4), WOOD);
    for z in [-0.195, 0.195] {
        it.block(at(0.0, 1.39, z), at(0.5, 0.04, 0.015), color);
    }
    for (x, z) in corners(0.22, 0.16) {
        rod(it, at(x, 1.37, z), at(x, 1.66, z), 0.011, color);
    }
    gable(it, at(0.0, 1.66, 0.0), (0.6, 0.18, 0.5), color);
    upright(
        it,
        at(0.0, 1.38, 0.0),
        &[(0.0, 0.12), (0.03, 0.06), (0.04, 0.01)],
        11,
        [0.5, 0.35, 0.12, 1.0],
    );
    settle(it);
}

/// A dog's house.
pub(crate) fn dog_house(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.04, 0.0), at(0.84, 0.08, 1.04), WOOD);
    for (_, y, number) in each(1, 5) {
        let y = 0.38 + y * 0.125;
        for x in [-0.39, 0.39] {
            it.block(
                at(x, y, 0.0),
                at(0.03, 0.12, 0.98),
                shade(color, 1.0 - 0.05 * f32::from(number % 2)),
            );
        }
        it.block(at(0.0, y, 0.48), at(0.78, 0.12, 0.03), color);
        for x in [-0.3, 0.3] {
            it.block(at(x, y, -0.48), at(0.2, 0.12, 0.03), color);
        }
    }
    it.block(at(0.0, 0.64, -0.48), at(0.42, 0.13, 0.03), color);
    it.turned(
        (at(0.0, 0.46, -0.465), -Vec3::Z),
        &[(0.0, 0.2), (0.001, 0.2)],
        16,
        DARK,
    );
    for z in [-0.48, 0.48] {
        it.plate(
            at(0.0, 0.7, z),
            &[(-0.4, 0.0), (0.4, 0.0), (0.0, 0.3)],
            0.03,
            (color, color),
        );
    }
    slab(it, at(0.0, 0.78, -0.5), at(0.34, 0.1, 0.02), WHITE);
    for x in [-0.08, 0.0, 0.08] {
        it.block(at(x, 0.78, -0.512), at(0.04, 0.05, 0.004), DARK);
    }
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 0.235, 0.86, 0.0),
            (Vec3::Z, -side * 0.65),
            |it| slab(it, Vec3::ZERO, at(0.66, 0.035, 1.14), IRON),
        );
    }
    upright(
        it,
        at(0.55, 0.0, -0.4),
        &[(0.0, 0.13), (0.08, 0.1), (0.08, 0.085), (0.03, 0.08)],
        14,
        STEEL,
    );
    settle(it);
}

/// A house for hens with a run.
pub(crate) fn hen_house(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.5, 0.4) {
        slab(it, at(x + 0.4, 0.45, z), at(0.07, 0.9, 0.07), WOOD);
    }
    slab(it, at(0.4, 0.82, 0.0), at(1.05, 0.72, 0.85), color);
    gable(it, at(0.4, 1.18, 0.0), (1.2, 0.36, 1.05), IRON);
    it.block(at(0.4, 0.86, -0.43), at(0.3, 0.3, 0.012), DARK);
    for x in [0.2, 0.6] {
        it.block(at(x, 0.86, -0.437), at(0.08, 0.32, 0.01), WHITE);
    }
    turned(it, at(-0.3, 0.26, 0.0), (Vec3::Z, 0.72), |it| {
        it.block(Vec3::ZERO, at(0.72, 0.025, 0.26), WOOD);
        for (x, _, _) in each(6, 1) {
            it.block(at(x * 0.11, 0.02, 0.0), at(0.02, 0.015, 0.26), WALNUT);
        }
    });
    it.block(at(-0.13, 0.72, 0.0), at(0.012, 0.4, 0.28), DARK);
    for z in [-0.42, 0.42] {
        for y in [0.04, 0.44] {
            slab(it, at(-0.1, y, z), at(2.0, 0.04, 0.04), WOOD);
        }
        for (x, _, _) in each(19, 1) {
            it.bar(
                at(-0.1 + x * 0.105, 0.04, z),
                at(-0.1 + x * 0.105, 0.44, z),
                0.004,
                3,
                STEEL,
            );
        }
    }
    for (_, z, _) in each(1, 8) {
        it.bar(
            at(-1.09, 0.04, z * 0.11),
            at(-1.09, 0.44, z * 0.11),
            0.004,
            3,
            STEEL,
        );
    }
    orb(
        it,
        at(-0.75, 0.16, 0.05),
        at(0.3, 0.2, 0.18),
        10,
        [0.6, 0.3, 0.12, 1.0],
    );
    orb(
        it,
        at(-0.9, 0.3, 0.05),
        at(0.1, 0.13, 0.09),
        8,
        [0.6, 0.3, 0.12, 1.0],
    );
    orb(it, at(-0.9, 0.38, 0.05), at(0.08, 0.05, 0.02), 6, RED);
    settle(it);
}

/// A rabbit hutch.
pub(crate) fn rabbit_hutch(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.58, 0.24) {
        slab(it, at(x, 0.45, z), at(0.06, 0.9, 0.06), color);
    }
    it.block(at(0.0, 0.42, 0.0), at(1.2, 0.03, 0.5), color);
    it.block(at(0.0, 0.66, 0.24), at(1.2, 0.48, 0.02), color);
    for x in [-0.59, 0.0, 0.59] {
        it.block(at(x, 0.66, 0.0), at(0.02, 0.48, 0.48), color);
    }
    slab(
        it,
        at(0.3, 0.66, -0.25),
        at(0.56, 0.44, 0.025),
        shade(color, 1.3),
    );
    knob(it, (0.08, 0.66), -0.262, 0.02, IRON);
    for (x, _, _) in each(12, 1) {
        it.bar(
            at(-0.3 + x * 0.048, 0.44, -0.25),
            at(-0.3 + x * 0.048, 0.89, -0.25),
            0.004,
            3,
            STEEL,
        );
    }
    for (_, y, _) in each(1, 8) {
        it.bar(
            at(-0.58, 0.66 + y * 0.055, -0.25),
            at(-0.02, 0.66 + y * 0.055, -0.25),
            0.004,
            3,
            STEEL,
        );
    }
    turned(it, at(0.0, 0.95, -0.02), (Vec3::X, -0.14), |it| {
        slab(it, Vec3::ZERO, at(1.34, 0.04, 0.68), IRON)
    });
    orb(
        it,
        at(-0.34, 0.51, 0.02),
        at(0.28, 0.17, 0.16),
        10,
        [0.6, 0.5, 0.4, 1.0],
    );
    orb(
        it,
        at(-0.47, 0.58, -0.02),
        at(0.11, 0.1, 0.1),
        8,
        [0.6, 0.5, 0.4, 1.0],
    );
    for z in [-0.045, 0.005] {
        orb(
            it,
            at(-0.44, 0.68, z),
            at(0.03, 0.14, 0.04),
            7,
            [0.6, 0.5, 0.4, 1.0],
        );
    }
    settle(it);
}

/// A house for ducks on a float.
pub(crate) fn duck_house(it: &mut Solid, color: Color) {
    for z in [-0.35, 0.0, 0.35] {
        it.turned(
            (at(-0.6, 0.09, z), Vec3::X),
            &[(0.0, 0.09), (1.2, 0.09)],
            11,
            WALNUT,
        );
    }
    for (x, _, _) in each(8, 1) {
        slab(it, at(x * 0.15, 0.195, 0.0), at(0.135, 0.03, 0.95), WOOD);
    }
    slab(it, at(0.1, 0.43, 0.05), at(0.6, 0.44, 0.55), color);
    gable(it, at(0.1, 0.65, 0.05), (0.74, 0.26, 0.72), CRUST);
    it.turned(
        (at(0.1, 0.4, -0.22), -Vec3::Z),
        &[(0.0, 0.12), (0.01, 0.12)],
        14,
        DARK,
    );
    orb(
        it,
        at(-0.42, 0.29, -0.18),
        at(0.17, 0.15, 0.28),
        10,
        [0.35, 0.3, 0.26, 1.0],
    );
    orb(
        it,
        at(-0.42, 0.42, -0.3),
        cube(0.1),
        8,
        [0.02, 0.2, 0.1, 1.0],
    );
    orb(it, at(-0.42, 0.405, -0.37), at(0.05, 0.02, 0.07), 6, YELLOW);
    settle(it);
}

/// An ant hill.
pub(crate) fn ant_hill(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.3),
            (0.05, 0.24),
            (0.13, 0.13),
            (0.19, 0.06),
            (0.19, 0.03),
            (0.15, 0.02),
        ],
        16,
        color,
    );
    for (sin, cos, number) in turns(14) {
        let out = 0.27 - 0.03 * f32::from(number % 5);
        stone(
            it,
            at(sin * out, 0.035 + 0.03 * f32::from(number % 5), cos * out),
            cube(0.035),
            number,
            shade(color, 1.4),
        );
        let out = 0.16 + 0.014 * f32::from(number);
        orb(
            it,
            at(cos * out, 0.17 - out * 0.45 + 0.012, sin * out),
            at(0.008, 0.008, 0.018),
            4,
            DARK,
        );
    }
    settle(it);
}
