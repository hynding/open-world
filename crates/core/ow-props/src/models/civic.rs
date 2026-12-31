//! More for offices, clinics, schools, gyms, churches, museums and hotels. Each stands on the
//! floor at zero, or hangs with its foot where it belongs on a wall, its front away from the
//! hand.

use super::bits::{
    BRASS, CREAM, DARK, LINEN, PANE, RED, WALNUT, YELLOW, corners, cube, cushion, each, flask, gay,
    knob, label, legs, orb, patch, posts, pull, screen, turned, turns, upright, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// Pale marble.
const MARBLE: Color = [0.72, 0.7, 0.66, 1.0];
/// Light of a screen.
const LIT: Color = [0.12, 0.42, 0.55, 1.0];

/// A chair on five wheels.
pub(crate) fn desk_chair(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(5) {
        it.bar(
            at(0.0, 0.1, 0.0),
            at(sin * 0.28, 0.075, cos * 0.28),
            0.018,
            7,
            DARK,
        );
        wheel(it, at(sin * 0.28, 0.03, cos * 0.28), (0.03, 0.03), IRON);
    }
    it.bar(at(0.0, 0.08, 0.0), at(0.0, 0.42, 0.0), 0.024, 9, STEEL);
    it.bevelled(at(0.0, 0.42, 0.0), at(0.3, 0.03, 0.3), 0.008, DARK);
    cushion(it, at(0.0, 0.475, 0.0), at(0.5, 0.09, 0.48), color);
    it.bar(at(0.0, 0.42, 0.16), at(0.0, 0.62, 0.29), 0.018, 7, DARK);
    turned(it, at(0.0, 0.86, 0.27), (Vec3::X, 0.12), |it| {
        cushion(it, Vec3::ZERO, at(0.46, 0.56, 0.08), color);
        cushion(it, at(0.0, 0.36, 0.0), at(0.28, 0.12, 0.07), color);
    });
    for x in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(x * 0.2, 0.43, 0.02),
                at(x * 0.29, 0.45, 0.02),
                at(x * 0.29, 0.66, 0.02),
            ],
            0.014,
            7,
            DARK,
        );
        it.bevelled(at(x * 0.29, 0.675, 0.0), at(0.07, 0.03, 0.26), 0.01, DARK);
    }
}

pub(crate) fn server_rack(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.0, 0.0), at(0.6, 2.0, 0.8), 0.01, color);
    label(it, (0.0, 1.0), -0.4015, (0.52, 1.9), DARK);
    for unit in 0..16_u8 {
        let y = 0.14 + 0.113 * f32::from(unit);
        it.bevelled(at(0.0, y, -0.408), at(0.48, 0.095, 0.014), 0.003, IRON);
        for (x, _, number) in each(4, 1) {
            label(
                it,
                (-0.13 + x * 0.055, y),
                -0.4165,
                (0.045, 0.05),
                shade(IRON, 0.5),
            );
            let is_on = (number + unit) % 3 != 0;
            label(
                it,
                (0.1 + x * 0.025, y + 0.02),
                -0.4165,
                (0.012, 0.012),
                if is_on { [0.05, 0.8, 0.2, 1.0] } else { YELLOW },
            );
        }
        label(it, (0.18, y - 0.015), -0.4165, (0.07, 0.03), LIT);
    }
    for x in [-0.275, 0.275] {
        it.bar(at(x, 0.05, -0.41), at(x, 1.95, -0.41), 0.009, 6, STEEL);
    }
}

pub(crate) fn paper_shredder(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.23, 0.0), at(0.38, 0.46, 0.27), 0.02, color);
    label(it, (0.0, 0.22), -0.1365, (0.26, 0.3), DARK);
    for (x, y, number) in each(9, 3) {
        let lean = f32::from(number * 5 % 7) - 3.0;
        turned(
            it,
            at(x * 0.027, 0.14 + y * 0.045, -0.1385),
            (Vec3::Z, lean * 0.2),
            |it| {
                it.block(
                    Vec3::ZERO,
                    at(0.009, 0.075, 0.002),
                    if number % 4 == 0 { LINEN } else { WHITE },
                );
            },
        );
    }
    it.bevelled(at(0.0, 0.5, 0.0), at(0.42, 0.1, 0.31), 0.02, DARK);
    it.block(at(0.0, 0.551, 0.0), at(0.3, 0.004, 0.014), RUBBER);
    turned(it, at(0.0, 0.62, 0.01), (Vec3::X, -0.08), |it| {
        it.block(Vec3::ZERO, at(0.21, 0.15, 0.002), WHITE)
    });
    for (x, tone) in [(0.12, [0.05, 0.6, 0.15, 1.0]), (0.16, RED)] {
        upright(
            it,
            at(x, 0.549, -0.09),
            &[(0.0, 0.013), (0.006, 0.011)],
            10,
            tone,
        );
    }
}

/// A white cloth to show pictures on, on its own feet.
pub(crate) fn projector_screen(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        it.bar(
            at(sin * 0.45, 0.012, cos * 0.45),
            at(0.0, 0.4, 0.05),
            0.012,
            6,
            IRON,
        );
    }
    it.bar(at(0.0, 0.3, 0.05), at(0.0, 2.15, 0.05), 0.014, 7, IRON);
    it.block(at(0.0, 1.38, 0.0), at(1.8, 1.38, 0.006), DARK);
    label(it, (0.0, 1.38), -0.0045, (1.7, 1.28), WHITE);
    it.bar(at(-0.95, 0.67, 0.0), at(0.95, 0.67, 0.0), 0.034, 12, color);
    it.bar(at(-0.92, 2.08, 0.0), at(0.92, 2.08, 0.0), 0.016, 8, color);
    // A picture stands on it.
    label(it, (0.0, 1.8), -0.006, (0.9, 0.12), [0.05, 0.14, 0.36, 1.0]);
    for (x, _, number) in each(5, 1) {
        let high = 0.2 + 0.11 * f32::from(number * 3 % 5);
        label(
            it,
            (-0.35 + x * 0.16, 0.95 + high * 0.5),
            -0.006,
            (0.1, high),
            gay(number),
        );
    }
    for (_, y, _) in each(1, 4) {
        label(
            it,
            (0.42, 1.3 + y * 0.13),
            -0.006,
            (0.55, 0.035),
            [0.3, 0.32, 0.35, 1.0],
        );
    }
}

