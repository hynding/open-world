//! Things with a plug or a spring, and small treasures. Each stands on what is under it at zero,
//! its front away from the hand.

use super::bits::{
    BRASS, CREAM, DARK, LINEN, PANE, RED, WALNUT, YELLOW, corners, cube, each, gay, knob, label,
    legs, orb, patch, screen, turned, turns, upright,
};
use super::{IRON, RUBBER, STEEL, WHITE, at, lathe};
use crate::glow::{GLOW, LAVA};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

const LIT: Color = [0.1, 0.3, 0.46, 1.0];

/// A tablet on a small stand.
pub(crate) fn tablet(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.008, 0.02), at(0.14, 0.016, 0.1), 0.004, STEEL);
    turned(it, at(0.0, 0.1, 0.0), (Vec3::X, 0.28), |it| {
        it.bevelled(at(0.0, 0.0, 0.006), at(0.25, 0.175, 0.008), 0.003, color);
        screen(it, at(0.0, 0.0, 0.0), (0.246, 0.171), LIT);
        for (x, y, number) in each(5, 3) {
            label(
                it,
                (x * 0.042, y * 0.042),
                -0.0125,
                (0.026, 0.026),
                gay(number),
            );
        }
    });
    it.bar(at(0.0, 0.012, 0.045), at(0.0, 0.09, 0.016), 0.008, 7, STEEL);
}

/// A game console with its two controllers.
pub(crate) fn game_console(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.035, 0.06), at(0.3, 0.06, 0.22), 0.012, color);
    it.block(at(0.0, 0.036, 0.06), at(0.302, 0.008, 0.222), DARK);
    label(it, (0.1, 0.05), -0.051, (0.04, 0.006), [0.1, 0.5, 0.9, 1.0]);
    legs(it, (0.12, 0.08), (0.0, 0.02), 0.012, RUBBER);
    for (x, tone) in [(-0.09_f32, color), (0.09, shade(color, 0.4))] {
        turned(it, at(x, 0.022, -0.12), (Vec3::Y, x * 2.0), |it| {
            it.bevelled(Vec3::ZERO, at(0.1, 0.026, 0.055), 0.01, tone);
            for side in [-1.0_f32, 1.0] {
                turned(
                    it,
                    at(side * 0.048, 0.0, 0.028),
                    (Vec3::Y, side * 0.35),
                    |it| {
                        orb(it, Vec3::ZERO, at(0.036, 0.03, 0.085), 10, tone);
                    },
                );
                upright(
                    it,
                    at(side * 0.022, 0.012, 0.012),
                    &[(0.0, 0.006), (0.008, 0.005), (0.009, 0.009), (0.013, 0.008)],
                    10,
                    DARK,
                );
            }
            for (sin, cos, number) in turns(4) {
                orb(
                    it,
                    at(0.036 + sin * 0.009, 0.014, -0.008 + cos * 0.009),
                    at(0.008, 0.005, 0.008),
                    6,
                    gay(number),
                );
            }
            it.block(at(-0.036, 0.0145, -0.008), at(0.022, 0.004, 0.007), DARK);
            it.block(at(-0.036, 0.0145, -0.008), at(0.007, 0.0042, 0.022), DARK);
        });
    }
}

/// A printer with a page coming out.
pub(crate) fn printer(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.09, 0.02), at(0.42, 0.16, 0.32), 0.015, color);
    it.bevelled(
        at(0.0, 0.181, 0.02),
        at(0.4, 0.03, 0.29),
        0.008,
        shade(color, 0.7),
    );
    label(it, (0.0, 0.075), -0.1405, (0.32, 0.05), DARK);
    it.bevelled(
        at(0.0, 0.048, -0.2),
        at(0.3, 0.008, 0.14),
        0.003,
        shade(color, 0.7),
    );
    it.block(at(0.0, 0.058, -0.17), at(0.21, 0.002, 0.18), WHITE);
    for (_, z, number) in each(1, 5) {
        it.block(
            at(-0.01 * f32::from(number % 2), 0.0595, -0.19 + z * 0.02),
            at(0.15, 0.0014, 0.006),
            DARK,
        );
    }
    turned(it, at(0.0, 0.25, 0.17), (Vec3::X, 0.35), |it| {
        it.bevelled(
            at(0.0, 0.0, 0.004),
            at(0.24, 0.16, 0.006),
            0.002,
            shade(color, 0.7),
        );
        it.block(at(0.0, 0.03, -0.003), at(0.21, 0.18, 0.006), WHITE);
    });
    label(it, (0.13, 0.145), -0.1405, (0.08, 0.03), LIT);
    for (x, _, number) in each(4, 1) {
        knob(it, (-0.1 + x * 0.03, 0.145), -0.139, 0.008, gay(number));
    }
    it.block(at(0.0, 0.005, 0.02), at(0.38, 0.012, 0.28), DARK);
}

