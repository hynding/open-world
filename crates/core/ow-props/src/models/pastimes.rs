//! More to play with and to make music on. Each stands on what is under it at zero, its front
//! away from the hand.

use super::bits::{
    BRASS, CREAM, DARK, LINEN, RED, WALNUT, YELLOW, corners, cube, each, gay, knob, label, orb,
    patch, posts, turned, turns, upright, wheel,
};
use super::{IRON, STEEL, WHITE, WOOD, at, lathe};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// A house for dolls with its front open.
pub(crate) fn doll_house(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.01, 0.0),
        at(0.74, 0.02, 0.36),
        0.004,
        [0.1, 0.28, 0.08, 1.0],
    );
    it.block(at(0.0, 0.29, 0.135), at(0.64, 0.54, 0.01), color);
    for x in [-0.315, 0.0, 0.315] {
        it.block(at(x, 0.29, 0.0), at(0.012, 0.54, 0.28), color);
    }
    for y in [0.025, 0.29, 0.555] {
        it.block(at(0.0, y, 0.0), at(0.64, 0.012, 0.28), WOOD);
    }
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 0.18, 0.67, 0.0),
            (Vec3::Z, -side * 0.6),
            |it| {
                it.bevelled(
                    Vec3::ZERO,
                    at(0.45, 0.016, 0.33),
                    0.004,
                    [0.3, 0.06, 0.05, 1.0],
                );
            },
        );
    }
    it.plate(
        at(0.0, 0.56, 0.13),
        &[(-0.31, 0.0), (0.31, 0.0), (0.0, 0.21)],
        0.01,
        (color, color),
    );
    it.bevelled(
        at(0.2, 0.77, 0.05),
        at(0.06, 0.16, 0.06),
        0.004,
        [0.4, 0.14, 0.08, 1.0],
    );
    // Its rooms: a bed, a bath, a table and a sofa.
    for (x, y, tone) in [
        (-0.16, 0.296, [0.55, 0.2, 0.3, 1.0]),
        (0.16, 0.296, [0.3, 0.5, 0.6, 1.0]),
        (-0.16, 0.031, [0.6, 0.5, 0.2, 1.0]),
        (0.16, 0.031, [0.3, 0.45, 0.25, 1.0]),
    ] {
        label(it, (x, y + 0.125), 0.1295, (0.29, 0.24), tone);
        label(
            it,
            (x + 0.05, y + 0.15),
            0.1275,
            (0.06, 0.08),
            [0.5, 0.7, 0.85, 1.0],
        );
    }
    it.bevelled(at(-0.2, 0.32, 0.05), at(0.15, 0.04, 0.09), 0.008, WHITE);
    it.bevelled(at(-0.27, 0.34, 0.05), at(0.01, 0.08, 0.095), 0.003, WALNUT);
    it.bevelled(at(0.18, 0.325, 0.05), at(0.16, 0.055, 0.08), 0.015, WHITE);
    upright(
        it,
        at(-0.17, 0.031, 0.0),
        &[
            (0.0, 0.03),
            (0.006, 0.006),
            (0.06, 0.006),
            (0.062, 0.05),
            (0.07, 0.05),
        ],
        14,
        WOOD,
    );
    it.bevelled(at(0.18, 0.06, 0.06), at(0.17, 0.05, 0.07), 0.012, RED);
    it.bevelled(at(0.18, 0.09, 0.09), at(0.17, 0.08, 0.025), 0.01, RED);
    for (x, tone) in [(0.06, YELLOW), (-0.06, [0.05, 0.2, 0.5, 1.0])] {
        upright(
            it,
            at(x, 0.031, -0.06),
            &[(0.0, 0.026), (0.06, 0.01)],
            10,
            tone,
        );
        orb(
            it,
            at(x, 0.108, -0.06),
            cube(0.036),
            8,
            [0.7, 0.45, 0.32, 1.0],
        );
    }
}

