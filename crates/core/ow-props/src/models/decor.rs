//! What hangs on the walls of homes, at the height of eyes, and what stands about in them: clocks,
//! plants and homes for pets.

use super::bits::{
    BRASS, CLAY, COCOA, CREAM, EARTH, LEAF, LINEN, PANE, RED, WALNUT, YELLOW, corners, cube, each,
    knob, label, leaf, legs, orb, pot, turned, turns, upright,
};
use super::{STEEL, WHITE, WOOD, at, lathe};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

const SKY: Color = [0.2, 0.42, 0.6, 1.0];
const SEA: Color = [0.03, 0.16, 0.28, 1.0];
const SAND: Color = [0.68, 0.52, 0.32, 1.0];

/// A round mirror with rays of gilded wood.
pub(crate) fn sun_mirror(it: &mut Solid, color: Color) {
    let middle = at(0.0, 1.55, 0.0);
    for (sin, cos, number) in turns(24) {
        let long = if number % 2 == 0 { 0.36 } else { 0.28 };
        let from = middle + at(sin * 0.17, cos * 0.17, 0.006);
        let to = middle + at(sin * long, cos * long, 0.006);
        it.turned(
            (from, to - from),
            &[(0.0, 0.016), (long - 0.17, 0.003)],
            5,
            color,
        );
    }
    it.turned(
        (middle + at(0.0, 0.0, 0.015), -Vec3::Z),
        &[(0.0, 0.19), (0.02, 0.19), (0.028, 0.165)],
        24,
        color,
    );
    it.turned(
        (middle - at(0.0, 0.0, 0.0125), -Vec3::Z),
        &[(0.0, 0.164), (0.004, 0.16)],
        24,
        PANE,
    );
}

/// A poster of a wave and a board.
pub(crate) fn surf_poster(it: &mut Solid, color: Color) {
    it.block(at(0.0, 1.5, 0.0), at(0.6, 0.84, 0.012), DARK_FRAME);
    label(it, (0.0, 1.5), -0.0065, (0.56, 0.8), CREAM);
    label(it, (0.0, 1.6), -0.0082, (0.5, 0.52), shade(color, 1.5));
    it.turned(
        (at(0.12, 1.72, -0.0082), -Vec3::Z),
        &[(0.0, 0.08), (0.0035, 0.08)],
        20,
        YELLOW,
    );
    // The wave curls over from the left.
    let wave = [
        (-0.25, -0.14),
        (0.25, -0.14),
        (0.25, -0.04),
        (0.08, -0.05),
        (-0.02, 0.02),
        (-0.06, 0.12),
        (-0.25, 0.14),
    ];
    it.plate(at(0.0, 1.48, -0.012), &wave, 0.003, (SEA, SEA));
    it.pipe(
        &[
            at(-0.24, 1.625, -0.014),
            at(-0.08, 1.61, -0.014),
            at(-0.01, 1.55, -0.014),
            at(-0.03, 1.51, -0.014),
        ],
        0.008,
        5,
        WHITE,
    );
    let board = [
        (-0.028, -0.09),
        (0.0, -0.11),
        (0.028, -0.09),
        (0.034, 0.0),
        (0.0, 0.13),
        (-0.034, 0.0),
    ];
    turned(it, at(0.12, 1.5, -0.016), (Vec3::Z, 0.5), |it| {
        it.plate(Vec3::ZERO, &board, 0.003, (RED, RED));
    });
    for (y, wide) in [(1.27, 0.42), (1.21, 0.28), (1.16, 0.34)] {
        label(it, (0.0, y), -0.0085, (wide, 0.03), color);
    }
}

const DARK_FRAME: Color = [0.03, 0.028, 0.026, 1.0];

