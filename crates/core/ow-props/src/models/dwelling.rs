//! A third set of what stands on the floors of homes: beds and seats, tables and cupboards, and
//! machines for the kitchen and the wash. Each stands at zero, its back to a wall and its front
//! away from the hand.

use super::bits::{
    BRASS, CREAM, DARK, LINEN, PANE, RED, WALNUT, corners, cube, cushion, each, flask, gay, knob,
    label, legs, orb, patch, posts, pull, turned, turns, upright, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe};
use crate::glow::{FIRE, LAMPSHADE};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// A mattress with a cover turned back and two pillows, its top half a metre up.
fn bedding(it: &mut Solid, wide: f32, color: Color) {
    it.bevelled(at(0.0, 0.38, 0.0), at(wide - 0.06, 0.2, 1.88), 0.05, LINEN);
    it.bevelled(at(0.0, 0.42, -0.3), at(wide, 0.19, 1.32), 0.05, color);
    it.bevelled(at(0.0, 0.5, 0.33), at(wide, 0.06, 0.2), 0.02, WHITE);
    for x in [-0.25, 0.25] {
        turned(it, at(x * wide, 0.55, 0.7), (Vec3::X, 0.35), |it| {
            cushion(it, Vec3::ZERO, at(wide * 0.42, 0.14, 0.38), WHITE);
        });
    }
}

/// A bed with four turned posts and a cloth over them at its head.
pub(crate) fn poster_bed(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.71, 0.96) {
        let rims = [
            (0.0, 0.03),
            (0.2, 0.035),
            (0.6, 0.03),
            (0.64, 0.038),
            (0.7, 0.022),
            (1.7, 0.018),
            (1.74, 0.028),
            (1.8, 0.012),
        ];
        upright(it, at(x, 0.0, z), &rims, 10, WALNUT);
    }
    for x in [-0.71, 0.71] {
        it.bevelled(at(x, 0.27, 0.0), at(0.04, 0.16, 1.9), 0.006, WALNUT);
        it.bar(at(x, 1.72, -0.96), at(x, 1.72, 0.96), 0.012, 6, WALNUT);
    }
    for z in [-0.96, 0.96] {
        it.bevelled(at(0.0, 0.27, z), at(1.4, 0.16, 0.04), 0.006, WALNUT);
        it.bar(at(-0.71, 1.72, z), at(0.71, 1.72, z), 0.012, 6, WALNUT);
    }
    it.bevelled(at(0.0, 0.72, 0.965), at(1.38, 0.62, 0.03), 0.01, WALNUT);
    // The cloth hangs in folds.
    for (x, _, number) in each(14, 1) {
        let out = if number % 2 == 0 { 0.985 } else { 0.965 };
        it.bevelled(
            at(x * 0.1, 1.24, out),
            at(0.105, 0.95, 0.02),
            0.006,
            shade(color, 1.15),
        );
    }
    it.block(at(0.0, 1.735, 0.7), at(1.42, 0.012, 0.55), color);
    it.block(at(0.0, 1.66, 0.425), at(1.42, 0.16, 0.012), color);
    bedding(it, 1.36, color);
}

/// A low bed of pale boards.
pub(crate) fn slat_bed(it: &mut Solid, color: Color) {
    posts(it, (0.7, 0.9), 0.24, 0.07, WOOD);
    it.bevelled(at(0.0, 0.25, 0.0), at(1.5, 0.07, 1.98), 0.01, WOOD);
    for (_, y, _) in each(1, 4) {
        it.bevelled(
            at(0.0, 0.7 + y * 0.13, 0.97),
            at(1.5, 0.1, 0.03),
            0.008,
            WOOD,
        );
    }
    for x in [-0.6, 0.6] {
        it.bevelled(at(x, 0.6, 0.985), at(0.06, 0.8, 0.03), 0.004, WOOD);
    }
    bedding(it, 1.42, color);
    it.bevelled(
        at(0.0, 0.524, -0.72),
        at(1.44, 0.05, 0.36),
        0.015,
        shade(color, 0.55),
    );
    for (x, tone) in [(-0.18, shade(color, 0.55)), (0.2, [0.7, 0.45, 0.14, 1.0])] {
        turned(it, at(x, 0.63, 0.5), (Vec3::X, 0.9), |it| {
            cushion(it, Vec3::ZERO, at(0.36, 0.1, 0.34), tone);
        });
    }
}

/// A sofa of woven cane.
pub(crate) fn wicker_sofa(it: &mut Solid, color: Color) {
    let cane = [0.42, 0.25, 0.11, 1.0];
    posts(it, (0.88, 0.36), 0.3, 0.05, shade(cane, 0.6));
    it.bevelled(at(0.0, 0.25, 0.0), at(1.84, 0.12, 0.8), 0.02, cane);
    it.bevelled(at(0.0, 0.52, 0.36), at(1.8, 0.5, 0.05), 0.015, cane);
    for x in [-0.9, 0.9] {
        it.bevelled(at(x, 0.42, 0.0), at(0.05, 0.3, 0.76), 0.015, cane);
        it.bar(
            at(x, 0.58, -0.4),
            at(x, 0.58, 0.4),
            0.032,
            8,
            shade(cane, 1.25),
        );
    }
    it.bar(
        at(-0.93, 0.78, 0.37),
        at(0.93, 0.78, 0.37),
        0.035,
        8,
        shade(cane, 1.25),
    );
    // The weave, in bands.
    for (x, y, number) in each(16, 4) {
        let tone = if (number / 16 + number % 16) % 2 == 0 {
            shade(cane, 1.3)
        } else {
            shade(cane, 0.75)
        };
        label(it, (x * 0.11, 0.55 + y * 0.09), 0.3345, (0.1, 0.075), tone);
    }
    for x in [-0.43, 0.43] {
        cushion(it, at(x, 0.37, -0.05), at(0.84, 0.13, 0.68), color);
        turned(it, at(x, 0.6, 0.25), (Vec3::X, 0.16), |it| {
            cushion(it, Vec3::ZERO, at(0.8, 0.36, 0.13), color);
        });
    }
}

