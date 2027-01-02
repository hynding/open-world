//! Parts a house is put together from.

use super::bits::{
    CLAY, CONCRETE, LEAF, PANE, RED, each, fan, gable, leaf, rod, settle, slab, stone_as, turned,
    two_sided, upright,
};
use super::parts::{PINK, VIOLET, bars, dotted, frame, masonry};
use super::{IRON, STEEL, WHITE, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// A striped awning.
pub(crate) fn striped_awning(it: &mut Solid, color: Color) {
    for (x, _, number) in each(10, 1) {
        let tone = if number % 2 == 0 { color } else { WHITE };
        let (from, to) = ((x - 0.5) * 0.24, (x + 0.5) * 0.24);
        two_sided(
            it,
            &[
                at(from, 0.85, 0.0),
                at(to, 0.85, 0.0),
                at(to, 0.25, -1.1),
                at(from, 0.25, -1.1),
            ],
            tone,
        );
        two_sided(
            it,
            &[
                at(from, 0.25, -1.1),
                at(to, 0.25, -1.1),
                at(to, 0.04, -1.1),
                at((from + to) * 0.5, 0.0, -1.1),
                at(from, 0.04, -1.1),
            ],
            tone,
        );
    }
    for x in [-1.2_f32, 1.2] {
        two_sided(
            it,
            &[at(x, 0.85, 0.0), at(x, 0.25, -1.1), at(x, 0.25, 0.0)],
            color,
        );
        rod(it, at(x, 0.25, 0.0), at(x, 0.25, -1.1), 0.014, STEEL);
    }
    rod(it, at(-1.2, 0.25, -1.1), at(1.2, 0.25, -1.1), 0.016, STEEL);
    rod(it, at(-1.2, 0.85, 0.0), at(1.2, 0.85, 0.0), 0.02, STEEL);
    settle(it);
}

/// A box of flowers under a window.
pub(crate) fn window_box(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.16, 0.0), at(1.3, 0.22, 0.24), 0.015, color);
    slab(
        it,
        at(0.0, 0.275, 0.0),
        at(1.36, 0.03, 0.29),
        shade(color, 1.3),
    );
    for x in [-0.45, 0.45] {
        slab(it, at(x, 0.03, 0.05), at(0.04, 0.08, 0.14), IRON);
    }
    for (x, _, number) in each(8, 1) {
        let foot = at(x * 0.155, 0.3, 0.01);
        stone_as(
            it,
            foot + at(0.0, 0.05, 0.0),
            at(0.2, 0.18, 0.22),
            (number, 7, 0.25),
            LEAF,
        );
        dotted(
            it,
            foot + at(0.0, 0.07, 0.0),
            at(0.2, 0.2, 0.22),
            8,
            (0.055, [RED, WHITE, PINK, VIOLET][usize::from(number % 4)]),
        );
        leaf(
            it,
            foot + at(0.0, 0.0, -0.13),
            foot + at(0.03 * x, -0.26, -0.17),
            0.07,
            LEAF,
        );
    }
    settle(it);
}

/// A small iron balcony.
pub(crate) fn iron_balcony(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.3, 0.0), at(1.8, 0.12, 0.8), CONCRETE);
    for x in [-0.65, 0.65] {
        it.pipe(
            &[
                at(x, 0.24, -0.3),
                at(x, 0.12, -0.05),
                at(x, 0.06, 0.2),
                at(x, 0.0, 0.36),
            ],
            0.03,
            6,
            color,
        );
    }
    for up in [0.44, 1.28] {
        rod(it, at(-0.86, up, -0.37), at(0.86, up, -0.37), 0.018, color);
        for x in [-0.86, 0.86] {
            rod(it, at(x, up, -0.37), at(x, up, 0.38), 0.018, color);
        }
    }
    bars(it, at(0.0, 0.84, -0.37), (1.72, 0.88), 15, 0.009, color);
    for x in [-0.86, 0.86] {
        for (_, z, _) in each(1, 6) {
            rod(
                it,
                at(x, 0.4, z * 0.13),
                at(x, 1.28, z * 0.13),
                0.009,
                color,
            );
        }
    }
    for (x, _, _) in each(7, 1) {
        it.hoop(
            &round(at(x * 0.246, 1.14, -0.37), Vec3::Z, (0.08, 0.08), 10),
            0.007,
            4,
            color,
        );
    }
    settle(it);
}