/// A computer with its screen, its keys and its mouse.
pub(crate) fn desktop_computer(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.006, 0.1), at(0.22, 0.012, 0.17), 0.004, STEEL);
    it.bevelled(at(0.0, 0.11, 0.14), at(0.05, 0.2, 0.02), 0.005, STEEL);
    screen(it, at(0.0, 0.31, 0.11), (0.56, 0.34), LIT);
    it.bevelled(at(0.0, 0.31, 0.124), at(0.54, 0.32, 0.016), 0.005, color);
    label(it, (-0.13, 0.33), 0.0965, (0.22, 0.2), WHITE);
    label(it, (0.13, 0.37), 0.0965, (0.2, 0.12), YELLOW);
    for (_, y, number) in each(1, 6) {
        label(
            it,
            (-0.13 - 0.01 * f32::from(number % 3), 0.33 + y * 0.028),
            0.0945,
            (0.16, 0.009),
            DARK,
        );
    }
    it.bevelled(at(-0.03, 0.01, -0.09), at(0.4, 0.016, 0.13), 0.004, WHITE);
    for (x, z, _) in each(12, 4) {
        patch(
            it,
            (-0.03 + x * 0.031, -0.09 + z * 0.028),
            0.0185,
            (0.025, 0.022),
            shade(color, 0.6),
        );
    }
    orb(it, at(0.23, 0.018, -0.09), at(0.06, 0.036, 0.1), 12, WHITE);
    it.bevelled(at(0.36, 0.2, 0.04), at(0.16, 0.4, 0.36), 0.008, color);
    label(it, (0.36, 0.34), -0.1405, (0.12, 0.02), DARK);
    knob(it, (0.36, 0.27), -0.14, 0.012, STEEL);
}

/// A projector for films.
pub(crate) fn projector(it: &mut Solid, color: Color) {
    legs(it, (0.12, 0.09), (0.0, 0.03), 0.01, RUBBER);
    it.bevelled(at(0.0, 0.075, 0.0), at(0.3, 0.1, 0.23), 0.015, color);
    it.turned(
        (at(-0.07, 0.075, -0.11), -Vec3::Z),
        &[(0.0, 0.042), (0.03, 0.042), (0.03, 0.034), (0.012, 0.03)],
        18,
        IRON,
    );
    knob(it, (-0.07, 0.075), -0.12, 0.028, PANE);
    for (x, _, _) in each(6, 1) {
        label(it, (0.08 + x * 0.014, 0.075), -0.1155, (0.006, 0.05), DARK);
    }
    for (x, z, _) in each(3, 2) {
        upright(
            it,
            at(0.07 + x * 0.03, 0.124, 0.04 + z * 0.03),
            &[(0.0, 0.009), (0.004, 0.008)],
            8,
            DARK,
        );
    }
    patch(it, (-0.07, 0.0), 0.1255, (0.05, 0.02), STEEL);
}

/// A small aircraft with four rotors and a camera.
pub(crate) fn drone(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.075, 0.0), at(0.11, 0.05, 0.19), 0.015, color);
    it.bevelled(at(0.0, 0.103, 0.01), at(0.07, 0.014, 0.12), 0.005, DARK);
    for (x, z) in corners(0.15, 0.14) {
        it.bar(
            at(x * 0.3, 0.08, z * 0.5),
            at(x, 0.09, z),
            0.009,
            7,
            shade(color, 0.6),
        );
        upright(
            it,
            at(x, 0.075, z),
            &[(0.0, 0.016), (0.035, 0.016), (0.042, 0.006)],
            10,
            IRON,
        );
        turned(it, at(x, 0.116, z), (Vec3::Y, x * 9.0 + z * 4.0), |it| {
            for side in [-1.0_f32, 1.0] {
                it.block(
                    at(side * 0.045, 0.001, 0.0),
                    at(0.09, 0.0025, 0.014),
                    RUBBER,
                );
            }
        });
        it.bar(
            at(x * 0.5, 0.06, z * 0.6),
            at(x * 0.6, 0.0, z * 0.7),
            0.005,
            6,
            RUBBER,
        );
    }
    orb(it, at(0.0, 0.05, -0.095), cube(0.036), 10, IRON);
    knob(it, (0.0, 0.05), -0.108, 0.01, PANE);
}

