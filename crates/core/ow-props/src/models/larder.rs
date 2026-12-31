//! More food: fruit and vegetables, packets, sweets, whole meals and drinks. Each stands on what
//! is under it at zero, its front away from the hand.

use super::bits::{
    BRASS, COCOA, CREAM, CRUST, LEAF, LINEN, PANE, RED, WALNUT, YELLOW, bowl, corners, cube, dish,
    each, flask, gay, label, leaf, orb, patch, turned, turns, upright,
};
use super::{STEEL, WHITE, WOOD, at, lathe};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

const GREEN: Color = [0.1, 0.3, 0.05, 1.0];
const MEAT: Color = [0.2, 0.06, 0.025, 1.0];

/// An open tray of thin card, as berries are sold in.
fn punnet(it: &mut Solid, (wide, high, long): (f32, f32, f32), color: Color) {
    it.block(at(0.0, 0.003, 0.0), at(wide, 0.006, long), color);
    for side in [-0.5_f32, 0.5] {
        it.block(
            at(side * wide, high * 0.5, 0.0),
            at(0.004, high, long),
            color,
        );
        it.block(
            at(0.0, high * 0.5, side * long),
            at(wide, high, 0.004),
            color,
        );
    }
}

pub(crate) fn pear(it: &mut Solid, color: Color) {
    let rims = [
        (0.0, 0.012),
        (0.008, 0.028),
        (0.026, 0.036),
        (0.044, 0.034),
        (0.062, 0.022),
        (0.078, 0.016),
        (0.086, 0.008),
    ];
    lathe(it, &rims, 14, color);
    it.bar(at(0.0, 0.08, 0.0), at(0.006, 0.104, 0.0), 0.002, 5, WALNUT);
    leaf(
        it,
        at(0.003, 0.092, 0.0),
        at(0.036, 0.1, -0.01),
        0.018,
        LEAF,
    );
}

pub(crate) fn grapes(it: &mut Solid, color: Color) {
    for (row, count) in [6_u8, 5, 4, 3, 1].into_iter().enumerate() {
        let far = 0.03 * row as f32;
        for (sin, cos, number) in turns(count) {
            let out = 0.008 * f32::from(count - 1);
            let up = 0.013 + (cos * 0.5 + 0.5) * out * 0.7;
            let tone = shade(color, 0.8 + 0.12 * f32::from(number % 4));
            orb(it, at(sin * out, up, 0.05 - far), cube(0.026), 8, tone);
        }
    }
    let stalk = [
        at(0.0, 0.03, 0.05),
        at(0.0, 0.05, 0.075),
        at(0.012, 0.055, 0.095),
    ];
    it.pipe(&stalk, 0.003, 5, WALNUT);
    leaf(it, at(0.0, 0.05, 0.075), at(-0.05, 0.05, 0.09), 0.045, LEAF);
}

pub(crate) fn strawberries(it: &mut Solid, color: Color) {
    punnet(it, (0.17, 0.06, 0.12), color);
    for (x, z, number) in each(5, 3) {
        let y = 0.047 + 0.012 * f32::from(number * 5 % 3);
        let place = at(x * 0.032, y, z * 0.036);
        orb(it, place, at(0.03, 0.036, 0.03), 8, RED);
        for (sin, cos, _) in turns(3) {
            let foot = place + at(0.0, 0.017, 0.0);
            leaf(
                it,
                foot,
                foot + at(sin * 0.013, 0.001, cos * 0.013),
                0.007,
                GREEN,
            );
        }
    }
}

/// One whole and one cut open with its stone.
pub(crate) fn avocados(it: &mut Solid, color: Color) {
    let rims = [
        (0.0, 0.01),
        (0.01, 0.027),
        (0.035, 0.034),
        (0.07, 0.022),
        (0.092, 0.008),
    ];
    turned(it, at(-0.04, 0.034, 0.045), (Vec3::X, -1.571), |it| {
        lathe(it, &rims, 14, color);
    });
    let outline: Vec<(f32, f32)> = rims
        .iter()
        .map(|(up, out)| (*out, *up))
        .chain(rims.iter().rev().map(|(up, out)| (-*out, *up)))
        .collect();
    turned(it, at(0.04, 0.012, 0.045), (Vec3::X, -1.571), |it| {
        it.plate(Vec3::ZERO, &outline, 0.024, ([0.6, 0.62, 0.16, 1.0], color));
    });
    orb(
        it,
        at(0.04, 0.026, 0.012),
        at(0.034, 0.026, 0.034),
        10,
        [0.2, 0.08, 0.03, 1.0],
    );
}

/// Tomatoes on their vine.
pub(crate) fn tomatoes(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(-0.09, 0.056, 0.0),
            at(0.0, 0.068, 0.004),
            at(0.1, 0.06, 0.0),
        ],
        0.003,
        5,
        GREEN,
    );
    for (x, z, _) in each(3, 2) {
        let place = at(x * 0.062, 0.027, z * 0.058);
        orb(it, place, at(0.058, 0.052, 0.058), 12, color);
        let top = place + at(0.0, 0.026, 0.0);
        it.bar(top, at(x * 0.06, 0.064, 0.002), 0.002, 4, GREEN);
        for (sin, cos, _) in turns(5) {
            leaf(
                it,
                top,
                top + at(sin * 0.018, -0.002, cos * 0.018),
                0.006,
                GREEN,
            );
        }
    }
}

/// Three ears of corn in their leaves.
pub(crate) fn corn(it: &mut Solid, color: Color) {
    for (x, turn) in [(-0.05, 0.12), (0.0, 0.0), (0.05, -0.12)] {
        turned(it, at(x, 0.024, 0.1), (Vec3::Y, turn), |it| {
            turned(it, Vec3::ZERO, (Vec3::X, -1.571), |it| {
                let rims = [(0.0, 0.016), (0.02, 0.023), (0.15, 0.019), (0.19, 0.006)];
                lathe(it, &rims, 12, color);
                for ring in 0..9_u8 {
                    let up = 0.05 + 0.014 * f32::from(ring);
                    lathe(
                        it,
                        &[(up, 0.0234), (up + 0.008, 0.0228)],
                        12,
                        shade(color, 1.25),
                    );
                }
                it.bar(at(0.0, -0.03, 0.0), at(0.0, 0.004, 0.0), 0.009, 7, GREEN);
            });
            for (sin, cos, _) in turns(5) {
                let from = at(sin * 0.014, cos * 0.014, 0.0);
                leaf(it, from, at(sin * 0.026, cos * 0.022, -0.12), 0.034, GREEN);
            }
        });
    }
}

