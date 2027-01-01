//! What stands on other sports grounds.

use super::bits::{
    BLUE, DARK, PANE, RED, YELLOW, cube, cushion, each, fan, orb, oval, rod, settle, slab, turned,
    turns, two_sided, upright,
};
use super::parts::{drum_out, frame, words};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::glow::AMBER;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A scoreboard for a ball field.
pub(crate) fn ball_scoreboard(it: &mut Solid, color: Color) {
    for x in [-1.1, 1.1] {
        slab(it, at(x, 1.5, 0.1), at(0.14, 3.0, 0.14), IRON);
    }
    it.bevelled(at(0.0, 3.0, 0.0), at(3.4, 1.7, 0.22), 0.03, color);
    frame(it, at(0.0, 3.0, -0.12), (3.4, 1.7), (0.06, 0.02), WHITE);
    for (x, word, score) in [(-1.05, "HOME", "4"), (1.05, "GUEST", "2")] {
        words(it, at(x, 3.55, -0.115), 0.22, word, WHITE);
        it.block(at(x, 3.05, -0.113), at(0.5, 0.6, 0.02), DARK);
        words(it, at(x, 3.05, -0.126), 0.46, score, AMBER);
    }
    words(it, at(0.0, 3.55, -0.115), 0.14, "INNING", WHITE);
    it.block(at(0.0, 3.1, -0.113), at(0.36, 0.44, 0.02), DARK);
    words(it, at(0.0, 3.1, -0.126), 0.32, "7", AMBER);
    for (x, word, lit) in [(-0.95, "BALL", 2_u8), (0.0, "STRIKE", 1), (0.95, "OUT", 1)] {
        words(it, at(x - 0.1, 2.42, -0.115), 0.13, word, WHITE);
        for lamp in 0..2_u8 {
            drum_out(
                it,
                at(x - 0.42, 2.35 + 0.14 * f32::from(lamp), -0.113),
                0.045,
                if lamp < lit { AMBER } else { DARK },
            );
        }
    }
}

/// A shelter with a bench for a team.
pub(crate) fn team_shelter(it: &mut Solid, color: Color) {
    for x in [-1.5, 1.5] {
        it.pipe(
            &[
                at(x, 0.0, -0.45),
                at(x, 0.0, 0.5),
                at(x, 1.7, 0.5),
                at(x, 2.0, 0.25),
                at(x, 2.1, -0.6),
            ],
            0.03,
            8,
            color,
        );
        two_sided(
            it,
            &[
                at(x, 0.1, 0.5),
                at(x, 1.7, 0.5),
                at(x, 2.0, 0.25),
                at(x, 2.05, -0.1),
                at(x, 0.1, -0.1),
            ],
            PANE,
        );
    }
    for (a, b) in [
        (at(0.0, 0.1, 0.5), at(0.0, 1.7, 0.5)),
        (at(0.0, 1.7, 0.5), at(0.0, 2.0, 0.25)),
        (at(0.0, 2.0, 0.25), at(0.0, 2.1, -0.6)),
    ] {
        let wide = Vec3::X * 1.5;
        two_sided(
            it,
            &[a - wide, a + wide, b + wide, b - wide],
            if b.y > 2.05 { color } else { PANE },
        );
        rod(it, b - wide, b + wide, 0.025, color);
    }
    for (x, _, _) in each(6, 1) {
        cushion(it, at(x * 0.48, 0.44, 0.15), at(0.42, 0.06, 0.38), color);
        cushion(it, at(x * 0.48, 0.68, 0.35), at(0.42, 0.34, 0.06), color);
    }
    slab(it, at(0.0, 0.36, 0.2), at(2.9, 0.06, 0.08), IRON);
    for x in [-1.2, 0.0, 1.2] {
        slab(it, at(x, 0.18, 0.25), at(0.06, 0.36, 0.3), IRON);
    }
    settle(it);
}

