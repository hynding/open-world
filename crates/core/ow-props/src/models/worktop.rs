//! A third set of small things of kitchens and bathrooms. Each stands on what is under it at zero,
//! its front away from the hand.

use super::bits::{
    BRASS, CREAM, CRUST, DARK, LINEN, PANE, RED, WALNUT, YELLOW, bowl, corners, cube, cushion,
    each, knob, label, orb, patch, turned, turns, upright,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A mixer with its bowl.
pub(crate) fn stand_mixer(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.02, 0.0), at(0.2, 0.04, 0.34), 0.012, color);
    it.bevelled(at(0.0, 0.14, 0.12), at(0.1, 0.24, 0.1), 0.025, color);
    it.bevelled(at(0.0, 0.3, -0.01), at(0.125, 0.11, 0.35), 0.035, color);
    it.block(at(0.0, 0.3, -0.01), at(0.1275, 0.012, 0.3), STEEL);
    bowl(it, at(0.0, 0.04, -0.07), (0.1, 0.13), STEEL);
    it.bar(at(0.0, 0.12, -0.07), at(0.0, 0.25, -0.07), 0.012, 8, STEEL);
    upright(
        it,
        at(0.0, 0.1, -0.07),
        &[(0.0, 0.01), (0.03, 0.05), (0.06, 0.03), (0.08, 0.01)],
        8,
        shade(STEEL, 1.4),
    );
    knob(it, (0.0, 0.3), -0.184, 0.028, STEEL);
    it.bar(at(0.06, 0.28, 0.06), at(0.08, 0.28, 0.06), 0.01, 7, STEEL);
    it.pipe(
        &[
            at(0.1, 0.16, -0.07),
            at(0.135, 0.15, -0.07),
            at(0.13, 0.09, -0.07),
            at(0.082, 0.085, -0.07),
        ],
        0.005,
        6,
        STEEL,
    );
}

/// A press for coffee, half full.
pub(crate) fn coffee_press(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.052), (0.02, 0.052)], 18, color);
    lathe(
        it,
        &[(0.02, 0.046), (0.11, 0.046)],
        18,
        [0.07, 0.03, 0.012, 1.0],
    );
    lathe(it, &[(0.11, 0.046), (0.17, 0.046)], 18, PANE);
    lathe(
        it,
        &[(0.168, 0.052), (0.178, 0.05), (0.19, 0.02), (0.195, 0.006)],
        18,
        color,
    );
    it.bar(at(0.0, 0.19, 0.0), at(0.0, 0.235, 0.0), 0.003, 6, STEEL);
    orb(it, at(0.0, 0.243, 0.0), cube(0.026), 10, RUBBER);
    for (sin, cos, _) in turns(4) {
        it.bar(
            at(sin * 0.049, 0.01, cos * 0.049),
            at(sin * 0.049, 0.17, cos * 0.049),
            0.0035,
            5,
            color,
        );
    }
    it.pipe(
        &[
            at(0.048, 0.155, 0.0),
            at(0.092, 0.15, 0.0),
            at(0.09, 0.04, 0.0),
            at(0.049, 0.03, 0.0),
        ],
        0.008,
        7,
        RUBBER,
    );
}