pub(crate) fn broccoli(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.018), (0.06, 0.022), (0.08, 0.034)],
        10,
        shade(color, 1.8),
    );
    for (count, out, up, size) in [
        (8_u8, 0.05, 0.085, 0.052),
        (5, 0.026, 0.108, 0.05),
        (1, 0.0, 0.12, 0.05),
    ] {
        for (sin, cos, number) in turns(count) {
            let tone = shade(color, 0.85 + 0.15 * f32::from(number % 3));
            orb(it, at(sin * out, up, cos * out), cube(size), 8, tone);
        }
    }
}

/// Three peppers, of which one has the main colour.
pub(crate) fn peppers(it: &mut Solid, color: Color) {
    for (x, z, tone) in [
        (-0.05, 0.02, color),
        (0.045, 0.03, YELLOW),
        (0.0, -0.045, GREEN),
    ] {
        for (sin, cos, _) in turns(4) {
            orb(
                it,
                at(x + sin * 0.017, 0.042, z + cos * 0.017),
                at(0.048, 0.084, 0.048),
                8,
                tone,
            );
        }
        it.bar(at(x, 0.076, z), at(x + 0.006, 0.104, z), 0.005, 6, GREEN);
    }
}

pub(crate) fn mushrooms(it: &mut Solid, color: Color) {
    punnet(it, (0.17, 0.045, 0.12), color);
    for (x, z, number) in each(4, 3) {
        let place = at(x * 0.04, 0.022 + 0.008 * f32::from(number % 3), z * 0.037);
        upright(it, place, &[(0.0, 0.008), (0.026, 0.007)], 7, LINEN);
        let cap = [(0.0, 0.018), (0.008, 0.019), (0.018, 0.012), (0.021, 0.0)];
        upright(it, place + at(0.0, 0.02, 0.0), &cap, 10, CREAM);
    }
}

/// Spaghetti in a clear packet.
pub(crate) fn pasta(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.13, 0.0),
        at(0.075, 0.26, 0.036),
        0.01,
        [0.8, 0.6, 0.25, 1.0],
    );
    it.bevelled(at(0.0, 0.05, 0.0), at(0.08, 0.1, 0.041), 0.008, color);
    it.bevelled(at(0.0, 0.235, 0.0), at(0.08, 0.04, 0.041), 0.008, color);
    for strand in 0..6_u8 {
        let x = -0.03 + 0.012 * f32::from(strand);
        label(
            it,
            (x, 0.157),
            -0.0182,
            (0.0035, 0.11),
            [0.62, 0.42, 0.13, 1.0],
        );
    }
    label(it, (0.0, 0.056), -0.0208, (0.06, 0.04), WHITE);
    label(it, (0.0, 0.056), -0.0228, (0.045, 0.012), color);
}

pub(crate) fn flour(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.085, 0.0), at(0.11, 0.17, 0.07), 0.008, LINEN);
    it.block(
        at(0.0, 0.176, 0.0),
        at(0.104, 0.02, 0.03),
        shade(LINEN, 0.85),
    );
    label(it, (0.0, 0.09), -0.0352, (0.111, 0.075), color);
    label(it, (0.0, 0.108), -0.0372, (0.08, 0.016), WHITE);
    // An ear of wheat.
    for (x, y, _) in each(2, 4) {
        let place = at(x * 0.012, 0.075 + y * 0.009, -0.0372);
        orb(it, place, at(0.01, 0.011, 0.003), 6, YELLOW);
    }
}

pub(crate) fn honey(it: &mut Solid, color: Color) {
    let amber = [0.75, 0.33, 0.02, 1.0];
    let rims = [
        (0.0, 0.034),
        (0.008, 0.043),
        (0.05, 0.045),
        (0.085, 0.034),
        (0.09, 0.033),
    ];
    lathe(it, &rims, 16, amber);
    lathe(
        it,
        &[(0.088, 0.037), (0.108, 0.037), (0.111, 0.034)],
        16,
        color,
    );
    lathe(it, &[(0.024, 0.0456), (0.062, 0.0456)], 16, WHITE);
    for (x, y, _) in each(3, 2) {
        let x = x * 0.014 + if y > 0.0 { 0.007 } else { 0.0 };
        it.turned(
            (at(x, 0.043 + y * 0.012, -0.042), -Vec3::Z),
            &[(0.0, 0.0075), (0.0055, 0.0065)],
            6,
            color,
        );
    }
}

pub(crate) fn olive_oil(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.09, 0.0),
        at(0.06, 0.18, 0.06),
        0.008,
        [0.3, 0.3, 0.02, 1.0],
    );
    let neck = [(0.0, 0.026), (0.02, 0.014), (0.07, 0.013)];
    upright(it, at(0.0, 0.178, 0.0), &neck, 12, [0.3, 0.3, 0.02, 1.0]);
    upright(
        it,
        at(0.0, 0.244, 0.0),
        &[(0.0, 0.0155), (0.026, 0.015)],
        12,
        shade(color, 0.5),
    );
    label(it, (0.0, 0.085), -0.0305, (0.05, 0.1), LINEN);
    label(it, (0.0, 0.112), -0.0325, (0.036, 0.018), color);
    for (x, y, _) in each(2, 2) {
        orb(
            it,
            at(x * 0.016, 0.072 + y * 0.02, -0.0325),
            at(0.011, 0.015, 0.004),
            6,
            GREEN,
        );
    }
}

/// Six jars of spices in a rack.
pub(crate) fn spice_jars(it: &mut Solid, color: Color) {
    for y in [0.004, 0.124] {
        it.block(at(0.0, y, 0.0), at(0.2, 0.008, 0.06), color);
        it.bar(
            at(-0.1, y + 0.035, -0.028),
            at(0.1, y + 0.035, -0.028),
            0.003,
            5,
            STEEL,
        );
    }
    for x in [-0.1, 0.1] {
        it.block(at(x, 0.115, 0.0), at(0.008, 0.23, 0.06), color);
    }
    let spices = [RED, YELLOW, GREEN, COCOA, CRUST, [0.3, 0.3, 0.12, 1.0]];
    for (x, y, number) in each(3, 2) {
        let foot = at(x * 0.058, if y < 0.0 { 0.009 } else { 0.129 }, 0.0);
        let tone = spices[usize::from(number) % spices.len()];
        upright(
            it,
            foot,
            &[(0.0, 0.021), (0.058, 0.021), (0.066, 0.016)],
            12,
            tone,
        );
        upright(
            it,
            foot + at(0.0, 0.064, 0.0),
            &[(0.0, 0.02), (0.02, 0.02)],
            12,
            STEEL,
        );
        label(it, (foot.x, foot.y + 0.03), -0.0205, (0.026, 0.024), WHITE);
    }
}