/// A lamp with drops of wax that rise in it.
pub(crate) fn lava_lamp(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.06), (0.05, 0.035), (0.1, 0.046)], 18, STEEL);
    lathe(it, &[(0.1, 0.045), (0.16, 0.054), (0.3, 0.032)], 18, LAVA);
    lathe(it, &[(0.3, 0.034), (0.35, 0.022), (0.354, 0.0)], 18, STEEL);
    for (sin, y, size) in [
        (0.6_f32, 0.13_f32, 0.05),
        (-0.8, 0.18, 0.036),
        (0.3, 0.22, 0.03),
        (-0.2, 0.27, 0.022),
    ] {
        let cos = -(1.0 - sin * sin).sqrt();
        let out = 0.054 - (y - 0.16).max(0.0) * 0.157 - 0.008;
        orb(
            it,
            at(sin * out, y, cos * out),
            at(size, size * 1.2, size * 0.7),
            10,
            color,
        );
    }
}

/// A lamp with a jointed arm for a desk.
pub(crate) fn desk_lamp(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.085), (0.014, 0.085), (0.03, 0.03), (0.036, 0.014)],
        20,
        color,
    );
    let elbow = at(0.0, 0.25, 0.09);
    let neck = at(0.0, 0.42, -0.07);
    for x in [-0.012, 0.012] {
        it.bar(at(x, 0.03, 0.0), at(x, 0.25, 0.09), 0.004, 6, STEEL);
        it.bar(at(x, 0.25, 0.09), at(x, 0.42, -0.07), 0.004, 6, STEEL);
    }
    for joint in [elbow, neck] {
        it.bar(
            joint - Vec3::X * 0.02,
            joint + Vec3::X * 0.02,
            0.012,
            8,
            color,
        );
    }
    let way = at(0.0, -0.75, -0.6);
    it.turned(
        (neck, way),
        &[
            (0.0, 0.022),
            (0.04, 0.03),
            (0.12, 0.07),
            (0.12, 0.066),
            (0.05, 0.028),
        ],
        18,
        color,
    );
    let bulb = neck + way.normalize_or(Vec3::Y) * 0.095;
    orb(it, bulb, cube(0.06), 10, GLOW);
}

/// A telephone to carry, on its charger.
pub(crate) fn mobile_phone(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.04), (0.008, 0.04), (0.012, 0.034)], 18, WHITE);
    turned(it, at(0.0, 0.086, 0.004), (Vec3::X, 0.3), |it| {
        it.bevelled(at(0.0, 0.0, 0.005), at(0.074, 0.152, 0.007), 0.003, color);
        screen_of_phone(it);
        for (x, z) in [(-0.02, 0.05), (-0.02, 0.03)] {
            it.turned(
                (at(x, z, 0.008), Vec3::Z),
                &[(0.0, 0.008), (0.003, 0.007)],
                10,
                DARK,
            );
        }
    });
    it.bevelled(at(0.0, 0.026, 0.024), at(0.03, 0.04, 0.014), 0.004, WHITE);
}

fn screen_of_phone(it: &mut Solid) {
    it.bevelled(Vec3::ZERO, at(0.072, 0.15, 0.006), 0.002, DARK);
    label(it, (0.0, 0.0), -0.003, (0.066, 0.138), LIT);
    label(it, (0.0, 0.045), -0.0045, (0.045, 0.018), WHITE);
    for (x, y, number) in each(4, 3) {
        label(
            it,
            (x * 0.0155, -0.025 + y * 0.018),
            -0.0045,
            (0.011, 0.011),
            gay(number),
        );
    }
}