/// A horse on rockers.
pub(crate) fn rocking_horse(it: &mut Solid, color: Color) {
    for x in [-0.13, 0.13] {
        let bow: Vec<Vec3> = (0..9_u8)
            .map(|step| {
                let share = f32::from(step) / 4.0 - 1.0;
                at(x, 0.016 + 0.11 * share * share, 0.44 * share)
            })
            .collect();
        it.pipe(&bow, 0.016, 7, RED);
        for z in [-0.22, 0.22] {
            it.bar(
                at(x, 0.05, z * 1.2),
                at(x * 0.55, 0.4, z * 0.8),
                0.024,
                8,
                color,
            );
        }
    }
    for z in [-0.26, 0.26] {
        it.bevelled(at(0.0, 0.07, z), at(0.26, 0.018, 0.05), 0.004, RED);
    }
    orb(it, at(0.0, 0.45, 0.0), at(0.2, 0.22, 0.56), 16, color);
    it.turned(
        (at(0.0, 0.48, -0.18), at(0.0, 0.9, -0.45)),
        &[(0.0, 0.075), (0.27, 0.05)],
        12,
        color,
    );
    turned(it, at(0.0, 0.76, -0.36), (Vec3::X, -0.5), |it| {
        orb(it, Vec3::ZERO, at(0.1, 0.12, 0.24), 12, color);
        for x in [-1.0_f32, 1.0] {
            it.turned(
                (at(x * 0.03, 0.05, 0.07), Vec3::Y),
                &[(0.0, 0.014), (0.05, 0.002)],
                6,
                color,
            );
            orb(it, at(x * 0.045, 0.02, 0.0), cube(0.018), 6, DARK);
        }
        it.hoop(
            &round(at(0.0, 0.0, -0.05), Vec3::Z, (0.05, 0.057), 12),
            0.005,
            5,
            RED,
        );
    });
    it.bar(at(-0.14, 0.7, -0.28), at(0.14, 0.7, -0.28), 0.012, 7, WOOD);
    for step in 0..7_u8 {
        let share = f32::from(step) / 6.0;
        orb(
            it,
            at(0.0, 0.56 + 0.25 * share, -0.15 - 0.13 * share),
            at(0.035, 0.08, 0.09),
            7,
            LINEN,
        );
    }
    it.pipe(
        &[at(0.0, 0.5, 0.26), at(0.0, 0.48, 0.36), at(0.0, 0.32, 0.38)],
        0.022,
        7,
        LINEN,
    );
    it.bevelled(at(0.0, 0.565, 0.0), at(0.18, 0.04, 0.2), 0.012, RED);
    it.bevelled(at(0.0, 0.6, 0.09), at(0.16, 0.06, 0.03), 0.01, RED);
}

/// A puzzle half done, with its box.
pub(crate) fn jigsaw(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.004, 0.0), at(0.5, 0.008, 0.36), 0.002, WALNUT);
    for (x, z, number) in each(8, 6) {
        if (u16::from(number) * 7 + u16::from(number / 8) * 3) % 11 > 7 && x > -1.0 {
            continue;
        }
        let place = at(-0.05 + x * 0.042, 0.0105, z * 0.042);
        let tone = if z < -1.0 {
            [0.25, 0.5, 0.75, 1.0]
        } else if z < 1.0 {
            color
        } else {
            [0.1, 0.32, 0.1, 1.0]
        };
        let tone = shade(tone, 0.85 + 0.1 * f32::from(number % 4));
        it.block(place, at(0.04, 0.005, 0.04), tone);
        it.block(
            place + at(0.02, 0.0002, 0.0),
            at(0.012, 0.0054, 0.012),
            tone,
        );
    }
    for (x, z, number) in each(2, 4) {
        turned(
            it,
            at(0.19 + x * 0.05, 0.011, 0.0 + z * 0.05),
            (Vec3::Y, f32::from(number) * 1.7),
            |it| {
                it.block(Vec3::ZERO, at(0.034, 0.005, 0.034), gay(number));
            },
        );
    }
    turned(it, at(0.12, 0.09, 0.14), (Vec3::X, 0.25), |it| {
        it.bevelled(Vec3::ZERO, at(0.24, 0.17, 0.035), 0.003, color);
        label(
            it,
            (0.0, 0.0),
            -0.0175,
            (0.21, 0.14),
            [0.25, 0.5, 0.75, 1.0],
        );
        label(
            it,
            (0.0, -0.045),
            -0.0195,
            (0.21, 0.05),
            [0.1, 0.32, 0.1, 1.0],
        );
    });
}

pub(crate) fn toy_plane(it: &mut Solid, color: Color) {
    let nose = at(0.0, 0.075, -0.12);
    it.turned(
        (nose, Vec3::Z),
        &[
            (0.0, 0.026),
            (0.02, 0.034),
            (0.1, 0.032),
            (0.23, 0.012),
            (0.24, 0.006),
        ],
        14,
        color,
    );
    for y in [0.055, 0.125] {
        it.bevelled(
            at(0.0, y, -0.06),
            at(0.34, 0.008, 0.07),
            0.003,
            if y < 0.1 { color } else { shade(color, 0.6) },
        );
        for x in [-0.12, 0.12] {
            it.turned(
                (at(x, y + 0.004, -0.06), Vec3::Y),
                &[(0.0, 0.022), (0.002, 0.022)],
                14,
                WHITE,
            );
        }
    }
    for (x, z) in corners(0.12, 0.022) {
        it.bar(
            at(x, 0.055, z - 0.06),
            at(x, 0.125, z - 0.06),
            0.003,
            5,
            WOOD,
        );
    }
    it.bevelled(at(0.0, 0.08, 0.1), at(0.13, 0.006, 0.04), 0.002, color);
    it.bevelled(
        at(0.0, 0.105, 0.105),
        at(0.006, 0.055, 0.035),
        0.002,
        shade(color, 0.6),
    );
    it.turned(
        (nose + at(0.0, 0.0, 0.002), -Vec3::Z),
        &[(0.0, 0.012), (0.018, 0.004)],
        10,
        YELLOW,
    );
    turned(it, nose - at(0.0, 0.0, 0.008), (Vec3::Z, 0.6), |it| {
        it.bevelled(Vec3::ZERO, at(0.13, 0.015, 0.005), 0.002, WOOD);
    });
    for x in [-0.035, 0.035] {
        it.bar(
            at(x * 0.4, 0.05, -0.07),
            at(x, 0.02, -0.075),
            0.003,
            5,
            STEEL,
        );
        wheel(it, at(x, 0.02, -0.075), (0.02, 0.01), YELLOW);
    }
    orb(
        it,
        at(0.0, 0.112, 0.0),
        cube(0.03),
        10,
        [0.7, 0.45, 0.32, 1.0],
    );
}