pub(crate) fn fish_tin(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.0125, 0.0), at(0.106, 0.025, 0.062), 0.008, STEEL);
    it.bevelled(at(0.0, 0.0125, 0.0), at(0.108, 0.013, 0.064), 0.004, color);
    patch(it, (0.0, 0.0), 0.0252, (0.088, 0.046), color);
    orb(
        it,
        at(-0.006, 0.027, 0.0),
        at(0.05, 0.006, 0.018),
        10,
        WHITE,
    );
    for side in [-1.0, 1.0] {
        leaf(
            it,
            at(0.016, 0.0282, 0.0),
            at(0.034, 0.0282, side * 0.01),
            0.008,
            WHITE,
        );
    }
}

pub(crate) fn butter(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.007, 0.0), at(0.18, 0.014, 0.1), 0.005, color);
    it.bevelled(at(0.0, 0.0165, 0.0), at(0.15, 0.005, 0.075), 0.002, WHITE);
    let gold = [0.85, 0.66, 0.24, 1.0];
    it.bevelled(at(-0.014, 0.042, 0.0), at(0.1, 0.048, 0.052), 0.003, gold);
    // A slice that has been cut off, and the knife.
    turned(it, at(0.055, 0.026, 0.0), (Vec3::Z, -1.2), |it| {
        it.bevelled(Vec3::ZERO, at(0.01, 0.046, 0.05), 0.002, gold);
    });
    turned(it, at(0.0, 0.069, -0.004), (Vec3::Y, 0.25), |it| {
        it.block(at(-0.045, 0.0, 0.0), at(0.1, 0.002, 0.018), STEEL);
        it.bevelled(at(0.045, 0.0, 0.0), at(0.08, 0.009, 0.014), 0.003, WALNUT);
    });
}

/// Four pots of yogurt in a sleeve.
pub(crate) fn yogurts(it: &mut Solid, color: Color) {
    for (x, z, number) in each(2, 2) {
        let foot = at(x * 0.072, 0.0, z * 0.072);
        upright(
            it,
            foot,
            &[(0.0, 0.025), (0.066, 0.032), (0.07, 0.034)],
            14,
            WHITE,
        );
        let lid = if number % 2 == 0 {
            color
        } else {
            shade(color, 0.6)
        };
        upright(
            it,
            foot + at(0.0, 0.069, 0.0),
            &[(0.0, 0.035), (0.003, 0.035)],
            14,
            lid,
        );
    }
    it.bevelled(at(0.0, 0.034, 0.0), at(0.142, 0.036, 0.142), 0.004, color);
    label(it, (0.0, 0.036), -0.0712, (0.1, 0.018), WHITE);
}

pub(crate) fn tea_box(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.05, 0.0), at(0.15, 0.1, 0.07), 0.002, color);
    label(it, (0.0, 0.05), -0.0352, (0.12, 0.07), CREAM);
    label(it, (0.0, 0.072), -0.0372, (0.08, 0.012), shade(color, 0.6));
    for (sin, _, number) in turns(3) {
        let _ = number;
        leaf(
            it,
            at(0.0, 0.03, -0.0385),
            at(sin * 0.026, 0.056, -0.0385),
            0.016,
            LEAF,
        );
    }
    // A bag of it hangs out.
    it.bar(
        at(0.05, 0.101, 0.0),
        at(0.05, 0.101, -0.038),
        0.001,
        4,
        WHITE,
    );
    it.bar(
        at(0.05, 0.101, -0.039),
        at(0.05, 0.07, -0.039),
        0.001,
        4,
        WHITE,
    );
    label(it, (0.05, 0.06), -0.0395, (0.02, 0.022), RED);
}

/// A bar of chocolate, half out of its paper.
pub(crate) fn chocolate(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.008, 0.0), at(0.075, 0.009, 0.16), 0.002, COCOA);
    for (x, z, _) in each(3, 6) {
        it.bevelled(
            at(x * 0.024, 0.0135, z * 0.026),
            at(0.021, 0.008, 0.023),
            0.003,
            COCOA,
        );
    }
    it.bevelled(at(0.0, 0.0095, 0.04), at(0.082, 0.019, 0.09), 0.003, color);
    it.bevelled(
        at(0.0, 0.0095, -0.008),
        at(0.08, 0.017, 0.012),
        0.002,
        STEEL,
    );
    patch(it, (0.0, 0.04), 0.0192, (0.06, 0.04), CREAM);
}

/// A glass jar of sweets.
pub(crate) fn sweet_jar(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.06), (0.006, 0.064), (0.02, 0.064)], 18, PANE);
    for (count, up) in [(9_u8, 0.036), (9, 0.064), (9, 0.092), (8, 0.12)] {
        for (sin, cos, number) in turns(count) {
            let place = at(sin * 0.045, up, cos * 0.045);
            orb(it, place, cube(0.034), 7, gay(number + (up * 100.0) as u8));
        }
    }
    for (sin, cos, _) in turns(6) {
        it.bar(
            at(sin * 0.064, 0.01, cos * 0.064),
            at(sin * 0.064, 0.15, cos * 0.064),
            0.002,
            4,
            PANE,
        );
    }
    lathe(
        it,
        &[(0.142, 0.066), (0.156, 0.054), (0.17, 0.052)],
        18,
        PANE,
    );
    lathe(
        it,
        &[(0.168, 0.058), (0.184, 0.058), (0.196, 0.014)],
        18,
        color,
    );
    orb(it, at(0.0, 0.204, 0.0), cube(0.026), 8, color);
}

pub(crate) fn popcorn(it: &mut Solid, color: Color) {
    let sides = 12_u8;
    for (sin, cos, number) in turns(sides) {
        let next = f32::from(number + 1) / f32::from(sides) * std::f32::consts::TAU;
        let (to_sin, to_cos) = (next.sin(), -next.cos());
        let tone = if number % 2 == 0 { color } else { WHITE };
        let ring = [
            at(sin * 0.048, 0.0, cos * 0.048),
            at(to_sin * 0.048, 0.0, to_cos * 0.048),
            at(to_sin * 0.07, 0.17, to_cos * 0.07),
            at(sin * 0.07, 0.17, cos * 0.07),
        ];
        it.face_from(at(0.0, 0.08, 0.0), &ring, tone);
    }
    lathe(it, &[(0.0, 0.046), (0.16, 0.062)], 12, WHITE);
    for (count, out, up) in [(9_u8, 0.052, 0.172), (6, 0.03, 0.188), (1, 0.0, 0.2)] {
        for (sin, cos, number) in turns(count) {
            let tone = if number % 3 == 0 {
                [0.85, 0.66, 0.3, 1.0]
            } else {
                CREAM
            };
            orb(
                it,
                at(sin * out, up, cos * out),
                at(0.034, 0.028, 0.03),
                6,
                tone,
            );
        }
    }
}

