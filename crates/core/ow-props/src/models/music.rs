//! Instruments, and what makes them loud.

use super::bits::{
    BRASS, COCOA, CREAM, DARK, LINEN, RED, WALNUT, YELLOW, corners, cube, cushion, drum, each, fan,
    gay, label, orb, ring, rod, settle, slab, turned, turns, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A grand piano.
pub(crate) fn grand_piano(it: &mut Solid, color: Color) {
    let outline = [
        (-0.72, 0.62),
        (0.72, 0.62),
        (0.74, 0.1),
        (0.66, -0.4),
        (0.38, -0.66),
        (0.16, -0.95),
        (-0.12, -1.15),
        (-0.5, -1.15),
        (-0.7, -0.95),
    ];
    let flat: Vec<(f32, f32)> = outline.iter().map(|(x, z)| (*x, -*z)).collect();
    fan(it, at(0.0, 0.78, 0.0), &flat, 0.26, color);
    for (x, z) in [(-0.55, -0.4), (0.55, -0.4), (-0.3, 0.85)] {
        upright(
            it,
            at(x, 0.0, z),
            &[(0.0, 0.03), (0.06, 0.035), (0.1, 0.05), (0.66, 0.075)],
            12,
            color,
        );
    }
    slab(it, at(0.0, 0.72, -0.7), at(1.46, 0.12, 0.3), color);
    it.block(at(0.0, 0.79, -0.72), at(1.24, 0.03, 0.16), WHITE);
    for (x, _, number) in each(35, 1) {
        if ![2, 6].contains(&(number % 7)) {
            it.block(
                at(x * 0.0345 + 0.017, 0.81, -0.69),
                at(0.016, 0.02, 0.1),
                DARK,
            );
        }
    }
    it.block(at(0.0, 0.913, 0.15), at(1.0, 0.006, 0.9), BRASS);
    turned(it, at(-0.72, 0.92, 0.12), (Vec3::Z, 0.75), |it| {
        let lid: Vec<(f32, f32)> = flat
            .iter()
            .map(|(x, z)| (x + 0.72, z - 0.12))
            .filter(|(_, z)| *z > -0.5)
            .chain([(1.44, -0.48), (0.0, -0.48)])
            .collect();
        fan(it, Vec3::ZERO, &lid, 0.025, color);
    });
    it.bar(at(0.62, 0.9, 0.0), at(0.36, 1.85, 0.0), 0.012, 6, WALNUT);
    turned(it, at(0.0, 1.02, -0.42), (Vec3::X, 0.25), |it| {
        slab(it, Vec3::ZERO, at(0.6, 0.22, 0.015), color)
    });
    rod(it, at(0.0, 0.66, -0.45), at(0.0, 0.1, -0.5), 0.02, color);
    for x in [-0.07, 0.0, 0.07] {
        slab(it, at(x, 0.07, -0.56), at(0.03, 0.012, 0.13), BRASS);
    }
    cushion(it, at(0.0, 0.48, -1.2), at(0.75, 0.09, 0.34), color);
    for (x, z) in corners(0.32, 0.12) {
        rod(it, at(x, 0.0, -1.2 + z), at(x, 0.45, -1.2 + z), 0.02, color);
    }
    settle(it);
}

/// A cello on its stand.
pub(crate) fn cello(it: &mut Solid, color: Color) {
    let body = [
        (0.0, -0.37),
        (0.13, -0.36),
        (0.21, -0.27),
        (0.21, -0.14),
        (0.14, -0.04),
        (0.13, 0.06),
        (0.17, 0.15),
        (0.17, 0.27),
        (0.1, 0.34),
        (0.0, 0.35),
        (-0.1, 0.34),
        (-0.17, 0.27),
        (-0.17, 0.15),
        (-0.13, 0.06),
        (-0.14, -0.04),
        (-0.21, -0.14),
        (-0.21, -0.27),
        (-0.13, -0.36),
    ];
    turned(it, at(0.0, 0.5, 0.0), (Vec3::X, 0.16), |it| {
        it.plate(Vec3::ZERO, &body, 0.11, (color, shade(color, 0.7)));
        for z in [-0.058, 0.058] {
            let edge: Vec<Vec3> = body.iter().map(|(x, y)| at(*x, *y, z)).collect();
            it.hoop(&edge, 0.006, 4, shade(color, 0.55));
        }
        slab(it, at(0.0, 0.52, -0.06), at(0.045, 0.62, 0.03), DARK);
        slab(it, at(0.0, -0.06, -0.085), at(0.12, 0.05, 0.012), WOOD);
        slab(it, at(0.0, -0.23, -0.075), at(0.05, 0.18, 0.02), DARK);
        slab(it, at(0.0, 0.87, -0.03), at(0.05, 0.16, 0.05), color);
        orb(it, at(0.0, 0.97, -0.03), at(0.05, 0.07, 0.08), 9, color);
        for (x, _, _) in each(4, 1) {
            it.bar(
                at(x * 0.012, -0.2, -0.09),
                at(x * 0.007, 0.85, -0.08),
                0.0015,
                3,
                STEEL,
            );
        }
        for (x, y) in [(-0.05, 0.84), (0.05, 0.84), (-0.05, 0.9), (0.05, 0.9)] {
            rod(it, at(0.0, y, -0.03), at(x * 1.3, y, -0.03), 0.008, DARK);
        }
        for x in [-0.08, 0.08] {
            label(it, (x, -0.06), -0.0565, (0.012, 0.13), DARK);
        }
    });
    rod(it, at(0.0, 0.0, -0.06), at(0.0, 0.14, -0.05), 0.006, STEEL);
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.24, 0.0, -0.2),
                at(side * 0.2, 0.06, 0.1),
                at(side * 0.06, 0.1, 0.22),
            ],
            0.012,
            6,
            IRON,
        );
    }
    rod(it, at(0.0, 0.1, 0.22), at(0.0, 0.95, 0.26), 0.012, IRON);
    settle(it);
}

