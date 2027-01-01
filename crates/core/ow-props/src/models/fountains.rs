//! Fountains and memorials.

use super::bits::{
    BASIN, BRASS, CONCRETE, CREAM, DARK, LEAF, RED, SPRAY, YELLOW, corners, cube, drum, each, fan,
    gay, jet, label, orb, oval, settle, slab, stone_as, thick_leaf, turned, turns, upright,
};
use super::{IRON, WHITE, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::{PI, TAU};

/// A fountain with a dolphin.
pub(crate) fn dolphin_fountain(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 1.5),
            (0.4, 1.5),
            (0.46, 1.58),
            (0.52, 1.58),
            (0.52, 1.38),
            (0.25, 1.36),
        ],
        22,
        color,
    );
    drum(it, at(0.0, 0.25, 0.0), (1.37, 0.17), BASIN);
    stone_as(
        it,
        at(0.0, 0.5, 0.0),
        at(0.8, 0.6, 0.8),
        (5, 10, 0.16),
        shade(color, 0.7),
    );
    let tone = [0.14, 0.27, 0.3, 1.0];
    let spots = [
        (0.3_f32, 0.72_f32, 0.05_f32),
        (0.28, 0.98, 0.1),
        (0.12, 1.24, 0.16),
        (-0.1, 1.42, 0.18),
        (-0.32, 1.48, 0.14),
        (-0.46, 1.44, 0.08),
    ];
    for pair in spots.windows(2) {
        let [(z, y, wide), (to_z, to_y, to_wide)] = *pair else {
            continue;
        };
        let (a, b) = (at(0.0, y, z), at(0.0, to_y, to_z));
        it.turned(
            (a, b - a),
            &[(0.0, wide), ((b - a).length(), to_wide)],
            12,
            tone,
        );
        orb(it, b, cube(to_wide * 2.0), 10, tone);
    }
    it.turned(
        (at(0.0, 1.42, -0.48), at(0.0, -0.1, -1.0)),
        &[(0.0, 0.05), (0.14, 0.025)],
        8,
        tone,
    );
    for side in [-1.0_f32, 1.0] {
        thick_leaf(
            it,
            at(0.0, 0.75, 0.3),
            at(side * 0.28, 0.62, 0.45),
            0.14,
            tone,
        );
        thick_leaf(
            it,
            at(side * 0.13, 1.28, -0.1),
            at(side * 0.32, 1.05, 0.0),
            0.12,
            tone,
        );
    }
    jet(it, at(0.0, 1.43, -0.62), at(0.0, 0.42, -1.2), 0.3, 0.02);
    for (sin, cos, _) in turns(8) {
        jet(
            it,
            at(sin * 1.3, 0.5, cos * 1.3),
            at(sin * 0.5, 0.42, cos * 0.5),
            0.45,
            0.012,
        );
    }
    settle(it);
}

/// Jets of water out of the ground.
pub(crate) fn ground_jets(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.04, 0.0), at(3.0, 0.08, 3.0), color);
    for (x, z, number) in each(3, 3) {
        let (x, z) = (x * 0.95, z * 0.95);
        fan(it, at(x, 0.083, z), &oval(0.13, 0.13), 0.01, IRON);
        let high = [0.7, 1.0, 0.7, 1.0, 1.7, 1.0, 0.7, 1.0, 0.7][usize::from(number)];
        it.turned(
            (at(x, 0.08, z), Vec3::Y),
            &[
                (0.0, 0.02),
                (high * 0.8, 0.035),
                (high, 0.06),
                (high + 0.05, 0.02),
            ],
            8,
            SPRAY,
        );
        for (sin, cos, _) in turns(5) {
            orb(
                it,
                at(x + sin * 0.1, high * 0.85, z + cos * 0.1),
                at(0.04, 0.09, 0.04),
                5,
                SPRAY,
            );
        }
    }
    settle(it);
}