/// A big pretzel on a paper.
pub(crate) fn pretzel(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.002, 0.0), at(0.18, 0.004, 0.15), 0.001, color);
    let mut path = Vec::new();
    for step in 0..=20_u8 {
        let share = f32::from(step) / 20.0;
        let turn = (share - 0.5) * 5.2;
        let out = 0.066;
        path.push(at(
            turn.sin() * out,
            0.017 + 0.012 * (1.0 - (share * 2.0 - 1.0).abs() * 1.0),
            -0.004 + turn.cos() * out * 0.8,
        ));
    }
    it.pipe(&path, 0.012, 8, CRUST);
    // Its ends cross over the middle.
    for (end, side, up) in [(path.first(), 1.0_f32, 0.026), (path.last(), -1.0, 0.03)] {
        if let Some(end) = end {
            it.bar(*end, at(side * 0.034, up, 0.034), 0.011, 8, CRUST);
            orb(it, *end, cube(0.024), 8, CRUST);
        }
    }
    for grain in 0..9_u8 {
        let place = path[usize::from(grain) * 2 + 2];
        it.block(place + at(0.0, 0.012, 0.0), cube(0.004), WHITE);
    }
}

/// Four muffins in a tin.
pub(crate) fn muffins(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.042, 0.0), at(0.2, 0.006, 0.2), 0.002, STEEL);
    for (x, z, number) in each(2, 2) {
        let foot = at(x * 0.092, 0.0, z * 0.092);
        upright(it, foot, &[(0.0, 0.027), (0.045, 0.037)], 14, color);
        let top = [(0.0, 0.037), (0.01, 0.042), (0.028, 0.032), (0.038, 0.0)];
        upright(it, foot + at(0.0, 0.044, 0.0), &top, 14, CRUST);
        for (sin, cos, _) in turns(4) {
            let berry = foot + at(sin * 0.022, 0.075, cos * 0.022);
            let tone = if number % 2 == 0 {
                [0.04, 0.03, 0.16, 1.0]
            } else {
                COCOA
            };
            orb(it, berry, cube(0.011), 6, tone);
        }
    }
}

pub(crate) fn cookies(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.12, color);
    let mut put = |x: f32, y: f32, z: f32, turn: f32| {
        turned(it, at(x, y, z), (Vec3::Y, turn), |it| {
            lathe(
                it,
                &[(0.0, 0.034), (0.006, 0.037), (0.011, 0.03)],
                14,
                [0.6, 0.36, 0.14, 1.0],
            );
            for (sin, cos, number) in turns(5) {
                let out = 0.01 + 0.012 * f32::from(number % 2);
                it.bevelled(at(sin * out, 0.011, cos * out), cube(0.008), 0.002, COCOA);
            }
        });
    };
    for (sin, cos, number) in turns(5) {
        put(sin * 0.056, 0.015, cos * 0.056, f32::from(number));
    }
    for (sin, cos, number) in turns(3) {
        put(sin * 0.033, 0.027, cos * 0.033, f32::from(number) + 0.5);
    }
    put(0.0, 0.039, 0.0, 0.3);
}

/// Six macarons in a row in their box.
pub(crate) fn macarons(it: &mut Solid, color: Color) {
    punnet(it, (0.22, 0.03, 0.06), WHITE);
    for (x, _, number) in each(6, 1) {
        let tone = if number % 3 == 0 {
            color
        } else {
            shade(gay(number), 1.5)
        };
        let foot = at(x * 0.034 - 0.013, 0.03, 0.0);
        let half = [(0.0, 0.018), (0.003, 0.022), (0.01, 0.022)];
        it.turned((foot, Vec3::X), &half, 12, tone);
        it.turned(
            (foot + Vec3::X * 0.01, Vec3::X),
            &[(0.0, 0.02), (0.006, 0.02)],
            12,
            CREAM,
        );
        let other = [(0.0, 0.022), (0.007, 0.022), (0.01, 0.018)];
        it.turned((foot + Vec3::X * 0.016, Vec3::X), &other, 12, tone);
    }
}

/// Lollipops in a block of wood.
pub(crate) fn lollipops(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.025, 0.0), at(0.22, 0.05, 0.1), 0.004, WOOD);
    for (x, z, number) in each(4, 2) {
        let foot = at(x * 0.05 + z * 0.02, 0.045, z * 0.05);
        let top = foot + at(0.0, 0.12 + 0.04 * (z + 0.5), 0.0);
        it.bar(foot, top, 0.002, 5, WHITE);
        let tone = if number % 3 == 0 { color } else { gay(number) };
        it.turned(
            (top + at(0.0, 0.0, 0.005), -Vec3::Z),
            &[(0.0, 0.024), (0.01, 0.024)],
            16,
            tone,
        );
        it.turned(
            (top - at(0.0, 0.0, 0.004), -Vec3::Z),
            &[(0.0, 0.016), (0.0035, 0.015)],
            14,
            WHITE,
        );
        it.turned(
            (top - at(0.0, 0.0, 0.007), -Vec3::Z),
            &[(0.0, 0.009), (0.0025, 0.008)],
            10,
            tone,
        );
    }
}

/// An ice cream with two scoops, in a stand.
pub(crate) fn ice_cream_cone(it: &mut Solid, color: Color) {
    let stand = [
        (0.0, 0.045),
        (0.006, 0.045),
        (0.012, 0.01),
        (0.06, 0.01),
        (0.066, 0.026),
        (0.072, 0.026),
    ];
    lathe(it, &stand, 16, STEEL);
    lathe(
        it,
        &[(0.055, 0.004), (0.165, 0.03), (0.172, 0.032)],
        12,
        [0.66, 0.4, 0.15, 1.0],
    );
    for ring in 0..4_u8 {
        let up = 0.09 + 0.02 * f32::from(ring);
        let out = 0.0052 + (up - 0.055) * 0.24;
        lathe(it, &[(up, out), (up + 0.004, out + 0.001)], 12, CRUST);
    }
    orb(it, at(0.0, 0.19, 0.0), at(0.068, 0.056, 0.068), 14, color);
    orb(it, at(0.004, 0.23, 0.0), at(0.058, 0.052, 0.058), 14, CREAM);
    orb(it, at(0.004, 0.261, 0.0), cube(0.02), 8, RED);
}