/// A safe with its door shut.
pub(crate) fn safe(it: &mut Solid, color: Color) {
    legs(it, (0.24, 0.24), (0.0, 0.06), 0.035, IRON);
    it.bevelled(at(0.0, 0.45, 0.0), at(0.66, 0.8, 0.62), 0.03, color);
    it.bevelled(
        at(0.0, 0.45, -0.315),
        at(0.52, 0.66, 0.04),
        0.012,
        shade(color, 1.4),
    );
    for y in [0.24, 0.66] {
        it.bar(
            at(-0.275, y - 0.05, -0.32),
            at(-0.275, y + 0.05, -0.32),
            0.022,
            10,
            STEEL,
        );
    }
    it.turned(
        (at(0.0, 0.56, -0.334), -Vec3::Z),
        &[
            (0.0, 0.07),
            (0.012, 0.068),
            (0.014, 0.045),
            (0.035, 0.04),
            (0.037, 0.03),
        ],
        24,
        STEEL,
    );
    for (sin, cos, _) in turns(16) {
        label(
            it,
            (sin * 0.058, 0.56 + cos * 0.058),
            -0.3485,
            (0.005, 0.005),
            DARK,
        );
    }
    it.bar(at(0.0, 0.34, -0.33), at(0.0, 0.34, -0.4), 0.018, 10, BRASS);
    for (sin, cos, _) in turns(5) {
        it.bar(
            at(0.0, 0.34, -0.39),
            at(sin * 0.1, 0.34 + cos * 0.1, -0.39),
            0.009,
            7,
            BRASS,
        );
        orb(
            it,
            at(sin * 0.1, 0.34 + cos * 0.1, -0.39),
            cube(0.032),
            8,
            BRASS,
        );
    }
}

/// An arch that finds metal on those who walk through.
pub(crate) fn scanner_arch(it: &mut Solid, color: Color) {
    for x in [-0.45, 0.45] {
        it.bevelled(at(x, 1.05, 0.0), at(0.1, 2.1, 0.55), 0.02, color);
        it.bevelled(at(x, 0.02, 0.0), at(0.16, 0.04, 0.62), 0.008, DARK);
        for y in [0.5, 1.0, 1.5] {
            label(
                it,
                (x, y),
                -0.2765,
                (0.04, 0.3),
                if y > 1.2 {
                    [0.05, 0.7, 0.2, 1.0]
                } else {
                    shade(color, 0.5)
                },
            );
        }
    }
    it.bevelled(at(0.0, 2.17, 0.0), at(1.0, 0.18, 0.55), 0.02, color);
    screen(it, at(0.0, 2.17, -0.28), (0.3, 0.1), LIT);
    patch(it, (0.0, 0.0), 0.012, (0.74, 0.5), IRON);
    it.block(at(0.0, 0.005, 0.0), at(0.74, 0.01, 0.55), RUBBER);
}

/// A machine that sells crisps and sweets.
pub(crate) fn snack_machine(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.93, 0.0), at(0.95, 1.86, 0.78), 0.02, color);
    label(it, (-0.12, 1.12), -0.3915, (0.62, 1.2), DARK);
    for (x, y, number) in each(5, 6) {
        let foot = at(-0.12 + x * 0.118, 1.04 + y * 0.19, -0.394);
        if number / 5 < 3 {
            it.bevelled(
                foot + Vec3::Y * 0.045,
                at(0.095, 0.05, 0.012),
                0.004,
                gay(number + number / 5),
            );
            label(it, (foot.x, foot.y + 0.045), -0.4015, (0.06, 0.018), WHITE);
        } else {
            it.bevelled(
                foot + Vec3::Y * 0.065,
                at(0.09, 0.11, 0.012),
                0.004,
                gay(number * 2 + number / 5),
            );
            label(it, (foot.x, foot.y + 0.07), -0.4015, (0.06, 0.03), CREAM);
        }
        it.block(foot + at(0.0, 0.004, 0.0), at(0.116, 0.008, 0.01), STEEL);
    }
    it.bevelled(at(-0.12, 0.28, -0.39), at(0.6, 0.2, 0.02), 0.006, IRON);
    label(it, (-0.12, 0.28), -0.4015, (0.5, 0.12), RUBBER);
    screen(it, at(0.34, 1.45, -0.395), (0.14, 0.08), LIT);
    for (x, y, _) in each(3, 4) {
        it.block(
            at(0.34 + x * 0.04, 1.22 + y * 0.04, -0.394),
            at(0.03, 0.03, 0.01),
            STEEL,
        );
    }
    it.block(at(0.34, 1.0, -0.394), at(0.012, 0.06, 0.012), DARK);
    it.bevelled(at(0.34, 0.8, -0.394), at(0.1, 0.08, 0.014), 0.004, STEEL);
}

/// A side table with coffee for everybody.
pub(crate) fn coffee_station(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.42, 0.0), at(1.2, 0.84, 0.5), 0.008, color);
    it.bevelled(at(0.0, 0.86, 0.0), at(1.24, 0.04, 0.54), 0.006, WALNUT);
    for x in [-0.3, 0.3] {
        it.bevelled(
            at(x, 0.42, -0.255),
            at(0.57, 0.74, 0.016),
            0.004,
            shade(color, 1.2),
        );
        pull(it, (x * 0.2, 0.5), (x * 0.2, 0.66), -0.264, STEEL);
    }
    for (x, tone) in [(-0.45, STEEL), (-0.27, shade(STEEL, 0.5))] {
        upright(
            it,
            at(x, 0.88, 0.05),
            &[
                (0.0, 0.075),
                (0.28, 0.075),
                (0.31, 0.05),
                (0.33, 0.045),
                (0.36, 0.03),
            ],
            16,
            tone,
        );
        it.bar(at(x, 1.17, 0.0), at(x, 1.17, -0.08), 0.014, 7, DARK);
        label(it, (x, 1.02), -0.027, (0.07, 0.05), WHITE);
    }
    for (x, _, number) in each(3, 1) {
        for cup in 0..5_u8 {
            upright(
                it,
                at(-0.02 + x * 0.1, 0.88 + 0.03 * f32::from(cup), 0.1),
                &[(0.0, 0.028), (0.09, 0.041)],
                10,
                if number == 1 { CREAM } else { WHITE },
            );
        }
    }
    it.bevelled(at(0.32, 0.92, 0.02), at(0.36, 0.08, 0.2), 0.006, WOOD);
    for (x, _, number) in each(4, 1) {
        for z in [-0.04, 0.04] {
            it.bevelled(
                at(0.32 + x * 0.08, 0.965, z),
                at(0.06, 0.04, 0.06),
                0.006,
                gay(number),
            );
        }
    }
    flask(it, at(0.12, 0.88, -0.14), (0.026, 0.13), (WHITE, RED));
    upright(
        it,
        at(0.02, 0.88, -0.14),
        &[(0.0, 0.035), (0.09, 0.035)],
        12,
        BRASS,
    );
}