/// A fountain with a lion's head.
pub(crate) fn wall_fountain(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.95, 0.28), at(1.5, 1.9, 0.2), color);
    for side in [-1.0_f32, 1.0] {
        upright(
            it,
            at(side * 0.72, 0.0, 0.2),
            &[(0.0, 0.14), (0.12, 0.1), (1.7, 0.09), (1.82, 0.14)],
            12,
            shade(color, 1.1),
        );
    }
    slab(
        it,
        at(0.0, 1.95, 0.24),
        at(1.8, 0.14, 0.38),
        shade(color, 1.1),
    );
    it.turned(
        (at(0.0, 2.0, 0.24), Vec3::Y),
        &[(0.0, 0.3), (0.2, 0.2), (0.26, 0.05)],
        14,
        color,
    );
    for (sin, cos, _) in turns(12) {
        orb(
            it,
            at(sin * 0.19, 1.4 - cos * 0.19, 0.15),
            at(0.14, 0.14, 0.12),
            6,
            BRASS,
        );
    }
    orb(it, at(0.0, 1.4, 0.1), at(0.32, 0.34, 0.24), 12, BRASS);
    orb(it, at(0.0, 1.34, 0.0), at(0.18, 0.14, 0.16), 9, BRASS);
    for side in [-1.0_f32, 1.0] {
        orb(it, at(side * 0.07, 1.45, 0.0), cube(0.035), 6, DARK);
    }
    jet(it, at(0.0, 1.31, -0.06), at(0.0, 0.5, -0.2), 0.04, 0.022);
    it.turned(
        (at(0.0, 0.0, 0.0), Vec3::Y),
        &[
            (0.0, 0.3),
            (0.12, 0.2),
            (0.3, 0.22),
            (0.5, 0.55),
            (0.58, 0.58),
            (0.58, 0.5),
            (0.46, 0.45),
        ],
        18,
        color,
    );
    drum(it, at(0.0, 0.46, 0.0), (0.48, 0.06), BASIN);
    settle(it);
}

/// A ball of stone that water turns.
pub(crate) fn ball_fountain(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 1.0),
            (0.3, 1.0),
            (0.34, 0.95),
            (0.34, 0.85),
            (0.2, 0.83),
        ],
        20,
        CONCRETE,
    );
    drum(it, at(0.0, 0.15, 0.0), (0.84, 0.1), BASIN);
    upright(
        it,
        at(0.0, 0.1, 0.0),
        &[(0.0, 0.45), (0.4, 0.42), (0.55, 0.48), (0.55, 0.3)],
        18,
        shade(CONCRETE, 0.8),
    );
    it.ball(at(0.0, 1.0, 0.0), cube(1.0), 20, &|way| {
        shade(
            color,
            if (way.x * 7.0 + way.y * 5.0).sin() > 0.8 {
                2.6
            } else {
                1.0
            },
        )
    });
    for (sin, cos, _) in turns(10) {
        it.pipe(
            &[
                at(sin * 0.44, 0.66, cos * 0.44),
                at(sin * 0.5, 0.56, cos * 0.5),
                at(sin * 0.52, 0.25, cos * 0.52),
            ],
            0.014,
            5,
            SPRAY,
        );
    }
    settle(it);
}

/// A wall with names cut in it.
pub(crate) fn memorial_wall(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.08, 0.0), at(3.2, 0.16, 1.0), CONCRETE);
    for (x, turn) in [(-1.02, 0.14), (0.0, 0.0), (1.02, -0.14)] {
        turned(
            it,
            at(x, 1.1, 0.1 - if turn == 0.0 { 0.0 } else { 0.07 }),
            (Vec3::Y, turn),
            |it| {
                slab(it, Vec3::ZERO, at(0.98, 1.9, 0.16), color);
                for (column, row, number) in each(2, 11) {
                    label(
                        it,
                        (column * 0.42, row * 0.14),
                        -0.082,
                        (0.24 + 0.03 * f32::from(number % 4), 0.035),
                        shade(CONCRETE, 0.9),
                    );
                }
            },
        );
    }
    for (x, tone) in [(-0.5, RED), (0.1, WHITE), (0.6, YELLOW)] {
        it.turned(
            (at(x, 0.18, -0.35), at(0.3, 0.12, 0.2)),
            &[(0.0, 0.02), (0.22, 0.05)],
            7,
            LEAF,
        );
        for (sin, cos, _) in turns(5) {
            orb(
                it,
                at(x + 0.24 + sin * 0.05, 0.28 + cos * 0.05, -0.2),
                cube(0.08),
                6,
                tone,
            );
        }
    }
    settle(it);
}