/// Eight pieces of sushi on a board with a dish of sauce and sticks.
pub(crate) fn sushi(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.022, 0.0), at(0.27, 0.014, 0.15), 0.003, WALNUT);
    for x in [-0.1, 0.1] {
        it.block(at(x, 0.008, 0.0), at(0.016, 0.016, 0.13), WALNUT);
    }
    for (x, _, number) in each(4, 1) {
        let place = at(x * 0.044 - 0.03, 0.04, 0.034);
        cushion_of_rice(it, place);
        let fish = if number % 2 == 0 {
            [0.85, 0.25, 0.1, 1.0]
        } else {
            [0.7, 0.12, 0.12, 1.0]
        };
        it.bevelled(
            place + at(0.0, 0.014, 0.0),
            at(0.026, 0.01, 0.058),
            0.003,
            fish,
        );
    }
    for (x, z, _) in each(4, 1) {
        let foot = at(x * 0.044 - 0.03, 0.029, -0.034 + z);
        upright(
            it,
            foot,
            &[(0.0, 0.017), (0.024, 0.017)],
            12,
            [0.015, 0.03, 0.015, 1.0],
        );
        upright(
            it,
            foot + at(0.0, 0.023, 0.0),
            &[(0.0, 0.0145), (0.0025, 0.0145)],
            12,
            WHITE,
        );
        upright(
            it,
            foot + at(0.0, 0.025, 0.0),
            &[(0.0, 0.006), (0.002, 0.006)],
            8,
            RED,
        );
    }
    bowl(it, at(0.1, 0.029, 0.03), (0.028, 0.018), color);
    upright(
        it,
        at(0.1, 0.036, 0.03),
        &[(0.0, 0.02), (0.003, 0.0215)],
        12,
        COCOA,
    );
    for z in [-0.03, -0.042] {
        it.bar(
            at(0.066, 0.032, z),
            at(0.133, 0.034, z - 0.02),
            0.0025,
            5,
            color,
        );
    }
}

fn cushion_of_rice(it: &mut Solid, middle: Vec3) {
    it.bevelled(middle, at(0.024, 0.021, 0.052), 0.006, WHITE);
}

pub(crate) fn tacos(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.125, color);
    for (x, _, number) in each(3, 1) {
        let middle = at(x * 0.056, 0.013, 0.0);
        let shell: Vec<(f32, f32)> = (0..=8_u8)
            .map(|step| {
                let turn = f32::from(step) / 8.0 * std::f32::consts::PI;
                (turn.cos() * 0.062, turn.sin() * 0.058)
            })
            .collect();
        for side in [-1.0_f32, 1.0] {
            turned(
                it,
                middle + at(side * 0.007, 0.0, 0.0),
                (Vec3::Z, -side * 0.18),
                |it| {
                    turned(it, Vec3::ZERO, (Vec3::Y, 1.571), |it| {
                        it.plate(Vec3::ZERO, &shell, 0.004, ([0.75, 0.5, 0.17, 1.0], CRUST));
                    });
                },
            );
        }
        for (along, _, bit) in each(6, 1) {
            let tone = [GREEN, RED, MEAT, CREAM][usize::from(bit + number) % 4];
            let up = 0.052 - along.abs() * 0.008;
            orb(
                it,
                middle + at(0.0, up, along * 0.018),
                cube(0.024),
                6,
                tone,
            );
        }
    }
}

/// Noodles in a deep bowl with half an egg.
pub(crate) fn noodles(it: &mut Solid, color: Color) {
    bowl(it, Vec3::ZERO, (0.1, 0.085), color);
    lathe(
        it,
        &[(0.058, 0.088), (0.066, 0.09)],
        18,
        [0.45, 0.2, 0.05, 1.0],
    );
    for (sin, cos, number) in turns(7) {
        let middle = at(sin * 0.035, 0.066, cos * 0.035);
        let out = 0.024 + 0.004 * f32::from(number % 3);
        it.hoop(
            &round(middle, Vec3::Y, (out, out), 10),
            0.0035,
            4,
            [0.8, 0.6, 0.26, 1.0],
        );
    }
    orb(it, at(0.04, 0.07, -0.035), at(0.04, 0.02, 0.05), 10, WHITE);
    orb(
        it,
        at(0.04, 0.078, -0.035),
        at(0.022, 0.008, 0.024),
        8,
        [0.85, 0.4, 0.03, 1.0],
    );
    for place in [at(-0.045, 0.072, 0.03), at(-0.02, 0.073, 0.05)] {
        it.bevelled(place, at(0.045, 0.008, 0.03), 0.003, MEAT);
    }
    for (x, _, _) in each(4, 1) {
        orb(
            it,
            at(-0.045 + x * 0.01, 0.074, -0.03 + x * 0.006),
            cube(0.009),
            6,
            GREEN,
        );
    }
    for z in [0.0, 0.012] {
        it.bar(
            at(-0.13, 0.092, 0.05 + z),
            at(0.12, 0.09, 0.02 + z),
            0.0028,
            5,
            WALNUT,
        );
    }
}

/// A steak with potatoes and beans.
pub(crate) fn steak(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.14, color);
    let outline = [
        (-0.06, -0.02),
        (-0.04, -0.045),
        (0.01, -0.05),
        (0.05, -0.03),
        (0.055, 0.01),
        (0.03, 0.035),
        (-0.02, 0.03),
        (-0.055, 0.02),
    ];
    turned(it, at(-0.02, 0.023, -0.03), (Vec3::X, -1.571), |it| {
        it.plate(Vec3::ZERO, &outline, 0.024, (MEAT, shade(MEAT, 1.5)));
    });
    for (x, _, _) in each(4, 1) {
        turned(
            it,
            at(-0.02 + x * 0.022, 0.036, -0.03),
            (Vec3::Y, 0.4),
            |it| {
                it.block(Vec3::ZERO, at(0.004, 0.004, 0.06), COCOA);
            },
        );
    }
    it.bevelled(
        at(-0.02, 0.042, -0.026),
        at(0.02, 0.01, 0.02),
        0.002,
        [0.85, 0.66, 0.24, 1.0],
    );
    for (x, z, number) in each(3, 2) {
        let place = at(
            0.05 + x * 0.026,
            0.026 + 0.004 * f32::from(number % 2),
            0.055 + z * 0.03,
        );
        orb(it, place, at(0.032, 0.026, 0.028), 8, [0.7, 0.5, 0.18, 1.0]);
    }
    for (x, _, number) in each(6, 1) {
        let y = 0.018 + 0.006 * f32::from(number % 2);
        it.bar(
            at(-0.09, y, 0.04 + x * 0.009),
            at(-0.02, y, 0.062 + x * 0.009),
            0.004,
            6,
            GREEN,
        );
    }
}