/// A woven cloth with a pattern, on a rod.
pub(crate) fn tapestry(it: &mut Solid, color: Color) {
    it.bar(at(-0.48, 1.92, 0.0), at(0.48, 1.92, 0.0), 0.012, 8, WALNUT);
    for x in [-0.48, 0.48] {
        orb(it, at(x, 1.92, 0.0), cube(0.045), 8, WALNUT);
    }
    it.block(at(0.0, 1.57, 0.0), at(0.86, 0.68, 0.01), LINEN);
    for (_, y, number) in each(1, 5) {
        let tone = [color, shade(color, 0.5), YELLOW][usize::from(number) % 3];
        label(it, (0.0, 1.57 + y * 0.14), -0.0055, (0.86, 0.05), tone);
        for (x, _, _) in each(8, 1) {
            let middle = at(x * 0.1, 1.57 + y * 0.14, -0.0085);
            let ring = [
                at(-0.03, 0.0, 0.0),
                at(0.0, -0.036, 0.0),
                at(0.03, 0.0, 0.0),
                at(0.0, 0.036, 0.0),
            ];
            it.face_from(at(0.0, 1.5, 0.5), &ring.map(|off| middle + off), CREAM);
        }
    }
    for (x, _, _) in each(22, 1) {
        it.bar(
            at(x * 0.039, 1.23, 0.0),
            at(x * 0.039, 1.15, 0.0),
            0.005,
            4,
            shade(color, 0.8),
        );
    }
}

/// Five painted plates on a wall.
pub(crate) fn wall_plates(it: &mut Solid, color: Color) {
    let spots = [
        (0.0, 1.55, 0.15),
        (-0.3, 1.68, 0.11),
        (0.3, 1.42, 0.11),
        (-0.27, 1.4, 0.09),
        (0.28, 1.7, 0.09),
    ];
    for (number, (x, y, radius)) in spots.into_iter().enumerate() {
        let foot = at(x, y, 0.012);
        it.turned(
            (foot, -Vec3::Z),
            &[
                (0.0, radius * 0.6),
                (0.016, radius),
                (0.02, radius * 0.97),
                (0.012, radius * 0.7),
            ],
            22,
            WHITE,
        );
        let tone = if number % 2 == 0 {
            color
        } else {
            shade(color, 0.5)
        };
        it.turned(
            (foot - Vec3::Z * 0.011, -Vec3::Z),
            &[(0.0, radius * 0.62), (0.0035, radius * 0.6)],
            18,
            tone,
        );
        for (sin, cos, _) in turns(8) {
            let place = foot + at(sin * radius * 0.84, cos * radius * 0.84, -0.0175);
            orb(it, place, at(radius * 0.16, radius * 0.16, 0.005), 6, tone);
        }
        orb(
            it,
            foot - Vec3::Z * 0.0145,
            at(radius * 0.4, radius * 0.4, 0.006),
            10,
            CREAM,
        );
    }
}

/// A clock like a small house, from which a bird comes.
pub(crate) fn cuckoo_clock(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.62, 0.0), at(0.26, 0.3, 0.13), 0.006, WALNUT);
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 0.095, 1.82, -0.01),
            (Vec3::Z, -side * 0.72),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.27, 0.025, 0.19), 0.005, color);
            },
        );
        let from = at(side * 0.13, 1.49, -0.07);
        leaf(it, from, from + at(side * 0.05, 0.16, -0.01), 0.07, LEAF);
        it.bar(
            at(side * 0.05, 1.47, -0.02),
            at(side * 0.05, 1.24 + side * 0.04, -0.02),
            0.002,
            4,
            BRASS,
        );
        let cone = [(0.0, 0.005), (0.03, 0.02), (0.07, 0.014), (0.08, 0.004)];
        upright(
            it,
            at(side * 0.05, 1.17 + side * 0.04, -0.02),
            &cone,
            8,
            COCOA,
        );
    }
    let gable = [(-0.13, 0.0), (0.13, 0.0), (0.0, 0.115)];
    it.plate(at(0.0, 1.765, -0.055), &gable, 0.02, (WALNUT, WALNUT));
    it.turned(
        (at(0.0, 1.6, -0.064), -Vec3::Z),
        &[(0.0, 0.085), (0.008, 0.08)],
        20,
        CREAM,
    );
    for (sin, cos, _) in turns(12) {
        orb(
            it,
            at(sin * 0.066, 1.6 + cos * 0.066, -0.073),
            cube(0.01),
            5,
            COCOA,
        );
    }
    it.bar(
        at(0.0, 1.6, -0.0745),
        at(0.03, 1.63, -0.0745),
        0.003,
        4,
        COCOA,
    );
    it.bar(
        at(0.0, 1.6, -0.0745),
        at(-0.012, 1.655, -0.0745),
        0.003,
        4,
        COCOA,
    );
    label(it, (0.0, 1.735), -0.0665, (0.06, 0.07), DARK_FRAME);
    orb(it, at(0.0, 1.73, -0.09), at(0.034, 0.034, 0.05), 8, SKY);
    it.turned(
        (at(0.0, 1.732, -0.112), -Vec3::Z),
        &[(0.0, 0.007), (0.02, 0.001)],
        6,
        YELLOW,
    );
    it.bar(
        at(0.0, 1.47, -0.04),
        at(0.02, 1.32, -0.04),
        0.004,
        5,
        WALNUT,
    );
    it.turned(
        (at(0.022, 1.31, -0.036), -Vec3::Z),
        &[(0.0, 0.026), (0.008, 0.024)],
        14,
        BRASS,
    );
}