/// A pin board on wheels between desks.
pub(crate) fn office_screen(it: &mut Solid, color: Color) {
    for x in [-0.72, 0.72] {
        it.bevelled(at(x, 0.02, 0.0), at(0.06, 0.04, 0.46), 0.008, STEEL);
        it.bar(at(x, 0.03, 0.0), at(x, 1.55, 0.0), 0.02, 8, STEEL);
    }
    it.bevelled(at(0.0, 0.85, 0.0), at(1.42, 1.4, 0.05), 0.012, color);
    for (x, y, number) in each(5, 2) {
        if number == 3 || number == 6 {
            continue;
        }
        turned(
            it,
            at(x * 0.24, 1.18 + y * 0.32, -0.0275),
            (Vec3::Z, 0.05 * (f32::from(number % 3) - 1.0)),
            |it| {
                it.block(
                    Vec3::ZERO,
                    at(0.17, 0.23, 0.003),
                    if number % 3 == 0 {
                        [0.85, 0.75, 0.3, 1.0]
                    } else {
                        WHITE
                    },
                );
                for line in 0..4_u8 {
                    label(
                        it,
                        (0.0, 0.05 - 0.035 * f32::from(line)),
                        -0.003,
                        (0.12, 0.01),
                        IRON,
                    );
                }
                knob(it, (0.0, 0.1), -0.001, 0.007, RED);
            },
        );
    }
}

/// A bed on wheels for the sick.
pub(crate) fn stretcher(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.24, 0.72) {
        wheel(it, at(x, 0.08, z), (0.08, 0.035), STEEL);
        it.bar(at(x, 0.12, z), at(x, 0.7, -z * 0.7), 0.014, 7, STEEL);
    }
    for z in [-0.72, 0.72] {
        it.bar(at(-0.24, 0.15, z), at(0.24, 0.15, z), 0.014, 7, STEEL);
    }
    it.bevelled(at(0.0, 0.72, 0.0), at(0.58, 0.05, 1.9), 0.01, STEEL);
    cushion(it, at(0.0, 0.79, -0.3), at(0.56, 0.1, 1.25), color);
    turned(it, at(0.0, 0.8, 0.32), (Vec3::X, -0.42), |it| {
        cushion(it, at(0.0, 0.0, 0.32), at(0.56, 0.1, 0.66), color);
        cushion(it, at(0.0, 0.075, 0.45), at(0.42, 0.08, 0.28), WHITE);
    });
    cushion(it, at(0.0, 0.85, -0.55), at(0.5, 0.05, 0.5), LINEN);
    for z in [-0.5, 0.05] {
        it.bevelled(at(0.0, 0.81, z), at(0.575, 0.115, 0.05), 0.004, DARK);
    }
    for x in [-0.31, 0.31] {
        it.pipe(
            &[
                at(x, 0.74, -0.45),
                at(x, 0.98, -0.4),
                at(x, 0.98, 0.25),
                at(x, 0.74, 0.3),
            ],
            0.011,
            7,
            STEEL,
        );
    }
}

/// Rows of letters to read, hung at the height of eyes.
pub(crate) fn eye_chart(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.55, 0.0), at(0.42, 0.7, 0.03), 0.006, color);
    label(it, (0.0, 1.55), -0.0165, (0.37, 0.65), WHITE);
    let mut y = 1.8;
    for row in 0..6_u8 {
        let size = 0.1 * 0.74_f32.powi(i32::from(row));
        for (x, _, number) in each(row + 1, 1) {
            let (x, wide) = (x * size * 1.35, size * 0.2);
            // Every letter is an E that looks one way or the other.
            let side = if (number + row) % 2 == 0 { -1.0 } else { 1.0 };
            label(it, (x + side * size * 0.3, y), -0.018, (wide, size), DARK);
            for bar in [-0.4, 0.0, 0.4] {
                label(
                    it,
                    (x - side * size * 0.1, y + bar * size),
                    -0.018,
                    (size * 0.62, wide),
                    DARK,
                );
            }
        }
        y -= size * 0.9 + 0.036;
    }
    label(it, (0.0, 1.26), -0.018, (0.3, 0.014), RED);
}

pub(crate) fn microscope(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.02, 0.0), at(0.16, 0.04, 0.22), 0.012, color);
    it.bevelled(at(0.0, 0.14, 0.08), at(0.05, 0.22, 0.05), 0.012, color);
    it.bevelled(at(0.0, 0.255, 0.03), at(0.05, 0.05, 0.14), 0.015, color);
    it.bevelled(at(0.0, 0.13, -0.02), at(0.13, 0.012, 0.13), 0.003, DARK);
    it.block(at(0.0, 0.1375, -0.03), at(0.07, 0.003, 0.025), PANE);
    upright(
        it,
        at(0.0, 0.04, -0.03),
        &[(0.0, 0.026), (0.02, 0.022)],
        14,
        [0.85, 0.85, 0.7, 1.0],
    );
    upright(
        it,
        at(0.0, 0.2, -0.03),
        &[(0.0, 0.028), (0.03, 0.03)],
        14,
        STEEL,
    );
    it.turned(
        (at(0.0, 0.2, -0.03), -Vec3::Y),
        &[(0.0, 0.012), (0.04, 0.012), (0.052, 0.005)],
        10,
        STEEL,
    );
    for x in [-0.6_f32, 0.6] {
        it.turned(
            (at(x * 0.03, 0.205, -0.03), at(x, -1.0, 0.3)),
            &[(0.0, 0.01), (0.036, 0.009)],
            10,
            BRASS,
        );
    }
    it.turned(
        (at(0.0, 0.26, -0.01), at(0.0, 1.0, 0.55)),
        &[(0.0, 0.022), (0.09, 0.02), (0.092, 0.024), (0.12, 0.024)],
        14,
        DARK,
    );
    for x in [-1.0_f32, 1.0] {
        it.turned(
            (at(x * 0.024, 0.09, 0.08), Vec3::X * x),
            &[(0.0, 0.024), (0.018, 0.024)],
            14,
            DARK,
        );
    }
}