/// A harp.
pub(crate) fn harp(it: &mut Solid, color: Color) {
    it.pipe(
        &[at(0.0, 0.1, -0.42), at(0.0, 1.55, -0.4)],
        0.035,
        10,
        color,
    );
    upright(
        it,
        at(0.0, 1.52, -0.4),
        &[(0.0, 0.04), (0.05, 0.06), (0.1, 0.06), (0.13, 0.03)],
        12,
        color,
    );
    it.pipe(
        &[
            at(0.0, 1.55, -0.38),
            at(0.0, 1.5, -0.25),
            at(0.0, 1.36, -0.08),
            at(0.0, 1.32, 0.1),
            at(0.0, 1.38, 0.28),
            at(0.0, 1.34, 0.38),
        ],
        0.032,
        9,
        color,
    );
    it.turned(
        (at(0.0, 0.12, -0.28), at(0.0, 1.22, 0.68)),
        &[(0.0, 0.13), (1.36, 0.05)],
        9,
        WALNUT,
    );
    it.bevelled(at(0.0, 0.08, -0.28), at(0.36, 0.14, 0.46), 0.04, color);
    for number in 0..15_u8 {
        let share = (f32::from(number) + 0.7) / 15.5;
        let low = at(0.0, 0.2 + share * 1.1, -0.3 + share * 0.62 - 0.06);
        let high = 1.5 - 0.17 * (share * 3.3).sin().abs();
        it.bar(
            low,
            at(0.0, high, -0.36 + share * 0.66),
            0.002,
            3,
            if number % 7 == 0 { RED } else { CREAM },
        );
    }
    for (x, z) in corners(0.14, 0.2) {
        orb(it, at(x, 0.025, -0.28 + z), at(0.08, 0.05, 0.08), 8, color);
    }
    settle(it);
}