/// A sofa with a high back full of buttons and arms as high.
pub(crate) fn button_sofa(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.84, 0.32) {
        upright(
            it,
            at(x, 0.0, z),
            &[(0.0, 0.018), (0.04, 0.034), (0.1, 0.024)],
            10,
            WALNUT,
        );
    }
    it.bevelled(at(0.0, 0.2, 0.0), at(1.86, 0.2, 0.8), 0.03, color);
    cushion(
        it,
        at(0.0, 0.37, -0.06),
        at(1.56, 0.16, 0.7),
        shade(color, 1.1),
    );
    it.bevelled(at(0.0, 0.52, 0.33), at(1.84, 0.5, 0.16), 0.05, color);
    it.bar(
        at(-0.92, 0.755, 0.33),
        at(0.92, 0.755, 0.33),
        0.068,
        12,
        color,
    );
    for x in [-0.86, 0.86] {
        it.bevelled(at(x, 0.46, -0.04), at(0.12, 0.5, 0.7), 0.03, color);
        it.bar(at(x, 0.71, -0.4), at(x, 0.71, 0.34), 0.075, 12, color);
        knob(it, (x, 0.71), -0.4, 0.05, shade(color, 0.6));
    }
    for (x, y, number) in each(9, 3) {
        let aside = if number / 9 == 1 { 0.045 } else { -0.045 };
        orb(
            it,
            at(x * 0.17 + aside, 0.57 + y * 0.09, 0.248),
            at(0.03, 0.03, 0.018),
            6,
            shade(color, 0.4),
        );
    }
}

/// A deep chair that leans back, with its footrest out.
pub(crate) fn recliner(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.12, 0.05), at(0.6, 0.24, 0.6), 0.02, IRON);
    for x in [-0.36, 0.36] {
        it.bevelled(at(x, 0.35, 0.03), at(0.17, 0.52, 0.74), 0.05, color);
        cushion(
            it,
            at(x, 0.61, -0.01),
            at(0.18, 0.09, 0.66),
            shade(color, 1.15),
        );
    }
    cushion(it, at(0.0, 0.4, 0.0), at(0.56, 0.2, 0.64), color);
    turned(it, at(0.0, 0.74, 0.36), (Vec3::X, 0.3), |it| {
        cushion(it, at(0.0, -0.08, 0.0), at(0.6, 0.46, 0.2), color);
        cushion(
            it,
            at(0.0, 0.25, -0.02),
            at(0.56, 0.26, 0.2),
            shade(color, 1.15),
        );
    });
    turned(it, at(0.0, 0.33, -0.52), (Vec3::X, -0.25), |it| {
        cushion(it, Vec3::ZERO, at(0.54, 0.12, 0.38), color);
    });
    for x in [-0.2, 0.2] {
        it.bar(at(x, 0.18, -0.2), at(x, 0.28, -0.5), 0.012, 6, STEEL);
    }
    it.bar(at(0.45, 0.3, 0.05), at(0.45, 0.4, -0.04), 0.01, 6, WALNUT);
}

/// A bag of beans to sink into.
pub(crate) fn beanbag(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.2, -0.04), at(0.84, 0.4, 0.8), 18, color);
    orb(it, at(0.0, 0.4, 0.12), at(0.66, 0.5, 0.48), 16, color);
    orb(it, at(0.0, 0.62, 0.17), at(0.3, 0.22, 0.24), 12, color);
    for (sin, cos, number) in turns(6) {
        let seam: Vec<Vec3> = (0..6_u8)
            .map(|step| {
                let up = f32::from(step) / 5.0 * 1.4 - 0.5;
                at(
                    sin * 0.422 * up.cos(),
                    0.2 + 0.2 * up.sin(),
                    -0.04 + cos * 0.402 * up.cos(),
                )
            })
            .collect();
        if number != 3 {
            it.pipe(&seam, 0.006, 4, shade(color, 0.6));
        }
    }
    it.bevelled(
        at(0.0, 0.725, 0.17),
        at(0.09, 0.05, 0.02),
        0.005,
        shade(color, 0.6),
    );
}

/// A round stool for the feet, with a fringe.
pub(crate) fn footstool(it: &mut Solid, color: Color) {
    legs(it, (0.16, 0.16), (0.0, 0.14), 0.018, WALNUT);
    let rims = [
        (0.0, 0.24),
        (0.02, 0.27),
        (0.2, 0.27),
        (0.25, 0.24),
        (0.27, 0.15),
    ];
    upright(it, at(0.0, 0.13, 0.0), &rims, 20, color);
    lathe(it, &[(0.2, 0.274), (0.222, 0.274)], 20, shade(color, 0.5));
    for (sin, cos, _) in turns(30) {
        it.bar(
            at(sin * 0.272, 0.2, cos * 0.272),
            at(sin * 0.274, 0.12, cos * 0.274),
            0.006,
            4,
            BRASS,
        );
    }
    orb(
        it,
        at(0.0, 0.4, 0.0),
        at(0.05, 0.016, 0.05),
        10,
        shade(color, 0.5),
    );
}

/// A chair to eat at a table on.
pub(crate) fn dining_chair(it: &mut Solid, color: Color) {
    for x in [-0.19, 0.19] {
        it.bevelled(at(x, 0.22, -0.19), at(0.038, 0.44, 0.038), 0.006, WALNUT);
        it.pipe(
            &[at(x, 0.0, 0.2), at(x, 0.45, 0.19), at(x, 0.94, 0.25)],
            0.019,
            7,
            WALNUT,
        );
        it.bar(at(x, 0.18, -0.19), at(x, 0.18, 0.19), 0.011, 6, WALNUT);
    }
    it.bevelled(at(0.0, 0.43, 0.0), at(0.43, 0.04, 0.43), 0.01, WALNUT);
    cushion(it, at(0.0, 0.465, -0.01), at(0.4, 0.05, 0.38), color);
    for (y, z) in [(0.62, 0.21), (0.76, 0.227), (0.9, 0.245)] {
        it.bevelled(at(0.0, y, z), at(0.38, 0.06, 0.018), 0.006, WALNUT);
    }
}

/// A baby's chair with a tray.
pub(crate) fn high_chair(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.24, 0.24) {
        it.bar(at(x, 0.0, z), at(x * 0.72, 0.62, z * 0.65), 0.017, 7, WOOD);
    }
    for z in [-0.215, 0.215] {
        it.bar(at(-0.21, 0.2, z), at(0.21, 0.2, z), 0.012, 6, WOOD);
    }
    it.bevelled(at(0.0, 0.63, 0.0), at(0.38, 0.04, 0.36), 0.01, WOOD);
    cushion(it, at(0.0, 0.665, 0.0), at(0.3, 0.04, 0.29), color);
    turned(it, at(0.0, 0.85, 0.18), (Vec3::X, 0.1), |it| {
        it.bevelled(Vec3::ZERO, at(0.36, 0.42, 0.03), 0.012, WOOD);
        cushion(it, at(0.0, -0.01, -0.03), at(0.29, 0.34, 0.035), color);
    });
    for x in [-0.18, 0.18] {
        it.bar(at(x, 0.8, 0.17), at(x, 0.8, -0.2), 0.013, 7, WOOD);
        it.bar(at(x, 0.64, -0.1), at(x, 0.8, -0.14), 0.011, 6, WOOD);
    }
    it.bevelled(at(0.0, 0.82, -0.2), at(0.46, 0.022, 0.26), 0.008, WHITE);
    let bowl = [(0.0, 0.04), (0.035, 0.06), (0.035, 0.054), (0.012, 0.036)];
    upright(it, at(-0.08, 0.83, -0.2), &bowl, 14, color);
    upright(
        it,
        at(0.12, 0.83, -0.18),
        &[(0.0, 0.028), (0.08, 0.032), (0.088, 0.02), (0.11, 0.012)],
        12,
        [0.7, 0.45, 0.08, 1.0],
    );
}

