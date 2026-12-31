//! More tools, and what stands in back gardens. Each stands on what is under it at zero, its
//! front away from the hand.

use super::bits::{
    BRASS, CREAM, DARK, EARTH, LEAF, LINEN, RED, WALNUT, YELLOW, corners, cube, cushion, each, gay,
    knob, label, legs, orb, patch, posts, pull, turned, turns, upright, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe};
use crate::glow::FIRE;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::PI;

/// Grey stone.
const STONE: Color = [0.42, 0.4, 0.37, 1.0];

/// Pliers, lying open.
pub(crate) fn pliers(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        let y = 0.011 + side * 0.003;
        it.pipe(
            &[
                at(side * 0.004, y, -0.01),
                at(side * 0.028, y, 0.03),
                at(side * 0.034, y, 0.07),
                at(side * 0.022, y, 0.12),
            ],
            0.0075,
            7,
            color,
        );
        turned(
            it,
            at(-side * 0.009, 0.011, -0.042),
            (Vec3::Y, side * 0.2),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.012, 0.012, 0.06), 0.003, STEEL);
            },
        );
    }
    it.turned(
        (at(0.0, 0.003, -0.01), Vec3::Y),
        &[(0.0, 0.015), (0.016, 0.015)],
        14,
        STEEL,
    );
    it.turned(
        (at(0.0, 0.019, -0.01), Vec3::Y),
        &[(0.0, 0.007), (0.002, 0.006)],
        10,
        IRON,
    );
}

pub(crate) fn tape_measure(it: &mut Solid, color: Color) {
    let side = [
        (-0.034, 0.0),
        (0.034, 0.0),
        (0.036, 0.03),
        (0.02, 0.066),
        (-0.02, 0.07),
        (-0.036, 0.05),
    ];
    turned(it, Vec3::ZERO, (Vec3::Y, PI * 0.5), |it| {
        it.plate(Vec3::ZERO, &side, 0.032, (color, color));
        for z in [-1.0_f32, 1.0] {
            it.turned(
                (at(0.0, 0.036, z * 0.016), Vec3::Z * z),
                &[(0.0, 0.024), (0.004, 0.022)],
                18,
                DARK,
            );
            it.turned(
                (at(0.0, 0.036, z * 0.02), Vec3::Z * z),
                &[(0.0, 0.014), (0.002, 0.013)],
                14,
                WHITE,
            );
        }
    });
    it.block(at(0.0, 0.006, -0.085), at(0.02, 0.002, 0.11), YELLOW);
    for (_, z, _) in each(1, 9) {
        patch(it, (0.0, -0.085 + z * 0.011), 0.0085, (0.014, 0.002), DARK);
    }
    it.block(at(0.0, 0.005, -0.14), at(0.02, 0.01, 0.002), STEEL);
}

pub(crate) fn spirit_level(it: &mut Solid, color: Color) {
    for y in [0.004, 0.056] {
        it.bevelled(at(0.0, y, 0.0), at(0.6, 0.008, 0.026), 0.002, color);
    }
    for (x, wide) in [(-0.21, 0.18), (0.21, 0.18), (0.0, 0.1)] {
        it.block(at(x, 0.03, 0.0), at(wide, 0.046, 0.012), color);
    }
    let green = [0.45, 0.75, 0.1, 1.0];
    it.bar(at(-0.04, 0.05, 0.0), at(0.04, 0.05, 0.0), 0.0075, 10, green);
    for x in [-0.01, 0.01] {
        it.bar(
            at(x, 0.05, 0.0),
            at(x + 0.0015, 0.05, 0.0),
            0.0082,
            10,
            DARK,
        );
    }
    for x in [-0.08, 0.08] {
        it.bar(at(x, 0.012, -0.004), at(x, 0.048, -0.004), 0.008, 10, green);
    }
    for x in [-0.3, 0.3] {
        it.bevelled(at(x, 0.03, 0.0), at(0.012, 0.06, 0.028), 0.003, DARK);
    }
}

