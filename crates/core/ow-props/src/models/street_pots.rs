//! Plants in pots for streets and squares.

use super::bits::{
    BLUE, COCOA, EARTH, GREEN, LEAF, ORANGE, SAND, corners, cube, drum, each, orb, rod, settle,
    slab, stone_as, thick_leaf, turned, turns, upright,
};
use super::{WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A palm in a large pot.
pub(crate) fn potted_palm(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.3),
            (0.5, 0.42),
            (0.6, 0.45),
            (0.6, 0.39),
            (0.54, 0.38),
        ],
        16,
        color,
    );
    drum(it, at(0.0, 0.5, 0.0), (0.38, 0.05), EARTH);
    upright(
        it,
        at(0.0, 0.52, 0.0),
        &[
            (0.0, 0.11),
            (0.4, 0.075),
            (0.9, 0.065),
            (1.2, 0.08),
            (1.25, 0.03),
        ],
        9,
        COCOA,
    );
    for (sin, cos, number) in turns(11) {
        let out = at(sin, 0.0, cos);
        let rise = if number % 2 == 0 { 0.45 } else { 0.15 };
        let root = at(0.0, 1.72, 0.0);
        let bend = root + out * 0.5 + Vec3::Y * rise;
        let tip = root + out * 1.0 + Vec3::Y * (rise - 0.5);
        thick_leaf(it, root, bend, 0.16, LEAF);
        thick_leaf(
            it,
            bend - out * 0.16 - Vec3::Y * 0.04,
            tip,
            0.2,
            if number % 3 == 0 { GREEN } else { LEAF },
        );
    }
    settle(it);
}

/// An olive tree in a pot.
pub(crate) fn potted_olive(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.26),
            (0.15, 0.36),
            (0.45, 0.4),
            (0.52, 0.43),
            (0.56, 0.43),
            (0.56, 0.37),
            (0.5, 0.36),
        ],
        16,
        color,
    );
    drum(it, at(0.0, 0.47, 0.0), (0.37, 0.05), EARTH);
    it.pipe(
        &[
            at(0.0, 0.5, 0.0),
            at(0.05, 0.85, 0.02),
            at(-0.03, 1.2, 0.0),
            at(0.0, 1.55, 0.0),
        ],
        0.055,
        8,
        [0.3, 0.25, 0.19, 1.0],
    );
    rod(
        it,
        at(-0.02, 1.15, 0.0),
        at(-0.3, 1.55, 0.05),
        0.03,
        [0.3, 0.25, 0.19, 1.0],
    );
    rod(
        it,
        at(-0.02, 1.2, 0.0),
        at(0.28, 1.5, -0.08),
        0.03,
        [0.3, 0.25, 0.19, 1.0],
    );
    for (x, y, z, size, seed) in [
        (0.0, 1.85, 0.0, 0.75, 1_u8),
        (-0.36, 1.68, 0.06, 0.55, 2),
        (0.34, 1.66, -0.08, 0.58, 3),
        (0.05, 1.68, 0.32, 0.5, 4),
        (-0.05, 1.7, -0.32, 0.5, 5),
    ] {
        stone_as(
            it,
            at(x, y, z),
            at(size, size * 0.8, size),
            (seed, 9, 0.2),
            if seed % 2 == 0 {
                [0.22, 0.28, 0.16, 1.0]
            } else {
                [0.17, 0.23, 0.12, 1.0]
            },
        );
    }
    settle(it);
}

/// An orange tree in a white tub.
pub(crate) fn potted_orange_tree(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.27, 0.0), at(0.62, 0.54, 0.62), 0.03, color);
    slab(it, at(0.0, 0.545, 0.0), at(0.52, 0.02, 0.52), EARTH);
    upright(
        it,
        at(0.0, 0.54, 0.0),
        &[(0.0, 0.05), (0.7, 0.035)],
        8,
        COCOA,
    );
    stone_as(
        it,
        at(0.0, 1.55, 0.0),
        at(0.95, 0.9, 0.95),
        (3, 11, 0.1),
        LEAF,
    );
    for (turn, high, number) in [
        (0.2_f32, 1.4_f32, 0_u8),
        (1.2, 1.7, 1),
        (2.3, 1.45, 2),
        (3.3, 1.65, 3),
        (4.1, 1.35, 4),
        (5.2, 1.7, 5),
        (5.8, 1.35, 6),
        (2.9, 1.3, 7),
    ] {
        let out = if number % 2 == 0 { 0.44 } else { 0.42 };
        orb(
            it,
            at(turn.sin() * out, high, -turn.cos() * out),
            cube(0.11),
            7,
            ORANGE,
        );
    }
    settle(it);
}