/// A table of glass on crossed legs, laid with a runner and a vase.
pub(crate) fn glass_table(it: &mut Solid, color: Color) {
    for x in [-0.5, 0.5] {
        it.bar(at(x, 0.013, -0.36), at(x, 0.72, 0.32), 0.022, 8, color);
        it.bar(at(x, 0.013, 0.36), at(x, 0.72, -0.32), 0.022, 8, color);
        for z in [-0.32, 0.32] {
            upright(
                it,
                at(x, 0.715, z),
                &[(0.0, 0.03), (0.016, 0.03)],
                12,
                STEEL,
            );
        }
    }
    it.bar(at(-0.5, 0.36, 0.0), at(0.5, 0.36, 0.0), 0.018, 8, color);
    it.bevelled(at(0.0, 0.74, 0.0), at(1.4, 0.018, 0.8), 0.006, PANE);
    it.bevelled(at(0.0, 0.752, 0.0), at(1.0, 0.007, 0.26), 0.001, LINEN);
    lathe(
        it,
        &[(0.754, 0.05), (0.8, 0.065), (0.86, 0.03), (0.88, 0.036)],
        14,
        shade(color, 0.7),
    );
    for (sin, cos, number) in turns(5) {
        let top = at(sin * 0.06, 0.97 + 0.02 * f32::from(number % 2), cos * 0.06);
        it.bar(at(0.0, 0.86, 0.0), top, 0.003, 4, [0.1, 0.3, 0.05, 1.0]);
        orb(it, top, at(0.05, 0.045, 0.05), 8, gay(number));
    }
}

/// A table of thick boards with a bench on either side.
pub(crate) fn bench_table(it: &mut Solid, color: Color) {
    for (z, _, _) in each(4, 1) {
        it.bevelled(
            at(0.0, 0.73, z * 0.115),
            at(1.4, 0.045, 0.112),
            0.006,
            color,
        );
    }
    posts(it, (0.6, 0.17), 0.71, 0.07, shade(color, 0.8));
    it.bevelled(
        at(0.0, 0.66, 0.0),
        at(1.2, 0.08, 0.36),
        0.006,
        shade(color, 0.8),
    );
    for z in [-0.31, 0.31] {
        it.bevelled(at(0.0, 0.43, z), at(1.3, 0.04, 0.18), 0.006, color);
        for x in [-0.52, 0.52] {
            it.bevelled(
                at(x, 0.21, z),
                at(0.05, 0.42, 0.15),
                0.006,
                shade(color, 0.8),
            );
        }
    }
    it.bevelled(at(0.0, 0.77, 0.0), at(0.34, 0.035, 0.2), 0.01, WALNUT);
    for (x, _, number) in each(4, 1) {
        let tone = [RED, [0.8, 0.52, 0.03, 1.0]][usize::from(number % 2)];
        orb(it, at(x * 0.07, 0.81, 0.02 * x), cube(0.07), 9, tone);
    }
}

/// A wardrobe whose doors slide, one of them a mirror.
pub(crate) fn mirror_wardrobe(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 1.0, 0.02),
        at(1.6, 2.0, 0.54),
        0.008,
        shade(color, 0.7),
    );
    for (x, z) in [(-0.4, -0.262), (0.385, -0.28)] {
        it.bevelled(at(x, 1.01, z), at(0.8, 1.88, 0.022), 0.005, color);
    }
    label(it, (0.385, 1.01), -0.292, (0.7, 1.78), PANE);
    // The light that falls across the mirror.
    for (x, wide) in [(0.27, 0.1), (0.42, 0.04)] {
        let ring = [
            at(x, 0.5, -0.2955),
            at(x + wide, 0.5, -0.2955),
            at(x + wide + 0.18, 1.5, -0.2955),
            at(x + 0.18, 1.5, -0.2955),
        ];
        it.face_from(at(0.0, 1.0, 0.0), &ring, shade(PANE, 1.25));
    }
    for (_, y, _) in each(1, 3) {
        label(
            it,
            (-0.4, 1.01 + y * 0.62),
            -0.274,
            (0.7, 0.56),
            shade(color, 1.15),
        );
    }
    it.block(at(-0.76, 1.0, -0.276), at(0.02, 0.4, 0.012), STEEL);
    it.block(at(0.0, 0.03, -0.27), at(1.58, 0.03, 0.05), STEEL);
    it.block(at(0.0, 1.975, -0.275), at(1.58, 0.03, 0.05), STEEL);
}

/// A cabinet with doors of glass and china behind them.
pub(crate) fn china_cabinet(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.9, 0.135),
        at(1.0, 1.8, 0.03),
        0.004,
        shade(color, 0.6),
    );
    for x in [-0.48, 0.48] {
        it.bevelled(at(x, 0.9, 0.01), at(0.04, 1.8, 0.26), 0.006, color);
    }
    it.bevelled(at(0.0, 0.32, 0.01), at(0.94, 0.56, 0.24), 0.004, color);
    it.bevelled(at(0.0, 0.04, 0.0), at(0.98, 0.08, 0.28), 0.006, color);
    it.bevelled(at(0.0, 1.775, 0.0), at(1.0, 0.05, 0.3), 0.012, color);
    for x in [-0.235, 0.235] {
        it.bevelled(
            at(x, 0.34, -0.12),
            at(0.45, 0.5, 0.018),
            0.006,
            shade(color, 1.2),
        );
        knob(it, (x * 0.2, 0.4), -0.129, 0.012, BRASS);
    }
    for y in [0.62, 1.0, 1.38] {
        it.block(at(0.0, y, 0.02), at(0.94, 0.02, 0.22), color);
    }
    for (x, y, number) in each(4, 3) {
        let foot = at(x * 0.22, 1.01 + y * 0.38, 0.03);
        if (number + number / 4) % 2 == 0 {
            it.turned(
                (foot + at(0.0, 0.1, 0.06), at(0.0, 0.2, -1.0)),
                &[(0.0, 0.06), (0.012, 0.095)],
                14,
                WHITE,
            );
            it.turned(
                (foot + at(0.0, 0.1024, 0.0465), at(0.0, 0.2, -1.0)),
                &[(0.0, 0.05), (0.002, 0.05)],
                14,
                [0.1, 0.25, 0.5, 1.0],
            );
        } else {
            let jug = [(0.0, 0.035), (0.06, 0.06), (0.13, 0.03), (0.17, 0.04)];
            upright(it, foot, &jug, 12, gay(number));
        }
    }
    // The frames of the doors.
    for x in [-0.455, -0.012, 0.012, 0.455] {
        it.block(at(x, 1.19, -0.12), at(0.022, 1.12, 0.016), color);
    }
    for y in [0.64, 1.74] {
        it.block(at(0.0, y, -0.12), at(0.92, 0.03, 0.016), color);
    }
}