/// A lamp on a wall, its shade open above and below.
pub(crate) fn wall_lamp(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.6, 0.08), at(0.09, 0.2, 0.02), 0.006, BRASS);
    it.pipe(
        &[
            at(0.0, 1.56, 0.07),
            at(0.0, 1.53, 0.0),
            at(0.0, 1.56, -0.03),
            at(0.0, 1.62, -0.03),
        ],
        0.008,
        7,
        BRASS,
    );
    upright(
        it,
        at(0.0, 1.62, -0.03),
        &[(0.0, 0.024), (0.01, 0.03), (0.02, 0.014)],
        12,
        BRASS,
    );
    orb(it, at(0.0, 1.69, -0.03), at(0.05, 0.09, 0.05), 10, GLOW);
    let shape = [(0.0, 0.095), (0.17, 0.065), (0.17, 0.06), (0.004, 0.09)];
    for pair in shape.windows(2) {
        it.band(
            (at(0.0, 1.63, -0.03), Vec3::Y),
            (pair[0], pair[1]),
            18,
            color,
        );
    }
    it.band(
        (at(0.0, 1.63, -0.03), Vec3::Y),
        (shape[3], shape[0]),
        18,
        color,
    );
}

/// Hooks with keys, a hat and a dog's lead.
pub(crate) fn key_rack(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.62, 0.0), at(0.7, 0.13, 0.025), 0.006, color);
    label(it, (0.0, 1.655), -0.0125, (0.3, 0.03), CREAM);
    for (x, _, number) in each(5, 1) {
        let x = x * 0.14;
        it.pipe(
            &[at(x, 1.6, -0.012), at(x, 1.585, -0.05), at(x, 1.61, -0.06)],
            0.005,
            6,
            BRASS,
        );
        if number % 2 == 0 {
            it.hoop(
                &round(at(x, 1.565, -0.048), Vec3::Z, (0.018, 0.018), 10),
                0.0025,
                4,
                STEEL,
            );
            for (side, tone) in [(-0.012_f32, STEEL), (0.01, BRASS)] {
                it.block(
                    at(x + side, 1.52, -0.048 + side * 0.4),
                    at(0.009, 0.055, 0.003),
                    tone,
                );
                it.turned(
                    (at(x + side, 1.547, -0.045 + side * 0.4), -Vec3::Z),
                    &[(0.0, 0.013), (0.0035, 0.013)],
                    10,
                    tone,
                );
            }
        }
    }
    it.pipe(
        &[
            at(-0.14, 1.59, -0.05),
            at(-0.17, 1.3, -0.045),
            at(-0.155, 1.235, -0.045),
            at(-0.133, 1.215, -0.045),
            at(-0.112, 1.235, -0.045),
            at(-0.1, 1.3, -0.045),
            at(-0.135, 1.59, -0.045),
        ],
        0.006,
        5,
        RED,
    );
    turned(it, at(0.14, 1.53, -0.05), (Vec3::X, 0.2), |it| {
        it.turned(
            (Vec3::ZERO, -Vec3::Z),
            &[
                (0.0, 0.15),
                (0.008, 0.15),
                (0.012, 0.085),
                (0.08, 0.075),
                (0.09, 0.04),
            ],
            18,
            [0.62, 0.46, 0.22, 1.0],
        );
        it.turned(
            (at(0.0, 0.0, -0.013), -Vec3::Z),
            &[(0.0, 0.087), (0.022, 0.084)],
            18,
            color,
        );
    });
}