/// A clipped box tree in a pot.
pub(crate) fn clipped_box_pot(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.25, 0.0), at(0.46, 0.5, 0.46), 0.02, color);
    slab(it, at(0.0, 0.505, 0.0), at(0.38, 0.02, 0.38), EARTH);
    rod(it, at(0.0, 0.5, 0.0), at(0.0, 1.5, 0.0), 0.022, COCOA);
    orb(it, at(0.0, 0.76, 0.0), cube(0.54), 13, LEAF);
    orb(it, at(0.0, 1.2, 0.0), cube(0.42), 12, LEAF);
    orb(it, at(0.0, 1.55, 0.0), cube(0.3), 11, LEAF);
    settle(it);
}

/// Bougainvillea in a pot.
pub(crate) fn bougainvillea_pot(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.22),
            (0.42, 0.33),
            (0.5, 0.36),
            (0.5, 0.3),
            (0.45, 0.29),
        ],
        14,
        color,
    );
    drum(it, at(0.0, 0.42, 0.0), (0.3, 0.04), EARTH);
    for x in [-0.22, 0.0, 0.22] {
        rod(
            it,
            at(x * 0.6, 0.45, 0.05),
            at(x * 1.6, 1.75, 0.08),
            0.01,
            WOOD,
        );
    }
    for (x, y, z, size, seed) in [
        (0.0, 0.75, 0.0, 0.5, 1_u8),
        (-0.2, 1.1, 0.02, 0.46, 2),
        (0.22, 1.2, 0.05, 0.5, 3),
        (-0.1, 1.5, 0.05, 0.46, 4),
        (0.25, 1.62, 0.05, 0.34, 5),
        (-0.34, 1.68, 0.06, 0.26, 6),
        (0.34, 0.66, -0.05, 0.28, 7),
    ] {
        stone_as(
            it,
            at(x, y, z),
            at(size, size * 0.8, size * 0.8),
            (seed, 8, 0.2),
            if seed % 3 == 1 {
                LEAF
            } else {
                [0.55, 0.03, 0.22, 1.0]
            },
        );
    }
    settle(it);
}

/// Birds of paradise in a pot.
pub(crate) fn paradise_flower_pot(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.2),
            (0.3, 0.34),
            (0.42, 0.33),
            (0.48, 0.36),
            (0.48, 0.3),
            (0.43, 0.29),
        ],
        16,
        color,
    );
    drum(it, at(0.0, 0.4, 0.0), (0.3, 0.04), EARTH);
    for (sin, cos, number) in turns(9) {
        let lean = if number % 2 == 0 { 0.3 } else { 0.5 };
        let out = at(sin, 0.0, cos);
        let mid = at(0.0, 0.85, 0.0) + out * lean * 0.5;
        rod(it, at(sin * 0.08, 0.43, cos * 0.08), mid, 0.011, GREEN);
        thick_leaf(it, mid, mid + out * lean * 0.8 + Vec3::Y * 0.5, 0.17, LEAF);
    }
    for (x, z, turn) in [
        (-0.2_f32, -0.12_f32, 0.5_f32),
        (0.2, -0.05, -0.4),
        (0.02, 0.2, 2.6),
    ] {
        let head = at(x * 1.5, 1.3, z * 1.5);
        rod(it, at(x * 0.3, 0.43, z * 0.3), head, 0.012, GREEN);
        turned(it, head, (Vec3::Y, turn), |it| {
            it.turned(
                (Vec3::ZERO, at(0.0, 0.12, -1.0)),
                &[(0.0, 0.025), (0.1, 0.022), (0.24, 0.004)],
                7,
                [0.3, 0.12, 0.12, 1.0],
            );
            for (step, tone) in [ORANGE, ORANGE, BLUE, ORANGE].into_iter().enumerate() {
                let rise = 0.1 + step as f32 * 0.035;
                thick_leaf(
                    it,
                    at(0.0, 0.01, 0.0),
                    at(0.0, rise, -0.15 + step as f32 * 0.05),
                    0.04,
                    tone,
                );
            }
        });
    }
    settle(it);
}