pub(crate) fn circular_saw(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.004, 0.0), at(0.16, 0.008, 0.3), 0.002, STEEL);
    let blade: Vec<(f32, f32)> = (0..48_u8)
        .map(|step| {
            let (sin, cos) = (f32::from(step) / 48.0 * PI * 2.0).sin_cos();
            let out = if step % 2 == 0 { 0.092 } else { 0.084 };
            (sin * out, cos * out)
        })
        .collect();
    turned(it, at(0.03, 0.1, -0.01), (Vec3::Y, PI * 0.5), |it| {
        it.plate(Vec3::ZERO, &blade, 0.003, (STEEL, STEEL));
        it.turned(
            (at(0.0, 0.0, -0.006), Vec3::Z),
            &[(0.0, 0.02), (0.012, 0.02)],
            14,
            IRON,
        );
    });
    // The guard over the upper half of the blade.
    let mut guard: Vec<(f32, f32)> = (0..=12_u8)
        .map(|step| {
            let (sin, cos) = (f32::from(step) / 12.0 * PI).sin_cos();
            (cos * 0.105, sin * 0.105)
        })
        .collect();
    guard.push((-0.105, -0.05));
    guard.push((0.105, -0.05));
    turned(it, at(0.012, 0.1, -0.01), (Vec3::Y, PI * 0.5), |it| {
        it.plate(Vec3::ZERO, &guard, 0.02, (color, color))
    });
    it.turned(
        (at(0.0, 0.12, 0.0), -Vec3::X),
        &[(0.0, 0.045), (0.09, 0.045), (0.1, 0.035)],
        16,
        DARK,
    );
    it.pipe(
        &[
            at(0.0, 0.18, -0.07),
            at(0.0, 0.225, -0.02),
            at(0.0, 0.225, 0.07),
            at(0.0, 0.13, 0.13),
            at(0.0, 0.07, 0.09),
        ],
        0.016,
        9,
        color,
    );
    it.bar(
        at(-0.01, 0.19, -0.09),
        at(-0.07, 0.21, -0.09),
        0.015,
        9,
        DARK,
    );
    it.pipe(
        &[
            at(0.0, 0.14, 0.13),
            at(-0.03, 0.08, 0.17),
            at(-0.06, 0.02, 0.14),
        ],
        0.005,
        5,
        DARK,
    );
}

pub(crate) fn sander(it: &mut Solid, color: Color) {
    it.block(
        at(0.0, 0.002, 0.0),
        at(0.1, 0.004, 0.18),
        [0.4, 0.18, 0.08, 1.0],
    );
    it.bevelled(at(0.0, 0.012, 0.0), at(0.1, 0.016, 0.18), 0.003, DARK);
    it.bevelled(at(0.0, 0.05, 0.0), at(0.09, 0.06, 0.15), 0.014, color);
    orb(it, at(0.0, 0.085, -0.03), at(0.08, 0.07, 0.1), 14, color);
    it.pipe(
        &[
            at(0.0, 0.09, -0.02),
            at(0.0, 0.118, 0.02),
            at(0.0, 0.1, 0.09),
            at(0.0, 0.05, 0.075),
        ],
        0.015,
        9,
        DARK,
    );
    label(it, (0.0, 0.05), -0.0765, (0.05, 0.02), WHITE);
    it.turned(
        (at(0.0, 0.04, 0.07), Vec3::Z),
        &[
            (0.0, 0.016),
            (0.03, 0.016),
            (0.031, 0.03),
            (0.1, 0.034),
            (0.11, 0.02),
        ],
        14,
        LINEN,
    );
}

pub(crate) fn paint_brushes(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.045),
            (0.002, 0.047),
            (0.11, 0.047),
            (0.112, 0.05),
            (0.11, 0.043),
            (0.01, 0.043),
        ],
        20,
        STEEL,
    );
    lathe(it, &[(0.03, 0.048), (0.08, 0.048)], 20, color);
    for (sin, cos, number) in turns(5) {
        let wide = 0.02 + 0.006 * f32::from(number % 3);
        turned(
            it,
            at(sin * 0.022, 0.06, cos * 0.022),
            (at(cos, 0.0, -sin), 0.16),
            |it| {
                it.bar(Vec3::ZERO, at(0.0, 0.12, 0.0), 0.005, 7, WOOD);
                it.bevelled(at(0.0, 0.13, 0.0), at(wide, 0.03, 0.012), 0.003, STEEL);
                it.bevelled(
                    at(0.0, 0.165, 0.0),
                    at(wide * 0.95, 0.045, 0.01),
                    0.003,
                    CREAM,
                );
                it.bevelled(
                    at(0.0, 0.183, 0.0),
                    at(wide, 0.018, 0.0115),
                    0.003,
                    gay(number),
                );
            },
        );
    }
}

