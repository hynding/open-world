//! More to wear, as shops show it. Each stands on what is under it at zero, its front away from
//! the hand.

use super::bits::{
    BRASS, CREAM, DARK, LINEN, RED, WALNUT, corners, cube, cushion, each, label, orb, patch,
    turned, turns, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at, lathe};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

const DENIM: f32 = 0.75;

/// A watch round its cushion.
pub(crate) fn watch(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.012, 0.0), at(0.09, 0.024, 0.09), 0.004, LINEN);
    orb(it, at(0.0, 0.055, 0.008), at(0.05, 0.07, 0.056), 12, LINEN);
    it.hoop(
        &round(at(0.0, 0.055, 0.0), Vec3::X, (0.034, 0.038), 18),
        0.006,
        6,
        color,
    );
    turned(it, at(0.0, 0.066, -0.034), (Vec3::X, 0.3), |it| {
        it.turned(
            (Vec3::ZERO, -Vec3::Z),
            &[(0.0, 0.022), (0.007, 0.023), (0.01, 0.02)],
            20,
            STEEL,
        );
        it.turned(
            (at(0.0, 0.0, -0.0095), -Vec3::Z),
            &[(0.0, 0.0185), (0.002, 0.0185)],
            20,
            WHITE,
        );
        it.bar(
            at(0.0, 0.0, -0.0125),
            at(0.007, 0.007, -0.0125),
            0.001,
            4,
            DARK,
        );
        it.bar(
            at(0.0, 0.0, -0.0125),
            at(-0.003, 0.013, -0.0125),
            0.001,
            4,
            DARK,
        );
        it.bar(
            at(0.021, 0.0, -0.005),
            at(0.027, 0.0, -0.005),
            0.003,
            6,
            STEEL,
        );
    });
}

/// A necklace on the neck of a dummy.
pub(crate) fn necklace(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.06), (0.012, 0.06), (0.018, 0.05)], 18, WALNUT);
    let velvet = [0.03, 0.03, 0.045, 1.0];
    for (y, wide, deep) in [(0.07, 0.17, 0.09), (0.11, 0.15, 0.085)] {
        orb(it, at(0.0, y, 0.0), at(wide, 0.12, deep), 14, velvet);
    }
    lathe(
        it,
        &[(0.14, 0.04), (0.17, 0.032), (0.23, 0.032), (0.235, 0.028)],
        14,
        velvet,
    );
    for step in 0..15_u8 {
        let turn = (f32::from(step) / 14.0 - 0.5) * 3.4;
        let place = at(
            turn.sin() * 0.056,
            0.175 - 0.07 * turn.cos().max(0.0),
            -0.01 - 0.05 * turn.cos(),
        );
        orb(it, place, cube(0.012), 6, BRASS);
    }
    orb(
        it,
        at(0.0, 0.086, -0.06),
        at(0.026, 0.034, 0.014),
        10,
        color,
    );
}

/// A pair of shoes with high heels.
pub(crate) fn high_heels(it: &mut Solid, color: Color) {
    for x in [-0.055_f32, 0.055] {
        let sole = [
            (0.12, 0.085),
            (0.08, 0.085),
            (0.02, 0.05),
            (-0.04, 0.008),
            (-0.13, 0.006),
        ];
        for (index, pair) in sole.windows(2).enumerate() {
            let (from, to) = (pair[0], pair[1]);
            let wide = [0.05, 0.05, 0.056, 0.07][index];
            let middle = at(x, f32::midpoint(from.1, to.1), f32::midpoint(from.0, to.0));
            let way = at(0.0, to.1 - from.1, to.0 - from.0);
            turned(it, middle, (Vec3::X, way.y.atan2(-way.z)), |it| {
                it.bevelled(
                    Vec3::ZERO,
                    at(wide, 0.01, way.length() + 0.006),
                    0.003,
                    WALNUT,
                );
            });
        }
        it.turned(
            (at(x, 0.084, 0.108), at(0.0, -1.0, 0.08)),
            &[(0.0, 0.021), (0.03, 0.01), (0.083, 0.006)],
            10,
            color,
        );
        // Its front and its back.
        orb(it, at(x, 0.022, -0.09), at(0.074, 0.046, 0.09), 12, color);
        orb(it, at(x, 0.105, 0.098), at(0.054, 0.056, 0.05), 12, color);
        for side in [-0.026_f32, 0.026] {
            it.pipe(
                &[
                    at(x + side, 0.105, 0.1),
                    at(x + side * 1.1, 0.075, 0.02),
                    at(x + side * 1.2, 0.034, -0.06),
                ],
                0.005,
                5,
                color,
            );
        }
    }
}