pub(crate) fn toy_boat(it: &mut Solid, color: Color) {
    for x in [-0.03, 0.03] {
        it.bevelled(at(x, 0.01, 0.0), at(0.012, 0.02, 0.1), 0.003, WOOD);
    }
    let hull = [
        (0.045, 0.0),
        (0.05, 0.02),
        (0.05, 0.1),
        (0.0, 0.17),
        (-0.05, 0.1),
        (-0.05, 0.02),
        (-0.045, 0.0),
    ];
    turned(
        it,
        at(0.0, 0.045, 0.08),
        (Vec3::X, -std::f32::consts::FRAC_PI_2),
        |it| {
            it.plate(Vec3::ZERO, &hull, 0.05, (WOOD, color));
        },
    );
    it.bar(at(0.0, 0.06, -0.01), at(0.0, 0.29, -0.01), 0.004, 6, WALNUT);
    for (outline, z_way) in [
        ([(0.012, 0.09), (0.095, 0.09), (0.012, 0.275)], 1.0_f32),
        ([(0.012, 0.1), (0.07, 0.1), (0.012, 0.23)], -1.0),
    ] {
        let ring = outline.map(|(z, y)| at(0.0, y, -0.01 + z * z_way));
        it.face_from(at(1.0, 0.1, 0.0), &ring, WHITE);
        it.face_from(at(-1.0, 0.1, 0.0), &ring, WHITE);
    }
    it.block(at(0.0, 0.14, 0.045), at(0.004, 0.02, 0.05), color);
    let flag = [
        at(0.0, 0.29, -0.01),
        at(0.0, 0.27, -0.01),
        at(0.0, 0.28, 0.03),
    ];
    it.face_from(at(1.0, 0.28, 0.0), &flag, RED);
    it.face_from(at(-1.0, 0.28, 0.0), &flag, RED);
}

/// A rabbit of cloth, sitting.
pub(crate) fn plush_rabbit(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.09, 0.0), at(0.15, 0.18, 0.13), 14, color);
    orb(it, at(0.0, 0.085, -0.03), at(0.1, 0.13, 0.09), 12, CREAM);
    orb(it, at(0.0, 0.215, -0.005), at(0.13, 0.12, 0.12), 14, color);
    orb(it, at(0.0, 0.2, -0.055), at(0.06, 0.045, 0.035), 10, CREAM);
    orb(
        it,
        at(0.0, 0.212, -0.071),
        cube(0.012),
        6,
        [0.6, 0.15, 0.2, 1.0],
    );
    for x in [-1.0_f32, 1.0] {
        orb(it, at(x * 0.027, 0.235, -0.058), cube(0.014), 7, DARK);
        turned(it, at(x * 0.03, 0.32, 0.0), (Vec3::Z, -x * 0.2), |it| {
            orb(it, Vec3::ZERO, at(0.042, 0.15, 0.024), 10, color);
            orb(
                it,
                at(0.0, -0.003, -0.008),
                at(0.024, 0.11, 0.014),
                8,
                [0.6, 0.35, 0.36, 1.0],
            );
        });
        orb(
            it,
            at(x * 0.075, 0.115, -0.03),
            at(0.045, 0.1, 0.05),
            9,
            color,
        );
        orb(
            it,
            at(x * 0.05, 0.028, -0.07),
            at(0.06, 0.055, 0.11),
            10,
            color,
        );
        orb(
            it,
            at(x * 0.05, 0.028, -0.121),
            at(0.034, 0.034, 0.012),
            8,
            CREAM,
        );
        orb(
            it,
            at(x * 0.02, 0.158, -0.055),
            at(0.035, 0.03, 0.02),
            8,
            RED,
        );
    }
    orb(it, at(0.0, 0.05, 0.075), cube(0.05), 8, CREAM);
}