/// Small drawers of nails and screws.
pub(crate) fn nail_drawers(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.15, 0.0), at(0.34, 0.3, 0.16), 0.004, color);
    for (x, y, number) in each(5, 5) {
        let middle = (x * 0.065, 0.15 + y * 0.056);
        let out = if number == 7 || number == 18 {
            0.03
        } else {
            0.0
        };
        it.bevelled(
            at(middle.0, middle.1, -0.08 - out * 0.5),
            at(0.06, 0.05, 0.008 + out),
            0.002,
            [0.55, 0.62, 0.66, 1.0],
        );
        label(
            it,
            (middle.0, middle.1 + 0.008),
            -0.0855 - out,
            (0.036, 0.016),
            WHITE,
        );
        it.block(
            at(middle.0, middle.1 - 0.013, -0.088 - out),
            at(0.02, 0.006, 0.01),
            DARK,
        );
    }
    pull(it, (-0.06, 0.312), (0.06, 0.312), 0.0, IRON);
}

/// A bench to work at, with a vice and tools behind.
pub(crate) fn workbench(it: &mut Solid, color: Color) {
    posts(it, (0.68, 0.25), 0.82, 0.08, WOOD);
    it.bevelled(at(0.0, 0.85, 0.0), at(1.6, 0.07, 0.65), 0.008, WOOD);
    it.bevelled(at(0.0, 0.2, 0.0), at(1.4, 0.04, 0.52), 0.005, WOOD);
    it.bevelled(at(0.0, 1.2, 0.3), at(1.56, 0.64, 0.025), 0.004, color);
    for (x, _, number) in each(6, 1) {
        let x = x * 0.2;
        it.bar(at(x, 1.42, 0.26), at(x, 1.22, 0.26), 0.012, 7, gay(number));
        it.bar(at(x, 1.22, 0.26), at(x, 1.08, 0.26), 0.006, 6, STEEL);
        if number % 2 == 0 {
            it.bevelled(at(x, 1.07, 0.26), at(0.09, 0.035, 0.03), 0.005, STEEL);
        }
        it.bar(at(x, 1.43, 0.29), at(x, 1.43, 0.24), 0.004, 5, IRON);
    }
    it.bevelled(
        at(-0.55, 0.92, -0.2),
        at(0.12, 0.08, 0.2),
        0.012,
        [0.05, 0.14, 0.32, 1.0],
    );
    for z in [-0.3, -0.36] {
        it.bevelled(at(-0.55, 0.96, z), at(0.15, 0.07, 0.03), 0.005, STEEL);
    }
    it.bar(
        at(-0.55, 0.92, -0.3),
        at(-0.55, 0.92, -0.44),
        0.011,
        8,
        STEEL,
    );
    it.bar(
        at(-0.62, 0.92, -0.43),
        at(-0.48, 0.92, -0.43),
        0.006,
        6,
        STEEL,
    );
    for (x, tone) in [(-0.4, RED), (0.05, [0.04, 0.14, 0.42, 1.0]), (0.45, YELLOW)] {
        it.bevelled(at(x, 0.32, 0.0), at(0.34, 0.2, 0.36), 0.01, tone);
        label(it, (x, 0.34), -0.1815, (0.14, 0.05), WHITE);
    }
    it.bevelled(
        at(0.3, 0.9, -0.05),
        at(0.5, 0.025, 0.14),
        0.003,
        shade(WOOD, 1.4),
    );
    it.bevelled(
        at(0.35, 0.925, -0.03),
        at(0.4, 0.025, 0.14),
        0.003,
        shade(WOOD, 1.25),
    );
}