/// A long low cupboard with plates and a lamp on it.
pub(crate) fn sideboard(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.62, 0.15) {
        it.turned(
            (at(x, 0.0, z), at(-x * 0.08, 1.0, 0.0)),
            &[(0.0, 0.012), (0.18, 0.022)],
            8,
            WALNUT,
        );
    }
    it.bevelled(at(0.0, 0.46, 0.0), at(1.5, 0.58, 0.42), 0.01, color);
    for x in [-0.495, 0.495] {
        label(it, (x, 0.46), -0.211, (0.46, 0.5), shade(color, 1.25));
        it.block(
            at(x - x.signum() * 0.19, 0.46, -0.22),
            at(0.014, 0.14, 0.02),
            BRASS,
        );
    }
    for (_, y, _) in each(1, 3) {
        label(
            it,
            (0.0, 0.46 + y * 0.17),
            -0.211,
            (0.48, 0.155),
            shade(color, 1.25),
        );
        it.block(at(0.0, 0.5 + y * 0.17, -0.22), at(0.14, 0.012, 0.02), BRASS);
    }
    lathe_at(
        it,
        at(-0.52, 0.75, 0.02),
        &[
            (0.0, 0.06),
            (0.02, 0.06),
            (0.03, 0.02),
            (0.12, 0.05),
            (0.2, 0.015),
        ],
        [0.05, 0.2, 0.24, 1.0],
    );
    lathe_at(
        it,
        at(-0.52, 0.94, 0.02),
        &[(0.0, 0.13), (0.17, 0.09)],
        LAMPSHADE,
    );
    screen_picture(it, at(0.1, 0.89, 0.12), color);
    let bowl = [(0.0, 0.05), (0.07, 0.13), (0.07, 0.122), (0.03, 0.07)];
    upright(it, at(0.52, 0.75, 0.0), &bowl, 18, CREAM);
}

fn lathe_at(it: &mut Solid, foot: Vec3, rims: &[(f32, f32)], color: Color) {
    upright(it, foot, rims, 16, color);
}

/// A picture in a frame that leans on the wall.
fn screen_picture(it: &mut Solid, middle: Vec3, color: Color) {
    turned(it, middle, (Vec3::X, 0.15), |it| {
        it.bevelled(Vec3::ZERO, at(0.36, 0.28, 0.02), 0.004, WALNUT);
        label(it, (0.0, 0.0), -0.0105, (0.31, 0.23), CREAM);
        label(it, (0.0, -0.05), -0.0125, (0.31, 0.13), shade(color, 1.6));
        orb(it, at(0.07, 0.05, -0.0125), at(0.06, 0.06, 0.008), 10, RED);
    });
}

/// Shoes on two shelves.
pub(crate) fn shoe_rack(it: &mut Solid, color: Color) {
    for x in [-0.4, 0.4] {
        it.bevelled(at(x, 0.25, 0.0), at(0.025, 0.5, 0.3), 0.005, color);
    }
    for y in [0.12, 0.32] {
        for z in [-0.1, 0.0, 0.1] {
            it.bar(at(-0.4, y, z), at(0.4, y, z), 0.01, 6, STEEL);
        }
    }
    it.bevelled(at(0.0, 0.505, 0.0), at(0.86, 0.025, 0.32), 0.006, color);
    for (x, y, number) in each(4, 2) {
        let tone = gay(number * 2 + 1);
        for side in [-0.045_f32, 0.045] {
            let foot = at(x * 0.19 + side, 0.232 + y * 0.2, 0.0);
            it.bevelled(
                foot + at(0.0, 0.006, 0.0),
                at(0.078, 0.022, 0.26),
                0.006,
                WHITE,
            );
            it.bevelled(
                foot + at(0.0, 0.04, -0.06),
                at(0.072, 0.05, 0.13),
                0.02,
                tone,
            );
            it.bevelled(
                foot + at(0.0, 0.055, 0.065),
                at(0.072, 0.08, 0.12),
                0.016,
                tone,
            );
        }
    }
    cushion(
        it,
        at(0.18, 0.545, 0.0),
        at(0.44, 0.06, 0.28),
        shade(color, 1.4),
    );
}

/// A trolley with bottles and glasses.
pub(crate) fn bar_cart(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.33, 0.18) {
        it.bar(at(x, 0.09, z), at(x, 0.84, z), 0.011, 7, BRASS);
        wheel(it, at(x, 0.045, z), (0.045, 0.02), BRASS);
    }
    for y in [0.24, 0.72] {
        it.bevelled(at(0.0, y, 0.0), at(0.68, 0.018, 0.38), 0.004, color);
        for z in [-0.18, 0.18] {
            it.bar(
                at(-0.33, y + 0.07, z),
                at(0.33, y + 0.07, z),
                0.006,
                6,
                BRASS,
            );
        }
    }
    it.pipe(
        &[
            at(0.33, 0.8, -0.18),
            at(0.4, 0.86, -0.18),
            at(0.4, 0.86, 0.18),
            at(0.33, 0.8, 0.18),
        ],
        0.01,
        7,
        BRASS,
    );
    let bottles = [
        (-0.24, 0.09, [0.05, 0.14, 0.05, 1.0]),
        (-0.13, 0.1, [0.5, 0.22, 0.03, 1.0]),
        (0.09, 0.1, [0.3, 0.02, 0.05, 1.0]),
    ];
    for (x, z, tone) in bottles {
        flask(it, at(x, 0.73, z), (0.038, 0.28), (tone, DARK));
    }
    for (x, _, _) in each(3, 1) {
        let glass = [
            (0.0, 0.028),
            (0.004, 0.028),
            (0.008, 0.004),
            (0.06, 0.004),
            (0.08, 0.03),
            (0.13, 0.034),
            (0.13, 0.031),
            (0.084, 0.024),
        ];
        upright(it, at(x * 0.09 - 0.04, 0.73, -0.09), &glass, 12, PANE);
    }
    upright(
        it,
        at(0.23, 0.73, 0.0),
        &[(0.0, 0.05), (0.13, 0.055), (0.15, 0.03), (0.17, 0.03)],
        14,
        STEEL,
    );
    for (x, _, number) in each(4, 1) {
        flask(
            it,
            at(x * 0.13, 0.25, 0.04),
            (0.036, 0.24),
            (gay(number), BRASS),
        );
    }
}