/// Plates and cups that dry in a rack.
pub(crate) fn dish_rack(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.01, 0.0), at(0.46, 0.02, 0.32), 0.006, WHITE);
    for y in [0.035, 0.12] {
        let ring = [
            at(-0.21, y, -0.14),
            at(0.21, y, -0.14),
            at(0.21, y, 0.14),
            at(-0.21, y, 0.14),
        ];
        it.hoop(&ring, 0.004, 5, STEEL);
    }
    for (x, _, _) in each(12, 1) {
        for z in [-0.14, 0.14] {
            it.bar(
                at(x * 0.036, 0.035, z),
                at(x * 0.036, 0.12, z),
                0.002,
                4,
                STEEL,
            );
        }
    }
    for (x, _, number) in each(5, 1) {
        let tone = if number % 2 == 0 { color } else { WHITE };
        it.turned(
            (at(-0.1 + x * 0.036, 0.15, 0.02), at(1.0, 0.12, 0.0)),
            &[(0.0, 0.06), (0.014, 0.115)],
            16,
            tone,
        );
    }
    for (z, tone) in [(-0.06, color), (0.05, CREAM)] {
        upright(
            it,
            at(0.09, 0.04, z),
            &[(0.0, 0.04), (0.08, 0.036), (0.085, 0.028)],
            14,
            tone,
        );
        it.pipe(
            &[
                at(0.125, 0.1, z),
                at(0.15, 0.095, z),
                at(0.15, 0.06, z),
                at(0.127, 0.055, z),
            ],
            0.0045,
            5,
            tone,
        );
    }
    upright(
        it,
        at(0.18, 0.03, -0.09),
        &[(0.0, 0.028), (0.1, 0.03)],
        12,
        STEEL,
    );
    for (sin, cos, _) in turns(5) {
        it.bar(
            at(0.18 + sin * 0.012, 0.1, -0.09 + cos * 0.012),
            at(0.18 + sin * 0.03, 0.2, -0.09 + cos * 0.025),
            0.004,
            5,
            STEEL,
        );
    }
}

/// Spoons and a whisk in a jar.
pub(crate) fn utensils(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.05),
            (0.01, 0.055),
            (0.14, 0.055),
            (0.15, 0.06),
            (0.15, 0.05),
            (0.03, 0.045),
        ],
        18,
        color,
    );
    let tops = [
        (-0.05, 0.28, -0.02),
        (0.045, 0.3, 0.01),
        (0.0, 0.32, 0.04),
        (-0.02, 0.29, -0.05),
        (0.055, 0.27, -0.04),
    ];
    for (number, (x, y, z)) in tops.into_iter().enumerate() {
        let foot = at(-x * 0.4, 0.04, -z * 0.4);
        let top = at(x, y, z);
        let tone = [WOOD, STEEL, IRON][number % 3];
        it.bar(foot, top, 0.005, 6, tone);
        match number {
            0 | 3 => orb(it, top, at(0.05, 0.07, 0.02), 10, tone),
            1 => {
                for (sin, cos, _) in turns(5) {
                    let side = at(cos, 0.0, sin) * 0.024;
                    it.pipe(
                        &[top, top + side + Vec3::Y * 0.03, top + Vec3::Y * 0.075],
                        0.0015,
                        4,
                        STEEL,
                    );
                }
            }
            _ => it.bevelled(top + Vec3::Y * 0.03, at(0.055, 0.075, 0.005), 0.002, tone),
        }
    }
}

/// A board with bread, a knife and half a lemon.
pub(crate) fn cutting_board(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.01, 0.0), at(0.38, 0.02, 0.25), 0.006, color);
    it.turned(
        (at(-0.13, 0.055, 0.03), Vec3::X),
        &[(0.0, 0.02), (0.012, 0.036), (0.13, 0.038), (0.132, 0.036)],
        14,
        CRUST,
    );
    it.turned(
        (at(0.0015, 0.055, 0.03), Vec3::X),
        &[(0.0, 0.034), (0.0028, 0.034)],
        14,
        CREAM,
    );
    for x in [0.02, 0.05] {
        turned(it, at(x, 0.028, 0.03), (Vec3::Z, 0.18), |it| {
            it.turned(
                (Vec3::ZERO, Vec3::Y),
                &[(0.0, 0.037), (0.012, 0.037)],
                14,
                CRUST,
            );
            it.turned(
                (at(0.0, 0.0105, 0.0), Vec3::Y),
                &[(0.0, 0.033), (0.003, 0.033)],
                14,
                CREAM,
            );
        });
    }
    turned(it, at(0.0, 0.0225, -0.07), (Vec3::Y, 0.12), |it| {
        it.block(at(-0.07, 0.0, 0.0), at(0.18, 0.0025, 0.028), STEEL);
        it.bevelled(at(0.075, 0.004, 0.0), at(0.11, 0.013, 0.022), 0.004, WALNUT);
    });
    orb(
        it,
        at(0.14, 0.032, -0.02),
        at(0.052, 0.026, 0.05),
        10,
        YELLOW,
    );
    for (x, z) in [(0.14, 0.05), (0.125, 0.085)] {
        orb(it, at(x, 0.04, z), cube(0.042), 10, RED);
    }
}