/// A ball of glass with a house in the snow.
pub(crate) fn snow_globe(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.055), (0.01, 0.058), (0.03, 0.045), (0.036, 0.042)],
        20,
        color,
    );
    label(it, (0.0, 0.018), -0.0545, (0.05, 0.012), BRASS);
    lathe(
        it,
        &[(0.036, 0.04), (0.046, 0.038), (0.054, 0.02)],
        16,
        WHITE,
    );
    it.block(at(0.008, 0.062, 0.0), at(0.03, 0.026, 0.026), RED);
    let gable = [(-0.02, 0.0), (0.02, 0.0), (0.0, 0.018)];
    it.plate(at(0.008, 0.075, 0.0), &gable, 0.032, (WHITE, WHITE));
    label(it, (0.008, 0.058), -0.014, (0.008, 0.014), YELLOW);
    upright(
        it,
        at(-0.02, 0.05, -0.008),
        &[(0.0, 0.012), (0.03, 0.0)],
        8,
        [0.04, 0.16, 0.06, 1.0],
    );
    for (sin, cos, number) in turns(9) {
        let y = 0.075 + 0.007 * f32::from(number * 4 % 7);
        orb(it, at(sin * 0.034, y, cos * 0.034), cube(0.004), 4, WHITE);
    }
    // Glass shows as three rings.
    let middle = at(0.0, 0.082, 0.0);
    for (axis, turn) in [
        (Vec3::X, 0.0),
        (Vec3::Z, 0.0),
        (at(1.0, 0.0, 1.0), 0.0),
        (at(1.0, 0.0, -1.0), 0.0),
    ] {
        let axis = axis.normalize_or(Vec3::X) + Vec3::Y * turn;
        it.hoop(&round(middle, axis, (0.05, 0.05), 18), 0.0012, 4, PANE);
    }
    it.hoop(&round(middle, Vec3::Y, (0.05, 0.05), 20), 0.0012, 4, PANE);
}

/// A box with a dancer who turns to its tune.
pub(crate) fn music_box(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.035, 0.0), at(0.18, 0.07, 0.13), 0.005, color);
    it.bevelled(
        at(0.0, 0.0705, 0.0),
        at(0.16, 0.006, 0.11),
        0.001,
        [0.4, 0.03, 0.08, 1.0],
    );
    turned(it, at(0.0, 0.07, 0.065), (Vec3::X, 0.2), |it| {
        it.bevelled(at(0.0, 0.065, 0.006), at(0.18, 0.13, 0.012), 0.004, color);
        label(it, (0.0, 0.065), -0.001, (0.14, 0.09), PANE);
    });
    it.bar(at(0.0, 0.073, 0.0), at(0.0, 0.095, 0.0), 0.002, 5, BRASS);
    upright(
        it,
        at(0.0, 0.095, 0.0),
        &[
            (0.0, 0.004),
            (0.02, 0.005),
            (0.021, 0.03),
            (0.028, 0.008),
            (0.045, 0.008),
        ],
        12,
        WHITE,
    );
    orb(
        it,
        at(0.0, 0.15, 0.0),
        cube(0.016),
        8,
        [0.7, 0.45, 0.32, 1.0],
    );
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.007, 0.136, 0.0),
                at(side * 0.024, 0.152, 0.0),
                at(side * 0.004, 0.172, 0.0),
            ],
            0.002,
            5,
            [0.7, 0.45, 0.32, 1.0],
        );
    }
    it.bar(at(0.09, 0.035, 0.0), at(0.105, 0.035, 0.0), 0.003, 5, BRASS);
    it.bevelled(at(0.108, 0.035, 0.0), at(0.005, 0.03, 0.012), 0.002, BRASS);
    for (x, _, _) in each(3, 1) {
        label(it, (x * 0.05, 0.035), -0.0655, (0.036, 0.036), BRASS);
    }
}