/// A scarf hung over a rail.
pub(crate) fn scarf(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.1), (0.01, 0.1), (0.016, 0.015)], 18, IRON);
    it.bar(at(0.0, 0.01, 0.0), at(0.0, 0.42, 0.0), 0.007, 8, IRON);
    it.bar(at(-0.13, 0.42, 0.0), at(0.13, 0.42, 0.0), 0.009, 8, IRON);
    cushion(it, at(0.0, 0.43, 0.0), at(0.18, 0.025, 0.07), color);
    for (z, low) in [(-0.032, 0.08), (0.03, 0.14)] {
        let high = 0.43 - low;
        it.bevelled(
            at(0.0, low + high * 0.5, z),
            at(0.18, high, 0.016),
            0.006,
            color,
        );
        for band in 0..5_u8 {
            let y = low + 0.03 + high * 0.17 * f32::from(band);
            it.block(
                at(0.0, y, z),
                at(0.1815, 0.014, 0.0185),
                if band % 2 == 0 {
                    CREAM
                } else {
                    shade(color, 0.45)
                },
            );
        }
        for (x, _, _) in each(9, 1) {
            it.bar(
                at(x * 0.02, low + 0.004, z),
                at(x * 0.02, low - 0.035, z),
                0.004,
                4,
                color,
            );
        }
    }
}

pub(crate) fn cowboy_hat(it: &mut Solid, color: Color) {
    // The brim turns up at the sides.
    let count = 24_u8;
    let edge = |step: u8, out: f32| {
        let (sin, cos) =
            (f32::from(step % count) / f32::from(count) * std::f32::consts::TAU).sin_cos();
        let up = 0.075 * sin.abs().powi(3) * ((out - 0.6) / 0.4).max(0.0);
        at(sin * 0.17 * out, 0.006 + up, cos * 0.2 * out)
    };
    for step in 0..count {
        for (inner, outer) in [(0.5, 0.8), (0.8, 1.0)] {
            let ring = [
                edge(step, inner),
                edge(step + 1, inner),
                edge(step + 1, outer),
                edge(step, outer),
            ];
            it.face(&[ring[0], ring[3], ring[2]], color);
            it.face(&[ring[0], ring[2], ring[1]], color);
            it.face(&[ring[0], ring[2], ring[3]], shade(color, 0.7));
            it.face(&[ring[0], ring[1], ring[2]], shade(color, 0.7));
        }
    }
    turned(it, Vec3::ZERO, (Vec3::Y, 0.0), |it| {
        for x in [-0.036, 0.036] {
            orb(it, at(x, 0.08, 0.005), at(0.12, 0.15, 0.19), 14, color);
        }
        orb(it, at(0.0, 0.066, 0.0), at(0.18, 0.13, 0.205), 16, color);
        it.hoop(
            &round(at(0.0, 0.026, 0.0), Vec3::Y, (0.0855, 0.098), 20),
            0.009,
            6,
            shade(color, 0.35),
        );
        knob_of_brass(it);
    });
}

fn knob_of_brass(it: &mut Solid) {
    orb(it, at(0.092, 0.027, 0.0), at(0.008, 0.02, 0.026), 8, BRASS);
}

/// Ties on a wheel that turns.
pub(crate) fn ties(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.1), (0.01, 0.1), (0.018, 0.02)], 18, WALNUT);
    it.bar(at(0.0, 0.01, 0.0), at(0.0, 0.55, 0.0), 0.009, 8, BRASS);
    lathe(it, &[(0.5, 0.04), (0.515, 0.04)], 14, WALNUT);
    orb(it, at(0.0, 0.565, 0.0), cube(0.034), 10, BRASS);
    for (sin, cos, number) in turns(8) {
        let tone = [
            color,
            [0.05, 0.08, 0.2, 1.0],
            shade(color, 0.45),
            [0.25, 0.03, 0.05, 1.0],
        ][usize::from(number % 4)];
        it.bar(
            at(sin * 0.03, 0.508, cos * 0.03),
            at(sin * 0.12, 0.508, cos * 0.12),
            0.004,
            5,
            BRASS,
        );
        let turn = (-sin).atan2(-cos);
        turned(
            it,
            at(sin * 0.105, 0.0, cos * 0.105),
            (Vec3::Y, turn),
            |it| {
                let outline = [
                    (-0.012, 0.51),
                    (0.012, 0.51),
                    (0.034, 0.16),
                    (0.0, 0.11),
                    (-0.034, 0.16),
                ];
                it.plate(Vec3::ZERO, &outline, 0.008, (tone, tone));
                for stripe in 0..4_u8 {
                    let y = 0.2 + 0.07 * f32::from(stripe);
                    let wide = 0.055 - 0.0085 * f32::from(stripe);
                    turned(it, at(0.0, y, 0.0), (Vec3::Z, 0.5), |it| {
                        it.block(
                            Vec3::ZERO,
                            at(wide, 0.01, 0.0112),
                            if number % 2 == 0 { CREAM } else { RED },
                        );
                    });
                }
            },
        );
    }
}