/// A bowl full of fruit.
pub(crate) fn fruit_bowl(it: &mut Solid, color: Color) {
    let rims = [
        (0.0, 0.06),
        (0.01, 0.065),
        (0.02, 0.05),
        (0.05, 0.12),
        (0.09, 0.15),
        (0.092, 0.142),
        (0.05, 0.1),
    ];
    lathe(it, &rims, 22, color);
    let fruit = [
        [0.6, 0.05, 0.03, 1.0],
        [0.85, 0.33, 0.02, 1.0],
        [0.25, 0.42, 0.06, 1.0],
    ];
    for (sin, cos, number) in turns(6) {
        orb(
            it,
            at(sin * 0.085, 0.1, cos * 0.085),
            cube(0.076),
            12,
            fruit[usize::from(number) % 3],
        );
    }
    for (sin, cos, number) in turns(3) {
        orb(
            it,
            at(cos * 0.038, 0.148, sin * 0.038),
            cube(0.074),
            12,
            fruit[usize::from(number + 1) % 3],
        );
    }
    for z in [-0.018, 0.012, 0.04] {
        let bent: Vec<Vec3> = [
            (-0.11, 0.15),
            (-0.06, 0.186),
            (0.0, 0.198),
            (0.06, 0.186),
            (0.1, 0.155),
        ]
        .map(|(x, y)| at(x, y, z + x * 0.12))
        .to_vec();
        it.pipe(&bent, 0.014, 7, YELLOW);
    }
}

/// Four glasses for wine, one of them full.
pub(crate) fn wine_glasses(it: &mut Solid, color: Color) {
    for (x, z, number) in each(2, 2) {
        let foot = at(x * 0.1, 0.0, z * 0.1);
        upright(
            it,
            foot,
            &[(0.0, 0.036), (0.003, 0.034), (0.008, 0.004), (0.09, 0.004)],
            14,
            PANE,
        );
        let cup = [(0.088, 0.004), (0.105, 0.03), (0.13, 0.04)];
        upright(it, foot, &cup, 14, if number < 2 { color } else { PANE });
        let rim = [
            (0.129, 0.0405),
            (0.16, 0.038),
            (0.19, 0.031),
            (0.19, 0.028),
            (0.135, 0.036),
        ];
        upright(it, foot, &rim, 14, PANE);
    }
}

/// Scales with a dish and a dial.
pub(crate) fn kitchen_scales(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.09, 0.0), at(0.19, 0.17, 0.13), 0.025, color);
    it.turned(
        (at(0.0, 0.09, -0.062), -Vec3::Z),
        &[(0.0, 0.07), (0.008, 0.066)],
        22,
        STEEL,
    );
    it.turned(
        (at(0.0, 0.09, -0.0695), -Vec3::Z),
        &[(0.0, 0.062), (0.004, 0.062)],
        22,
        WHITE,
    );
    for (sin, cos, _) in turns(12) {
        label(
            it,
            (sin * 0.052, 0.09 + cos * 0.052),
            -0.0745,
            (0.004, 0.004),
            DARK,
        );
    }
    it.bar(
        at(0.0, 0.09, -0.077),
        at(0.028, 0.13, -0.077),
        0.002,
        4,
        RED,
    );
    it.bar(at(0.0, 0.17, 0.0), at(0.0, 0.19, 0.0), 0.02, 8, STEEL);
    upright(
        it,
        at(0.0, 0.188, 0.0),
        &[
            (0.0, 0.05),
            (0.006, 0.1),
            (0.035, 0.12),
            (0.035, 0.115),
            (0.01, 0.095),
        ],
        22,
        STEEL,
    );
}