/// A clock for the shelf over a fire.
pub(crate) fn mantel_clock(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.015, 0.0), at(0.34, 0.03, 0.13), 0.006, color);
    let shape: Vec<(f32, f32)> = [
        (-0.15, 0.0),
        (0.15, 0.0),
        (0.13, 0.05),
        (0.09, 0.09),
        (0.07, 0.16),
        (0.0, 0.19),
        (-0.07, 0.16),
        (-0.09, 0.09),
        (-0.13, 0.05),
    ]
    .to_vec();
    it.plate(at(0.0, 0.03, 0.0), &shape, 0.1, (color, shade(color, 0.7)));
    it.turned(
        (at(0.0, 0.125, -0.05), -Vec3::Z),
        &[(0.0, 0.068), (0.008, 0.062)],
        22,
        BRASS,
    );
    it.turned(
        (at(0.0, 0.125, -0.057), -Vec3::Z),
        &[(0.0, 0.056), (0.0035, 0.056)],
        22,
        CREAM,
    );
    for (sin, cos, _) in turns(12) {
        label(
            it,
            (sin * 0.046, 0.125 + cos * 0.046),
            -0.0615,
            (0.005, 0.005),
            DARK,
        );
    }
    it.bar(
        at(0.0, 0.125, -0.0645),
        at(0.02, 0.145, -0.0645),
        0.002,
        4,
        DARK,
    );
    it.bar(
        at(0.0, 0.125, -0.0645),
        at(-0.008, 0.163, -0.0645),
        0.0016,
        4,
        DARK,
    );
}

/// An open box with rings and pearls.
pub(crate) fn jewellery_box(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.04, 0.0), at(0.24, 0.08, 0.16), 0.006, color);
    it.bevelled(
        at(0.0, 0.0805, 0.0),
        at(0.215, 0.006, 0.135),
        0.001,
        [0.3, 0.02, 0.06, 1.0],
    );
    turned(it, at(0.0, 0.08, 0.08), (Vec3::X, 0.25), |it| {
        it.bevelled(at(0.0, 0.08, 0.008), at(0.24, 0.16, 0.016), 0.005, color);
        label(it, (0.0, 0.08), -0.001, (0.2, 0.12), PANE);
    });
    for y in [0.022, 0.054] {
        label(it, (0.0, y), -0.0805, (0.22, 0.026), shade(color, 1.4));
        knob(it, (0.0, y), -0.082, 0.006, BRASS);
    }
    for (sin, cos, _) in turns(14) {
        orb(
            it,
            at(-0.05 + sin * 0.034, 0.088, cos * 0.044),
            cube(0.0125),
            6,
            WHITE,
        );
    }
    for (x, z, tone) in [
        (0.04, 0.03, RED),
        (0.08, 0.03, [0.05, 0.2, 0.7, 1.0]),
        (0.04, -0.03, [0.05, 0.45, 0.2, 1.0]),
        (0.08, -0.03, PANE),
    ] {
        it.hoop(
            &round(at(x, 0.09, z), Vec3::Z, (0.01, 0.01), 12),
            0.002,
            5,
            BRASS,
        );
        it.bevelled(at(x, 0.1025, z), cube(0.008), 0.002, tone);
    }
}

/// An old typewriter with a page in it.
pub(crate) fn typewriter(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.035, 0.0), at(0.32, 0.06, 0.34), 0.012, color);
    it.bevelled(at(0.0, 0.1, 0.08), at(0.3, 0.1, 0.17), 0.02, color);
    label(it, (0.0, 0.11), -0.006, (0.12, 0.02), BRASS);
    for row in 0..4_u8 {
        let share = f32::from(row);
        for (x, _, _) in each(10, 1) {
            let place = at(
                x * 0.026 + 0.006 * (share - 1.5),
                0.064 + 0.012 * share,
                -0.14 + 0.033 * share,
            );
            upright(it, place, &[(0.0, 0.0095), (0.007, 0.0095)], 8, CREAM);
        }
    }
    it.bevelled(at(0.0, 0.066, -0.163), at(0.16, 0.012, 0.014), 0.003, DARK);
    it.bar(
        at(-0.18, 0.165, 0.11),
        at(0.18, 0.165, 0.11),
        0.022,
        14,
        RUBBER,
    );
    for x in [-0.185, 0.185] {
        it.turned(
            (at(x - 0.008, 0.165, 0.11), Vec3::X),
            &[(0.0, 0.026), (0.016, 0.026)],
            12,
            IRON,
        );
    }
    it.bar(
        at(-0.18, 0.185, 0.09),
        at(-0.21, 0.21, 0.03),
        0.004,
        6,
        STEEL,
    );
    it.block(at(0.0, 0.25, 0.13), at(0.21, 0.17, 0.002), WHITE);
    for (_, y, number) in each(1, 4) {
        label(
            it,
            (0.01 * f32::from(number % 3), 0.265 + y * 0.022),
            0.129,
            (0.16, 0.005),
            DARK,
        );
    }
    legs(it, (0.14, 0.15), (0.0, 0.01), 0.012, RUBBER);
}

