//! What stands before the door of a bar.

use super::bits::{
    BLUE, BRASS, DARK, EARTH, GREEN, PANE, RED, SAND, YELLOW, blades, each, turned, upright,
};
use super::fits::{boxes, cans, labels, orbs, rods};
use super::parts::{PINK, strewn, words};
use super::{IRON, WHITE, WOOD, at};
use crate::glow::{FIRE, GLOW, LANTERN_GLASS};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A rope and a stand for the list.
pub(crate) fn door_rope_and_stand(it: &mut Solid, color: Color) {
    for x in [-0.9_f32, 0.1] {
        upright(
            it,
            at(x, 0.0, 0.0),
            &[
                (0.0, 0.16),
                (0.03, 0.15),
                (0.05, 0.025),
                (0.92, 0.025),
                (0.94, 0.05),
                (1.0, 0.03),
            ],
            14,
            BRASS,
        );
    }
    for step in 0..8_u8 {
        let place = |s: u8| {
            let t = f32::from(s) / 8.0;
            at(-0.9 + t, 0.86 - 0.9 * t * (1.0 - t), 0.0)
        };
        it.bar(place(step), place(step + 1), 0.02, 7, color);
    }
    boxes(it, DARK, &[[0.65, 0.0, 0.05, 0.4, 0.05, 0.36]]);
    boxes(it, DARK, &[[0.65, 0.05, 0.05, 0.08, 1.0, 0.08]]);
    turned(it, at(0.65, 1.1, 0.03), (Vec3::X, -0.35), |it| {
        boxes(it, DARK, &[[0.0, 0.0, 0.0, 0.46, 0.03, 0.36]]);
        boxes(it, WHITE, &[[0.0, 0.03, 0.0, 0.22, 0.006, 0.3]]);
    });
    orbs(it, LANTERN_GLASS, &[[0.8, 1.2, 0.1, 0.06, 0.08, 0.06]]);
}

/// A tall heater with a flame in glass.
pub(crate) fn flame_heater(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.5, 0.62, 0.5]]);
    boxes(it, shade(color, 0.8), &[[0.0, 0.62, 0.0, 0.56, 0.04, 0.56]]);
    for (x, z) in [(-0.2_f32, -0.2_f32), (0.2, -0.2), (-0.2, 0.2), (0.2, 0.2)] {
        rods(it, 0.016, color, &[[x, 0.66, z, x * 0.45, 2.1, z * 0.45]]);
    }
    upright(
        it,
        at(0.0, 0.66, 0.0),
        &[(0.0, 0.07), (1.4, 0.07)],
        10,
        PANE,
    );
    upright(
        it,
        at(0.0, 0.7, 0.0),
        &[(0.0, 0.075), (0.5, 0.072), (0.9, 0.02)],
        7,
        FIRE[0],
    );
    upright(
        it,
        at(0.0, 0.7, 0.0),
        &[(0.0, 0.08), (0.2, 0.074), (0.4, 0.02)],
        7,
        FIRE[2],
    );
    upright(
        it,
        at(0.0, 2.1, 0.0),
        &[(0.0, 0.24), (0.04, 0.24), (0.2, 0.03)],
        4,
        color,
    );
    labels(it, DARK, &[[0.0, 0.35, -0.253, 0.3, 0.3]]);
}

/// A half barrel to smoke by.
pub(crate) fn standing_ashtray_barrel(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.3),
            (0.24, 0.35),
            (0.5, 0.33),
            (0.5, 0.3),
            (0.42, 0.29),
        ],
        14,
        color,
    );
    for y in [0.06_f32, 0.36] {
        let wide = 0.32 + y * 0.085;
        upright(it, at(0.0, y, 0.0), &[(0.0, wide), (0.05, wide)], 14, IRON);
    }
    upright(
        it,
        at(0.0, 0.42, 0.0),
        &[(0.0, 0.295), (0.02, 0.29)],
        14,
        SAND,
    );
    for number in 0..11_u8 {
        let (x, z) = strewn(number);
        rods(
            it,
            0.006,
            WHITE,
            &[[
                x * 0.36 - 0.18,
                0.43,
                z * 0.36 - 0.18,
                x * 0.36 - 0.17,
                0.49,
                z * 0.36 - 0.16,
            ]],
        );
    }
}

/// A chalkboard that says what is on tonight.
pub(crate) fn bar_chalkboard(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(0.0, 0.0, side * 0.24),
            (Vec3::X, -side * 0.2),
            |it| {
                boxes(it, color, &[[0.0, 0.1, 0.0, 0.64, 0.95, 0.02]]);
                boxes(
                    it,
                    WOOD,
                    &[
                        [0.33, 0.0, 0.0, 0.04, 1.12, 0.04],
                        [-0.33, 0.0, 0.0, 0.04, 1.12, 0.04],
                    ],
                );
                boxes(
                    it,
                    WOOD,
                    &[
                        [0.0, 0.07, 0.0, 0.62, 0.04, 0.04],
                        [0.0, 1.05, 0.0, 0.7, 0.05, 0.04],
                    ],
                );
                if side < 0.0 {
                    words(it, at(0.0, 0.92, -0.016), 0.09, "TONIGHT", YELLOW);
                    words(it, at(0.0, 0.74, -0.016), 0.13, "LIVE", WHITE);
                    words(it, at(0.0, 0.57, -0.016), 0.1, "MUSIC", PINK);
                    labels(
                        it,
                        WHITE,
                        &[
                            [0.0, 0.42, -0.013, 0.36, 0.015],
                            [0.0, 0.34, -0.013, 0.42, 0.015],
                            [0.0, 0.26, -0.013, 0.3, 0.015],
                        ],
                    );
                }
            },
        );
    }
}