/// A trough of agaves.
pub(crate) fn agave_trough(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.25, 0.0), at(1.6, 0.5, 0.5), 0.02, color);
    slab(it, at(0.0, 0.505, 0.0), at(1.5, 0.02, 0.4), SAND);
    for (x, _, number) in each(3, 1) {
        for (sin, cos, leaf) in turns(13) {
            let root = at(x * 0.5, 0.51, 0.0);
            let (out, up) = if leaf % 2 == 0 {
                (0.25, 0.3)
            } else {
                (0.12, 0.42)
            };
            it.turned(
                (root, at(sin * out, up, cos * out)),
                &[
                    (0.0, 0.03),
                    (0.14, 0.036),
                    (if number == 1 { 0.5 } else { 0.4 }, 0.003),
                ],
                5,
                if leaf % 2 == 0 {
                    [0.16, 0.28, 0.22, 1.0]
                } else {
                    [0.2, 0.34, 0.27, 1.0]
                },
            );
        }
    }
    settle(it);
}

/// A bowl of succulents.
pub(crate) fn succulent_bowl(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.18),
            (0.06, 0.2),
            (0.08, 0.16),
            (0.24, 0.42),
            (0.28, 0.44),
            (0.28, 0.39),
            (0.24, 0.38),
        ],
        18,
        color,
    );
    drum(it, at(0.0, 0.2, 0.0), (0.38, 0.05), SAND);
    for (x, z, size, tone) in [
        (0.0, -0.04, 0.17, [0.3, 0.42, 0.34, 1.0]),
        (-0.22, -0.12, 0.12, [0.45, 0.2, 0.25, 1.0]),
        (0.22, -0.12, 0.13, GREEN),
        (0.16, 0.2, 0.14, [0.45, 0.2, 0.25, 1.0]),
        (-0.18, 0.16, 0.13, [0.34, 0.42, 0.2, 1.0]),
    ] {
        for (sin, cos, number) in turns(9) {
            let (out, up) = [(1.0, 0.25), (0.65, 0.5), (0.3, 0.75)][usize::from(number % 3)];
            let root = at(x, 0.245, z);
            orb(
                it,
                root + at(sin * out, up, cos * out) * (size * 0.55),
                at(size * 0.55, size * 0.42, size * 0.55),
                6,
                tone,
            );
        }
    }
    settle(it);
}

/// A box of lavender.
pub(crate) fn lavender_box(it: &mut Solid, color: Color) {
    for y in [0.1, 0.28] {
        slab(it, at(0.0, y, 0.0), at(1.1, 0.16, 0.42), color);
    }
    for (x, z) in corners(0.53, 0.2) {
        slab(it, at(x, 0.2, z), at(0.06, 0.4, 0.06), shade(color, 0.7));
    }
    slab(it, at(0.0, 0.37, 0.0), at(1.0, 0.02, 0.34), EARTH);
    for (x, z, number) in each(6, 2) {
        let root = at(x * 0.165, 0.37, z * 0.15);
        orb(
            it,
            root + Vec3::Y * 0.1,
            at(0.18, 0.22, 0.18),
            6,
            [0.24, 0.3, 0.2, 1.0],
        );
        for (sin, cos, _) in turns(3) {
            let top = root + at(sin * 0.1, 0.36 + 0.03 * f32::from(number % 3), cos * 0.1);
            rod(it, root, top, 0.005, GREEN);
            it.turned(
                (top, Vec3::Y),
                &[(0.0, 0.014), (0.05, 0.018), (0.12, 0.005)],
                5,
                [0.25, 0.13, 0.5, 1.0],
            );
        }
    }
    settle(it);
}