/// An accordion.
pub(crate) fn accordion(it: &mut Solid, color: Color) {
    for (x, tone) in [(-0.17, color), (0.17, color)] {
        it.bevelled(at(x, 0.19, 0.0), at(0.09, 0.38, 0.19), 0.015, tone);
    }
    for (x, _, number) in each(13, 1) {
        let size = if number % 2 == 0 { 1.0 } else { 0.9 };
        it.block(
            at(x * 0.0195, 0.19, 0.0),
            at(0.0195, 0.36 * size, 0.175 * size),
            if number % 2 == 0 { DARK } else { IRON },
        );
    }
    it.block(at(0.235, 0.19, -0.03), at(0.04, 0.37, 0.1), WHITE);
    for (_, y, number) in each(1, 20) {
        if ![2, 6].contains(&(number % 7)) {
            it.block(
                at(0.248, 0.19 + y * 0.018 + 0.009, -0.01),
                at(0.03, 0.009, 0.06),
                DARK,
            );
        }
    }
    for (x, y, _) in each(3, 9) {
        it.turned(
            (at(-0.17 + x * 0.022, 0.19 + y * 0.034, -0.095), -Vec3::Z),
            &[(0.0, 0.007), (0.006, 0.006)],
            6,
            WHITE,
        );
    }
    label(it, (0.16, 0.19), -0.098, (0.05, 0.3), BRASS);
    it.pipe(
        &[
            at(0.13, 0.34, 0.1),
            at(0.12, 0.36, 0.17),
            at(0.12, 0.2, 0.2),
            at(0.12, 0.05, 0.17),
            at(0.13, 0.04, 0.1),
        ],
        0.01,
        6,
        COCOA,
    );
    settle(it);
}

/// A banjo.
pub(crate) fn banjo(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.17, 0.035), -Vec3::Z),
        &[(0.0, 0.14), (0.0, 0.155), (0.07, 0.155), (0.072, 0.14)],
        24,
        color,
    );
    it.turned(
        (at(0.0, 0.17, -0.035), -Vec3::Z),
        &[(0.0, 0.142), (0.006, 0.142)],
        24,
        CREAM,
    );
    for (sin, cos, _) in turns(12) {
        slab(
            it,
            at(sin * 0.158, 0.17 + cos * 0.158, -0.01),
            at(0.014, 0.014, 0.06),
            STEEL,
        );
    }
    slab(it, at(0.0, 0.57, -0.03), at(0.045, 0.56, 0.03), color);
    slab(it, at(0.0, 0.57, -0.048), at(0.04, 0.54, 0.008), DARK);
    for (_, y, _) in each(1, 10) {
        it.block(
            at(0.0, 0.57 + y * 0.05, -0.053),
            at(0.04, 0.003, 0.003),
            BRASS,
        );
    }
    slab(it, at(0.0, 0.91, -0.025), at(0.075, 0.14, 0.02), color);
    for (x, y) in [(-0.05, 0.88), (0.05, 0.88), (-0.05, 0.94), (0.05, 0.94)] {
        rod(
            it,
            at(x * 0.6, y, -0.025),
            at(x * 1.3, y, -0.025),
            0.006,
            STEEL,
        );
        orb(
            it,
            at(x * 1.35, y, -0.025),
            at(0.016, 0.022, 0.012),
            6,
            CREAM,
        );
    }
    slab(it, at(0.0, 0.11, -0.05), at(0.07, 0.016, 0.02), WOOD);
    for (x, _, _) in each(4, 1) {
        it.bar(
            at(x * 0.01, 0.04, -0.045),
            at(x * 0.009, 0.9, -0.058),
            0.001,
            3,
            STEEL,
        );
    }
    settle(it);
}

/// Two record decks and a mixer.
pub(crate) fn dj_decks(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.42, 0.05), at(1.6, 0.84, 0.5), color);
    label(it, (0.0, 0.45), -0.202, (1.3, 0.5), [0.35, 0.06, 0.4, 1.0]);
    for (x, _, number) in each(11, 1) {
        let high = 0.1 + 0.07 * f32::from((number * 5) % 6);
        label(
            it,
            (x * 0.11, 0.24 + high * 0.5),
            -0.206,
            (0.07, high),
            YELLOW,
        );
    }
    slab(it, at(0.0, 0.86, 0.02), at(1.7, 0.04, 0.6), IRON);
    for x in [-0.55, 0.55] {
        it.bevelled(at(x, 0.92, 0.0), at(0.46, 0.08, 0.4), 0.01, STEEL);
        drum(it, at(x - 0.04, 0.96, 0.0), (0.165, 0.014), DARK);
        drum(it, at(x - 0.04, 0.973, 0.0), (0.05, 0.004), RED);
        rod(
            it,
            at(x + 0.18, 1.0, 0.13),
            at(x + 0.08, 0.99, -0.08),
            0.006,
            WHITE,
        );
        drum(it, at(x + 0.18, 0.96, 0.13), (0.03, 0.045), DARK);
    }
    it.bevelled(at(0.0, 0.92, 0.0), at(0.34, 0.09, 0.4), 0.01, DARK);
    for (x, z, number) in each(4, 3) {
        drum(
            it,
            at(x * 0.07, 0.965, 0.08 + z * 0.045),
            (0.013, 0.014),
            gay(number),
        );
    }
    for (x, _, _) in each(3, 1) {
        it.block(at(x * 0.08, 0.967, -0.11), at(0.008, 0.004, 0.11), STEEL);
        slab(
            it,
            at(x * 0.08, 0.975, -0.1 + x * 0.02),
            at(0.03, 0.018, 0.016),
            WHITE,
        );
    }
    settle(it);
}