/// A table with little players on rods.
pub(crate) fn football_table(it: &mut Solid, color: Color) {
    posts(it, (0.33, 0.6), 0.68, 0.08, shade(color, 0.7));
    it.bevelled(at(0.0, 0.71, 0.0), at(0.72, 0.06, 1.3), 0.008, color);
    it.block(
        at(0.0, 0.742, 0.0),
        at(0.64, 0.006, 1.2),
        [0.04, 0.3, 0.08, 1.0],
    );
    for x in [-0.34, 0.34] {
        it.bevelled(at(x, 0.8, 0.0), at(0.04, 0.16, 1.3), 0.006, color);
    }
    for z in [-0.63, 0.63] {
        it.bevelled(at(0.0, 0.8, z), at(0.64, 0.16, 0.04), 0.006, color);
        it.block(at(0.0, 0.775, z * 0.967), at(0.2, 0.07, 0.006), DARK);
        for (x, _, _) in each(8, 1) {
            orb(
                it,
                at(x * 0.026, 0.893, z),
                cube(0.022),
                6,
                gay((z > 0.0) as u8),
            );
        }
    }
    patch(it, (0.0, 0.0), 0.7455, (0.64, 0.012), WHITE);
    for (_, z, rod) in each(1, 6) {
        let z = z * 0.19;
        let team = rod % 2;
        let side = if team == 0 { 1.0 } else { -1.0 };
        it.bar(
            at(-side * 0.42, 0.85, z),
            at(side * 0.52, 0.85, z),
            0.007,
            6,
            STEEL,
        );
        it.bar(
            at(side * 0.5, 0.85, z),
            at(side * 0.6, 0.85, z),
            0.017,
            8,
            DARK,
        );
        let players = [2_u8, 3, 4, 4, 3, 2][usize::from(rod)];
        for (x, _, _) in each(players, 1) {
            let tone = if team == 0 {
                RED
            } else {
                [0.04, 0.14, 0.45, 1.0]
            };
            it.bevelled(at(x * 0.15, 0.82, z), at(0.034, 0.1, 0.024), 0.004, tone);
            orb(it, at(x * 0.15, 0.885, z), cube(0.03), 6, CREAM);
        }
    }
    orb(it, at(0.05, 0.763, 0.04), cube(0.034), 8, WHITE);
}

/// A table on which a flat puck floats.
pub(crate) fn air_hockey(it: &mut Solid, color: Color) {
    for z in [-0.72, 0.72] {
        it.bevelled(
            at(0.0, 0.35, z),
            at(0.7, 0.7, 0.12),
            0.012,
            shade(color, 0.5),
        );
        it.bevelled(at(0.0, 0.02, z), at(0.8, 0.04, 0.2), 0.008, DARK);
    }
    it.bevelled(at(0.0, 0.73, 0.0), at(1.04, 0.12, 2.04), 0.02, color);
    it.block(at(0.0, 0.792, 0.0), at(0.92, 0.006, 1.92), WHITE);
    for x in [-0.49, 0.49] {
        it.bevelled(at(x, 0.81, 0.0), at(0.06, 0.05, 2.04), 0.01, color);
    }
    for z in [-0.99, 0.99] {
        for x in [-0.33, 0.33] {
            it.bevelled(at(x, 0.81, z), at(0.36, 0.05, 0.06), 0.01, color);
        }
        it.hoop(
            &round(at(0.0, 0.795, z * 0.97), Vec3::Y, (0.2, 0.2), 18),
            0.004,
            4,
            RED,
        );
    }
    patch(it, (0.0, 0.0), 0.7955, (0.92, 0.016), [0.05, 0.2, 0.6, 1.0]);
    it.hoop(
        &round(at(0.0, 0.7955, 0.0), Vec3::Y, (0.18, 0.18), 22),
        0.004,
        4,
        [0.05, 0.2, 0.6, 1.0],
    );
    for (x, z, tone) in [(0.12, -0.6, RED), (-0.1, 0.65, [0.04, 0.35, 0.12, 1.0])] {
        upright(
            it,
            at(x, 0.796, z),
            &[
                (0.0, 0.05),
                (0.02, 0.05),
                (0.026, 0.02),
                (0.06, 0.018),
                (0.068, 0.01),
            ],
            16,
            tone,
        );
    }
    upright(
        it,
        at(-0.05, 0.796, -0.12),
        &[(0.0, 0.04), (0.01, 0.04)],
        18,
        YELLOW,
    );
    for z in [-0.35, 0.35] {
        it.bar(at(-0.5, 0.8, z), at(-0.5, 1.3, z * 0.5), 0.014, 7, STEEL);
    }
    it.bevelled(
        at(-0.5, 1.36, 0.0),
        at(0.08, 0.2, 0.46),
        0.012,
        shade(color, 0.5),
    );
    for x in [-0.542, -0.458] {
        for (z, _, number) in each(2, 1) {
            it.block(
                at(x, 1.36, z * 0.2),
                at(0.004, 0.11, 0.09),
                if number == 0 {
                    RED
                } else {
                    [0.05, 0.6, 0.15, 1.0]
                },
            );
        }
    }
}