/// A flag in the hole of a golf green.
pub(crate) fn putting_flag(it: &mut Solid, color: Color) {
    fan(
        it,
        at(0.0, 0.03, 0.0),
        &oval(1.3, 1.1),
        0.06,
        [0.1, 0.34, 0.08, 1.0],
    );
    it.turned(
        (at(0.0, 0.062, 0.0), Vec3::Y),
        &[(0.0, 0.07), (0.004, 0.07)],
        14,
        DARK,
    );
    rod(it, at(0.0, 0.05, 0.0), at(0.0, 2.2, 0.0), 0.012, WHITE);
    for (low, tone) in [(0.5, RED), (1.1, RED)] {
        rod(
            it,
            at(0.0, low, 0.0),
            at(0.0, low + 0.25, 0.0),
            0.0135,
            tone,
        );
    }
    let edge = [
        at(0.0, 2.18, 0.0),
        at(0.18, 2.17, 0.04),
        at(0.34, 2.15, -0.02),
        at(0.5, 2.14, 0.03),
    ];
    for pair in edge.windows(2) {
        let &[a, b] = pair else { continue };
        two_sided(it, &[a, b, b - Vec3::Y * 0.33, a - Vec3::Y * 0.33], color);
    }
    orb(it, at(0.38, 0.083, -0.25), cube(0.045), 8, WHITE);
}

/// A washer for golf balls.
pub(crate) fn ball_washer(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 0.75, 0.0), 0.03, IRON);
    upright(it, Vec3::ZERO, &[(0.0, 0.15), (0.03, 0.15)], 14, IRON);
    upright(
        it,
        at(0.0, 0.72, 0.0),
        &[(0.0, 0.07), (0.04, 0.1), (0.32, 0.1), (0.38, 0.06)],
        16,
        color,
    );
    rod(it, at(0.0, 1.08, 0.0), at(0.0, 1.22, 0.0), 0.014, STEEL);
    orb(it, at(0.0, 1.24, 0.0), cube(0.08), 10, DARK);
    words(it, at(0.0, 0.92, -0.101), 0.07, "GOLF", WHITE);
    for side in [-1.0, 1.0] {
        rod(
            it,
            at(side * 0.09, 0.98, 0.0),
            at(side * 0.16, 0.98, 0.0),
            0.01,
            STEEL,
        );
    }
    two_sided(
        it,
        &[
            at(0.15, 0.99, -0.07),
            at(0.15, 0.99, 0.07),
            at(0.17, 0.62, 0.08),
            at(0.17, 0.62, -0.06),
        ],
        WHITE,
    );
    it.bevelled(at(-0.18, 0.86, 0.0), at(0.12, 0.3, 0.16), 0.02, DARK);
}

/// A target for archery with arrows.
pub(crate) fn archery_target(it: &mut Solid, color: Color) {
    for x in [-0.45, 0.45] {
        rod(it, at(x, 0.0, -0.15), at(x * 0.4, 1.65, 0.08), 0.03, WOOD);
    }
    rod(it, at(0.0, 0.0, 0.7), at(0.0, 1.6, 0.1), 0.03, WOOD);
    turned(it, at(0.0, 0.98, -0.1), (Vec3::X, 0.13), |it| {
        it.turned(
            (at(0.0, 0.0, 0.12), -Vec3::Z),
            &[(0.0, 0.58), (0.03, 0.62), (0.13, 0.62), (0.16, 0.58)],
            24,
            color,
        );
        for (number, (radius, tone)) in [
            (0.54, WHITE),
            (0.43, DARK),
            (0.32, BLUE),
            (0.21, RED),
            (0.1, YELLOW),
        ]
        .into_iter()
        .enumerate()
        {
            it.turned(
                (at(0.0, 0.0, -0.038), -Vec3::Z),
                &[(0.0, radius), (0.004 * (number as f32 + 1.0), radius)],
                24,
                tone,
            );
        }
        for (x, y, lean) in [(0.05, 0.03, 0.03), (-0.13, 0.08, -0.05), (0.1, -0.2, 0.04)] {
            let (from, tip) = (at(x, y, -0.03), at(x + lean, y + 0.03, -0.7));
            rod(it, from, tip, 0.005, WOOD);
            for (sin, cos, _) in turns(3) {
                two_sided(
                    it,
                    &[
                        tip,
                        tip + at(sin * 0.03, cos * 0.03, 0.02),
                        tip + at(sin * 0.03, cos * 0.03, 0.1),
                        tip + at(0.0, 0.0, 0.12),
                    ],
                    RED,
                );
            }
        }
    });
    settle(it);
}