/// Two crutches that lean together.
pub(crate) fn crutches(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 0.15, 0.0, 0.0),
            (Vec3::Z, side * 0.09),
            |it| {
                upright(
                    it,
                    Vec3::Y * 0.01,
                    &[(0.0, 0.02), (0.05, 0.015)],
                    10,
                    RUBBER,
                );
                it.bar(at(0.0, 0.04, 0.0), at(0.0, 0.5, 0.0), 0.011, 8, STEEL);
                for z in [-1.0_f32, 1.0] {
                    it.pipe(
                        &[
                            at(0.0, 0.42, 0.0),
                            at(0.0, 0.62, z * 0.05),
                            at(0.0, 1.22, z * 0.07),
                        ],
                        0.011,
                        7,
                        STEEL,
                    );
                }
                it.bar(at(0.0, 0.82, -0.06), at(0.0, 0.82, 0.06), 0.016, 9, color);
                it.bevelled(at(0.0, 1.24, 0.0), at(0.05, 0.05, 0.2), 0.02, color);
            },
        );
    }
}

/// A big lamp on an arm for whoever examines.
pub(crate) fn exam_lamp(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(5) {
        it.bar(
            at(0.0, 0.09, 0.0),
            at(sin * 0.26, 0.06, cos * 0.26),
            0.016,
            7,
            STEEL,
        );
        orb(it, at(sin * 0.26, 0.03, cos * 0.26), cube(0.06), 8, RUBBER);
    }
    it.pipe(
        &[
            at(0.0, 0.07, 0.0),
            at(0.0, 1.5, 0.0),
            at(0.0, 1.78, -0.12),
            at(0.0, 1.76, -0.4),
        ],
        0.016,
        8,
        STEEL,
    );
    it.turned(
        (at(0.0, 1.77, -0.43), at(0.0, -1.0, -0.25)),
        &[(0.0, 0.04), (0.03, 0.12), (0.09, 0.17), (0.1, 0.17)],
        22,
        color,
    );
    it.turned(
        (at(0.0, 1.673, -0.454), at(0.0, -1.0, -0.25)),
        &[(0.0, 0.15), (0.01, 0.15)],
        22,
        GLOW,
    );
    it.bar(at(0.16, 1.7, -0.45), at(0.26, 1.7, -0.45), 0.012, 7, DARK);
}

/// A box on the wall with a machine that starts a heart.
pub(crate) fn defibrillator(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.35, 0.0), at(0.38, 0.42, 0.18), 0.012, WHITE);
    label(it, (0.0, 1.31), -0.0915, (0.31, 0.27), PANE);
    it.bevelled(at(0.0, 1.29, -0.096), at(0.24, 0.17, 0.012), 0.004, color);
    label(
        it,
        (0.0, 1.5),
        -0.0915,
        (0.32, 0.08),
        [0.02, 0.35, 0.12, 1.0],
    );
    // A heart with a bolt.
    let heart = [
        (0.0, -0.045),
        (0.05, 0.01),
        (0.045, 0.035),
        (0.022, 0.042),
        (0.0, 0.022),
        (-0.022, 0.042),
        (-0.045, 0.035),
        (-0.05, 0.01),
    ];
    it.plate(at(0.0, 1.29, -0.104), &heart, 0.005, (WHITE, WHITE));
    let bolt = [
        (0.008, 0.025),
        (-0.014, -0.004),
        (-0.002, -0.004),
        (-0.008, -0.03),
        (0.014, 0.004),
        (0.002, 0.004),
    ];
    it.plate(at(0.0, 1.29, -0.108), &bolt, 0.004, (color, color));
    for x in [-0.13, 0.13] {
        label(it, (x, 1.5), -0.093, (0.03, 0.03), WHITE);
    }
    pull(it, (0.17, 1.24), (0.17, 1.38), -0.092, STEEL);
}

pub(crate) fn book_trolley(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.36, 0.17) {
        wheel(it, at(x, 0.06, z), (0.06, 0.03), STEEL);
    }
    for x in [-0.4, 0.4] {
        it.bevelled(at(x, 0.58, 0.0), at(0.03, 0.96, 0.4), 0.008, color);
    }
    for (shelf, y) in [0.2_f32, 0.52, 0.84].into_iter().enumerate() {
        it.bevelled(at(0.0, y, 0.0), at(0.78, 0.025, 0.4), 0.004, color);
        it.block(at(0.0, y + 0.1, 0.0), at(0.78, 0.2, 0.012), color);
        for (x, _, number) in each(13, 1) {
            let high = 0.18 + 0.02 * f32::from((number * 5 + shelf as u8) % 5);
            for (z, shift) in [(-0.1, 0), (0.1, 2)] {
                it.block(
                    at(x * 0.056, y + 0.013 + high * 0.5, z),
                    at(0.044, high, 0.15),
                    gay(number * 3 + shift + shelf as u8),
                );
            }
        }
    }
}

/// A glass case with cups that were won.
pub(crate) fn trophy_case(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.25, 0.0), at(1.3, 0.5, 0.45), 0.01, color);
    for x in [-0.32, 0.32] {
        it.bevelled(
            at(x, 0.25, -0.228),
            at(0.58, 0.4, 0.012),
            0.004,
            shade(color, 1.3),
        );
        knob(it, (x * 0.2, 0.28), -0.234, 0.014, BRASS);
    }
    it.block(at(0.0, 1.22, 0.215), at(1.3, 1.44, 0.02), shade(color, 0.6));
    for (x, z) in corners(0.63, 0.205) {
        it.block(at(x, 1.2, z), at(0.035, 1.4, 0.035), color);
    }
    it.bevelled(at(0.0, 1.93, 0.0), at(1.34, 0.08, 0.49), 0.01, color);
    for y in [0.97, 1.42] {
        it.block(at(0.0, y, 0.0), at(1.24, 0.012, 0.38), PANE);
    }
    for (x, y, number) in each(5, 3) {
        let foot = at(
            x * 0.23,
            [0.5, 0.976, 1.426][usize::from(number / 5)] + y * 0.0,
            0.03,
        );
        let tone = if number % 3 == 0 { STEEL } else { BRASS };
        let high = 0.2 + 0.05 * f32::from(number * 2 % 5);
        if number % 4 == 3 {
            it.bevelled(
                foot + Vec3::Y * high * 0.5,
                at(0.16, high, 0.02),
                0.006,
                WALNUT,
            );
            label(
                it,
                (foot.x, foot.y + high * 0.55),
                0.0185,
                (0.11, high * 0.55),
                BRASS,
            );
            continue;
        }
        upright(it, foot, &[(0.0, 0.05), (0.05, 0.05)], 8, DARK);
        upright(
            it,
            foot + Vec3::Y * 0.05,
            &[
                (0.0, 0.035),
                (0.02, 0.01),
                (high * 0.35, 0.01),
                (high * 0.5, 0.045),
                (high, 0.062),
            ],
            10,
            tone,
        );
        for side in [-1.0_f32, 1.0] {
            it.pipe(
                &[
                    foot + at(side * 0.055, 0.03 + high, 0.0),
                    foot + at(side * 0.092, high, 0.0),
                    foot + at(side * 0.045, 0.06 + high * 0.55, 0.0),
                ],
                0.005,
                4,
                tone,
            );
        }
    }
}