/// A hand of cards, with the rest and some chips.
pub(crate) fn playing_cards(it: &mut Solid, color: Color) {
    it.bevelled(
        at(-0.07, 0.012, 0.02),
        at(0.063, 0.024, 0.088),
        0.002,
        WHITE,
    );
    patch(it, (-0.07, 0.02), 0.0245, (0.053, 0.078), color);
    for (index, _, number) in each(5, 1) {
        turned(
            it,
            at(
                0.04 + index * 0.022,
                0.002 + 0.0016 * f32::from(number),
                -0.01 + index.abs() * 0.006,
            ),
            (Vec3::Y, -index * 0.2),
            |it| {
                it.block(Vec3::ZERO, at(0.063, 0.0015, 0.088), WHITE);
                let tone = if number % 2 == 0 { RED } else { DARK };
                for (x, z) in [(-0.02, -0.03), (0.0, 0.0), (0.02, 0.03)] {
                    it.turned(
                        (at(x, 0.0005, z), Vec3::Y),
                        &[(0.0, 0.007), (0.0011, 0.006)],
                        4,
                        tone,
                    );
                }
            },
        );
    }
    for (x, z, high, tone) in [
        (-0.06, -0.06, 6_u8, RED),
        (-0.1, -0.05, 4, [0.04, 0.14, 0.45, 1.0]),
        (-0.02, -0.075, 3, color),
    ] {
        for chip in 0..high {
            let foot = at(x + 0.001 * f32::from(chip % 2), 0.0035 * f32::from(chip), z);
            upright(
                it,
                foot,
                &[(0.0, 0.018), (0.0032, 0.018)],
                14,
                if chip % 2 == 0 {
                    tone
                } else {
                    shade(tone, 1.5)
                },
            );
        }
    }
}

/// The body of a guitar or a violin, lying in the front's plane: two rounds and a waist.
fn body(
    it: &mut Solid,
    foot: Vec3,
    (low, waist, top, high): (f32, f32, f32, f32),
    thick: f32,
    colors: (Color, Color),
) {
    let count = 24_u8;
    let outline: Vec<(f32, f32)> = (0..count)
        .map(|step| {
            let turn = f32::from(step) / f32::from(count) * std::f32::consts::TAU;
            let (sin, cos) = turn.sin_cos();
            let share = 0.5 - 0.5 * cos;
            // Wide below, narrow in its waist, less wide above.
            let wide = if share < 0.55 {
                let into = share / 0.55;
                low + (waist - low) * (into * into)
            } else {
                waist + (top - waist) * ((share - 0.55) / 0.45).sqrt()
            };
            (sin * wide, share * high)
        })
        .collect();
    it.plate(foot, &outline, thick, colors);
}

/// The neck of something with strings: its board, its head, its pegs and the strings.
fn neck(it: &mut Solid, (from, to): (f32, f32), wide: f32, z: f32, pegs: u8, color: Color) {
    it.bevelled(
        at(0.0, f32::midpoint(from, to), z),
        at(wide, to - from, 0.018),
        0.003,
        WALNUT,
    );
    it.bevelled(
        at(0.0, to + 0.05, z + 0.006),
        at(wide * 1.35, 0.11, 0.014),
        0.004,
        color,
    );
    for peg in 0..pegs {
        let side = if peg % 2 == 0 { 1.0 } else { -1.0 };
        let y = to + 0.02 + 0.03 * f32::from(peg / 2);
        it.bar(
            at(0.0, y, z + 0.006),
            at(side * wide * 1.05, y, z + 0.006),
            0.0035,
            5,
            STEEL,
        );
        orb(
            it,
            at(side * wide * 1.15, y, z + 0.006),
            at(0.018, 0.014, 0.01),
            6,
            CREAM,
        );
    }
}

pub(crate) fn ukulele(it: &mut Solid, color: Color) {
    body(
        it,
        at(0.0, 0.0, 0.0),
        (0.085, 0.055, 0.068, 0.24),
        0.06,
        (color, shade(color, 0.5)),
    );
    it.turned(
        (at(0.0, 0.15, -0.03), -Vec3::Z),
        &[(0.0, 0.03), (0.003, 0.028)],
        18,
        CREAM,
    );
    it.turned(
        (at(0.0, 0.15, -0.0325), -Vec3::Z),
        &[(0.0, 0.023), (0.003, 0.023)],
        18,
        DARK,
    );
    it.bevelled(at(0.0, 0.06, -0.034), at(0.07, 0.012, 0.01), 0.002, WALNUT);
    neck(it, (0.2, 0.46), 0.036, -0.03, 4, color);
    for (x, _, _) in each(4, 1) {
        it.bar(
            at(x * 0.008, 0.06, -0.041),
            at(x * 0.007, 0.47, -0.041),
            0.0007,
            3,
            WHITE,
        );
    }
    for fret in 0..9_u8 {
        label(
            it,
            (0.0, 0.24 + 0.024 * f32::from(fret)),
            -0.0395,
            (0.035, 0.002),
            STEEL,
        );
    }
}