/// A chest on wheels with many drawers for tools.
pub(crate) fn tool_chest(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.29, 0.17) {
        wheel(it, at(x, 0.06, z), (0.06, 0.035), STEEL);
        it.block(at(x, 0.12, z), at(0.06, 0.02, 0.08), IRON);
    }
    it.bevelled(at(0.0, 0.5, 0.0), at(0.7, 0.75, 0.46), 0.012, color);
    it.bevelled(at(0.0, 1.06, 0.02), at(0.66, 0.33, 0.38), 0.012, color);
    it.bevelled(at(0.0, 0.885, 0.0), at(0.72, 0.02, 0.48), 0.004, DARK);
    let front = |it: &mut Solid, (y, high): (f32, f32), z: f32| {
        it.bevelled(
            at(0.0, y, z),
            at(0.62, high, 0.012),
            0.004,
            shade(color, 1.15),
        );
        it.bevelled(
            at(0.0, y + high * 0.36, z - 0.012),
            at(0.58, 0.014, 0.016),
            0.004,
            STEEL,
        );
    };
    for (y, high) in [
        (0.22, 0.17),
        (0.4, 0.16),
        (0.55, 0.11),
        (0.67, 0.1),
        (0.79, 0.1),
    ] {
        front(it, (y, high), -0.232);
    }
    for y in [0.95, 1.04, 1.13] {
        front(it, (y, 0.08), -0.172);
    }
    it.pipe(
        &[
            at(0.35, 0.8, -0.14),
            at(0.4, 0.8, -0.14),
            at(0.4, 0.8, 0.14),
            at(0.35, 0.8, 0.14),
        ],
        0.011,
        7,
        STEEL,
    );
}

pub(crate) fn garden_shovel(it: &mut Solid, color: Color) {
    // It stands in the clod it dug.
    orb(it, at(0.0, 0.05, 0.0), at(0.34, 0.1, 0.3), 12, EARTH);
    let blade = [
        (-0.1, 0.36),
        (0.1, 0.36),
        (0.11, 0.2),
        (0.07, 0.09),
        (0.0, 0.05),
        (-0.07, 0.09),
        (-0.11, 0.2),
    ];
    turned(it, Vec3::ZERO, (Vec3::X, 0.1), |it| {
        it.plate(Vec3::ZERO, &blade, 0.008, (STEEL, STEEL));
        it.turned(
            (at(0.0, 0.26, 0.0), Vec3::Y),
            &[(0.0, 0.006), (0.1, 0.02), (0.22, 0.019)],
            10,
            STEEL,
        );
        it.bar(at(0.0, 0.46, 0.0), at(0.0, 1.06, 0.0), 0.016, 8, WOOD);
        it.pipe(
            &[
                at(0.0, 1.05, 0.0),
                at(-0.055, 1.11, 0.0),
                at(-0.055, 1.17, 0.0),
                at(0.055, 1.17, 0.0),
                at(0.055, 1.11, 0.0),
                at(0.0, 1.05, 0.0),
            ],
            0.013,
            7,
            color,
        );
    });
}

pub(crate) fn garden_shears(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        let y = 0.018 + side * 0.004;
        turned(it, at(0.0, y, 0.0), (Vec3::Y, side * 0.13), |it| {
            it.bevelled(at(0.0, 0.0, -0.13), at(0.034, 0.006, 0.24), 0.002, STEEL);
            it.bar(
                at(0.0, 0.0, 0.0),
                at(side * 0.02, 0.0, 0.08),
                0.008,
                7,
                STEEL,
            );
            it.bar(
                at(side * 0.02, 0.0, 0.07),
                at(side * 0.05, 0.0, 0.26),
                0.014,
                9,
                color,
            );
        });
    }
    it.turned(
        (at(0.0, 0.008, -0.005), Vec3::Y),
        &[(0.0, 0.014), (0.02, 0.014), (0.023, 0.008)],
        12,
        IRON,
    );
}