/// A bench with a tap, glass and a burner.
pub(crate) fn lab_bench(it: &mut Solid, color: Color) {
    for x in [-0.6, 0.6] {
        it.bevelled(at(x, 0.42, 0.05), at(0.5, 0.84, 0.6), 0.008, color);
        for y in [0.2, 0.46, 0.7] {
            it.bevelled(
                at(x, y, -0.255),
                at(0.44, 0.22, 0.014),
                0.004,
                shade(color, 1.3),
            );
            pull(
                it,
                (x - 0.06, y + 0.05),
                (x + 0.06, y + 0.05),
                -0.262,
                STEEL,
            );
        }
    }
    it.bevelled(at(0.0, 0.87, 0.0), at(1.8, 0.06, 0.75), 0.008, DARK);
    patch(it, (0.55, 0.05), 0.9015, (0.4, 0.34), STEEL);
    patch(it, (0.55, 0.05), 0.903, (0.34, 0.28), shade(STEEL, 0.4));
    it.pipe(
        &[
            at(0.55, 0.9, 0.27),
            at(0.55, 1.18, 0.27),
            at(0.55, 1.22, 0.18),
            at(0.55, 1.12, 0.12),
        ],
        0.012,
        7,
        STEEL,
    );
    it.bevelled(at(-0.45, 0.93, 0.1), at(0.42, 0.02, 0.1), 0.003, WOOD);
    it.bevelled(at(-0.45, 1.02, 0.1), at(0.42, 0.014, 0.1), 0.003, WOOD);
    for x in [-0.65, -0.25] {
        it.block(at(x, 0.97, 0.1), at(0.014, 0.12, 0.1), WOOD);
    }
    for (x, _, number) in each(6, 1) {
        let foot = at(-0.45 + x * 0.06, 0.94, 0.1);
        upright(
            it,
            foot,
            &[(0.0, 0.004), (0.01, 0.011), (0.07, 0.011)],
            8,
            gay(number),
        );
        upright(
            it,
            foot,
            &[(0.07, 0.0112), (0.15, 0.0112), (0.155, 0.014)],
            8,
            PANE,
        );
    }
    for (x, tone) in [(-0.1, [0.1, 0.45, 0.6, 1.0]), (0.1, [0.6, 0.35, 0.05, 1.0])] {
        upright(
            it,
            at(x, 0.9, -0.12),
            &[(0.0, 0.06), (0.07, 0.032)],
            14,
            tone,
        );
        upright(
            it,
            at(x, 0.9, -0.12),
            &[(0.07, 0.032), (0.1, 0.017), (0.15, 0.017), (0.155, 0.021)],
            14,
            PANE,
        );
    }
    upright(
        it,
        at(-0.7, 0.9, -0.15),
        &[(0.0, 0.045), (0.012, 0.045), (0.016, 0.01), (0.13, 0.01)],
        12,
        BRASS,
    );
}

/// A machine to walk on air with.
pub(crate) fn cross_trainer(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.04, 0.0), at(0.09, 0.07, 1.5), 0.015, IRON);
    for z in [-0.72, 0.72] {
        it.bevelled(at(0.0, 0.03, z), at(0.6, 0.06, 0.08), 0.012, DARK);
    }
    it.turned(
        (at(-0.07, 0.38, -0.5), Vec3::X),
        &[(0.0, 0.27), (0.02, 0.3), (0.12, 0.3), (0.14, 0.27)],
        26,
        color,
    );
    it.bar(at(0.0, 0.08, -0.35), at(0.0, 1.45, -0.42), 0.035, 9, IRON);
    it.bevelled(at(0.0, 1.5, -0.4), at(0.3, 0.2, 0.05), 0.012, DARK);
    // Whoever trains looks at it from behind.
    it.block(at(0.0, 1.51, -0.373), at(0.22, 0.12, 0.004), LIT);
    for side in [-1.0_f32, 1.0] {
        let lift = 0.09 * side;
        it.bar(
            at(side * 0.12, 0.38 + lift, -0.5),
            at(side * 0.18, 0.2 + lift * 0.5, 0.45),
            0.02,
            7,
            STEEL,
        );
        it.bevelled(
            at(side * 0.18, 0.25 + lift * 0.6, 0.25),
            at(0.15, 0.04, 0.4),
            0.012,
            DARK,
        );
        it.pipe(
            &[
                at(side * 0.18, 0.3 + lift, -0.35),
                at(side * 0.2, 0.9, -0.33 - lift),
                at(side * 0.22, 1.3, -0.24 - lift * 2.0),
                at(side * 0.22, 1.55, -0.14 - lift * 2.0),
            ],
            0.018,
            8,
            STEEL,
        );
        it.bar(
            at(side * 0.22, 1.32, -0.232 - lift * 2.0),
            at(side * 0.22, 1.55, -0.14 - lift * 2.0),
            0.024,
            8,
            RUBBER,
        );
        it.bar(
            at(side * 0.16, 0.2 + lift * 0.5, 0.45),
            at(side * 0.2, 0.2 + lift * 0.5, 0.45),
            0.05,
            12,
            RUBBER,
        );
    }
}