/// A table with a mirror to dress at, and its stool.
pub(crate) fn dressing_table(it: &mut Solid, color: Color) {
    legs(it, (0.46, 0.17), (0.0, 0.6), 0.016, color);
    it.bevelled(at(0.0, 0.67, 0.0), at(1.0, 0.15, 0.4), 0.01, color);
    for x in [-0.25, 0.25] {
        label(it, (x, 0.67), -0.201, (0.46, 0.11), shade(color, 1.2));
        knob(it, (x, 0.67), -0.203, 0.013, BRASS);
    }
    it.turned(
        (at(0.0, 1.12, 0.165), -Vec3::Z),
        &[(0.0, 0.3), (0.014, 0.33), (0.028, 0.3)],
        24,
        BRASS,
    );
    it.turned(
        (at(0.0, 1.12, 0.14), -Vec3::Z),
        &[(0.0, 0.29), (0.005, 0.288)],
        24,
        PANE,
    );
    it.bevelled(at(0.0, 0.79, 0.165), at(0.14, 0.1, 0.05), 0.01, color);
    for (x, high, tone) in [
        (-0.38, 0.12, RED),
        (-0.3, 0.09, BRASS),
        (0.36, 0.14, [0.3, 0.1, 0.3, 1.0]),
    ] {
        flask(it, at(x, 0.745, 0.04), (0.025, high), (tone, BRASS));
    }
    it.bevelled(at(0.24, 0.755, -0.06), at(0.16, 0.02, 0.05), 0.006, WALNUT);
    // The stool is half under the table.
    for (x, z) in corners(0.15, 0.1) {
        it.bar(at(x, 0.0, z - 0.3), at(x, 0.4, z - 0.3), 0.013, 6, WALNUT);
    }
    cushion(
        it,
        at(0.0, 0.44, -0.3),
        at(0.4, 0.09, 0.3),
        [0.62, 0.3, 0.32, 1.0],
    );
}

/// A chest full of toys with its lid up.
pub(crate) fn toy_chest(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.02, 0.0),
        at(0.76, 0.04, 0.42),
        0.006,
        shade(color, 0.6),
    );
    for x in [-0.36, 0.36] {
        it.bevelled(at(x, 0.22, 0.0), at(0.03, 0.38, 0.4), 0.005, color);
    }
    for z in [-0.185, 0.185] {
        it.bevelled(at(0.0, 0.22, z), at(0.7, 0.38, 0.03), 0.005, color);
    }
    turned(it, at(0.0, 0.415, 0.185), (Vec3::X, 0.25), |it| {
        it.bevelled(
            at(0.0, 0.19, 0.0),
            at(0.76, 0.38, 0.025),
            0.006,
            shade(color, 1.3),
        );
    });
    for (x, _, number) in each(4, 1) {
        orb(
            it,
            at(x * 0.15, 0.22, -0.202),
            at(0.09, 0.09, 0.012),
            10,
            gay(number + 1),
        );
    }
    for (x, z, number) in each(5, 2) {
        let place = at(
            x * 0.13,
            0.4 + 0.02 * f32::from(number % 3),
            z * 0.15 + 0.01,
        );
        if number % 2 == 0 {
            orb(it, place, cube(0.13), 10, gay(number));
        } else {
            turned(it, place, (Vec3::ONE, f32::from(number)), |it| {
                it.bevelled(Vec3::ZERO, cube(0.1), 0.01, gay(number + 2));
            });
        }
    }
}