/// A model of a ship under sail.
pub(crate) fn model_ship(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.012, 0.0), at(0.26, 0.024, 0.08), 0.005, WALNUT);
    for x in [-0.07, 0.07] {
        it.bar(at(x, 0.02, 0.0), at(x, 0.06, 0.0), 0.004, 6, BRASS);
    }
    let hull = [
        (-0.17, 0.045),
        (-0.13, 0.0),
        (0.12, 0.0),
        (0.17, 0.055),
        (0.0, 0.035),
    ];
    it.plate(
        at(0.0, 0.055, 0.0),
        &hull,
        0.045,
        (color, shade(color, 0.7)),
    );
    it.plate(
        at(0.0, 0.055, 0.0),
        &[
            (-0.13, 0.004),
            (0.12, 0.004),
            (0.14, 0.024),
            (-0.145, 0.024),
        ],
        0.05,
        (CREAM, CREAM),
    );
    it.bevelled(at(-0.13, 0.105, 0.0), at(0.07, 0.025, 0.042), 0.003, WALNUT);
    it.bar(
        at(0.15, 0.105, 0.0),
        at(0.225, 0.135, 0.0),
        0.003,
        5,
        WALNUT,
    );
    for (x, high) in [(-0.09, 0.29), (0.0, 0.34), (0.09, 0.3)] {
        it.bar(at(x, 0.09, 0.0), at(x, high, 0.0), 0.003, 6, WALNUT);
        let rise = (high - 0.13) / 3.0;
        for sail in 0..3_u8 {
            let share = f32::from(sail);
            let (low, wide) = (0.125 + rise * share, 0.055 - 0.011 * share);
            it.bar(
                at(x, low + rise * 0.92, -wide),
                at(x, low + rise * 0.92, wide),
                0.002,
                4,
                WALNUT,
            );
            let bulge = x + 0.018;
            let rows = [
                (low, x + 0.004),
                (low + rise * 0.45, bulge),
                (low + rise * 0.9, x + 0.004),
            ];
            for pair in rows.windows(2) {
                let ring = [
                    at(pair[0].1, pair[0].0, -wide),
                    at(pair[0].1, pair[0].0, wide),
                    at(pair[1].1, pair[1].0, wide),
                    at(pair[1].1, pair[1].0, -wide),
                ];
                it.face_from(at(x - 1.0, low, 0.0), &ring, LINEN);
                it.face_from(at(x + 1.0, low, 0.0), &ring, LINEN);
            }
        }
        it.bar(at(x - 0.03, 0.09, -0.02), at(x, high, 0.0), 0.0008, 3, DARK);
        it.bar(at(x - 0.03, 0.09, 0.02), at(x, high, 0.0), 0.0008, 3, DARK);
    }
    let flag = [
        at(0.0, 0.34, 0.001),
        at(-0.035, 0.332, 0.001),
        at(0.0, 0.32, 0.001),
    ];
    it.face_from(at(0.0, 0.33, 1.0), &flag, RED);
    it.face_from(at(0.0, 0.33, -1.0), &flag, RED);
}