pub(crate) fn lawnmower(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.25, 0.25) {
        wheel(it, at(x, 0.1, z), (0.1, 0.05), WHITE);
    }
    it.bevelled(at(0.0, 0.17, 0.0), at(0.45, 0.14, 0.62), 0.03, color);
    it.bevelled(at(0.0, 0.29, -0.04), at(0.27, 0.12, 0.3), 0.025, DARK);
    upright(
        it,
        at(0.0, 0.34, -0.04),
        &[(0.0, 0.1), (0.04, 0.095), (0.05, 0.07)],
        18,
        IRON,
    );
    it.bevelled(at(0.13, 0.36, 0.05), at(0.08, 0.07, 0.12), 0.015, RED);
    it.bevelled(
        at(0.0, 0.3, 0.45),
        at(0.42, 0.28, 0.4),
        0.05,
        shade(LINEN, 0.35),
    );
    for x in [-0.2, 0.2] {
        it.pipe(
            &[at(x, 0.2, 0.26), at(x, 0.55, 0.5), at(x, 0.98, 0.86)],
            0.012,
            7,
            STEEL,
        );
    }
    it.bar(at(-0.2, 0.98, 0.86), at(0.2, 0.98, 0.86), 0.017, 8, DARK);
    it.bar(at(-0.2, 0.9, 0.79), at(0.2, 0.9, 0.79), 0.008, 6, RED);
    label(it, (0.0, 0.17), -0.3105, (0.2, 0.04), WHITE);
}

/// A round grill on three legs, food upon it.
pub(crate) fn barbecue(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        it.bar(
            at(sin * 0.3, 0.005, cos * 0.3),
            at(sin * 0.16, 0.6, cos * 0.16),
            0.013,
            7,
            STEEL,
        );
    }
    it.bar(at(-0.27, 0.07, 0.17), at(0.27, 0.07, 0.17), 0.009, 6, STEEL);
    let kettle = [
        (0.52, 0.08),
        (0.54, 0.16),
        (0.62, 0.25),
        (0.72, 0.285),
        (0.735, 0.29),
        (0.735, 0.275),
        (0.7, 0.26),
    ];
    lathe(it, &kettle, 22, color);
    lathe(
        it,
        &[(0.68, 0.265), (0.69, 0.265)],
        20,
        [0.35, 0.07, 0.02, 1.0],
    );
    for (x, _, _) in each(13, 1) {
        let x = x * 0.04;
        let far = (0.0724 - x * x).max(0.001).sqrt();
        it.bar(at(x, 0.735, -far), at(x, 0.735, far), 0.004, 4, STEEL);
    }
    for (x, z) in [(-0.1, -0.08), (0.04, -0.13), (-0.06, 0.08)] {
        upright(
            it,
            at(x, 0.739, z),
            &[(0.0, 0.05), (0.018, 0.05), (0.022, 0.044)],
            14,
            [0.16, 0.06, 0.025, 1.0],
        );
    }
    for z in [-0.03, 0.02, 0.07] {
        it.bar(
            at(0.07, 0.752, z),
            at(0.19, 0.752, z + 0.02),
            0.013,
            8,
            [0.42, 0.12, 0.05, 1.0],
        );
    }
    // The lid stands open behind.
    turned(it, at(0.0, 0.76, 0.27), (Vec3::X, 1.25), |it| {
        let lid = [
            (0.0, 0.285),
            (0.02, 0.29),
            (0.1, 0.25),
            (0.17, 0.14),
            (0.19, 0.03),
        ];
        it.turned((at(0.0, 0.0, -0.29), Vec3::Y), &lid, 20, color);
        it.pipe(
            &[
                at(-0.05, 0.17, -0.29),
                at(-0.05, 0.22, -0.29),
                at(0.05, 0.22, -0.29),
                at(0.05, 0.17, -0.29),
            ],
            0.01,
            7,
            WOOD,
        );
    });
    it.bevelled(at(0.42, 0.72, 0.0), at(0.24, 0.02, 0.3), 0.005, WOOD);
    upright(
        it,
        at(0.42, 0.73, 0.06),
        &[(0.0, 0.028), (0.12, 0.028), (0.15, 0.01), (0.17, 0.01)],
        12,
        RED,
    );
    it.bar(at(0.28, 0.7, 0.0), at(0.32, 0.71, 0.0), 0.012, 6, STEEL);
}