/// A kitchen with doors of boards, a deep white sink, an iron range and an open shelf. It is as
/// large as the other and has its sink and its tap in the same places.
pub(crate) fn farm_kitchen(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.05, 0.03), at(2.36, 0.1, 0.48), 0.002, DARK);
    it.block(at(-0.6, 0.48, 0.03), at(1.2, 0.76, 0.54), color);
    it.block(at(0.9, 0.48, 0.03), at(0.6, 0.76, 0.54), color);
    for (x, wide) in [(-0.6, 1.2), (0.9, 0.6)] {
        it.bevelled(at(x, 0.88, 0.0), at(wide, 0.04, 0.6), 0.006, WOOD);
    }
    // Doors of upright boards with a round knob.
    for (x, side) in [(-1.04, 1.0), (-0.16, -1.0), (0.9, 1.0)] {
        let wide = if x > 0.0 { 0.56 } else { 0.28 };
        it.bevelled(
            at(x, 0.48, -0.248),
            at(wide, 0.68, 0.018),
            0.004,
            shade(color, 1.12),
        );
        let boards = if x > 0.0 { 5_u8 } else { 3 };
        for (aside, _, _) in each(boards - 1, 1) {
            label(
                it,
                (x + aside * wide / f32::from(boards), 0.48),
                -0.2568,
                (0.006, 0.62),
                shade(color, 0.55),
            );
        }
        knob(it, (x + side * wide * 0.4, 0.66), -0.257, 0.014, BRASS);
    }
    it.bevelled(
        at(-0.6, 0.38, -0.248),
        at(0.56, 0.48, 0.018),
        0.004,
        shade(color, 1.12),
    );
    // The sink stands out over its door.
    let sink = at(-0.62, 0.78, -0.03);
    for (off, size) in [
        (at(0.0, 0.0, -0.24), at(0.56, 0.25, 0.04)),
        (at(0.0, 0.0, 0.2), at(0.56, 0.25, 0.04)),
        (at(-0.26, 0.0, -0.02), at(0.04, 0.25, 0.42)),
        (at(0.26, 0.0, -0.02), at(0.04, 0.25, 0.42)),
    ] {
        it.bevelled(sink + off, size, 0.008, WHITE);
    }
    it.block(
        at(-0.62, 0.903, -0.04),
        at(0.47, 0.004, 0.39),
        shade(STEEL, 0.8),
    );
    it.pipe(
        &[
            at(-0.625, 0.9, 0.235),
            at(-0.625, 1.1, 0.235),
            at(-0.625, 1.15, 0.17),
            at(-0.625, 1.13, 0.07),
        ],
        0.013,
        8,
        BRASS,
    );
    // The range.
    it.bevelled(at(0.3, 0.46, 0.01), at(0.58, 0.88, 0.56), 0.01, IRON);
    it.bevelled(
        at(0.3, 0.42, -0.275),
        at(0.5, 0.42, 0.02),
        0.008,
        shade(IRON, 1.6),
    );
    label(it, (0.3, 0.42), -0.285, (0.32, 0.18), DARK);
    pull(it, (0.1, 0.68), (0.5, 0.68), -0.27, BRASS);
    for (x, _, _) in each(5, 1) {
        knob(it, (0.3 + x * 0.1, 0.79), -0.27, 0.016, BRASS);
    }
    for (x, z, _) in each(2, 2) {
        let rims = [(0.0, 0.09), (0.012, 0.09)];
        upright(it, at(0.3 + x * 0.26, 0.9, z * 0.24), &rims, 12, DARK);
    }
    // Shelves on the wall, with what is used every day.
    for (y, x, wide) in [
        (1.5, -0.6, 1.16),
        (1.86, -0.6, 1.16),
        (1.5, 0.9, 0.58),
        (1.86, 0.9, 0.58),
    ] {
        it.bevelled(at(x, y, 0.16), at(wide, 0.03, 0.26), 0.005, WOOD);
        for side in [-0.42, 0.42] {
            it.pipe(
                &[
                    at(x + side * wide, y - 0.12, 0.28),
                    at(x + side * wide, y - 0.015, 0.08),
                ],
                0.008,
                5,
                IRON,
            );
        }
    }
    for (x, y, number) in each(6, 2) {
        let foot = at(-0.6 + x * 0.18, 1.695 + y * 0.36, 0.16);
        if number % 3 == 0 {
            upright(
                it,
                foot,
                &[(0.0, 0.05), (0.05, 0.08), (0.12, 0.085)],
                10,
                gay(number + 4),
            );
        } else {
            upright(
                it,
                foot,
                &[(0.0, 0.05), (0.14, 0.05)],
                10,
                if number % 2 == 0 { color } else { CREAM },
            );
            upright(
                it,
                foot + at(0.0, 0.139, 0.0),
                &[(0.0, 0.052), (0.02, 0.05)],
                10,
                WOOD,
            );
        }
    }
    for (x, y, number) in each(3, 2) {
        let foot = at(0.9 + x * 0.17, 1.695 + y * 0.36, 0.16);
        upright(
            it,
            foot,
            &[(0.0, 0.055), (0.018 * f32::from(1 + number % 4), 0.075)],
            10,
            WHITE,
        );
    }
    // The hood over the range, its top as high as cupboards are.
    let hood = [
        at(0.02, 1.6, -0.1),
        at(0.58, 1.6, -0.1),
        at(0.42, 2.0, 0.1),
        at(0.18, 2.0, 0.1),
    ];
    let middle = at(0.3, 1.8, 0.2);
    it.face_from(middle, &hood, color);
    it.face_from(
        middle,
        &[hood[0], hood[3], at(0.18, 2.0, 0.295), at(0.02, 1.6, 0.295)],
        color,
    );
    it.face_from(
        middle,
        &[hood[1], hood[2], at(0.42, 2.0, 0.295), at(0.58, 1.6, 0.295)],
        color,
    );
    it.block(at(0.3, 1.58, 0.0975), at(0.6, 0.05, 0.395), WOOD);
    it.block(at(0.3, 2.05, 0.1975), at(0.24, 0.1, 0.195), color);
}

/// A cooker with four rings and an oven.
pub(crate) fn cooker(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.45, 0.01), at(0.6, 0.9, 0.58), 0.008, color);
    it.bevelled(at(0.0, 0.905, 0.01), at(0.6, 0.016, 0.58), 0.004, DARK);
    it.bevelled(at(0.0, 0.98, 0.28), at(0.6, 0.15, 0.04), 0.006, color);
    label(
        it,
        (0.0, 0.99),
        0.2595,
        (0.16, 0.05),
        [0.03, 0.2, 0.12, 1.0],
    );
    for (x, z, number) in each(2, 2) {
        let radius = if number % 3 == 0 { 0.1 } else { 0.075 };
        let place = at(x * 0.28, 0.918, z * 0.26 + 0.0);
        for ring in [radius, radius * 0.55] {
            it.hoop(&round(place, Vec3::Y, (ring, ring), 16), 0.006, 5, IRON);
        }
    }
    for (x, _, _) in each(5, 1) {
        knob(it, (x * 0.1, 0.83), -0.28, 0.02, STEEL);
    }
    it.bevelled(
        at(0.0, 0.46, -0.288),
        at(0.56, 0.52, 0.024),
        0.008,
        shade(color, 0.9),
    );
    label(it, (0.0, 0.43), -0.3, (0.4, 0.3), DARK);
    pull(it, (-0.22, 0.67), (0.22, 0.67), -0.298, STEEL);
    label(it, (0.0, 0.11), -0.281, (0.56, 0.12), shade(color, 0.9));
    upright(
        it,
        at(-0.14, 0.92, -0.13),
        &[(0.0, 0.09), (0.1, 0.09), (0.105, 0.095)],
        16,
        [0.5, 0.1, 0.04, 1.0],
    );
    upright(
        it,
        at(-0.14, 1.024, -0.13),
        &[(0.0, 0.092), (0.02, 0.05), (0.024, 0.015), (0.045, 0.018)],
        16,
        STEEL,
    );
}

/// A dishwasher with its door down and the lower rack out.
pub(crate) fn dishwasher(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.42, 0.27), at(0.6, 0.84, 0.04), 0.004, color);
    for x in [-0.285, 0.285] {
        it.bevelled(at(x, 0.42, 0.02), at(0.03, 0.84, 0.5), 0.004, color);
    }
    for y in [0.06, 0.83] {
        it.bevelled(
            at(0.0, y, 0.02),
            at(0.58, if y < 0.5 { 0.12 } else { 0.04 }, 0.5),
            0.004,
            color,
        );
    }
    it.block(at(0.0, 0.46, 0.24), at(0.54, 0.68, 0.01), STEEL);
    it.bevelled(at(0.0, 0.1, -0.5), at(0.59, 0.04, 0.56), 0.006, color);
    it.block(at(0.0, 0.1235, -0.5), at(0.5, 0.006, 0.46), STEEL);
    for (z, _, _) in each(5, 1) {
        it.bar(
            at(-0.25, 0.17, -0.3 + z * 0.1),
            at(0.25, 0.17, -0.3 + z * 0.1),
            0.004,
            4,
            STEEL,
        );
    }
    for x in [-0.25, 0.25] {
        it.bar(at(x, 0.24, -0.52), at(x, 0.24, -0.08), 0.004, 4, STEEL);
        it.bar(at(x, 0.17, -0.52), at(x, 0.17, -0.08), 0.004, 4, STEEL);
    }
    for (x, _, number) in each(7, 1) {
        let tone = if number % 3 == 0 {
            [0.1, 0.25, 0.45, 1.0]
        } else {
            WHITE
        };
        it.turned(
            (at(x * 0.058, 0.285, -0.3), Vec3::X),
            &[(0.0, 0.07), (0.012, 0.115)],
            14,
            tone,
        );
    }
    for (x, _, _) in each(5, 1) {
        upright(
            it,
            at(x * 0.095, 0.55, 0.0),
            &[(0.0, 0.034), (0.09, 0.037), (0.09, 0.034), (0.01, 0.03)],
            10,
            PANE,
        );
    }
    it.block(at(0.0, 0.54, 0.0), at(0.52, 0.01, 0.4), STEEL);
}