/// A window with wooden shutters.
pub(crate) fn wooden_shutters(it: &mut Solid, color: Color) {
    frame(it, at(0.0, 0.8, 0.0), (1.0, 1.4), (0.08, 0.1), WHITE);
    it.block(at(0.0, 0.8, 0.02), at(0.86, 1.26, 0.02), PANE);
    slab(it, at(0.0, 0.8, 0.0), at(0.84, 0.04, 0.05), WHITE);
    slab(it, at(0.0, 0.8, 0.0), at(0.035, 1.24, 0.05), WHITE);
    slab(it, at(0.0, 0.06, -0.06), at(1.16, 0.07, 0.24), WHITE);
    for side in [-0.76_f32, 0.76] {
        frame(it, at(side, 0.8, -0.02), (0.48, 1.4), (0.06, 0.05), color);
        slab(it, at(side, 0.8, -0.02), at(0.38, 0.06, 0.05), color);
        for (_, y, _) in each(1, 20) {
            turned(it, at(side, 0.8 + y * 0.062, -0.02), (Vec3::X, 0.6), |it| {
                it.block(Vec3::ZERO, at(0.37, 0.05, 0.01), color)
            });
        }
    }
    settle(it);
}

/// A brick chimney.
pub(crate) fn brick_chimney(it: &mut Solid, color: Color) {
    masonry(it, Vec3::ZERO, (0.9, 1.7, 0.6), (4, 14), color);
    slab(
        it,
        at(0.0, 1.74, 0.0),
        at(1.02, 0.1, 0.72),
        shade(color, 0.8),
    );
    slab(it, at(0.0, 1.83, 0.0), at(1.1, 0.08, 0.8), CONCRETE);
    for x in [-0.25, 0.25] {
        upright(
            it,
            at(x, 1.87, 0.0),
            &[
                (0.0, 0.14),
                (0.05, 0.13),
                (0.34, 0.11),
                (0.38, 0.14),
                (0.42, 0.14),
                (0.42, 0.09),
                (0.2, 0.085),
            ],
            12,
            CLAY,
        );
    }
}

/// A window for a sloping roof.
pub(crate) fn dormer_window(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.6, 0.0), at(1.3, 1.2, 1.2), 0.01, color);
    gable(
        it,
        at(0.0, 1.18, 0.0),
        (1.64, 0.55, 1.5),
        [0.14, 0.13, 0.13, 1.0],
    );
    frame(it, at(0.0, 0.66, -0.62), (0.84, 0.96), (0.07, 0.05), WHITE);
    it.block(at(0.0, 0.66, -0.605), at(0.72, 0.84, 0.02), PANE);
    slab(it, at(0.0, 0.66, -0.62), at(0.7, 0.035, 0.03), WHITE);
    slab(it, at(0.0, 0.66, -0.62), at(0.035, 0.84, 0.03), WHITE);
    for (_, y, _) in each(1, 8) {
        for x in [-0.53, 0.53] {
            it.block(
                at(x, 0.6 + y * 0.15, -0.603),
                at(0.22, 0.012, 0.012),
                shade(color, 0.7),
            );
        }
    }
}

/// Brick steps with a rail.
pub(crate) fn front_steps(it: &mut Solid, color: Color) {
    for step in 0..3_u8 {
        let share = f32::from(step);
        let deep = 1.05 - share * 0.3;
        masonry(
            it,
            at(0.0, share * 0.17, 0.525 - deep * 0.5),
            (1.5, 0.17, deep),
            (6, 2),
            color,
        );
        slab(
            it,
            at(0.0, share * 0.17 + 0.17, 0.5 - deep * 0.5),
            at(1.56, 0.035, deep + 0.04),
            CONCRETE,
        );
    }
    for x in [-0.72, 0.72] {
        it.pipe(
            &[
                at(x, 0.16, -0.42),
                at(x, 0.98, -0.42),
                at(x, 1.06, -0.36),
                at(x, 1.38, 0.3),
                at(x, 1.38, 0.42),
                at(x, 0.5, 0.42),
            ],
            0.02,
            7,
            IRON,
        );
        for (z, low, high) in [(-0.15, 0.34, 1.16), (0.12, 0.5, 1.28)] {
            rod(it, at(x, low, z), at(x, high, z), 0.01, IRON);
        }
    }
}