pub(crate) fn piggy_bank(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.085, 0.0), at(0.12, 0.115, 0.17), 18, color);
    for (x, z) in corners(0.032, 0.045) {
        it.bar(at(x, 0.0, z), at(x, 0.05, z), 0.015, 8, color);
    }
    it.turned(
        (at(0.0, 0.088, -0.075), -Vec3::Z),
        &[(0.0, 0.026), (0.026, 0.022)],
        12,
        shade(color, 0.85),
    );
    for x in [-1.0_f32, 1.0] {
        orb(
            it,
            at(x * 0.009, 0.089, -0.101),
            at(0.007, 0.01, 0.004),
            6,
            DARK,
        );
        orb(
            it,
            at(x * 0.03, 0.11, -0.066),
            at(0.011, 0.011, 0.009),
            6,
            DARK,
        );
        it.turned(
            (at(x * 0.032, 0.126, -0.046), at(x * 0.35, 1.0, -0.1)),
            &[(0.0, 0.015), (0.03, 0.002)],
            7,
            shade(color, 0.85),
        );
    }
    it.block(at(0.0, 0.1425, 0.0), at(0.006, 0.004, 0.034), DARK);
    it.pipe(
        &[
            at(0.0, 0.1, 0.082),
            at(0.008, 0.106, 0.091),
            at(0.009, 0.118, 0.096),
            at(0.0, 0.123, 0.1),
            at(-0.008, 0.115, 0.103),
            at(-0.004, 0.104, 0.107),
        ],
        0.004,
        5,
        color,
    );
}

pub(crate) fn hourglass(it: &mut Solid, color: Color) {
    for y in [0.0, 0.158] {
        upright(
            it,
            at(0.0, y, 0.0),
            &[(0.0, 0.045), (0.004, 0.048), (0.012, 0.045)],
            18,
            color,
        );
    }
    for (sin, cos, _) in turns(3) {
        it.bar(
            at(sin * 0.04, 0.01, cos * 0.04),
            at(sin * 0.04, 0.16, cos * 0.04),
            0.0035,
            6,
            color,
        );
    }
    let sand = [0.75, 0.55, 0.28, 1.0];
    lathe(
        it,
        &[(0.012, 0.03), (0.03, 0.029), (0.045, 0.006)],
        14,
        sand,
    );
    lathe(
        it,
        &[(0.044, 0.0215), (0.07, 0.01), (0.085, 0.004), (0.1, 0.01)],
        14,
        PANE,
    );
    lathe(
        it,
        &[(0.1, 0.0105), (0.118, 0.022), (0.121, 0.022)],
        14,
        sand,
    );
    lathe(
        it,
        &[(0.121, 0.0225), (0.14, 0.029), (0.158, 0.029)],
        14,
        PANE,
    );
}

/// A cup won at something.
pub(crate) fn trophy(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.03, 0.0), at(0.12, 0.06, 0.12), 0.006, color);
    label(it, (0.0, 0.03), -0.0605, (0.07, 0.028), BRASS);
    lathe(
        it,
        &[
            (0.06, 0.04),
            (0.07, 0.036),
            (0.085, 0.01),
            (0.12, 0.012),
            (0.14, 0.035),
            (0.19, 0.062),
            (0.26, 0.068),
            (0.264, 0.062),
            (0.2, 0.052),
        ],
        20,
        BRASS,
    );
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.064, 0.245, 0.0),
                at(side * 0.105, 0.24, 0.0),
                at(side * 0.1, 0.19, 0.0),
                at(side * 0.045, 0.155, 0.0),
            ],
            0.005,
            6,
            BRASS,
        );
    }
    let mut star = Vec::new();
    for step in 0..10_u8 {
        let (sin, cos) = (f32::from(step) * std::f32::consts::PI / 5.0).sin_cos();
        let out = if step % 2 == 0 { 0.024 } else { 0.01 };
        star.push((sin * out, cos * out));
    }
    it.plate(at(0.0, 0.22, -0.066), &star, 0.008, (CREAM, CREAM));
}

/// A flat machine that cleans floors by itself.
pub(crate) fn robot_cleaner(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.008, 0.16), (0.02, 0.17), (0.075, 0.17), (0.085, 0.16)],
        28,
        DARK,
    );
    lathe(it, &[(0.084, 0.155), (0.09, 0.15)], 28, color);
    lathe(it, &[(0.089, 0.045), (0.105, 0.042)], 18, DARK);
    for x in [-0.03, 0.03] {
        orb(it, at(x, 0.091, -0.1), at(0.022, 0.007, 0.022), 8, WHITE);
    }
    for x in [-0.1, 0.1] {
        it.bar(at(x, 0.02, -0.08), at(x, 0.0, -0.08), 0.012, 6, RUBBER);
        for (sin, cos, _) in turns(3) {
            it.bar(
                at(x, 0.006, -0.12),
                at(x + sin * 0.06, 0.004, -0.12 + cos * 0.06),
                0.003,
                4,
                LINEN,
            );
        }
    }
}