/// A machine to push weights with the legs.
pub(crate) fn leg_press(it: &mut Solid, color: Color) {
    for x in [-0.32, 0.32] {
        it.bevelled(at(x, 0.04, 0.0), at(0.08, 0.08, 1.9), 0.012, IRON);
        it.bar(at(x, 0.1, 0.15), at(x, 1.3, -0.85), 0.028, 9, STEEL);
        it.bar(at(x, 0.06, -0.85), at(x, 1.3, -0.85), 0.03, 9, IRON);
    }
    for z in [-0.9, 0.9] {
        it.bevelled(at(0.0, 0.04, z), at(0.72, 0.08, 0.09), 0.012, IRON);
    }
    turned(it, at(0.0, 0.82, -0.48), (Vec3::X, 0.88), |it| {
        it.bevelled(Vec3::ZERO, at(0.6, 0.6, 0.05), 0.01, STEEL);
        for side in [-1.0_f32, 1.0] {
            it.bar(
                at(side * 0.3, 0.0, 0.0),
                at(side * 0.5, 0.0, 0.0),
                0.022,
                8,
                STEEL,
            );
            for (out, radius, tone) in [(0.35, 0.2, IRON), (0.41, 0.2, color), (0.46, 0.14, IRON)] {
                it.turned(
                    (at(side * out, 0.0, 0.0), Vec3::X * side),
                    &[(0.0, radius), (0.04, radius)],
                    18,
                    tone,
                );
            }
        }
    });
    cushion(it, at(0.0, 0.33, 0.4), at(0.5, 0.1, 0.36), color);
    it.bevelled(at(0.0, 0.17, 0.4), at(0.3, 0.25, 0.3), 0.012, IRON);
    turned(it, at(0.0, 0.62, 0.72), (Vec3::X, 0.6), |it| {
        cushion(it, Vec3::ZERO, at(0.5, 0.72, 0.1), color);
        cushion(it, at(0.0, 0.25, -0.05), at(0.3, 0.16, 0.08), DARK);
    });
}

/// A frame to pull oneself up on, with rings.
pub(crate) fn pull_up_frame(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.6, 0.55) {
        it.bevelled(at(x, 1.15, z), at(0.07, 2.3, 0.07), 0.01, color);
        it.bevelled(at(x, 0.01, z), at(0.16, 0.02, 0.16), 0.004, IRON);
    }
    for x in [-0.6, 0.6] {
        for y in [0.35, 2.27] {
            it.bevelled(at(x, y, 0.0), at(0.06, 0.06, 1.05), 0.01, color);
        }
    }
    it.bevelled(at(0.0, 2.27, 0.55), at(1.15, 0.06, 0.06), 0.01, color);
    for (z, y) in [(-0.55, 2.25), (0.0, 2.25)] {
        it.bar(at(-0.6, y, z), at(0.6, y, z), 0.017, 9, STEEL);
    }
    for x in [-0.25, 0.25] {
        it.bar(at(x, 2.24, 0.0), at(x, 1.62, 0.0), 0.007, 5, YELLOW);
        it.hoop(
            &round(at(x, 1.52, 0.0), Vec3::Z, (0.1, 0.1), 18),
            0.014,
            7,
            WOOD,
        );
    }
    // A bar with weights in its hooks.
    it.bar(at(-1.0, 1.3, -0.62), at(1.0, 1.3, -0.62), 0.014, 9, STEEL);
    for side in [-1.0_f32, 1.0] {
        it.bevelled(
            at(side * 0.6, 1.27, -0.61),
            at(0.05, 0.04, 0.09),
            0.006,
            IRON,
        );
        for (out, radius, tone) in [(0.76, 0.22, RED), (0.82, 0.17, IRON)] {
            it.turned(
                (at(side * out, 1.3, -0.62), Vec3::X * side),
                &[(0.0, radius), (0.04, radius)],
                20,
                tone,
            );
        }
    }
}

/// An organ with its pipes.
pub(crate) fn church_organ(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.55, 0.1), at(1.9, 1.1, 0.7), 0.015, color);
    for x in [-0.98, 0.98] {
        it.bevelled(at(x, 1.35, 0.15), at(0.14, 2.7, 0.55), 0.015, color);
    }
    for (x, _, number) in each(13, 1) {
        let far = x.abs() / 6.0;
        let high = 1.05 + 0.42 * (1.0 - far) + if number % 2 == 0 { 0.06 } else { 0.0 };
        let foot = at(x * 0.136, 1.1, 0.0);
        upright(
            it,
            foot,
            &[(0.0, 0.02), (0.14, 0.06), (high, 0.06), (high, 0.05)],
            10,
            if number % 2 == 0 { BRASS } else { STEEL },
        );
        label(it, (foot.x, foot.y + 0.2), -0.0625, (0.05, 0.05), DARK);
    }
    it.bevelled(
        at(0.0, 1.13, 0.0),
        at(1.84, 0.08, 0.3),
        0.01,
        shade(color, 1.3),
    );
    for (row, (y, z)) in [(0.76_f32, -0.42_f32), (0.84, -0.33)]
        .into_iter()
        .enumerate()
    {
        it.bevelled(at(0.0, y - 0.025, z), at(1.1, 0.03, 0.18), 0.004, WALNUT);
        it.block(at(0.0, y, z - 0.005), at(1.0, 0.02, 0.15), WHITE);
        for (x, _, number) in each(24, 1) {
            if ![2, 6].contains(&(number % 7)) {
                it.block(
                    at(x * 0.041, y + 0.012, z + 0.02),
                    at(0.018, 0.018, 0.085),
                    DARK,
                );
            }
        }
        for (x, _, number) in each(6, 1) {
            let x = x * 0.05 + if row == 0 { -0.75 } else { 0.75 };
            knob(
                it,
                (x, 0.88),
                -0.252,
                0.016,
                if number % 3 == 0 { RED } else { CREAM },
            );
        }
    }
    for (x, _, _) in each(9, 1) {
        it.bevelled(at(x * 0.1, 0.06, -0.4), at(0.03, 0.03, 0.34), 0.006, WOOD);
    }
    it.bevelled(at(0.0, 1.0, -0.27), at(0.6, 0.26, 0.02), 0.005, WALNUT);
    label(it, (-0.12, 1.0), -0.2815, (0.2, 0.2), WHITE);
    label(it, (0.1, 1.0), -0.2815, (0.2, 0.2), WHITE);
}