/// A calendar with a picture over its month.
pub(crate) fn calendar(it: &mut Solid, color: Color) {
    knob(it, (0.0, 1.8), 0.004, 0.006, STEEL);
    it.block(at(0.0, 1.5, 0.0), at(0.34, 0.58, 0.006), WHITE);
    label(it, (0.0, 1.64), -0.0035, (0.32, 0.26), SKY);
    label(it, (0.0, 1.545), -0.0055, (0.32, 0.07), SAND);
    label(it, (0.0, 1.595), -0.0055, (0.32, 0.03), SEA);
    it.bar(
        at(0.08, 1.54, -0.008),
        at(0.06, 1.68, -0.008),
        0.005,
        5,
        WALNUT,
    );
    for (sin, cos, _) in turns(7) {
        let top = at(0.06, 1.68, -0.009);
        leaf(
            it,
            top,
            top + at(sin * 0.055, cos * 0.03 - 0.012, -0.001),
            0.018,
            LEAF,
        );
    }
    label(it, (0.0, 1.475), -0.0035, (0.32, 0.045), color);
    for (x, y, number) in each(7, 5) {
        let tone = if number % 7 == 0 {
            color
        } else {
            [0.3, 0.3, 0.32, 1.0]
        };
        label(
            it,
            (x * 0.044, 1.34 + y * 0.044),
            -0.003,
            (0.017, 0.017),
            tone,
        );
    }
    for (x, _, _) in each(14, 1) {
        it.bar(
            at(x * 0.022, 1.783, -0.006),
            at(x * 0.022, 1.797, -0.002),
            0.003,
            4,
            STEEL,
        );
    }
}

/// Three pictures side by side that make one, of the coast.
pub(crate) fn three_pictures(it: &mut Solid, color: Color) {
    for (x, _, number) in each(3, 1) {
        let middle = x * 0.34;
        it.bevelled(at(middle, 1.55, 0.0), at(0.31, 0.6, 0.03), 0.004, CREAM);
        label(it, (middle, 1.55), -0.0155, (0.31, 0.6), shade(color, 1.5));
        label(it, (middle, 1.4), -0.0175, (0.31, 0.3), SEA);
        let low = 0.05 + 0.03 * f32::from(number);
        label(it, (middle, 1.25 + low), -0.0195, (0.31, low * 2.0), SAND);
        // The hills behind the bay go through all three.
        let hills = [
            (-0.155, 0.0),
            (0.155, 0.0),
            (0.155, 0.13 - 0.045 * f32::from(number)),
            (-0.155, 0.17 - 0.045 * f32::from(number)),
        ];
        it.plate(
            at(middle, 1.55, -0.0195),
            &hills,
            0.003,
            (shade(LEAF, 1.2), LEAF),
        );
    }
    it.turned(
        (at(0.36, 1.74, -0.0175), -Vec3::Z),
        &[(0.0, 0.05), (0.004, 0.05)],
        18,
        YELLOW,
    );
    let sail = [(-0.04, 0.0), (0.04, 0.0), (0.0, 0.1)];
    it.plate(at(0.3, 1.46, -0.021), &sail, 0.003, (WHITE, WHITE));
}