/// A long bag for clothes and shoes.
pub(crate) fn duffel_bag(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.25, 0.135, 0.0), Vec3::X),
        &[(0.0, 0.11), (0.03, 0.135), (0.47, 0.135), (0.5, 0.11)],
        18,
        color,
    );
    for x in [-0.13, 0.13] {
        it.turned(
            (at(x - 0.018, 0.135, 0.0), Vec3::X),
            &[(0.0, 0.1375), (0.036, 0.1375)],
            18,
            shade(color, 0.45),
        );
        for z in [-1.0_f32, 1.0] {
            let handle = [
                at(x, 0.24, z * 0.09),
                at(x * 0.8, 0.33, z * 0.05),
                at(-x * 0.8, 0.33, z * 0.05),
                at(-x, 0.24, z * 0.09),
            ];
            if x > 0.0 {
                it.pipe(&handle, 0.009, 6, shade(color, 0.45));
            }
        }
    }
    it.block(at(0.0, 0.27, 0.0), at(0.4, 0.006, 0.014), STEEL);
    it.bevelled(
        at(0.0, 0.13, -0.13),
        at(0.2, 0.13, 0.04),
        0.012,
        shade(color, 0.75),
    );
    label(it, (0.0, 0.15), -0.1505, (0.09, 0.03), WHITE);
    it.bevelled(at(0.0, 0.005, 0.0), at(0.4, 0.01, 0.1), 0.003, DARK);
}

/// A top with a hood, on the shoulders of a stand.
pub(crate) fn hoodie(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.16), (0.015, 0.16), (0.03, 0.02)], 18, STEEL);
    it.bar(at(0.0, 0.02, 0.0), at(0.0, 0.8, 0.0), 0.014, 8, STEEL);
    it.bevelled(at(0.0, 0.98, 0.0), at(0.42, 0.58, 0.18), 0.07, color);
    it.bevelled(
        at(0.0, 0.7, 0.0),
        at(0.4, 0.06, 0.17),
        0.02,
        shade(color, 0.6),
    );
    it.bevelled(at(0.0, 1.24, 0.0), at(0.34, 0.12, 0.15), 0.05, color);
    for side in [-1.0_f32, 1.0] {
        let arm = [
            at(side * 0.18, 1.2, 0.0),
            at(side * 0.26, 1.05, -0.01),
            at(side * 0.29, 0.76, -0.03),
        ];
        it.pipe(&arm, 0.062, 10, color);
        it.bar(
            at(side * 0.289, 0.77, -0.03),
            at(side * 0.294, 0.71, -0.035),
            0.046,
            10,
            shade(color, 0.6),
        );
        it.pipe(
            &[
                at(side * 0.04, 1.28, -0.095),
                at(side * 0.045, 1.12, -0.102),
            ],
            0.005,
            5,
            WHITE,
        );
    }
    // The hood lies open.
    let hood = [
        (0.0, 0.1),
        (0.06, 0.125),
        (0.13, 0.1),
        (0.13, 0.085),
        (0.05, 0.1),
    ];
    turned(it, at(0.0, 1.25, 0.04), (Vec3::X, 0.35), |it| {
        upright(it, Vec3::ZERO, &hood, 16, shade(color, 0.85))
    });
    let pocket = [(-0.15, 0.0), (0.15, 0.0), (0.1, 0.13), (-0.1, 0.13)];
    it.plate(
        at(0.0, 0.76, -0.095),
        &pocket,
        0.012,
        (shade(color, 0.85), shade(color, 0.6)),
    );
    label(it, (0.0, 1.03), -0.0905, (0.17, 0.06), CREAM);
}