pub(crate) fn bird_bath(it: &mut Solid, color: Color) {
    let stone = [
        (0.0, 0.2),
        (0.05, 0.2),
        (0.07, 0.13),
        (0.2, 0.075),
        (0.42, 0.07),
        (0.6, 0.1),
        (0.66, 0.2),
        (0.76, 0.34),
        (0.79, 0.34),
        (0.785, 0.31),
        (0.72, 0.22),
        (0.7, 0.1),
    ];
    lathe(it, &stone, 22, STONE);
    lathe(
        it,
        &[(0.73, 0.26), (0.755, 0.27)],
        22,
        [0.2, 0.42, 0.5, 1.0],
    );
    // A bird on its rim.
    let bird = at(0.18, 0.79, -0.27);
    orb(
        it,
        bird + at(0.0, 0.045, 0.0),
        at(0.06, 0.06, 0.09),
        10,
        color,
    );
    orb(it, bird + at(0.0, 0.085, -0.035), cube(0.044), 10, color);
    orb(
        it,
        bird + at(0.0, 0.04, -0.02),
        at(0.045, 0.045, 0.06),
        8,
        [0.6, 0.25, 0.08, 1.0],
    );
    it.turned(
        (bird + at(0.0, 0.085, -0.055), -Vec3::Z),
        &[(0.0, 0.006), (0.016, 0.001)],
        6,
        YELLOW,
    );
    turned(it, bird + at(0.0, 0.045, 0.06), (Vec3::X, 0.3), |it| {
        it.bevelled(Vec3::ZERO, at(0.025, 0.007, 0.07), 0.002, shade(color, 0.6))
    });
    for x in [-0.012, 0.012] {
        it.bar(
            bird + at(x, 0.0, 0.0),
            bird + at(x, 0.02, 0.0),
            0.0025,
            4,
            IRON,
        );
    }
}

/// A small house for birds on a post.
pub(crate) fn bird_house(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.7, 0.0), at(0.07, 1.4, 0.07), 0.006, WOOD);
    it.bevelled(at(0.0, 0.03, 0.0), at(0.3, 0.06, 0.3), 0.01, EARTH);
    it.bevelled(at(0.0, 1.41, 0.0), at(0.3, 0.02, 0.32), 0.004, WOOD);
    let gable = [
        (-0.11, 0.0),
        (0.11, 0.0),
        (0.11, 0.18),
        (0.0, 0.28),
        (-0.11, 0.18),
    ];
    it.plate(at(0.0, 1.42, 0.0), &gable, 0.22, (color, shade(color, 0.8)));
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 0.07, 1.65, 0.0),
            (Vec3::Z, -side * 0.74),
            |it| {
                it.bevelled(
                    Vec3::ZERO,
                    at(0.21, 0.016, 0.3),
                    0.003,
                    [0.2, 0.07, 0.04, 1.0],
                );
            },
        );
    }
    it.turned(
        (at(0.0, 1.56, -0.11), -Vec3::Z),
        &[(0.0, 0.032), (0.004, 0.03)],
        16,
        WHITE,
    );
    it.turned(
        (at(0.0, 1.56, -0.113), -Vec3::Z),
        &[(0.0, 0.023), (0.003, 0.023)],
        14,
        DARK,
    );
    it.bar(at(0.0, 1.49, -0.1), at(0.0, 1.49, -0.16), 0.006, 6, WOOD);
}

/// A bed to lie on in the sun, its back raised.
pub(crate) fn sun_lounger(it: &mut Solid, color: Color) {
    for x in [-0.3, 0.3] {
        it.bevelled(at(x, 0.27, 0.0), at(0.04, 0.05, 1.9), 0.008, WOOD);
        for z in [-0.8, 0.55] {
            it.bevelled(at(x, 0.125, z), at(0.045, 0.25, 0.06), 0.006, WOOD);
        }
    }
    for (_, z, _) in each(1, 9) {
        it.block(at(0.0, 0.3, -0.33 + z * 0.14), at(0.62, 0.02, 0.07), WOOD);
    }
    cushion(it, at(0.0, 0.345, -0.33), at(0.6, 0.07, 1.22), color);
    turned(it, at(0.0, 0.31, 0.27), (Vec3::X, -0.7), |it| {
        it.bevelled(at(0.0, 0.0, 0.33), at(0.62, 0.025, 0.7), 0.005, WOOD);
        cushion(it, at(0.0, 0.05, 0.33), at(0.6, 0.075, 0.7), color);
        cushion(it, at(0.0, 0.11, 0.54), at(0.45, 0.07, 0.2), WHITE);
    });
    for x in [-0.22, 0.22] {
        it.bar(at(x, 0.28, 0.8), at(x, 0.62, 0.66), 0.012, 6, STEEL);
    }
}