pub(crate) fn violin(it: &mut Solid, color: Color) {
    body(
        it,
        at(0.0, 0.0, 0.0),
        (0.1, 0.055, 0.08, 0.35),
        0.035,
        (color, shade(color, 0.45)),
    );
    for side in [-1.0_f32, 1.0] {
        let slit = [
            at(side * 0.036, 0.13, -0.019),
            at(side * 0.03, 0.15, -0.019),
            at(side * 0.03, 0.18, -0.019),
            at(side * 0.022, 0.2, -0.019),
        ];
        it.pipe(&slit, 0.003, 4, DARK);
    }
    it.bevelled(at(0.0, 0.16, -0.032), at(0.045, 0.006, 0.03), 0.002, CREAM);
    it.plate(
        at(0.0, 0.03, -0.03),
        &[(-0.009, 0.0), (0.009, 0.0), (0.02, 0.1), (-0.02, 0.1)],
        0.008,
        (DARK, DARK),
    );
    turned(it, at(0.0, 0.0, 0.0), (Vec3::X, -0.02), |it| {
        neck(it, (0.2, 0.52), 0.026, -0.03, 4, color)
    });
    it.turned(
        (at(-0.01, 0.6, -0.024), Vec3::X),
        &[(0.0, 0.017), (0.02, 0.017)],
        12,
        color,
    );
    orb(it, at(-0.05, 0.03, -0.022), at(0.07, 0.05, 0.016), 10, DARK);
    for (x, _, _) in each(4, 1) {
        it.pipe(
            &[
                at(x * 0.007, 0.12, -0.036),
                at(x * 0.009, 0.16, -0.048),
                at(x * 0.005, 0.52, -0.05),
            ],
            0.0006,
            3,
            STEEL,
        );
    }
    // The bow leans beside it.
    it.bar(
        at(0.14, 0.0, -0.01),
        at(0.13, 0.72, -0.01),
        0.004,
        6,
        WALNUT,
    );
    it.bar(
        at(0.128, 0.03, -0.01),
        at(0.122, 0.71, -0.01),
        0.0025,
        4,
        WHITE,
    );
    it.bevelled(at(0.132, 0.045, -0.01), at(0.02, 0.04, 0.01), 0.002, DARK);
}

/// A trumpet on its peg.
pub(crate) fn trumpet(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.07), (0.01, 0.07), (0.016, 0.01), (0.12, 0.008)],
        16,
        IRON,
    );
    let y = 0.17;
    it.turned(
        (at(0.0, y, -0.03), -Vec3::Z),
        &[
            (0.0, 0.006),
            (0.1, 0.009),
            (0.17, 0.02),
            (0.205, 0.042),
            (0.215, 0.06),
            (0.212, 0.056),
            (0.18, 0.018),
        ],
        20,
        color,
    );
    it.bar(at(0.0, y, 0.0), at(0.0, y, -0.05), 0.0065, 8, color);
    let loops = [
        at(0.0, y, 0.2),
        at(0.0, y, 0.0),
        at(0.0, y, -0.1),
        at(0.0, y - 0.02, -0.13),
        at(0.0, y - 0.055, -0.13),
        at(0.0, y - 0.075, -0.1),
        at(0.0, y - 0.075, 0.08),
        at(0.0, y - 0.055, 0.11),
        at(0.0, y - 0.02, 0.11),
        at(0.0, y, 0.08),
    ];
    it.pipe(&loops, 0.0065, 8, color);
    it.turned(
        (at(0.0, y, 0.2), Vec3::Z),
        &[(0.0, 0.006), (0.03, 0.007), (0.045, 0.014), (0.05, 0.013)],
        12,
        STEEL,
    );
    for (_, z, number) in each(1, 3) {
        let foot = at(0.0, y - 0.1, z * 0.028 - 0.01);
        upright(
            it,
            foot,
            &[(0.0, 0.01), (0.005, 0.0125), (0.13, 0.0125)],
            12,
            shade(color, 1.15),
        );
        let up = if number == 1 { 0.012 } else { 0.022 };
        it.bar(
            foot + Vec3::Y * 0.13,
            foot + Vec3::Y * (0.13 + up),
            0.004,
            6,
            STEEL,
        );
        upright(
            it,
            foot + Vec3::Y * (0.128 + up),
            &[(0.0, 0.009), (0.005, 0.009)],
            10,
            CREAM,
        );
    }
}