/// A tall clock with a pendulum behind glass.
pub(crate) fn grandfather_clock(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.05, 0.0), at(0.5, 0.1, 0.3), 0.01, color);
    it.bevelled(at(0.0, 0.3, 0.0), at(0.44, 0.42, 0.26), 0.008, color);
    it.bevelled(at(0.0, 0.95, 0.09), at(0.34, 0.92, 0.05), 0.004, color);
    for x in [-0.155, 0.155] {
        it.bevelled(at(x, 0.95, 0.0), at(0.035, 0.92, 0.22), 0.006, color);
    }
    it.bevelled(at(0.0, 1.62, 0.0), at(0.46, 0.46, 0.27), 0.008, color);
    it.bevelled(
        at(0.0, 1.41, 0.0),
        at(0.5, 0.04, 0.3),
        0.01,
        shade(color, 1.3),
    );
    it.turned(
        (at(0.0, 1.8, 0.13), -Vec3::Z),
        &[(0.0, 0.2), (0.27, 0.2)],
        20,
        color,
    );
    for x in [-0.2, 0.0, 0.2] {
        orb(
            it,
            at(x, if x == 0.0 { 2.03 } else { 1.89 }, 0.0),
            at(0.05, 0.07, 0.05),
            8,
            BRASS,
        );
    }
    label(it, (0.0, 0.3), -0.131, (0.34, 0.32), shade(color, 1.3));
    it.turned(
        (at(0.0, 1.64, -0.133), -Vec3::Z),
        &[(0.0, 0.175), (0.012, 0.17)],
        24,
        BRASS,
    );
    it.turned(
        (at(0.0, 1.64, -0.144), -Vec3::Z),
        &[(0.0, 0.155), (0.004, 0.155)],
        24,
        CREAM,
    );
    for (sin, cos, number) in turns(12) {
        let size = if number % 3 == 0 { 0.022 } else { 0.012 };
        label(
            it,
            (sin * 0.128, 1.64 + cos * 0.128),
            -0.149,
            (size, size),
            DARK_FRAME,
        );
    }
    it.bar(
        at(0.0, 1.64, -0.153),
        at(0.055, 1.69, -0.153),
        0.005,
        5,
        DARK_FRAME,
    );
    it.bar(
        at(0.0, 1.64, -0.153),
        at(-0.02, 1.75, -0.153),
        0.004,
        5,
        DARK_FRAME,
    );
    it.bar(at(0.0, 1.38, 0.02), at(0.035, 0.75, 0.02), 0.006, 6, BRASS);
    it.turned(
        (at(0.037, 0.72, 0.03), -Vec3::Z),
        &[(0.0, 0.055), (0.012, 0.065), (0.022, 0.05)],
        18,
        BRASS,
    );
    for (x, low) in [(-0.09, 0.85), (0.1, 1.02)] {
        it.bar(at(x, 1.38, 0.04), at(x, low, 0.04), 0.002, 4, BRASS);
        upright(
            it,
            at(x, low - 0.17, 0.04),
            &[(0.0, 0.02), (0.17, 0.02)],
            10,
            BRASS,
        );
    }
}

/// A tree of posts for a cat, with its bed, its cave and a ball.
pub(crate) fn cat_tree(it: &mut Solid, color: Color) {
    let rope = [0.58, 0.44, 0.26, 1.0];
    it.bevelled(at(0.0, 0.025, 0.0), at(0.6, 0.05, 0.5), 0.012, color);
    for (x, z, high) in [(-0.2, 0.14, 0.78), (0.2, 0.14, 1.3), (0.2, -0.15, 0.5)] {
        it.bar(at(x, 0.05, z), at(x, high, z), 0.042, 10, rope);
        for ring in 0..(high * 9.0) as u8 {
            let y = 0.1 + 0.1 * f32::from(ring);
            upright(
                it,
                at(x, y, z),
                &[(0.0, 0.0445), (0.03, 0.0445)],
                10,
                shade(rope, 0.75),
            );
        }
    }
    it.bevelled(at(0.05, 0.52, 0.0), at(0.5, 0.04, 0.44), 0.015, color);
    it.bevelled(at(-0.13, 0.8, 0.1), at(0.34, 0.04, 0.3), 0.015, color);
    let nest = [
        (0.0, 0.17),
        (0.02, 0.2),
        (0.1, 0.21),
        (0.11, 0.19),
        (0.03, 0.16),
    ];
    upright(it, at(0.16, 1.3, 0.05), &nest, 18, color);
    // The cave under the middle floor.
    it.bevelled(
        at(-0.1, 0.22, -0.06),
        at(0.32, 0.34, 0.32),
        0.03,
        shade(color, 0.8),
    );
    it.turned(
        (at(-0.1, 0.2, -0.218), -Vec3::Z),
        &[(0.0, 0.1), (0.005, 0.1)],
        18,
        DARK_FRAME,
    );
    it.bar(
        at(-0.25, 0.79, -0.02),
        at(-0.25, 0.62, -0.02),
        0.002,
        4,
        WHITE,
    );
    orb(it, at(-0.25, 0.6, -0.02), cube(0.05), 8, RED);
}