/// A ring of stones with a fire in it.
pub(crate) fn fire_pit(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(13) {
        let turn = (-sin).atan2(-cos);
        turned(
            it,
            at(sin * 0.44, 0.13, cos * 0.44),
            (Vec3::Y, turn),
            |it| {
                let tone = shade(STONE, 0.7 + 0.12 * f32::from(number % 4));
                it.bevelled(Vec3::ZERO, at(0.205, 0.26, 0.15), 0.03, tone);
            },
        );
    }
    lathe(it, &[(0.0, 0.42), (0.05, 0.4)], 20, DARK);
    for (sin, cos, number) in turns(6) {
        let tip = at(sin * 0.04, 0.26, cos * 0.04);
        it.bar(
            at(sin * 0.29, 0.07, cos * 0.29),
            tip,
            0.035,
            8,
            if number % 2 == 0 {
                color
            } else {
                shade(WALNUT, 0.6)
            },
        );
    }
    for (sin, cos, number) in turns(7) {
        let high = 0.28 + 0.07 * f32::from(number * 3 % 5);
        let foot = at(sin * 0.13, 0.1, cos * 0.13);
        it.turned(
            (foot, at(-sin * 0.25, 1.0, -cos * 0.25)),
            &[
                (0.0, 0.05),
                (high * 0.3, 0.07),
                (high * 0.7, 0.035),
                (high, 0.002),
            ],
            8,
            FIRE[usize::from(number % 3)],
        );
    }
}

/// A seat for two that swings under a roof of cloth.
pub(crate) fn garden_swing(it: &mut Solid, color: Color) {
    for x in [-0.92, 0.92] {
        for z in [-0.55, 0.55] {
            it.bar(at(x, 0.02, z), at(x, 1.72, 0.0), 0.024, 8, IRON);
        }
        it.bar(at(x, 0.024, -0.55), at(x, 0.024, 0.55), 0.024, 8, IRON);
    }
    it.bar(at(-0.94, 1.72, 0.0), at(0.94, 1.72, 0.0), 0.026, 8, IRON);
    turned(it, at(0.0, 1.8, 0.0), (Vec3::X, 0.08), |it| {
        it.bevelled(Vec3::ZERO, at(1.96, 0.03, 1.0), 0.01, color);
        for (x, _, number) in each(14, 1) {
            it.block(
                at(x * 0.14, -0.06, -0.495),
                at(0.138, 0.11, 0.008),
                if number % 2 == 0 { WHITE } else { color },
            );
        }
    });
    it.bevelled(at(0.0, 0.42, 0.0), at(1.5, 0.05, 0.5), 0.01, WOOD);
    turned(it, at(0.0, 0.7, 0.27), (Vec3::X, 0.18), |it| {
        it.bevelled(Vec3::ZERO, at(1.5, 0.52, 0.04), 0.01, WOOD);
        for x in [-0.37, 0.37] {
            cushion(it, at(x, 0.02, -0.06), at(0.7, 0.42, 0.1), color);
        }
    });
    for x in [-0.37, 0.37] {
        cushion(it, at(x, 0.49, -0.02), at(0.72, 0.1, 0.46), color);
    }
    for x in [-0.74, 0.74] {
        it.bevelled(at(x, 0.65, 0.0), at(0.05, 0.03, 0.5), 0.006, WOOD);
        for z in [-0.22, 0.22] {
            it.bar(at(x, 0.42, z), at(x, 0.65, z), 0.014, 6, WOOD);
            it.bar(at(x, 0.65, z), at(x * 1.1, 1.72, 0.0), 0.006, 5, STEEL);
        }
    }
}