pub(crate) fn tumble_dryer(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.425, 0.0), at(0.6, 0.85, 0.58), 0.012, color);
    label(it, (0.0, 0.78), -0.2905, (0.56, 0.1), shade(color, 0.8));
    knob(it, (0.2, 0.78), -0.292, 0.03, STEEL);
    label(
        it,
        (-0.05, 0.78),
        -0.2925,
        (0.14, 0.05),
        [0.03, 0.2, 0.12, 1.0],
    );
    it.turned(
        (at(0.0, 0.42, -0.288), -Vec3::Z),
        &[(0.0, 0.21), (0.02, 0.2), (0.02, 0.15), (0.006, 0.145)],
        24,
        STEEL,
    );
    it.turned(
        (at(0.0, 0.42, -0.288), -Vec3::Z),
        &[(0.0, 0.144), (0.012, 0.13), (0.018, 0.08)],
        20,
        DARK,
    );
    pull(it, (0.17, 0.36), (0.17, 0.48), -0.3, STEEL);
    label(it, (-0.2, 0.09), -0.2905, (0.14, 0.08), shade(color, 0.7));
    // What has been folded lies on it.
    for number in 0..4_u8 {
        let y = 0.875 + 0.05 * f32::from(number);
        it.bevelled(
            at(-0.08, y, 0.0),
            at(0.34, 0.046, 0.28),
            0.018,
            gay(number * 2 + 1),
        );
    }
}

/// An ironing board with an iron and a shirt.
pub(crate) fn ironing_board(it: &mut Solid, color: Color) {
    let outline: Vec<(f32, f32)> = vec![
        (-0.62, -0.17),
        (0.35, -0.17),
        (0.56, -0.1),
        (0.65, 0.0),
        (0.56, 0.1),
        (0.35, 0.17),
        (-0.62, 0.17),
    ];
    turned(it, at(0.0, 0.88, 0.0), (Vec3::X, -1.571), |it| {
        it.plate(Vec3::ZERO, &outline, 0.03, (color, shade(color, 0.7)));
    });
    for z in [-0.12, 0.12] {
        it.bar(at(-0.42, 0.012, z), at(0.36, 0.865, z), 0.012, 6, STEEL);
        it.bar(at(0.42, 0.012, z), at(-0.36, 0.865, z), 0.012, 6, STEEL);
    }
    for x in [-0.42, 0.42] {
        it.bar(at(x, 0.014, -0.17), at(x, 0.014, 0.17), 0.013, 6, STEEL);
    }
    // The iron stands on its heel.
    turned(it, at(-0.5, 0.9, 0.0), (Vec3::Z, 0.18), |it| {
        it.bevelled(at(-0.02, 0.12, 0.0), at(0.02, 0.23, 0.1), 0.006, STEEL);
        it.bevelled(
            at(0.025, 0.1, 0.0),
            at(0.07, 0.18, 0.09),
            0.02,
            [0.05, 0.2, 0.4, 1.0],
        );
        it.pipe(
            &[
                at(0.05, 0.03, 0.0),
                at(0.11, 0.05, 0.0),
                at(0.11, 0.17, 0.0),
                at(0.05, 0.19, 0.0),
            ],
            0.013,
            7,
            WHITE,
        );
    });
    it.bevelled(at(0.08, 0.904, 0.0), at(0.5, 0.018, 0.34), 0.006, WHITE);
    it.bevelled(at(0.08, 0.8, -0.178), at(0.5, 0.2, 0.012), 0.004, WHITE);
}

/// A vacuum cleaner that stands upright.
pub(crate) fn vacuum_cleaner(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.06, -0.12), at(0.3, 0.1, 0.24), 0.02, color);
    it.block(at(0.0, 0.04, -0.242), at(0.26, 0.03, 0.008), DARK);
    for x in [-0.12, 0.12] {
        wheel(it, at(x, 0.06, 0.05), (0.06, 0.03), color);
    }
    turned(it, at(0.0, 0.1, -0.02), (Vec3::X, 0.16), |it| {
        it.bevelled(
            at(0.0, 0.12, 0.0),
            at(0.2, 0.24, 0.16),
            0.03,
            shade(color, 0.7),
        );
        lathe(
            it,
            &[(0.2, 0.075), (0.24, 0.085), (0.5, 0.085), (0.52, 0.06)],
            18,
            PANE,
        );
        lathe(
            it,
            &[(0.22, 0.05), (0.42, 0.04)],
            12,
            [0.2, 0.17, 0.14, 1.0],
        );
        lathe(it, &[(0.5, 0.088), (0.58, 0.07), (0.62, 0.03)], 18, color);
        it.bar(at(0.0, 0.55, 0.01), at(0.0, 0.98, 0.0), 0.014, 8, STEEL);
        it.hoop(
            &round(at(0.0, 1.03, 0.0), Vec3::X, (0.04, 0.06), 12),
            0.013,
            6,
            color,
        );
        let hose: Vec<Vec3> = (0..9_u8)
            .map(|step| {
                let share = f32::from(step) / 8.0;
                at(
                    0.11,
                    0.1 + 0.7 * share,
                    0.06 + 0.1 * (share * std::f32::consts::PI).sin(),
                )
            })
            .collect();
        it.pipe(&hose, 0.017, 7, RUBBER);
    });
}