/// A plant of stiff upright leaves with pale edges.
pub(crate) fn snake_plant(it: &mut Solid, color: Color) {
    pot(it, Vec3::ZERO, (0.17, 0.28), color);
    for (count, out, high) in [(8_u8, 0.1, 0.62), (6, 0.055, 0.82), (3, 0.02, 0.95)] {
        for (sin, cos, number) in turns(count) {
            let high = high - 0.06 * f32::from(number % 3);
            let foot = at(sin * out * 0.8, 0.25, cos * out * 0.8);
            let tip = at(sin * out * 1.9, 0.25 + high, cos * out * 1.9);
            let aside = at(cos, 0.0, -sin);
            let middle = foot + (tip - foot) * 0.5;
            let outward = at(-sin, 0.0, -cos) * 0.008;
            for (wide, tone, lift) in [(0.03, [0.45, 0.5, 0.12, 1.0], 0.0), (0.022, LEAF, 1.0)] {
                let ring = [
                    foot - aside * (wide * 0.7),
                    middle - aside * wide,
                    tip,
                    middle + aside * wide,
                    foot + aside * (wide * 0.7),
                ];
                let off = outward * (0.2 + 0.25 * lift);
                it.face(&ring.map(|at| at + off), tone);
                let mut back = ring.map(|at| at - off);
                back.reverse();
                it.face(&back, tone);
            }
        }
    }
}

/// A small tree with broad shining leaves.
pub(crate) fn rubber_plant(it: &mut Solid, color: Color) {
    pot(it, Vec3::ZERO, (0.19, 0.32), color);
    for (lean, high) in [(0.0_f32, 1.45), (0.12, 1.1), (-0.1, 0.95)] {
        let foot = at(lean * 0.3, 0.28, lean * 0.2);
        let top = at(lean * 1.4, high, lean * 0.8);
        it.bar(foot, top, 0.011, 6, WALNUT);
        for step in 0..11_u8 {
            let share = 0.25 + 0.075 * f32::from(step);
            let (sin, cos) = (f32::from(step) * 2.4 + lean * 9.0).sin_cos();
            let from = foot + (top - foot) * share;
            let to = from + at(sin * 0.23, 0.08 - 0.05 * share, cos * 0.23);
            leaf(
                it,
                from,
                to,
                0.11,
                shade(LEAF, 0.7 + 0.12 * f32::from(step % 4)),
            );
        }
        leaf(
            it,
            top,
            top + at(0.02, 0.12, 0.0),
            0.05,
            [0.3, 0.12, 0.06, 1.0],
        );
    }
}

/// An orchid with two bows of flowers.
pub(crate) fn orchid(it: &mut Solid, color: Color) {
    pot(it, Vec3::ZERO, (0.065, 0.11), WHITE);
    for (sin, cos, number) in turns(6) {
        let to = at(sin * 0.14, 0.13 + 0.02 * f32::from(number % 2), cos * 0.14);
        leaf(it, at(sin * 0.02, 0.1, cos * 0.02), to, 0.05, LEAF);
    }
    for side in [-1.0_f32, 1.0] {
        let bow: Vec<Vec3> = (0..8_u8)
            .map(|step| {
                let share = f32::from(step) / 7.0;
                at(
                    side * (0.02 + 0.15 * share * share),
                    0.1 + 0.42 * (share * 1.9).sin() + 0.03 * side,
                    -0.02 * share,
                )
            })
            .collect();
        it.pipe(&bow, 0.003, 5, [0.12, 0.26, 0.06, 1.0]);
        for middle in bow.iter().skip(3) {
            let heart = *middle + at(0.0, -0.012, -0.018);
            for (sin, cos, _) in turns(5) {
                let tip = heart + at(sin * 0.034, cos * 0.034, -0.004);
                let aside = at(cos * 0.015, -sin * 0.015, -0.006);
                let half = heart + at(sin * 0.02, cos * 0.02, 0.0);
                it.face_from(
                    heart + Vec3::Z,
                    &[heart, half - aside, tip, half + aside],
                    color,
                );
                it.face_from(
                    heart - Vec3::Z,
                    &[heart, half - aside, tip, half + aside],
                    shade(color, 0.8),
                );
            }
            orb(it, heart - Vec3::Z * 0.006, cube(0.012), 6, YELLOW);
        }
    }
}