/// Jeans folded in piles, by colour.
pub(crate) fn jeans(it: &mut Solid, color: Color) {
    for (x, _, pile) in each(2, 1) {
        for layer in 0..4_u8 {
            let tone = shade(
                color,
                (DENIM + 0.25 * f32::from(pile)) * (0.8 + 0.12 * f32::from(layer % 3)),
            );
            let y = 0.0225 + 0.044 * f32::from(layer);
            cushion(it, at(x * 0.25, y, 0.0), at(0.23, 0.045, 0.28), tone);
            it.block(at(x * 0.25, y, -0.1405), at(0.18, 0.004, 0.003), BRASS);
        }
        patch(
            it,
            (x * 0.25 + 0.05, -0.06),
            0.1775,
            (0.09, 0.1),
            shade(color, 0.5),
        );
        patch(
            it,
            (x * 0.25 + 0.05, -0.115),
            0.1795,
            (0.05, 0.03),
            [0.4, 0.2, 0.08, 1.0],
        );
    }
}

/// A skirt with pleats, on a hanger from a stand.
pub(crate) fn skirt(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.15), (0.015, 0.15), (0.03, 0.02)], 18, STEEL);
    it.bar(at(0.0, 0.02, 0.0), at(0.0, 1.06, 0.0), 0.012, 8, STEEL);
    orb(it, at(0.0, 1.07, 0.0), cube(0.04), 10, STEEL);
    let folds = 28_u8;
    let place = |step: u8, (y, out): (f32, f32)| {
        let turn = f32::from(step % folds) / f32::from(folds) * std::f32::consts::TAU;
        let out = out * if step.is_multiple_of(2) { 1.0 } else { 0.86 };
        at(turn.sin() * out, y, turn.cos() * out * 0.75)
    };
    for step in 0..folds {
        let (high, low) = ((0.94, 0.14), (0.42, 0.29));
        let ring = [
            place(step, low),
            place(step + 1, low),
            place(step + 1, high),
            place(step, high),
        ];
        let tone = if step.is_multiple_of(2) {
            color
        } else {
            shade(color, 0.7)
        };
        it.face(&ring, tone);
        let mut back = ring;
        back.reverse();
        it.face(&back, shade(color, 0.5));
    }
    let band = |it: &mut Solid| {
        it.hoop(
            &round(at(0.0, 0.95, 0.0), Vec3::Y, (0.105, 0.14), 20),
            0.02,
            6,
            shade(color, 0.45),
        );
    };
    band(it);
    orb(it, at(0.0, 0.95, -0.122), cube(0.024), 8, BRASS);
}

/// A bathing suit on a cut-out figure.
pub(crate) fn swimsuit(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.14), (0.015, 0.14), (0.03, 0.02)], 18, WOOD);
    it.bar(at(0.0, 0.02, 0.0), at(0.0, 0.5, 0.0), 0.012, 8, WOOD);
    let body = [
        (-0.05, 0.42),
        (0.05, 0.42),
        (0.17, 0.56),
        (0.12, 0.76),
        (0.16, 0.95),
        (0.17, 1.1),
        (0.05, 1.14),
        (0.045, 1.2),
        (-0.045, 1.2),
        (-0.05, 1.14),
        (-0.17, 1.1),
        (-0.16, 0.95),
        (-0.12, 0.76),
        (-0.17, 0.56),
    ];
    it.plate(Vec3::ZERO, &body, 0.05, (WOOD, shade(WOOD, 0.7)));
    let suit = [
        (-0.045, 0.425),
        (0.045, 0.425),
        (0.168, 0.575),
        (0.12, 0.76),
        (0.158, 0.93),
        (0.11, 0.99),
        (0.0, 0.93),
        (-0.11, 0.99),
        (-0.158, 0.93),
        (-0.12, 0.76),
        (-0.168, 0.575),
    ];
    it.plate(Vec3::ZERO, &suit, 0.062, (color, shade(color, 0.7)));
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.1, 0.97, -0.033),
                at(side * 0.09, 1.13, -0.02),
                at(side * 0.09, 1.13, 0.02),
                at(side * 0.1, 0.97, 0.033),
            ],
            0.008,
            5,
            color,
        );
    }
    for (x, y, number) in each(3, 4) {
        let x = x * 0.07 + if number / 3 % 2 == 0 { 0.02 } else { -0.02 };
        orb(
            it,
            at(x, 0.74 + y * 0.09, -0.031),
            at(0.028, 0.028, 0.006),
            8,
            CREAM,
        );
    }
}