/// A large arrow with bulbs along its edge.
pub(crate) fn bulb_arrow_sign(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.5, 0.0, 0.03, 0.06, 0.06, 0.5],
            [-0.5, 0.0, 0.03, 0.06, 0.06, 0.5],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.5, 0.06, 0.06, 0.05, 1.2, 0.05],
            [-0.5, 0.06, 0.06, 0.05, 1.2, 0.05],
        ],
    );
    boxes(it, color, &[[0.18, 1.27, 0.0, 0.9, 0.34, 0.1]]);
    it.plate(
        at(-0.42, 1.44, 0.0),
        &[(-0.36, 0.0), (0.18, -0.4), (0.18, 0.4)],
        0.1,
        (color, color),
    );
    for (x, _, _) in each(6, 1) {
        orbs(
            it,
            GLOW,
            &[
                [x * 0.15 + 0.22, 1.32, -0.06, 0.06, 0.06, 0.05],
                [x * 0.15 + 0.22, 1.56, -0.06, 0.06, 0.06, 0.05],
            ],
        );
    }
    for spot in 0..4_u8 {
        orbs(
            it,
            GLOW,
            &[
                [
                    -0.3 - f32::from(spot) * 0.12,
                    1.73 - f32::from(spot) * 0.088,
                    -0.06,
                    0.06,
                    0.06,
                    0.05,
                ],
                [
                    -0.3 - f32::from(spot) * 0.12,
                    1.15 + f32::from(spot) * 0.088,
                    -0.06,
                    0.06,
                    0.06,
                    0.05,
                ],
            ],
        );
    }
}

/// Two half barrels with palms.
pub(crate) fn barrel_planter_pair(it: &mut Solid, color: Color) {
    for x in [-0.55_f32, 0.55] {
        upright(
            it,
            at(x, 0.0, 0.0),
            &[
                (0.0, 0.24),
                (0.2, 0.28),
                (0.42, 0.27),
                (0.42, 0.24),
                (0.36, 0.24),
            ],
            14,
            color,
        );
        for y in [0.05_f32, 0.3] {
            let wide = 0.255 + y * 0.08;
            upright(it, at(x, y, 0.0), &[(0.0, wide), (0.04, wide)], 14, IRON);
        }
        cans(it, EARTH, &[[x, 0.34, 0.0, 0.24, 0.03]]);
        blades(it, at(x, 0.36, 0.0), 22, (0.5, 0.9), 0.06, GREEN);
    }
}

/// Beer kegs with cushions to sit on.
pub(crate) fn keg_seats(it: &mut Solid, color: Color) {
    for (x, z, tone) in [
        (-0.5_f32, 0.0_f32, RED),
        (0.05, 0.15, BLUE),
        (0.52, -0.1, GREEN),
    ] {
        upright(
            it,
            at(x, 0.0, z),
            &[
                (0.0, 0.17),
                (0.03, 0.19),
                (0.1, 0.19),
                (0.12, 0.2),
                (0.14, 0.19),
                (0.38, 0.19),
                (0.4, 0.2),
                (0.42, 0.19),
                (0.5, 0.18),
            ],
            16,
            color,
        );
        upright(
            it,
            at(x, 0.5, z),
            &[(0.0, 0.17), (0.02, 0.19), (0.07, 0.19), (0.09, 0.15)],
            14,
            tone,
        );
    }
}

/// Two posts with a string of bulbs.
pub(crate) fn string_light_posts(it: &mut Solid, color: Color) {
    for x in [-1.9_f32, 1.9] {
        upright(
            it,
            at(x, 0.0, 0.0),
            &[(0.0, 0.2), (0.34, 0.24), (0.34, 0.2), (0.3, 0.2)],
            12,
            shade(color, 1.5),
        );
        cans(it, EARTH, &[[x, 0.29, 0.0, 0.2, 0.02]]);
        cans(it, color, &[[x, 0.3, 0.0, 0.035, 2.1]]);
    }
    for step in 0..12_u8 {
        let place = |s: u8| {
            let t = f32::from(s) / 12.0;
            at(-1.9 + 3.8 * t, 2.36 - 1.5 * t * (1.0 - t), 0.0)
        };
        it.bar(place(step), place(step + 1), 0.006, 5, DARK);
        if step > 0 {
            let p = place(step);
            cans(it, DARK, &[[p.x, p.y - 0.05, 0.0, 0.014, 0.05]]);
            orbs(it, GLOW, &[[p.x, p.y - 0.08, 0.0, 0.06, 0.07, 0.06]]);
        }
    }
}