/// Flower pots in a pile, one lying.
pub(crate) fn flower_pots(it: &mut Solid, color: Color) {
    let shape = [
        (0.0, 0.055),
        (0.12, 0.08),
        (0.12, 0.088),
        (0.15, 0.09),
        (0.15, 0.08),
        (0.04, 0.052),
    ];
    for layer in 0..4_u8 {
        upright(
            it,
            at(-0.08, 0.036 * f32::from(layer), 0.02),
            &shape,
            18,
            if layer == 3 {
                color
            } else {
                shade(super::bits::CLAY, 0.85 + 0.15 * f32::from(layer))
            },
        );
    }
    it.turned(
        (at(0.09, 0.106, 0.08), at(0.35, -0.16, -1.0)),
        &shape,
        18,
        super::bits::CLAY,
    );
    for (x, z) in [(0.14, -0.1), (0.1, -0.12), (0.17, -0.13)] {
        orb(it, at(x, 0.015, z), at(0.07, 0.03, 0.06), 8, EARTH);
    }
}

/// A greenhouse no higher than the hip, with tomatoes.
pub(crate) fn cold_frame(it: &mut Solid, color: Color) {
    for (x, size) in [(-0.58, 0.04), (0.58, 0.04)] {
        turned(it, at(x, 0.0, 0.0), (Vec3::Y, PI * 0.5), |it| {
            it.plate(
                Vec3::ZERO,
                &[(-0.35, 0.0), (0.35, 0.0), (0.35, 0.3), (-0.35, 0.5)],
                size,
                (color, color),
            );
        });
    }
    it.block(at(0.0, 0.15, -0.34), at(1.16, 0.3, 0.03), color);
    it.block(at(0.0, 0.25, 0.34), at(1.16, 0.5, 0.03), color);
    it.block(at(0.0, 0.1, 0.0), at(1.12, 0.2, 0.66), EARTH);
    for (x, z, number) in each(6, 3) {
        let foot = at(x * 0.18, 0.2, z * 0.2);
        orb(
            it,
            foot + Vec3::Y * 0.04,
            at(0.13, 0.1, 0.13),
            7,
            shade(LEAF, 0.9 + 0.2 * f32::from(number % 3)),
        );
        if number % 2 == 0 {
            orb(it, foot + at(0.03, 0.08, -0.04), cube(0.035), 7, RED);
        }
    }
    for x in [-0.3, 0.3] {
        let open = if x < 0.0 { 0.28 } else { 1.0 };
        turned(it, at(x, 0.51, 0.34), (Vec3::X, open), |it| {
            for side in [-0.27, 0.0, 0.27] {
                it.block(at(side, 0.0, -0.36), at(0.025, 0.025, 0.72), WHITE);
            }
            for z in [-0.012, -0.36, -0.71] {
                it.block(at(0.0, 0.0, z), at(0.56, 0.027, 0.025), WHITE);
            }
        });
    }
    knob(it, (0.0, 0.15), -0.355, 0.02, IRON);
}

/// A bin that turns garden waste to soil.
pub(crate) fn compost_bin(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.38),
            (0.72, 0.3),
            (0.74, 0.32),
            (0.78, 0.32),
            (0.84, 0.24),
            (0.87, 0.06),
        ],
        22,
        color,
    );
    for y in [0.18, 0.36, 0.54] {
        let radius = 0.385 - 0.111 * y;
        it.hoop(
            &round(at(0.0, y, 0.0), Vec3::Y, (radius, radius), 22),
            0.009,
            5,
            shade(color, 0.7),
        );
    }
    it.bevelled(at(0.0, 0.14, -0.355), at(0.3, 0.2, 0.05), 0.01, DARK);
    pull(it, (-0.06, 0.18), (0.06, 0.18), -0.38, STEEL);
    orb(it, at(0.0, 0.045, -0.42), at(0.36, 0.09, 0.2), 10, EARTH);
    upright(
        it,
        at(0.0, 0.86, 0.0),
        &[(0.0, 0.05), (0.04, 0.045), (0.05, 0.02)],
        12,
        DARK,
    );
    legs(it, (0.24, 0.24), (0.0, 0.05), 0.03, RUBBER);
    label(it, (0.0, 0.62), -0.34, (0.16, 0.06), BRASS);
}