pub(crate) fn saxophone(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.12), (0.012, 0.12), (0.018, 0.01)],
        18,
        IRON,
    );
    it.bar(at(0.0, 0.01, 0.0), at(0.0, 0.2, 0.03), 0.007, 6, IRON);
    let tube = [
        at(0.0, 0.72, 0.05),
        at(0.0, 0.5, 0.055),
        at(0.0, 0.25, 0.06),
        at(0.0, 0.14, 0.04),
        at(0.0, 0.1, -0.02),
        at(0.0, 0.14, -0.08),
        at(0.0, 0.24, -0.1),
    ];
    for (step, pair) in tube.windows(2).enumerate() {
        let thick = 0.016 + 0.0052 * step as f32;
        let way = pair[1] - pair[0];
        it.turned(
            (pair[0], way),
            &[(0.0, thick), (way.length(), thick + 0.0052)],
            14,
            color,
        );
        orb(it, pair[1], cube(2.0 * (thick + 0.0052)), 12, color);
    }
    it.turned(
        (at(0.0, 0.24, -0.1), at(0.0, 1.0, -0.12)),
        &[
            (0.0, 0.046),
            (0.1, 0.056),
            (0.17, 0.085),
            (0.168, 0.078),
            (0.08, 0.045),
        ],
        20,
        color,
    );
    it.pipe(
        &[
            at(0.0, 0.72, 0.05),
            at(0.0, 0.78, 0.055),
            at(0.0, 0.8, 0.09),
            at(0.0, 0.785, 0.15),
        ],
        0.011,
        8,
        color,
    );
    it.bar(at(0.0, 0.788, 0.14), at(0.0, 0.76, 0.21), 0.0125, 8, DARK);
    for key in 0..8_u8 {
        let y = 0.24 + 0.056 * f32::from(key);
        let z = 0.03 - 0.0002 * f32::from(key);
        it.turned(
            (at(0.0, y, z + 0.006), -Vec3::Z),
            &[(0.0, 0.017), (0.012, 0.018), (0.015, 0.012)],
            12,
            shade(color, 1.3),
        );
        orb(it, at(0.026, y + 0.012, z + 0.012), cube(0.014), 6, CREAM);
    }
    it.bar(
        at(0.024, 0.22, 0.045),
        at(0.02, 0.68, 0.045),
        0.003,
        5,
        STEEL,
    );
}

/// An electric guitar on its stand.
pub(crate) fn electric_guitar(it: &mut Solid, color: Color) {
    let shape = [
        (-0.12, 0.02),
        (-0.04, 0.0),
        (0.06, 0.005),
        (0.14, 0.05),
        (0.15, 0.14),
        (0.105, 0.22),
        (0.11, 0.3),
        (0.15, 0.39),
        (0.1, 0.4),
        (0.03, 0.34),
        (-0.03, 0.34),
        (-0.1, 0.42),
        (-0.15, 0.42),
        (-0.12, 0.3),
        (-0.115, 0.21),
        (-0.16, 0.12),
    ];
    it.plate(at(0.0, 0.1, 0.0), &shape, 0.045, (color, shade(color, 0.6)));
    let guard = [
        (-0.02, 0.06),
        (0.1, 0.08),
        (0.08, 0.2),
        (0.085, 0.3),
        (-0.03, 0.3),
        (-0.07, 0.22),
    ];
    it.plate(at(0.0, 0.1, -0.0235), &guard, 0.004, (WHITE, WHITE));
    for y in [0.2, 0.27, 0.34] {
        it.bevelled(at(0.0, y, -0.028), at(0.08, 0.024, 0.012), 0.004, DARK);
    }
    it.bevelled(at(0.0, 0.15, -0.028), at(0.085, 0.022, 0.014), 0.003, STEEL);
    for (x, y) in [(0.07, 0.19), (0.095, 0.24), (0.1, 0.17)] {
        knob(it, (x, y), -0.025, 0.012, CREAM);
    }
    neck(it, (0.38, 0.86), 0.05, -0.026, 6, color);
    for fret in 0..14_u8 {
        label(
            it,
            (0.0, 0.44 + 0.029 * f32::from(fret)),
            -0.035,
            (0.048, 0.003),
            STEEL,
        );
    }
    for (x, _, _) in each(6, 1) {
        it.bar(
            at(x * 0.0085, 0.15, -0.038),
            at(x * 0.007, 0.87, -0.038),
            0.0007,
            3,
            STEEL,
        );
    }
    for x in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(x * 0.15, 0.006, -0.1),
                at(x * 0.1, 0.09, -0.05),
                at(x * 0.1, 0.12, 0.05),
                at(x * 0.02, 0.45, 0.06),
            ],
            0.009,
            6,
            DARK,
        );
    }
    it.pipe(
        &[
            at(0.0, 0.006, 0.2),
            at(0.0, 0.45, 0.06),
            at(0.0, 0.62, 0.03),
        ],
        0.009,
        6,
        DARK,
    );
}

pub(crate) fn amplifier(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.25, 0.0), at(0.52, 0.48, 0.26), 0.012, color);
    label(
        it,
        (0.0, 0.21),
        -0.1305,
        (0.46, 0.34),
        [0.2, 0.17, 0.12, 1.0],
    );
    it.turned(
        (at(0.0, 0.21, -0.1315), -Vec3::Z),
        &[(0.0, 0.15), (0.004, 0.148)],
        26,
        [0.12, 0.1, 0.07, 1.0],
    );
    it.turned(
        (at(0.0, 0.21, -0.135), -Vec3::Z),
        &[(0.0, 0.05), (0.006, 0.03)],
        18,
        DARK,
    );
    label(it, (0.0, 0.435), -0.1305, (0.46, 0.06), STEEL);
    for (x, _, number) in each(7, 1) {
        knob(
            it,
            (x * 0.055, 0.435),
            -0.132,
            0.013,
            if number == 0 { RED } else { DARK },
        );
    }
    label(it, (-0.14, 0.345), -0.1335, (0.12, 0.03), CREAM);
    it.pipe(
        &[
            at(-0.1, 0.49, 0.0),
            at(-0.08, 0.53, 0.0),
            at(0.08, 0.53, 0.0),
            at(0.1, 0.49, 0.0),
        ],
        0.012,
        7,
        DARK,
    );
    for (x, z) in corners(0.22, 0.09) {
        upright(it, at(x, 0.0, z), &[(0.0, 0.018), (0.014, 0.018)], 8, DARK);
        it.bevelled(
            at(x * 1.13, 0.47, z * 1.35),
            at(0.036, 0.036, 0.036),
            0.008,
            BRASS,
        );
    }
}