/// A tiny old tree in a tray.
pub(crate) fn bonsai(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.035, 0.0), at(0.3, 0.05, 0.2), 0.012, color);
    for (x, z) in corners(0.11, 0.07) {
        it.bevelled(at(x, 0.008, z), at(0.04, 0.016, 0.03), 0.004, color);
    }
    it.bevelled(at(0.0, 0.0605, 0.0), at(0.27, 0.008, 0.17), 0.002, EARTH);
    orb(
        it,
        at(0.06, 0.06, -0.02),
        at(0.13, 0.03, 0.1),
        10,
        [0.12, 0.24, 0.04, 1.0],
    );
    let trunk = [
        at(-0.05, 0.06, 0.0),
        at(-0.02, 0.12, 0.01),
        at(-0.05, 0.18, 0.0),
        at(0.0, 0.25, -0.01),
        at(-0.01, 0.31, 0.0),
    ];
    for (step, pair) in trunk.windows(2).enumerate() {
        it.bar(pair[0], pair[1], 0.022 - 0.004 * step as f32, 8, WALNUT);
    }
    it.bar(trunk[1], at(0.07, 0.17, 0.0), 0.009, 6, WALNUT);
    it.bar(trunk[2], at(-0.13, 0.23, 0.01), 0.008, 6, WALNUT);
    for (x, y, wide) in [
        (0.09, 0.185, 0.14),
        (-0.14, 0.245, 0.13),
        (0.0, 0.33, 0.17),
        (0.05, 0.27, 0.12),
    ] {
        for (sin, cos, number) in turns(5) {
            let place = at(
                x + sin * wide * 0.28,
                y + 0.008 * f32::from(number % 2),
                cos * wide * 0.26,
            );
            orb(
                it,
                place,
                at(wide * 0.5, 0.045, wide * 0.5),
                7,
                shade(LEAF, 0.9 + 0.25 * f32::from(number % 3)),
            );
        }
    }
    orb(
        it,
        at(0.1, 0.07, 0.05),
        at(0.04, 0.03, 0.03),
        7,
        [0.3, 0.3, 0.3, 1.0],
    );
}

/// Three fat little plants in pots.
pub(crate) fn succulents(it: &mut Solid, color: Color) {
    for (x, _, number) in each(3, 1) {
        let foot = at(x * 0.11, 0.0, 0.0);
        pot(
            it,
            foot,
            (0.045, 0.07),
            if number == 1 { CLAY } else { color },
        );
        let green = [
            [0.2, 0.36, 0.22, 1.0],
            [0.3, 0.14, 0.16, 1.0],
            [0.12, 0.3, 0.1, 1.0],
        ][usize::from(number)];
        for ring in 0..3_u8 {
            let share = f32::from(ring);
            for (sin, cos, _) in turns(8 - ring * 2) {
                let out = 0.036 - 0.011 * share;
                let from = foot + at(0.0, 0.064 + 0.008 * share, 0.0);
                let to = from + at(sin * out, 0.012 + 0.012 * share, cos * out);
                it.turned(
                    (from, to - from),
                    &[(0.0, 0.004), (out * 0.75, 0.009), (out * 1.15, 0.001)],
                    5,
                    shade(green, 1.0 + 0.2 * share),
                );
            }
        }
    }
}