/// A small roof on two columns.
pub(crate) fn porch_roof(it: &mut Solid, color: Color) {
    for x in [-1.05, 1.05] {
        slab(it, at(x, 0.1, -0.5), at(0.36, 0.2, 0.36), color);
        upright(
            it,
            at(x, 0.2, -0.5),
            &[
                (0.0, 0.15),
                (0.05, 0.13),
                (2.1, 0.105),
                (2.14, 0.14),
                (2.2, 0.16),
            ],
            16,
            color,
        );
        slab(it, at(x, 2.44, -0.5), at(0.36, 0.08, 0.36), color);
    }
    slab(it, at(0.0, 2.6, 0.0), at(2.7, 0.26, 1.5), color);
    let side = [(-1.5, 0.0), (1.5, 0.0), (0.0, 0.8)];
    it.plate(at(0.0, 2.73, 0.05), &side, 1.5, (shade(color, 0.9), color));
    for turn in [-1.0_f32, 1.0] {
        turned(
            it,
            at(turn * 0.78, 3.16, 0.0),
            (Vec3::Z, -turn * 0.49),
            |it| slab(it, Vec3::ZERO, at(1.8, 0.06, 1.7), [0.15, 0.13, 0.12, 1.0]),
        );
    }
    it.turned(
        (at(0.0, 2.98, -0.7), -Vec3::Z),
        &[(0.0, 0.2), (0.03, 0.17)],
        18,
        WHITE,
    );
    it.turned(
        (at(0.0, 2.38, -0.3), Vec3::Y),
        &[(0.0, 0.1), (0.1, 0.13)],
        12,
        GLOW,
    );
}

/// A bay window.
pub(crate) fn bay_window(it: &mut Solid, color: Color) {
    let plan = [(-1.1, 0.0), (-0.65, -0.55), (0.65, -0.55), (1.1, 0.0)];
    for (low, high, grow, tone) in [
        (0.0, 0.5, 1.0, color),
        (0.5, 0.58, 1.06, WHITE),
        (1.9, 2.05, 1.06, WHITE),
    ] {
        let ring: Vec<(f32, f32)> = plan.iter().map(|(x, z)| (x * grow, z * grow)).collect();
        fan(
            it,
            at(0.0, (low + high) * 0.5, 0.0),
            &ring,
            high - low,
            tone,
        );
    }
    for pair in plan.windows(2) {
        let &[a, b] = pair else { continue };
        let (a, b) = (at(a.0, 0.0, a.1), at(b.0, 0.0, b.1));
        let along = b - a;
        let turn = -along.z.atan2(along.x);
        turned(
            it,
            (a + b) * 0.5 + at(0.0, 1.24, 0.0),
            (Vec3::Y, turn),
            |it| {
                frame(it, Vec3::ZERO, (along.length(), 1.32), (0.08, 0.08), WHITE);
                it.block(Vec3::ZERO, at(along.length() - 0.12, 1.2, 0.02), PANE);
                slab(
                    it,
                    at(0.0, 0.25, 0.0),
                    at(along.length() - 0.1, 0.04, 0.05),
                    WHITE,
                );
                if along.length() > 1.0 {
                    slab(it, Vec3::ZERO, at(0.05, 1.2, 0.05), WHITE);
                }
            },
        );
    }
    let top = [at(-0.8, 2.45, 0.0), at(0.8, 2.45, 0.0)];
    let edge: Vec<Vec3> = plan
        .iter()
        .map(|(x, z)| at(x * 1.1, 2.05, z * 1.1))
        .collect();
    let slate = [0.15, 0.13, 0.12, 1.0];
    two_sided(it, &[edge[0], edge[1], top[0]], slate);
    two_sided(it, &[edge[1], edge[2], top[1], top[0]], shade(slate, 1.15));
    two_sided(it, &[edge[2], edge[3], top[1]], slate);
    settle(it);
}