/// The numbers of the hymns, on the wall.
pub(crate) fn hymn_board(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.65, 0.0), at(0.42, 0.72, 0.03), 0.006, color);
    it.plate(
        at(0.0, 2.01, 0.0),
        &[(-0.24, 0.0), (0.24, 0.0), (0.0, 0.13)],
        0.034,
        (shade(color, 0.7), color),
    );
    for row in 0..4_u8 {
        let y = 1.9 - 0.165 * f32::from(row);
        it.block(
            at(0.0, y - 0.07, -0.018),
            at(0.38, 0.01, 0.012),
            shade(color, 0.6),
        );
        for (x, _, number) in each(3, 1) {
            label(it, (x * 0.11, y), -0.0165, (0.09, 0.12), WHITE);
            // Strokes that read as numerals from afar.
            let digit = (row * 3 + number * 5 + 1) % 4;
            let x = x * 0.11;
            label(it, (x - 0.02, y), -0.018, (0.012, 0.09), DARK);
            if digit > 0 {
                label(it, (x, y + 0.04), -0.018, (0.045, 0.012), DARK);
            }
            if digit > 1 {
                label(it, (x, y), -0.018, (0.045, 0.012), DARK);
                label(it, (x, y - 0.04), -0.018, (0.045, 0.012), DARK);
            }
            if digit == 3 {
                label(it, (x + 0.02, y + 0.02), -0.018, (0.012, 0.045), DARK);
            }
        }
    }
}

/// A figure of marble that holds up a hand.
pub(crate) fn statue(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.05, 0.0),
        at(0.7, 0.1, 0.7),
        0.012,
        shade(color, 0.7),
    );
    it.bevelled(at(0.0, 0.32, 0.0), at(0.56, 0.44, 0.56), 0.012, color);
    label(it, (0.0, 0.32), -0.2815, (0.26, 0.1), BRASS);
    it.bevelled(
        at(0.0, 0.57, 0.0),
        at(0.62, 0.06, 0.62),
        0.012,
        shade(color, 0.7),
    );
    // A robe in folds, wide at its foot.
    let folds = 26_u8;
    let ring = |y: f32, out: f32, deep: f32| -> Vec<Vec3> {
        (0..folds)
            .map(|step| {
                let (sin, cos) =
                    (f32::from(step) / f32::from(folds) * std::f32::consts::TAU).sin_cos();
                let out = out * if step % 2 == 0 { 1.0 } else { 1.0 - deep };
                at(sin * out, y, cos * out * 0.8)
            })
            .collect()
    };
    let rims = [
        ring(0.6, 0.23, 0.16),
        ring(1.0, 0.18, 0.14),
        ring(1.32, 0.135, 0.06),
        ring(1.6, 0.18, 0.02),
        ring(1.72, 0.1, 0.0),
    ];
    for pair in rims.windows(2) {
        for step in 0..usize::from(folds) {
            let next = (step + 1) % usize::from(folds);
            let middle = at(0.0, f32::midpoint(pair[0][0].y, pair[1][0].y), 0.0);
            it.face_from(
                middle,
                &[pair[0][step], pair[0][next], pair[1][next], pair[1][step]],
                MARBLE,
            );
        }
    }
    it.hoop(
        &round(at(0.0, 1.33, 0.0), Vec3::Y, (0.11, 0.137), 18),
        0.014,
        6,
        shade(MARBLE, 0.8),
    );
    it.bar(at(0.0, 1.68, 0.0), at(0.0, 1.8, 0.0), 0.052, 12, MARBLE);
    orb(it, at(0.0, 1.89, -0.01), at(0.17, 0.23, 0.2), 16, MARBLE);
    orb(
        it,
        at(0.0, 1.93, 0.03),
        at(0.2, 0.2, 0.2),
        12,
        shade(MARBLE, 0.8),
    );
    it.bevelled(at(0.0, 1.88, -0.112), at(0.022, 0.05, 0.03), 0.006, MARBLE);
    it.pipe(
        &[
            at(0.15, 1.62, 0.0),
            at(0.29, 1.68, -0.08),
            at(0.3, 1.95, -0.14),
        ],
        0.04,
        9,
        MARBLE,
    );
    orb(it, at(0.3, 2.02, -0.145), at(0.06, 0.13, 0.05), 9, MARBLE);
    it.pipe(
        &[
            at(-0.15, 1.62, 0.0),
            at(-0.24, 1.36, 0.0),
            at(-0.1, 1.26, -0.16),
        ],
        0.04,
        9,
        MARBLE,
    );
    it.bevelled(at(-0.03, 1.29, -0.19), at(0.2, 0.26, 0.05), 0.008, MARBLE);
}

/// An old painted jar on a pillar.
pub(crate) fn urn_on_pillar(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.04, 0.0), at(0.44, 0.08, 0.44), 0.01, MARBLE);
    it.bevelled(at(0.0, 0.46, 0.0), at(0.34, 0.78, 0.34), 0.01, MARBLE);
    it.bevelled(at(0.0, 0.875, 0.0), at(0.42, 0.06, 0.42), 0.01, MARBLE);
    label(it, (0.0, 0.62), -0.1715, (0.2, 0.1), BRASS);
    let jar = [
        (0.905, 0.07),
        (0.925, 0.075),
        (0.94, 0.045),
        (1.08, 0.15),
        (1.2, 0.17),
        (1.32, 0.1),
        (1.42, 0.055),
        (1.47, 0.06),
        (1.5, 0.085),
        (1.51, 0.075),
        (1.45, 0.045),
    ];
    lathe(it, &jar, 24, [0.5, 0.2, 0.08, 1.0]);
    for (low, high, radius) in [(1.05, 1.07, 0.1475), (1.225, 1.245, 0.168)] {
        lathe(
            it,
            &[
                (low, radius - 0.003),
                (high, radius - if low > 1.1 { 0.012 } else { -0.012 }),
            ],
            24,
            DARK,
        );
    }
    for (sin, cos, number) in turns(9) {
        orb(
            it,
            at(sin * 0.162, 1.15, cos * 0.162),
            at(0.05, 0.07, 0.05),
            7,
            if number % 2 == 0 { DARK } else { color },
        );
    }
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.055, 1.44, 0.0),
                at(side * 0.15, 1.42, 0.0),
                at(side * 0.14, 1.27, 0.0),
            ],
            0.013,
            7,
            DARK,
        );
    }
}