/// A wok with vegetables in it.
pub(crate) fn wok(it: &mut Solid, color: Color) {
    let rims = [
        (0.0, 0.07),
        (0.03, 0.12),
        (0.09, 0.175),
        (0.092, 0.168),
        (0.04, 0.12),
    ];
    lathe(it, &rims, 24, IRON);
    lathe(it, &[(0.04, 0.12), (0.052, 0.128)], 20, shade(CRUST, 0.6));
    for (count, out) in [(9_u8, 0.09), (6, 0.045)] {
        for (sin, cos, number) in turns(count) {
            turned(
                it,
                at(sin * out, 0.06, cos * out),
                (Vec3::Y, f32::from(number)),
                |it| {
                    it.bevelled(
                        Vec3::ZERO,
                        at(0.05, 0.014, 0.016),
                        0.004,
                        [RED, YELLOW, [0.08, 0.3, 0.05, 1.0]][usize::from(number) % 3],
                    );
                },
            );
        }
    }
    it.turned(
        (at(0.0, 0.078, 0.165), at(0.0, 0.25, 1.0)),
        &[(0.0, 0.012), (0.05, 0.012), (0.06, 0.016), (0.2, 0.013)],
        10,
        color,
    );
    it.pipe(
        &[
            at(-0.04, 0.085, -0.165),
            at(-0.03, 0.1, -0.2),
            at(0.03, 0.1, -0.2),
            at(0.04, 0.085, -0.165),
        ],
        0.007,
        6,
        IRON,
    );
}

/// Brushes for teeth in a cup, with their paste.
pub(crate) fn toothbrushes(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.034), (0.09, 0.038), (0.09, 0.034), (0.01, 0.03)],
        16,
        color,
    );
    for (x, z, tone) in [
        (-0.022, 0.01, RED),
        (0.02, 0.016, [0.04, 0.2, 0.5, 1.0]),
        (0.0, -0.022, YELLOW),
    ] {
        let top = at(x * 1.7, 0.18, z * 1.7);
        it.bar(at(-x * 0.6, 0.012, -z * 0.6), top, 0.004, 6, tone);
        it.bevelled(
            top + at(0.0, 0.004, -0.006),
            at(0.01, 0.028, 0.012),
            0.002,
            WHITE,
        );
    }
    // The tube lies beside it.
    it.bar(
        at(0.055, 0.012, -0.06),
        at(0.055, 0.012, -0.042),
        0.011,
        8,
        color,
    );
    let tube = [(0.0, 0.012), (0.01, 0.017), (0.11, 0.017)];
    it.turned((at(0.055, 0.017, -0.044), Vec3::Z), &tube, 10, WHITE);
    it.bevelled(
        at(0.055, 0.017, 0.072),
        at(0.04, 0.034, 0.004),
        0.001,
        WHITE,
    );
    it.turned(
        (at(0.055, 0.017, -0.01), Vec3::Z),
        &[(0.0, 0.0178), (0.045, 0.0178)],
        10,
        RED,
    );
}

/// Rolls of paper in a pile, one of them on its holder.
pub(crate) fn toilet_rolls(it: &mut Solid, color: Color) {
    let roll = [(0.0, 0.052), (0.004, 0.056), (0.096, 0.056), (0.1, 0.052)];
    for (x, y) in [(-0.06, 0.0), (0.06, 0.0), (0.0, 0.1)] {
        upright(it, at(x, y, 0.0), &roll, 18, WHITE);
        upright(
            it,
            at(x, y + 0.0995, 0.0),
            &[(0.0, 0.021), (0.0025, 0.021)],
            12,
            [0.45, 0.33, 0.2, 1.0],
        );
    }
    it.bevelled(at(0.0, 0.05, -0.0575), at(0.1, 0.05, 0.004), 0.001, color);
    it.block(at(0.054, 0.155, -0.02), at(0.004, 0.09, 0.06), WHITE);
}