pub(crate) fn slippers(it: &mut Solid, color: Color) {
    for x in [-0.06, 0.06] {
        it.bevelled(at(x, 0.01, 0.0), at(0.09, 0.02, 0.27), 0.009, WALNUT);
        it.bevelled(at(x, 0.024, 0.01), at(0.08, 0.012, 0.23), 0.004, LINEN);
        orb(it, at(x, 0.034, -0.07), at(0.098, 0.066, 0.13), 14, color);
        orb(it, at(x, 0.036, -0.008), at(0.08, 0.05, 0.03), 12, CREAM);
        orb(it, at(x, 0.068, -0.07), cube(0.026), 8, CREAM);
    }
}

/// Socks in rows on a card.
pub(crate) fn socks(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.008, 0.05), at(0.34, 0.016, 0.12), 0.003, WHITE);
    it.block(at(0.0, 0.17, 0.045), at(0.34, 0.32, 0.006), WHITE);
    for (x, _, number) in each(3, 1) {
        let tone = [color, shade(color, 0.45), [0.6, 0.6, 0.58, 1.0]][usize::from(number)];
        let x = x * 0.11;
        let leg = [
            (0.02, 0.06),
            (0.02, 0.28),
            (-0.025, 0.28),
            (-0.025, 0.09),
            (0.0, 0.07),
        ];
        it.plate(at(x, 0.0, 0.03), &leg, 0.022, (tone, tone));
        let foot = [
            (-0.05, 0.03),
            (0.0, 0.025),
            (0.022, 0.045),
            (0.02, 0.09),
            (-0.025, 0.09),
            (-0.05, 0.06),
        ];
        it.plate(at(x, 0.0, 0.029), &foot, 0.023, (shade(tone, 0.9), tone));
        for (y, stripe) in [(0.27, WHITE), (0.25, RED), (0.23, WHITE)] {
            label(it, (x - 0.0025, y), 0.0175, (0.046, 0.01), stripe);
        }
    }
    label(it, (0.0, 0.31), 0.0415, (0.2, 0.024), color);
}

/// Round boxes for hats, one open.
pub(crate) fn hat_boxes(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.17), (0.15, 0.17)], 24, color);
    lathe(it, &[(0.13, 0.176), (0.17, 0.176)], 24, CREAM);
    upright(
        it,
        at(0.02, 0.17, 0.0),
        &[(0.0, 0.14), (0.12, 0.14)],
        22,
        shade(color, 1.5),
    );
    upright(
        it,
        at(0.02, 0.27, 0.0),
        &[(0.0, 0.146), (0.036, 0.146)],
        22,
        shade(color, 0.5),
    );
    for (sin, cos, _) in turns(12) {
        label_round(it, at(sin * 0.17, 0.065, cos * 0.17), CREAM);
    }
    for (x, z) in corners(0.03, 0.0) {
        orb(it, at(0.02 + x, 0.313, z), at(0.055, 0.02, 0.035), 8, RED);
    }
    orb(it, at(0.02, 0.314, 0.0), cube(0.02), 8, RED);
}

fn label_round(it: &mut Solid, middle: Vec3, color: Color) {
    orb(it, middle, cube(0.034), 8, color);
}

/// A wallet and a belt.
pub(crate) fn wallet(it: &mut Solid, color: Color) {
    it.bevelled(at(-0.06, 0.012, 0.0), at(0.11, 0.024, 0.095), 0.004, color);
    patch(it, (-0.06, 0.0), 0.0245, (0.09, 0.075), shade(color, 0.7));
    it.block(at(-0.06, 0.013, -0.0485), at(0.1, 0.004, 0.003), CREAM);
    for (turn, radius) in [(0.0_f32, 0.052), (1.0, 0.043), (2.0, 0.034)] {
        let y = 0.018 + turn * 0.0004;
        let ring = round(at(0.075, y, 0.0), Vec3::Y, (radius, radius), 20);
        for pair in 0..ring.len() {
            let (from, to) = (ring[pair], ring[(pair + 1) % ring.len()]);
            let middle = (from + to) * 0.5;
            let way = to - from;
            turned(it, middle, (Vec3::Y, way.x.atan2(way.z)), |it| {
                it.block(
                    Vec3::ZERO,
                    at(0.004, 0.036, way.length() * 1.08),
                    shade(color, 0.8),
                );
            });
        }
    }
    for x in [0.06, 0.09] {
        it.bar(at(x, 0.018, -0.026), at(x, 0.018, -0.054), 0.006, 6, BRASS);
    }
    it.bevelled(
        at(0.075, 0.018, -0.056),
        at(0.04, 0.04, 0.006),
        0.002,
        BRASS,
    );
}