/// A round gate of stone.
pub(crate) fn moon_gate(it: &mut Solid, color: Color) {
    let path: Vec<Vec3> = round(at(0.0, 1.35, 0.0), Vec3::Z, (1.2, 1.2), 28);
    for off in [-0.16, 0.16] {
        let path: Vec<Vec3> = path.iter().map(|place| *place + Vec3::Z * off).collect();
        it.hoop(&path, 0.17, 8, color);
    }
    for (sin, cos, number) in turns(14) {
        turned(
            it,
            at(sin * 1.2, 1.35 - cos * 1.2, 0.0),
            (Vec3::Z, PI + (sin).atan2(cos)),
            |it| {
                slab(
                    it,
                    Vec3::ZERO,
                    at(0.5, 0.42, 0.56),
                    shade(color, 0.85 + 0.08 * f32::from(number % 4)),
                )
            },
        );
    }
    for side in [-1.0_f32, 1.0] {
        slab(
            it,
            at(side * 1.15, 0.25, 0.0),
            at(0.8, 0.5, 0.7),
            shade(color, 0.8),
        );
    }
    settle(it);
}

/// A lantern of stone.
pub(crate) fn stone_lantern(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.3),
            (0.1, 0.3),
            (0.16, 0.14),
            (0.75, 0.11),
            (0.82, 0.24),
            (0.92, 0.26),
        ],
        6,
        color,
    );
    for (x, z) in corners(0.15, 0.15) {
        slab(it, at(x, 1.08, z), at(0.08, 0.34, 0.08), color);
    }
    slab(it, at(0.0, 1.08, 0.0), at(0.24, 0.3, 0.24), GLOW);
    upright(
        it,
        at(0.0, 1.24, 0.0),
        &[(0.0, 0.4), (0.06, 0.42), (0.16, 0.24), (0.28, 0.1)],
        6,
        shade(color, 0.85),
    );
    upright(
        it,
        at(0.0, 1.5, 0.0),
        &[(0.0, 0.05), (0.08, 0.1), (0.2, 0.02)],
        9,
        color,
    );
    settle(it);
}

/// A winding bench in mosaic.
pub(crate) fn mosaic_bench(it: &mut Solid, color: Color) {
    for step in 0..14_u8 {
        let spot = |share: f32| at((share - 0.5) * 3.2, 0.0, (share * TAU * 1.1).sin() * 0.38);
        let (a, b) = (
            spot(f32::from(step) / 14.0),
            spot(f32::from(step + 1) / 14.0),
        );
        let (middle, way) = ((a + b) * 0.5, b - a);
        turned(it, middle, (Vec3::Y, (-way.z).atan2(way.x)), |it| {
            let long = way.length() + 0.05;
            slab(it, at(0.0, 0.2, 0.0), at(long, 0.4, 0.42), CREAM);
            slab(it, at(0.0, 0.42, 0.0), at(long, 0.06, 0.48), gay(step));
            slab(
                it,
                at(0.0, 0.64, 0.22),
                at(long, 0.44, 0.1),
                if step % 2 == 0 { color } else { YELLOW },
            );
            slab(it, at(0.0, 0.2, -0.213), at(0.12, 0.2, 0.01), gay(step + 2));
        });
    }
    settle(it);
}