/// Keys on numbered hooks behind a hotel's desk.
pub(crate) fn key_cabinet(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.55, 0.0), at(1.0, 0.72, 0.09), 0.008, color);
    for (x, y, number) in each(7, 4) {
        let middle = (x * 0.132, 1.55 + y * 0.166);
        label(it, middle, -0.0465, (0.118, 0.15), shade(color, 0.45));
        label(
            it,
            (middle.0, middle.1 + 0.055),
            -0.048,
            (0.04, 0.022),
            BRASS,
        );
        if number % 4 == 1 {
            it.bevelled(
                at(middle.0, middle.1 - 0.05, -0.05),
                at(0.09, 0.035, 0.01),
                0.002,
                WHITE,
            );
            continue;
        }
        it.bar(
            at(middle.0, middle.1 + 0.03, -0.045),
            at(middle.0, middle.1 + 0.03, -0.062),
            0.004,
            5,
            BRASS,
        );
        it.bar(
            at(middle.0, middle.1 + 0.03, -0.058),
            at(middle.0, middle.1 - 0.015, -0.058),
            0.004,
            5,
            STEEL,
        );
        it.bevelled(
            at(middle.0, middle.1 - 0.038, -0.058),
            at(0.03, 0.046, 0.01),
            0.003,
            if number % 3 == 0 { RED } else { BRASS },
        );
    }
}

/// The bones of a hunting dinosaur on a stage.
pub(crate) fn fossil(it: &mut Solid, color: Color) {
    let bone = [0.6, 0.48, 0.32, 1.0];
    it.bevelled(at(0.0, 0.09, 0.0), at(1.1, 0.18, 3.2), 0.02, color);
    label(it, (0.0, 0.09), -1.6015, (0.4, 0.09), BRASS);
    let spine = [
        at(0.0, 2.05, -1.05),
        at(0.0, 1.85, -0.75),
        at(0.0, 1.55, -0.45),
        at(0.0, 1.48, -0.1),
        at(0.0, 1.45, 0.25),
        at(0.0, 1.4, 0.65),
        at(0.0, 1.32, 1.05),
        at(0.0, 1.28, 1.5),
    ];
    for (step, pair) in spine.windows(2).enumerate() {
        let thick = [0.045, 0.05, 0.06, 0.065, 0.055, 0.04, 0.024][step];
        for part in 0..3_u8 {
            let place = pair[0] + (pair[1] - pair[0]) * ((f32::from(part) + 0.5) / 3.0);
            orb(it, place, at(thick * 1.7, thick * 2.0, 0.14), 6, bone);
            it.block(
                place + Vec3::Y * thick * 1.3,
                at(0.012, thick * 1.8, 0.04),
                bone,
            );
        }
    }
    for rib in 0..7_u8 {
        let z = -0.42 + 0.1 * f32::from(rib);
        let deep = 0.42 - 0.012 * (f32::from(rib) - 2.0).powi(2);
        for side in [-1.0_f32, 1.0] {
            it.pipe(
                &[
                    at(0.0, 1.52, z),
                    at(side * 0.2, 1.42, z - 0.02),
                    at(side * 0.22, 1.5 - deep * 0.7, z - 0.06),
                    at(side * 0.06, 1.52 - deep, z - 0.12),
                ],
                0.014,
                5,
                bone,
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        let step = side * 0.24;
        it.pipe(
            &[
                at(side * 0.12, 1.42, 0.3),
                at(side * 0.2, 0.98, 0.08 - step),
                at(side * 0.2, 0.55, 0.4 - step),
                at(side * 0.2, 0.25, 0.25 - step),
            ],
            0.035,
            7,
            bone,
        );
        orb(it, at(side * 0.13, 1.42, 0.3), at(0.1, 0.22, 0.28), 9, bone);
        for toe in [-1.0_f32, 0.0, 1.0] {
            it.turned(
                (at(side * 0.2, 0.25, 0.25 - step), at(toe * 0.4, -0.3, -1.0)),
                &[(0.0, 0.026), (0.18, 0.018), (0.22, 0.002)],
                6,
                bone,
            );
        }
        it.pipe(
            &[
                at(side * 0.16, 1.32, -0.42),
                at(side * 0.2, 1.14, -0.44),
                at(side * 0.18, 1.08, -0.58),
            ],
            0.017,
            6,
            bone,
        );
        // Jaws with teeth, and the eye.
        it.bevelled(
            at(side * 0.075, 1.98, -1.32),
            at(0.035, 0.06, 0.4),
            0.01,
            bone,
        );
        orb(
            it,
            at(side * 0.09, 2.18, -1.16),
            at(0.05, 0.09, 0.1),
            8,
            DARK,
        );
        for (_, z, _) in each(1, 6) {
            it.turned(
                (at(side * 0.075, 2.1, -1.36 + z * 0.055), -Vec3::Y),
                &[(0.0, 0.013), (0.055, 0.001)],
                5,
                WHITE,
            );
        }
    }
    it.bevelled(at(0.0, 2.16, -1.12), at(0.17, 0.2, 0.26), 0.04, bone);
    it.bevelled(at(0.0, 2.14, -1.36), at(0.18, 0.1, 0.32), 0.03, bone);
    it.bevelled(at(0.0, 1.97, -1.5), at(0.18, 0.05, 0.05), 0.012, bone);
    for z in [-0.4, 0.7] {
        it.bar(at(0.0, 0.18, z), at(0.0, 1.42, z), 0.014, 7, IRON);
    }
}

/// Mats, blocks and rollers for the gym on their rack.
pub(crate) fn mat_rack(it: &mut Solid, color: Color) {
    posts(it, (0.55, 0.2), 1.3, 0.04, IRON);
    for y in [0.12, 0.52, 0.92, 1.28] {
        it.bevelled(at(0.0, y, 0.0), at(1.14, 0.03, 0.44), 0.005, WOOD);
    }
    for (x, y, number) in each(6, 2) {
        let middle = at(x * 0.18, 0.62 + (y + 0.5) * 0.4, 0.0);
        let tone = if number % 3 == 0 { color } else { gay(number) };
        it.bar(
            middle - Vec3::Z * 0.2,
            middle + Vec3::Z * 0.2,
            0.08,
            14,
            tone,
        );
        for radius in [0.055, 0.03] {
            it.turned(
                (middle - Vec3::Z * (0.206 - radius * 0.1), -Vec3::Z),
                &[(0.0, radius), (0.004, radius)],
                12,
                if radius > 0.04 {
                    shade(tone, 0.4)
                } else {
                    tone
                },
            );
        }
    }
    for (x, y, number) in each(5, 2) {
        it.bevelled(
            at(x * 0.2, 0.2 + y * 0.09 + 0.035, 0.0),
            at(0.17, 0.085, 0.3),
            0.012,
            if number % 2 == 0 { color } else { DARK },
        );
    }
}