/// A keyboard on its crossed stand.
pub(crate) fn synthesizer(it: &mut Solid, color: Color) {
    for z in [-0.09, 0.09] {
        it.bar(at(-0.36, 0.02, z), at(0.36, 0.74, z), 0.015, 7, IRON);
        it.bar(at(0.36, 0.02, z), at(-0.36, 0.74, z), 0.015, 7, IRON);
    }
    for x in [-0.36, 0.36] {
        it.bar(at(x, 0.02, -0.2), at(x, 0.02, 0.2), 0.018, 7, IRON);
        it.bar(at(x, 0.74, -0.14), at(x, 0.74, 0.14), 0.015, 7, IRON);
    }
    it.bevelled(at(0.0, 0.795, 0.0), at(1.0, 0.08, 0.32), 0.01, color);
    // Whoever plays stands before it.
    for (x, _, _) in each(28, 1) {
        it.block(at(x * 0.034, 0.84, -0.08), at(0.032, 0.014, 0.14), WHITE);
    }
    for (x, _, number) in each(27, 1) {
        if ![2, 6].contains(&(number % 7)) {
            it.block(at(x * 0.034, 0.852, -0.05), at(0.018, 0.016, 0.085), DARK);
        }
    }
    patch(
        it,
        (0.0, 0.085),
        0.8355,
        (0.24, 0.07),
        [0.1, 0.35, 0.45, 1.0],
    );
    for (x, _, number) in each(8, 1) {
        let side = if number < 4 { -0.14 } else { 0.14 };
        upright(
            it,
            at(side + x * 0.055, 0.834, 0.085),
            &[(0.0, 0.014), (0.016, 0.012)],
            8,
            if number % 3 == 0 { RED } else { STEEL },
        );
    }
}

/// A microphone on a stand.
pub(crate) fn microphone(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.14), (0.018, 0.14), (0.035, 0.03), (0.05, 0.014)],
        20,
        IRON,
    );
    lathe(
        it,
        &[
            (0.04, 0.012),
            (0.9, 0.012),
            (0.905, 0.016),
            (0.94, 0.016),
            (0.945, 0.008),
            (1.45, 0.008),
        ],
        10,
        STEEL,
    );
    turned(it, at(0.0, 1.46, 0.0), (Vec3::X, -0.9), |it| {
        it.turned(
            (at(0.0, -0.12, 0.0), Vec3::Y),
            &[(0.0, 0.012), (0.12, 0.018), (0.15, 0.024)],
            12,
            color,
        );
        orb(it, at(0.0, 0.055, 0.0), at(0.058, 0.068, 0.058), 14, STEEL);
        it.turned(
            (at(0.0, 0.042, 0.0), Vec3::Y),
            &[(0.0, 0.0305), (0.01, 0.0305)],
            14,
            BRASS,
        );
    });
    let cord: Vec<Vec3> = (0..10_u8)
        .map(|step| {
            let turn = f32::from(step) * 0.9;
            at(
                turn.sin() * 0.022,
                1.36 - 0.14 * f32::from(step),
                turn.cos() * 0.022 + 0.004,
            )
        })
        .collect();
    it.pipe(&cord, 0.004, 5, DARK);
}

/// Two drums for the hands.
pub(crate) fn bongos(it: &mut Solid, color: Color) {
    for (x, radius) in [(-0.105_f32, 0.095), (0.1, 0.08)] {
        let foot = at(x, 0.0, 0.0);
        upright(it, foot, &[(0.0, radius * 0.78), (0.17, radius)], 18, color);
        upright(
            it,
            foot,
            &[(0.16, radius * 1.05), (0.185, radius * 1.05)],
            18,
            BRASS,
        );
        upright(
            it,
            foot,
            &[(0.02, radius * 0.86), (0.035, radius * 0.88)],
            18,
            BRASS,
        );
        upright(
            it,
            foot + Vec3::Y * 0.182,
            &[(0.0, radius * 0.98), (0.008, radius * 0.94)],
            18,
            CREAM,
        );
        for (sin, cos, _) in turns(5) {
            it.bar(
                foot + at(sin * radius * 0.92, 0.02, cos * radius * 0.92),
                foot + at(sin * radius * 1.09, 0.17, cos * radius * 1.09),
                0.004,
                5,
                STEEL,
            );
        }
    }
    it.bevelled(at(0.0, 0.1, 0.0), at(0.06, 0.06, 0.05), 0.008, WALNUT);
}