pub(crate) fn salad(it: &mut Solid, color: Color) {
    bowl(it, Vec3::ZERO, (0.13, 0.09), color);
    lathe(it, &[(0.05, 0.1), (0.075, 0.108), (0.085, 0.07)], 14, LEAF);
    for ring in 0..3_u8 {
        for (sin, cos, number) in turns(9 - ring * 2) {
            let out = 0.1 - 0.034 * f32::from(ring);
            let up = 0.08 + 0.014 * f32::from(ring);
            let tip = at(sin * (out + 0.02), up + 0.022, cos * (out + 0.02));
            let tone = shade(GREEN, 0.8 + 0.4 * f32::from(number % 3));
            leaf(
                it,
                at(sin * out * 0.4, up, cos * out * 0.4),
                tip,
                0.06,
                tone,
            );
        }
    }
    for (sin, cos, number) in turns(6) {
        let out = 0.03 + 0.03 * f32::from(number % 2);
        let place = at(sin * out, 0.112, cos * out);
        if number % 2 == 0 {
            orb(it, place, cube(0.028), 8, RED);
        } else {
            upright(
                it,
                place,
                &[(0.0, 0.018), (0.005, 0.018)],
                12,
                [0.45, 0.6, 0.25, 1.0],
            );
        }
    }
}

pub(crate) fn pancakes(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.125, color);
    for number in 0..5_u8 {
        let aside = 0.004 * (f32::from(number) * 2.1).sin();
        let foot = at(aside, 0.012 + 0.013 * f32::from(number), -aside);
        let rims = [(0.0, 0.072), (0.004, 0.077), (0.009, 0.077), (0.013, 0.072)];
        upright(it, foot, &rims, 18, [0.75, 0.48, 0.17, 1.0]);
        upright(
            it,
            foot + at(0.0, 0.0115, 0.0),
            &[(0.0, 0.069), (0.0025, 0.066)],
            18,
            CRUST,
        );
    }
    let syrup = [0.28, 0.09, 0.01, 1.0];
    upright(
        it,
        at(0.0, 0.079, 0.0),
        &[(0.0, 0.046), (0.003, 0.042)],
        14,
        syrup,
    );
    for (sin, cos, _) in turns(5) {
        it.pipe(
            &[
                at(sin * 0.035, 0.08, cos * 0.035),
                at(sin * 0.076, 0.077, cos * 0.076),
                at(sin * 0.082, 0.045, cos * 0.082),
            ],
            0.006,
            5,
            syrup,
        );
    }
    it.bevelled(
        at(0.0, 0.088, 0.0),
        at(0.024, 0.013, 0.024),
        0.003,
        [0.85, 0.66, 0.24, 1.0],
    );
}

pub(crate) fn fries(it: &mut Solid, color: Color) {
    let front = [
        (-0.04, 0.0),
        (0.04, 0.0),
        (0.054, 0.095),
        (0.0, 0.078),
        (-0.054, 0.095),
    ];
    it.plate(
        at(0.0, 0.0, -0.02),
        &front,
        0.004,
        (color, shade(color, 0.7)),
    );
    let back = [(-0.04, 0.0), (0.04, 0.0), (0.056, 0.125), (-0.056, 0.125)];
    it.plate(at(0.0, 0.0, 0.02), &back, 0.004, (color, shade(color, 0.7)));
    it.block(at(0.0, 0.03, 0.0), at(0.08, 0.06, 0.036), shade(color, 0.7));
    label(it, (0.0, 0.045), -0.0225, (0.04, 0.026), YELLOW);
    for (x, z, number) in each(7, 3) {
        let high = 0.115 + 0.012 * f32::from(number * 5 % 4);
        turned(
            it,
            at(x * 0.0125, 0.05, z * 0.011),
            (Vec3::Z, -x * 0.06),
            |it| {
                it.block(
                    at(0.0, (high - 0.04) * 0.5, 0.0),
                    at(0.008, high - 0.04, 0.008),
                    [0.85, 0.6, 0.18, 1.0],
                );
            },
        );
    }
}

/// A roast bird on a dish with potatoes.
pub(crate) fn roast_chicken(it: &mut Solid, color: Color) {
    turned(it, Vec3::ZERO, (Vec3::Y, 0.0), |it| {
        it.bevelled(at(0.0, 0.008, 0.0), at(0.38, 0.016, 0.26), 0.006, color);
        it.bevelled(
            at(0.0, 0.0172, 0.0),
            at(0.33, 0.004, 0.21),
            0.001,
            shade(color, 1.2),
        );
    });
    let skin = [0.55, 0.25, 0.06, 1.0];
    orb(it, at(0.0, 0.075, 0.0), at(0.21, 0.125, 0.15), 16, skin);
    orb(
        it,
        at(-0.03, 0.1, 0.0),
        at(0.14, 0.085, 0.12),
        12,
        shade(skin, 1.15),
    );
    for side in [-1.0_f32, 1.0] {
        orb(
            it,
            at(0.06, 0.06, side * 0.066),
            at(0.1, 0.07, 0.06),
            10,
            skin,
        );
        it.bar(
            at(0.09, 0.066, side * 0.062),
            at(0.15, 0.085, side * 0.04),
            0.011,
            7,
            skin,
        );
        orb(it, at(0.156, 0.087, side * 0.038), cube(0.026), 7, LINEN);
        orb(
            it,
            at(-0.06, 0.07, side * 0.074),
            at(0.09, 0.035, 0.03),
            8,
            skin,
        );
    }
    for (x, _, number) in each(6, 1) {
        let side = if number % 2 == 0 { 0.095 } else { -0.095 };
        orb(
            it,
            at(x * 0.05, 0.034, side),
            at(0.045, 0.034, 0.036),
            8,
            [0.72, 0.48, 0.16, 1.0],
        );
    }
    for (x, z) in corners(0.15, 0.08) {
        leaf(
            it,
            at(x, 0.02, z),
            at(x * 1.12, 0.035, z * 1.1),
            0.03,
            GREEN,
        );
    }
}