/// Three bottles for the hair.
pub(crate) fn shampoo(it: &mut Solid, color: Color) {
    for (x, high, tone, cap) in [
        (-0.066, 0.2, color, WHITE),
        (0.0, 0.17, WHITE, color),
        (0.064, 0.14, shade(color, 0.5), BRASS),
    ] {
        it.bevelled(
            at(x, high * 0.43, 0.0),
            at(0.056, high * 0.86, 0.036),
            0.012,
            tone,
        );
        upright(
            it,
            at(x, high * 0.84, 0.0),
            &[(0.0, 0.015), (high * 0.16, 0.014)],
            12,
            cap,
        );
        label(it, (x, high * 0.42), -0.0182, (0.032, high * 0.36), CREAM);
        label(
            it,
            (x, high * 0.48),
            -0.0202,
            (0.022, 0.012),
            shade(color, 0.7),
        );
    }
}

/// A bottle of scent with a round stopper.
pub(crate) fn perfume(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.033, 0.0), at(0.075, 0.066, 0.034), 0.01, color);
    it.bevelled(
        at(0.0, 0.028, -0.0165),
        at(0.05, 0.034, 0.003),
        0.001,
        CREAM,
    );
    upright(
        it,
        at(0.0, 0.064, 0.0),
        &[(0.0, 0.012), (0.012, 0.012)],
        12,
        BRASS,
    );
    orb(it, at(0.0, 0.092, 0.0), cube(0.036), 14, PANE);
    it.pipe(
        &[
            at(0.012, 0.07, 0.0),
            at(0.04, 0.074, 0.0),
            at(0.052, 0.062, 0.0),
        ],
        0.003,
        5,
        BRASS,
    );
    orb(
        it,
        at(0.056, 0.048, 0.0),
        at(0.03, 0.036, 0.03),
        10,
        shade(color, 0.5),
    );
}

pub(crate) fn rubber_duck(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.035, 0.01), at(0.08, 0.07, 0.105), 16, color);
    turned(it, at(0.0, 0.05, 0.055), (Vec3::X, 0.7), |it| {
        it.turned(
            (Vec3::ZERO, Vec3::Y),
            &[(0.0, 0.022), (0.03, 0.004)],
            10,
            color,
        );
    });
    orb(it, at(0.0, 0.085, -0.022), cube(0.062), 16, color);
    for x in [-1.0_f32, 1.0] {
        orb(
            it,
            at(x * 0.018, 0.096, -0.046),
            at(0.01, 0.012, 0.008),
            8,
            DARK,
        );
        orb(
            it,
            at(x * 0.037, 0.042, 0.012),
            at(0.018, 0.034, 0.06),
            10,
            shade(color, 0.8),
        );
    }
    it.bevelled(
        at(0.0, 0.082, -0.058),
        at(0.026, 0.009, 0.026),
        0.003,
        [0.8, 0.2, 0.02, 1.0],
    );
}

/// A dryer for hair, on its stand.
pub(crate) fn blow_dryer(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.05), (0.008, 0.05), (0.014, 0.02), (0.03, 0.018)],
        16,
        WHITE,
    );
    it.turned(
        (at(0.0, 0.17, 0.08), -Vec3::Z),
        &[
            (0.0, 0.034),
            (0.02, 0.045),
            (0.07, 0.045),
            (0.12, 0.034),
            (0.16, 0.03),
        ],
        16,
        color,
    );
    it.turned(
        (at(0.0, 0.17, -0.078), -Vec3::Z),
        &[(0.0, 0.026), (0.025, 0.02)],
        12,
        DARK,
    );
    it.turned(
        (at(0.0, 0.17, 0.078), Vec3::Z),
        &[(0.0, 0.033), (0.005, 0.028)],
        14,
        IRON,
    );
    it.bar(at(0.0, 0.02, 0.012), at(0.0, 0.14, 0.03), 0.017, 10, color);
    it.bevelled(at(0.0, 0.1, 0.008), at(0.012, 0.03, 0.01), 0.003, IRON);
    let cord = [
        at(0.0, 0.03, 0.03),
        at(0.04, 0.012, 0.05),
        at(0.08, 0.006, 0.02),
        at(0.07, 0.006, -0.05),
    ];
    it.pipe(&cord, 0.003, 5, RUBBER);
}