/// A cage on a stand with a yellow bird.
pub(crate) fn bird_cage(it: &mut Solid, color: Color) {
    legs(it, (0.14, 0.14), (0.0, 0.8), 0.012, WALNUT);
    it.bevelled(at(0.0, 0.3, 0.0), at(0.3, 0.02, 0.3), 0.005, WALNUT);
    it.bevelled(at(0.0, 0.8, 0.0), at(0.4, 0.03, 0.4), 0.008, WALNUT);
    upright(
        it,
        at(0.0, 0.815, 0.0),
        &[(0.0, 0.18), (0.05, 0.18), (0.055, 0.17)],
        20,
        color,
    );
    for (sin, cos, _) in turns(16) {
        let wire: Vec<Vec3> = [
            (0.86, 0.17),
            (1.2, 0.17),
            (1.29, 0.15),
            (1.36, 0.1),
            (1.4, 0.02),
        ]
        .map(|(y, out)| at(sin * out, y, cos * out))
        .to_vec();
        it.pipe(&wire, 0.0025, 4, BRASS);
    }
    it.hoop(
        &round(at(0.0, 1.2, 0.0), Vec3::Y, (0.171, 0.171), 20),
        0.004,
        5,
        BRASS,
    );
    it.hoop(
        &round(at(0.0, 1.45, 0.0), Vec3::Z, (0.03, 0.04), 12),
        0.004,
        5,
        BRASS,
    );
    it.bar(at(-0.165, 1.0, 0.0), at(0.165, 1.0, 0.0), 0.006, 6, WOOD);
    orb(it, at(0.02, 1.05, 0.0), at(0.06, 0.085, 0.06), 10, YELLOW);
    orb(it, at(0.02, 1.1, -0.012), cube(0.045), 10, YELLOW);
    it.turned(
        (at(0.02, 1.098, -0.033), -Vec3::Z),
        &[(0.0, 0.007), (0.014, 0.001)],
        6,
        RED,
    );
    leaf(
        it,
        at(0.02, 1.03, 0.02),
        at(0.02, 0.96, 0.05),
        0.03,
        shade(YELLOW, 0.6),
    );
    upright(
        it,
        at(-0.1, 0.87, -0.08),
        &[(0.0, 0.025), (0.03, 0.03)],
        10,
        WHITE,
    );
}

/// Moss and ferns under a bell of glass.
pub(crate) fn terrarium(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.13), (0.02, 0.135), (0.03, 0.12)], 22, color);
    lathe(it, &[(0.03, 0.11), (0.055, 0.1), (0.065, 0.06)], 18, EARTH);
    for (sin, cos, number) in turns(7) {
        let place = at(sin * 0.07, 0.062, cos * 0.07);
        orb(
            it,
            place,
            at(0.06, 0.035, 0.05),
            7,
            shade([0.12, 0.26, 0.05, 1.0], 0.8 + 0.2 * f32::from(number % 3)),
        );
    }
    for (sin, cos, number) in turns(11) {
        let high = 0.13 + 0.025 * f32::from(number * 4 % 5);
        leaf(
            it,
            at(sin * 0.01, 0.06, cos * 0.01),
            at(sin * 0.07, high, cos * 0.07),
            0.024,
            LEAF,
        );
    }
    orb(
        it,
        at(0.05, 0.075, -0.06),
        at(0.04, 0.04, 0.035),
        8,
        [0.35, 0.34, 0.33, 1.0],
    );
    // Glass shows as its edges.
    for y in [0.032_f32, 0.2] {
        it.hoop(
            &round(at(0.0, y, 0.0), Vec3::Y, (0.118, 0.118), 22),
            0.0025,
            4,
            PANE,
        );
    }
    for (sin, cos, _) in turns(8) {
        let rib: Vec<Vec3> = [
            (0.032, 0.118),
            (0.2, 0.118),
            (0.25, 0.09),
            (0.275, 0.04),
            (0.28, 0.01),
        ]
        .map(|(y, out)| at(sin * out, y, cos * out))
        .to_vec();
        it.pipe(&rib, 0.002, 4, PANE);
    }
    orb(it, at(0.0, 0.295, 0.0), cube(0.03), 10, color);
}