/// Loudspeakers for a stage.
pub(crate) fn loudspeaker_tower(it: &mut Solid, color: Color) {
    for (y, high) in [(0.35, 0.68), (1.03, 0.66), (1.62, 0.5)] {
        it.bevelled(at(0.0, y, 0.0), at(0.62, high, 0.55), 0.02, color);
        label(it, (0.0, y), -0.277, (0.56, high - 0.07), IRON);
    }
    for (y, r) in [(0.35, 0.23), (1.03, 0.22), (1.57, 0.14)] {
        it.turned(
            (at(0.0, y, -0.279), -Vec3::Z),
            &[
                (0.0, r),
                (0.02, r),
                (0.02, r * 0.88),
                (0.004, r * 0.3),
                (0.016, r * 0.28),
                (0.022, r * 0.1),
            ],
            20,
            DARK,
        );
        ring(it, at(0.0, y, -0.298), Vec3::Z, r * 0.94, 0.008, STEEL);
    }
    it.turned(
        (at(0.0, 1.78, -0.279), -Vec3::Z),
        &[(0.0, 0.05), (0.012, 0.04)],
        12,
        STEEL,
    );
    for y in [0.35, 1.03, 1.62] {
        for x in [-0.312, 0.312] {
            slab(it, at(x, y, 0.0), at(0.01, 0.05, 0.16), STEEL);
        }
    }
    settle(it);
}

/// A music stand.
pub(crate) fn music_stand(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        rod(
            it,
            at(0.0, 0.3, 0.0),
            at(sin * 0.25, 0.01, cos * 0.25),
            0.008,
            color,
        );
    }
    rod(it, at(0.0, 0.12, 0.0), at(0.0, 1.1, 0.0), 0.011, color);
    turned(it, at(0.0, 1.2, -0.01), (Vec3::X, 0.45), |it| {
        slab(it, Vec3::ZERO, at(0.5, 0.34, 0.012), color);
        slab(it, at(0.0, -0.17, -0.03), at(0.5, 0.012, 0.06), color);
        for x in [-0.115, 0.115] {
            label(it, (x, 0.0), -0.01, (0.21, 0.3), WHITE);
            for (_, y, _) in each(1, 6) {
                label(it, (x, y * 0.045), -0.013, (0.18, 0.006), DARK);
                label(
                    it,
                    (x + y * 0.02, y * 0.045 + 0.012),
                    -0.013,
                    (0.012, 0.018),
                    DARK,
                );
            }
        }
    });
    settle(it);
}

/// A gong.
pub(crate) fn gong(it: &mut Solid, color: Color) {
    for x in [-0.55, 0.55] {
        slab(it, at(x, 0.03, 0.0), at(0.1, 0.06, 0.5), WALNUT);
        slab(it, at(x, 0.72, 0.0), at(0.07, 1.4, 0.07), WALNUT);
    }
    slab(
        it,
        at(0.0, 1.42, 0.0),
        at(1.34, 0.08, 0.08),
        [0.45, 0.04, 0.03, 1.0],
    );
    for x in [-0.2, 0.2] {
        it.bar(at(x, 1.4, 0.0), at(x * 0.9, 1.08, 0.0), 0.006, 5, CREAM);
    }
    it.turned(
        (at(0.0, 0.75, 0.03), -Vec3::Z),
        &[
            (0.0, 0.36),
            (0.03, 0.4),
            (0.05, 0.4),
            (0.06, 0.34),
            (0.065, 0.12),
            (0.09, 0.08),
        ],
        28,
        color,
    );
    rod(it, at(0.62, 0.62, -0.05), at(0.62, 1.0, -0.05), 0.011, WOOD);
    orb(it, at(0.62, 1.03, -0.05), cube(0.1), 9, LINEN);
    settle(it);
}