/// A fan on a stand.
pub(crate) fn electric_fan(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.2), (0.02, 0.2), (0.045, 0.05), (0.06, 0.03)],
        20,
        color,
    );
    lathe(
        it,
        &[(0.05, 0.02), (0.7, 0.02), (0.72, 0.014), (1.0, 0.014)],
        10,
        STEEL,
    );
    it.turned(
        (at(0.0, 1.04, 0.13), -Vec3::Z),
        &[(0.0, 0.04), (0.03, 0.06), (0.13, 0.05)],
        14,
        color,
    );
    let hub = at(0.0, 1.04, -0.02);
    for (sin, cos, _) in turns(4) {
        let tip = hub + at(sin * 0.17, cos * 0.17, 0.01);
        let aside = at(cos * 0.055, -sin * 0.055, 0.03);
        for ring in [
            [hub, tip - aside, tip + aside],
            [hub, tip + aside, tip - aside],
        ] {
            it.face(&ring, shade(color, 1.5));
        }
    }
    knob(it, (0.0, 1.04), -0.01, 0.035, shade(color, 1.5));
    for (z, radius) in [(0.02, 0.19), (-0.03, 0.215), (-0.08, 0.17)] {
        it.hoop(
            &round(at(0.0, 1.04, z), Vec3::Z, (radius, radius), 20),
            0.005,
            4,
            STEEL,
        );
    }
    for (sin, cos, _) in turns(16) {
        it.pipe(
            &[
                at(sin * 0.03, 1.04 + cos * 0.03, -0.092),
                at(sin * 0.17, 1.04 + cos * 0.17, -0.08),
                at(sin * 0.215, 1.04 + cos * 0.215, -0.03),
                at(sin * 0.19, 1.04 + cos * 0.19, 0.02),
            ],
            0.002,
            3,
            STEEL,
        );
    }
    knob(it, (0.0, 1.04), -0.09, 0.03, color);
    it.bevelled(at(0.0, 0.71, -0.02), at(0.07, 0.12, 0.05), 0.01, color);
}

/// An iron stove that burns wood, with its pipe and a basket of logs.
pub(crate) fn wood_stove(it: &mut Solid, color: Color) {
    let iron = shade(color, 0.35);
    legs(it, (0.2, 0.15), (0.0, 0.16), 0.02, IRON);
    it.bevelled(at(0.0, 0.42, 0.0), at(0.52, 0.52, 0.4), 0.02, iron);
    it.bevelled(at(0.0, 0.7, 0.0), at(0.58, 0.04, 0.46), 0.01, IRON);
    it.bevelled(at(0.0, 0.43, -0.206), at(0.4, 0.36, 0.02), 0.008, IRON);
    label(it, (0.0, 0.44), -0.217, (0.3, 0.24), DARK);
    for (x, high, tone) in [
        (-0.07, 0.15, FIRE[0]),
        (0.0, 0.2, FIRE[1]),
        (0.07, 0.13, FIRE[2]),
    ] {
        let ring = [
            at(x - 0.045, 0.34, -0.2205),
            at(x + 0.045, 0.34, -0.2205),
            at(x + 0.01, 0.34 + high, -0.2205),
        ];
        it.face_from(at(0.0, 0.4, 0.0), &ring, tone);
    }
    it.bar(
        at(-0.12, 0.345, -0.224),
        at(0.12, 0.35, -0.224),
        0.012,
        6,
        WALNUT,
    );
    pull(it, (0.175, 0.38), (0.175, 0.5), -0.215, BRASS);
    lathe_at(
        it,
        at(0.0, 0.71, 0.08),
        &[(0.0, 0.085), (0.03, 0.075), (0.032, 0.07), (1.3, 0.07)],
        IRON,
    );
    lathe_at(it, at(0.0, 1.5, 0.08), &[(0.0, 0.076), (0.04, 0.076)], IRON);
    upright(
        it,
        at(-0.16, 0.72, -0.06),
        &[(0.0, 0.07), (0.05, 0.085), (0.1, 0.07), (0.115, 0.03)],
        14,
        color,
    );
    it.pipe(
        &[at(-0.1, 0.79, -0.06), at(-0.05, 0.84, -0.06)],
        0.012,
        6,
        color,
    );
    it.hoop(
        &round(at(-0.16, 0.84, -0.06), Vec3::Z, (0.055, 0.05), 10),
        0.006,
        5,
        IRON,
    );
}

/// A sewing machine on its table of iron.
pub(crate) fn sewing_table(it: &mut Solid, color: Color) {
    for x in [-0.36, 0.36] {
        for z in [-0.17, 0.17] {
            it.pipe(
                &[at(x, 0.0, z * 1.2), at(x, 0.36, z * 0.4), at(x, 0.7, z)],
                0.013,
                6,
                IRON,
            );
        }
        it.hoop(
            &round(at(x, 0.36, 0.0), Vec3::X, (0.07, 0.07), 12),
            0.009,
            5,
            IRON,
        );
    }
    it.bevelled(at(0.0, 0.14, 0.0), at(0.3, 0.02, 0.22), 0.005, IRON);
    it.bar(at(-0.36, 0.13, 0.0), at(0.36, 0.13, 0.0), 0.01, 6, IRON);
    it.hoop(
        &round(at(0.25, 0.3, 0.05), Vec3::X, (0.14, 0.14), 18),
        0.01,
        5,
        IRON,
    );
    it.bevelled(at(0.0, 0.72, 0.0), at(0.9, 0.035, 0.42), 0.006, WOOD);
    it.bevelled(at(0.02, 0.76, 0.06), at(0.4, 0.045, 0.17), 0.008, color);
    it.bevelled(at(0.17, 0.87, 0.06), at(0.09, 0.2, 0.09), 0.02, color);
    it.bevelled(at(0.02, 0.97, 0.06), at(0.38, 0.075, 0.08), 0.02, color);
    it.bevelled(at(-0.13, 0.9, 0.06), at(0.07, 0.14, 0.08), 0.015, color);
    it.bar(
        at(-0.13, 0.78, 0.06),
        at(-0.13, 0.86, 0.06),
        0.004,
        5,
        STEEL,
    );
    it.turned(
        (at(0.21, 0.93, 0.06), Vec3::X),
        &[(0.0, 0.05), (0.02, 0.055), (0.03, 0.04)],
        16,
        STEEL,
    );
    label(it, (0.02, 0.97), 0.0195, (0.18, 0.03), BRASS);
    for (x, tone) in [(-0.04, RED), (0.07, [0.8, 0.52, 0.03, 1.0])] {
        upright(
            it,
            at(x, 1.005, 0.06),
            &[(0.0, 0.018), (0.045, 0.014)],
            10,
            tone,
        );
    }
    patch(it, (-0.2, -0.05), 0.7395, (0.3, 0.2), [0.3, 0.1, 0.14, 1.0]);
    it.bevelled(at(-0.25, 0.64, -0.16), at(0.24, 0.12, 0.08), 0.006, WALNUT);
    knob(it, (-0.25, 0.64), -0.2, 0.012, BRASS);
}