/// Two hurdles on a track.
pub(crate) fn track_hurdle(it: &mut Solid, color: Color) {
    for (x, z) in [(-0.68, 0.0), (0.68, 0.0)] {
        for side in [-0.57, 0.57] {
            it.pipe(
                &[
                    at(x + side, 0.03, z - 0.5),
                    at(x + side, 0.03, z + 0.05),
                    at(x + side, 0.98, z + 0.05),
                ],
                0.02,
                7,
                color,
            );
            slab(it, at(x + side, 0.05, z - 0.3), at(0.06, 0.06, 0.16), IRON);
        }
        slab(it, at(x, 1.02, z + 0.03), at(1.2, 0.09, 0.025), WHITE);
        for (step, _, _) in each(3, 1) {
            slab(
                it,
                at(x + step * 0.4, 1.02, z + 0.03),
                at(0.18, 0.092, 0.027),
                DARK,
            );
        }
        rod(
            it,
            at(x - 0.57, 0.55, z + 0.05),
            at(x + 0.57, 0.55, z + 0.05),
            0.014,
            color,
        );
    }
    settle(it);
}

/// A bar and a mat for the high jump.
pub(crate) fn high_jump(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.32, 0.75), at(3.2, 0.64, 1.7), 0.06, color);
    for x in [-0.8, 0.0, 0.8] {
        it.block(at(x, 0.32, 0.75), at(0.02, 0.645, 1.705), shade(color, 0.6));
    }
    it.block(at(0.0, 0.642, 0.75), at(2.9, 0.01, 1.4), shade(color, 1.6));
    for x in [-1.8, 1.8] {
        slab(it, at(x, 0.03, -0.3), at(0.4, 0.06, 0.5), IRON);
        rod(it, at(x, 0.0, -0.3), at(x, 2.1, -0.3), 0.025, STEEL);
        slab(it, at(x * 0.985, 1.5, -0.3), at(0.1, 0.05, 0.07), IRON);
    }
    for (x, _, number) in each(7, 1) {
        it.turned(
            (at(x * 0.51 - 0.255, 1.545, -0.3), Vec3::X),
            &[(0.0, 0.017), (0.51, 0.017)],
            8,
            if number % 2 == 0 { RED } else { WHITE },
        );
    }
}

/// Starting blocks for a runner.
pub(crate) fn starting_blocks(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.025, 0.0), at(0.07, 0.03, 0.9), STEEL);
    for z in [-0.42, 0.42] {
        slab(it, at(0.0, 0.015, z), at(0.24, 0.03, 0.05), STEEL);
    }
    for (x, z) in [(-0.13, -0.12), (0.13, 0.2)] {
        slab(it, at(x * 0.6, 0.04, z), at(0.2, 0.03, 0.05), STEEL);
        turned(it, at(x, 0.1, z), (Vec3::X, -0.75), |it| {
            it.bevelled(Vec3::ZERO, at(0.13, 0.03, 0.2), 0.01, color);
            for (_, step, _) in each(1, 6) {
                it.block(at(0.0, 0.017, step * 0.03), at(0.12, 0.008, 0.012), RUBBER);
            }
        });
        rod(
            it,
            at(x, 0.09, z + 0.02),
            at(x * 0.5, 0.04, z + 0.14),
            0.01,
            STEEL,
        );
    }
    settle(it);
}

/// A net for volleyball on sand.
pub(crate) fn sand_net(it: &mut Solid, color: Color) {
    for x in [-3.6, 3.6] {
        rod(it, at(x, 0.0, 0.0), at(x, 2.5, 0.0), 0.06, WOOD);
        it.turned(
            (at(x, 0.25, 0.0), Vec3::Y),
            &[(0.0, 0.1), (1.7, 0.1)],
            12,
            BLUE,
        );
        rod(it, at(x, 2.35, 0.0), at(x * 0.91, 2.35, 0.0), 0.008, WHITE);
        rod(it, at(x, 1.45, 0.0), at(x * 0.91, 1.45, 0.0), 0.008, WHITE);
    }
    for up in [1.45, 2.39] {
        slab(it, at(0.0, up, 0.0), at(6.55, 0.08, 0.012), color);
    }
    for (x, _, _) in each(45, 1) {
        it.bar(
            at(x * 0.149, 1.45, 0.0),
            at(x * 0.149, 2.37, 0.0),
            0.005,
            3,
            DARK,
        );
    }
    for (_, y, _) in each(1, 8) {
        it.bar(
            at(-3.28, 1.92 + y * 0.105, 0.0),
            at(3.28, 1.92 + y * 0.105, 0.0),
            0.005,
            3,
            DARK,
        );
    }
}