/// A brush and a comb.
pub(crate) fn hairbrush(it: &mut Solid, color: Color) {
    turned(it, at(-0.03, 0.03, 0.0), (Vec3::Y, 0.15), |it| {
        orb(it, at(0.0, 0.0, -0.06), at(0.075, 0.02, 0.13), 14, color);
        it.turned(
            (at(0.0, 0.0, -0.005), Vec3::Z),
            &[(0.0, 0.012), (0.03, 0.009), (0.09, 0.012), (0.115, 0.008)],
            10,
            color,
        );
        for (x, z, _) in each(4, 7) {
            it.bar(
                at(x * 0.014, -0.004, -0.06 + z * 0.015),
                at(x * 0.014, -0.029, -0.06 + z * 0.015),
                0.0016,
                4,
                DARK,
            );
        }
    });
    it.bevelled(
        at(0.05, 0.004, 0.0),
        at(0.012, 0.006, 0.18),
        0.002,
        shade(color, 0.5),
    );
    for (z, _, _) in each(26, 1) {
        it.block(
            at(0.068, 0.004, z * 0.0065),
            at(0.026, 0.004, 0.003),
            shade(color, 0.5),
        );
    }
}

/// Scales to stand on.
pub(crate) fn bath_scales(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.12, 0.12) {
        upright(
            it,
            at(x, 0.0, z),
            &[(0.0, 0.015), (0.012, 0.015)],
            8,
            RUBBER,
        );
    }
    it.bevelled(at(0.0, 0.028, 0.0), at(0.31, 0.034, 0.31), 0.01, color);
    for x in [-0.075, 0.075] {
        for (z, _, _) in each(6, 1) {
            patch(
                it,
                (x, 0.03 + z * 0.032),
                0.0455,
                (0.09, 0.016),
                shade(color, 0.6),
            );
        }
    }
    patch(it, (0.0, -0.11), 0.046, (0.12, 0.05), DARK);
    patch(
        it,
        (0.0, -0.11),
        0.048,
        (0.07, 0.024),
        [0.2, 0.55, 0.4, 1.0],
    );
}

/// Folded towels with a sponge and a brush on them.
pub(crate) fn bath_set(it: &mut Solid, color: Color) {
    for number in 0..3_u8 {
        let y = 0.03 + 0.056 * f32::from(number);
        let tone = [color, LINEN, shade(color, 0.6)][usize::from(number)];
        cushion(
            it,
            at(0.0, y, 0.0),
            at(0.3 - 0.01 * f32::from(number), 0.058, 0.22),
            tone,
        );
        it.block(
            at(0.0, y, -0.1105),
            at(0.22, 0.008, 0.003),
            shade(tone, 0.7),
        );
    }
    it.bevelled(at(-0.07, 0.193, 0.0), at(0.1, 0.04, 0.07), 0.008, YELLOW);
    turned(it, at(0.05, 0.185, 0.0), (Vec3::Y, 0.4), |it| {
        it.bevelled(at(0.0, 0.022, 0.0), at(0.05, 0.014, 0.16), 0.005, WOOD);
        for (x, z, _) in each(3, 8) {
            it.bar(
                at(x * 0.013, 0.016, z * 0.014 - 0.012),
                at(x * 0.013, -0.01, z * 0.014 - 0.012),
                0.004,
                4,
                LINEN,
            );
        }
    });
}