/// Two fried eggs with bacon and toast.
pub(crate) fn breakfast(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.13, color);
    for (x, z) in [(-0.045, -0.035), (0.035, -0.05)] {
        let white = [(0.0, 0.042), (0.004, 0.04), (0.007, 0.016)];
        upright(it, at(x, 0.0125, z), &white, 14, WHITE);
        orb(
            it,
            at(x, 0.021, z),
            at(0.03, 0.022, 0.03),
            10,
            [0.88, 0.45, 0.02, 1.0],
        );
    }
    for (z, tone) in [(0.018, MEAT), (0.042, [0.4, 0.07, 0.04, 1.0])] {
        let path: Vec<Vec3> = (0..9_u8)
            .map(|step| {
                let up = if step % 2 == 0 { 0.018 } else { 0.028 };
                at(-0.09 + 0.015 * f32::from(step), up, z)
            })
            .collect();
        for pair in path.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            for (aside, tone) in [(-0.006, tone), (0.002, CREAM), (0.008, tone)] {
                it.bar(
                    from + at(0.0, 0.0, aside),
                    to + at(0.0, 0.0, aside),
                    0.0042,
                    4,
                    tone,
                );
            }
        }
    }
    for (step, y) in [(0.0_f32, 0.024), (1.0, 0.038)] {
        turned(
            it,
            at(0.068, y, 0.045 - step * 0.012),
            (Vec3::Y, 0.4 + step * 0.3),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.075, 0.013, 0.075), 0.004, CRUST);
                it.block(
                    Vec3::ZERO,
                    at(0.064, 0.0165, 0.064),
                    [0.72, 0.46, 0.18, 1.0],
                );
            },
        );
    }
}

pub(crate) fn beer_glass(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.032), (0.012, 0.034), (0.014, 0.031)],
        16,
        PANE,
    );
    lathe(
        it,
        &[(0.013, 0.031), (0.11, 0.038), (0.112, 0.039)],
        16,
        [0.75, 0.38, 0.03, 1.0],
    );
    lathe(
        it,
        &[(0.111, 0.0395), (0.14, 0.0415), (0.152, 0.03), (0.156, 0.0)],
        16,
        WHITE,
    );
    let handle = [
        at(0.034, 0.03, 0.0),
        at(0.066, 0.04, 0.0),
        at(0.069, 0.1, 0.0),
        at(0.038, 0.112, 0.0),
    ];
    it.pipe(&handle, 0.0055, 6, PANE);
    lathe(it, &[(0.045, 0.0345), (0.082, 0.037)], 16, color);
    label(it, (0.0, 0.063), -0.0362, (0.03, 0.018), WHITE);
}

/// Six bottles in a carrier of card.
pub(crate) fn six_pack(it: &mut Solid, color: Color) {
    let glass = [0.14, 0.05, 0.01, 1.0];
    for (x, z, _) in each(3, 2) {
        flask(
            it,
            at(x * 0.066, 0.004, z * 0.07),
            (0.03, 0.22),
            (glass, YELLOW),
        );
    }
    it.bevelled(at(0.0, 0.045, 0.0), at(0.206, 0.09, 0.142), 0.002, color);
    it.block(at(0.0, 0.14, 0.0), at(0.2, 0.2, 0.005), color);
    label(it, (0.0, 0.05), -0.0712, (0.13, 0.05), CREAM);
    label(it, (0.0, 0.055), -0.0732, (0.09, 0.016), shade(color, 0.6));
    it.block(
        at(0.0, 0.25, 0.0),
        at(0.11, 0.024, 0.012),
        shade(color, 0.7),
    );
}

/// A bottle in a bucket of ice.
pub(crate) fn champagne(it: &mut Solid, color: Color) {
    let bucket = [
        (0.0, 0.07),
        (0.005, 0.075),
        (0.17, 0.095),
        (0.18, 0.1),
        (0.184, 0.096),
        (0.16, 0.086),
    ];
    lathe(it, &bucket, 20, STEEL);
    for (sin, cos, number) in turns(9) {
        let out = 0.045 + 0.018 * f32::from(number % 2);
        turned(
            it,
            at(sin * out, 0.168, cos * out),
            (Vec3::Y, f32::from(number)),
            |it| {
                it.bevelled(Vec3::ZERO, cube(0.034), 0.005, [0.72, 0.82, 0.86, 1.0]);
            },
        );
    }
    turned(it, at(0.0, 0.06, 0.0), (Vec3::Z, -0.18), |it| {
        let glass = [0.03, 0.08, 0.03, 1.0];
        lathe(
            it,
            &[(0.0, 0.042), (0.14, 0.042), (0.2, 0.017), (0.23, 0.016)],
            14,
            glass,
        );
        lathe(
            it,
            &[(0.2, 0.0185), (0.27, 0.017), (0.275, 0.02), (0.29, 0.018)],
            14,
            BRASS,
        );
        lathe(it, &[(0.115, 0.0428), (0.143, 0.0428)], 14, color);
    });
    for x in [-1.0_f32, 1.0] {
        it.hoop(
            &round(at(x * 0.1, 0.14, 0.0), Vec3::X, (0.018, 0.018), 10),
            0.004,
            5,
            BRASS,
        );
    }
}

pub(crate) fn milkshake(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.036), (0.006, 0.036), (0.014, 0.01), (0.024, 0.012)],
        16,
        PANE,
    );
    lathe(
        it,
        &[(0.024, 0.014), (0.06, 0.03), (0.15, 0.038), (0.156, 0.04)],
        16,
        color,
    );
    let cream = [
        (0.0, 0.037),
        (0.012, 0.036),
        (0.018, 0.027),
        (0.028, 0.026),
        (0.034, 0.014),
        (0.046, 0.0),
    ];
    upright(it, at(0.0, 0.153, 0.0), &cream, 14, WHITE);
    orb(it, at(0.0, 0.203, 0.0), cube(0.02), 8, RED);
    it.bar(at(0.012, 0.15, 0.0), at(0.036, 0.245, 0.0), 0.004, 7, WHITE);
    for ring in 0..4_u8 {
        let share = 0.4 + 0.15 * f32::from(ring);
        let place = at(0.012 + 0.024 * share, 0.15 + 0.095 * share, 0.0);
        it.bar(place, place + at(0.0015, 0.006, 0.0), 0.0047, 7, RED);
    }
}

/// A jug of lemonade with a glass.
pub(crate) fn lemonade(it: &mut Solid, color: Color) {
    let drink = [0.85, 0.7, 0.2, 1.0];
    let jug = at(-0.04, 0.0, 0.0);
    upright(
        it,
        jug,
        &[(0.0, 0.05), (0.01, 0.056), (0.14, 0.05)],
        18,
        drink,
    );
    upright(
        it,
        jug + at(0.0, 0.138, 0.0),
        &[(0.0, 0.051), (0.05, 0.056), (0.054, 0.053), (0.01, 0.047)],
        18,
        PANE,
    );
    let handle = [
        at(-0.09, 0.17, 0.0),
        at(-0.13, 0.165, 0.0),
        at(-0.132, 0.06, 0.0),
        at(-0.093, 0.045, 0.0),
    ];
    it.pipe(&handle, 0.007, 7, PANE);
    for (sin, cos, _) in turns(3) {
        let middle = jug + at(sin * 0.024, 0.146, cos * 0.024);
        upright(it, middle, &[(0.0, 0.02), (0.005, 0.02)], 12, YELLOW);
        upright(
            it,
            middle + at(0.0, 0.0045, 0.0),
            &[(0.0, 0.016), (0.0025, 0.016)],
            12,
            CREAM,
        );
    }
    let glass = at(0.075, 0.0, -0.01);
    upright(
        it,
        glass,
        &[(0.0, 0.028), (0.008, 0.029), (0.075, 0.032)],
        14,
        drink,
    );
    upright(
        it,
        glass + at(0.0, 0.074, 0.0),
        &[(0.0, 0.033), (0.026, 0.035), (0.027, 0.032), (0.004, 0.03)],
        14,
        PANE,
    );
    it.bar(
        glass + at(0.01, 0.05, 0.0),
        glass + at(0.026, 0.15, 0.0),
        0.0035,
        6,
        color,
    );
    leaf(
        it,
        jug + at(0.0, 0.155, 0.02),
        jug + at(0.02, 0.18, 0.03),
        0.022,
        GREEN,
    );
}

/// Bottles of water wrapped together.
pub(crate) fn water_pack(it: &mut Solid, color: Color) {
    for (x, z, _) in each(4, 2) {
        let foot = at(x * 0.068, 0.0, z * 0.068);
        flask(it, foot, (0.033, 0.25), ([0.5, 0.68, 0.76, 1.0], color));
    }
    it.bevelled(at(0.0, 0.085, 0.0), at(0.276, 0.09, 0.14), 0.012, color);
    label(it, (0.0, 0.088), -0.0705, (0.17, 0.04), WHITE);
    for (x, _, _) in each(3, 1) {
        orb(
            it,
            at(x * 0.045, 0.088, -0.0715),
            at(0.018, 0.026, 0.006),
            8,
            [0.1, 0.35, 0.6, 1.0],
        );
    }
    it.pipe(
        &[at(-0.06, 0.2, 0.0), at(0.0, 0.265, 0.0), at(0.06, 0.2, 0.0)],
        0.004,
        5,
        WHITE,
    );
}

pub(crate) fn cocktail(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.035), (0.003, 0.034), (0.008, 0.004), (0.085, 0.004)],
        18,
        PANE,
    );
    lathe(it, &[(0.084, 0.004), (0.128, 0.048)], 18, color);
    lathe(
        it,
        &[
            (0.127, 0.049),
            (0.138, 0.058),
            (0.138, 0.055),
            (0.13, 0.046),
        ],
        18,
        PANE,
    );
    it.bar(
        at(-0.03, 0.11, 0.0),
        at(0.062, 0.156, 0.01),
        0.0015,
        4,
        WOOD,
    );
    for share in [0.35_f32, 0.6] {
        orb(
            it,
            at(-0.03 + 0.092 * share, 0.11 + 0.046 * share, 0.01 * share),
            cube(0.018),
            8,
            GREEN,
        );
    }
    // A paper umbrella on the rim.
    turned(it, at(-0.05, 0.15, -0.01), (Vec3::Z, 0.5), |it| {
        it.bar(at(0.0, -0.03, 0.0), at(0.0, 0.028, 0.0), 0.0012, 4, WOOD);
        lathe(
            it,
            &[(0.008, 0.032), (0.011, 0.03), (0.026, 0.0)],
            10,
            shade(color, 0.5),
        );
    });
}

/// A cup of coffee with a heart in its milk, on a saucer with a spoon.
pub(crate) fn latte(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.08, color);
    let cup = [
        (0.0, 0.026),
        (0.006, 0.03),
        (0.03, 0.046),
        (0.062, 0.052),
        (0.062, 0.048),
        (0.05, 0.046),
    ];
    upright(it, at(0.0, 0.009, 0.0), &cup, 18, color);
    upright(
        it,
        at(0.0, 0.058, 0.0),
        &[(0.0, 0.0455), (0.005, 0.047)],
        18,
        [0.35, 0.16, 0.05, 1.0],
    );
    for x in [-0.009, 0.009] {
        orb(it, at(x, 0.0635, 0.008), at(0.026, 0.004, 0.024), 8, CREAM);
    }
    leaf(
        it,
        at(0.0, 0.0645, 0.012),
        at(0.0, 0.0645, -0.026),
        0.032,
        CREAM,
    );
    let handle = [
        at(0.044, 0.058, 0.0),
        at(0.075, 0.06, 0.0),
        at(0.072, 0.034, 0.0),
        at(0.036, 0.028, 0.0),
    ];
    it.pipe(&handle, 0.0045, 6, color);
    it.bar(
        at(-0.066, 0.021, -0.03),
        at(-0.03, 0.0205, -0.068),
        0.002,
        5,
        STEEL,
    );
    orb(
        it,
        at(-0.024, 0.021, -0.073),
        at(0.02, 0.006, 0.02),
        8,
        STEEL,
    );
}

pub(crate) fn juice_box(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.055, 0.0), at(0.052, 0.11, 0.038), 0.002, color);
    label(it, (0.0, 0.086), -0.0192, (0.042, 0.018), WHITE);
    orb(
        it,
        at(0.0, 0.044, -0.0195),
        at(0.034, 0.034, 0.006),
        12,
        [0.85, 0.35, 0.02, 1.0],
    );
    leaf(
        it,
        at(0.0, 0.06, -0.0215),
        at(0.014, 0.07, -0.0215),
        0.009,
        GREEN,
    );
    it.pipe(
        &[
            at(0.013, 0.108, 0.006),
            at(0.013, 0.135, 0.006),
            at(0.026, 0.148, 0.0),
        ],
        0.0025,
        6,
        WHITE,
    );
}
