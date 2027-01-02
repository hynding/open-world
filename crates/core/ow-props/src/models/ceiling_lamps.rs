//! Lamps that hang from a ceiling.

use super::bits::{
    BRASS, CREAM, DARK, GREEN, PANE, RED, YELLOW, at_each, each, orb, rod, settle, turns,
    two_sided, upright,
};
use super::fits::{beads, boxes, cans, hoops, pegs, plain, rings, rods};
use super::{STEEL, WHITE, at};
use crate::glow::{GLOW, LAMPSHADE, LANTERN_GLASS};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// A round lamp close to the ceiling.
pub(crate) fn round_lamp_on_the_ceiling(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.0, 0.0), Vec3::Y),
        &[(0.0, 0.1), (0.03, 0.17), (0.08, 0.19)],
        20,
        GLOW,
    );
    rings(it, Vec3::Y, (0.19, 0.014), color, &[[0.0, 0.075, 0.0]]);
    cans(it, color, &[[0.0, 0.08, 0.0, 0.15, 0.03]]);
    cans(it, color, &[[0.0, -0.015, 0.0, 0.015, 0.02]]);
    settle(it);
}

/// Three globes on a brass arm.
pub(crate) fn lamp_with_three_globes(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.4, 0.0, 0.06, 0.03]]);
    cans(it, color, &[[0.0, 0.14, 0.0, 0.012, 0.28]]);
    for (sin, cos, _) in turns(3) {
        rods(
            it,
            0.01,
            color,
            &[[0.0, 0.2, 0.0, sin * 0.22, 0.16, cos * 0.22]],
        );
        cans(it, color, &[[sin * 0.22, 0.12, cos * 0.22, 0.02, 0.05]]);
        it.ball(
            at(sin * 0.22, 0.065, cos * 0.22),
            at(0.13, 0.13, 0.13),
            10,
            &|_| GLOW,
        );
    }
}

/// A fan with a lamp under it.
pub(crate) fn ceiling_fan_with_a_lamp(it: &mut Solid, color: Color) {
    cans(
        it,
        shade(DARK, 3.0),
        &[[0.0, 0.34, 0.0, 0.06, 0.03], [0.0, 0.2, 0.0, 0.012, 0.15]],
    );
    cans(it, BRASS, &[[0.0, 0.1, 0.0, 0.09, 0.11]]);
    for (sin, cos, _) in turns(5) {
        two_sided(
            it,
            &[
                at(sin * 0.1 - cos * 0.03, 0.15, cos * 0.1 + sin * 0.03),
                at(sin * 0.1 + cos * 0.03, 0.155, cos * 0.1 - sin * 0.03),
                at(sin * 0.55 + cos * 0.07, 0.165, cos * 0.55 - sin * 0.07),
                at(sin * 0.55 - cos * 0.07, 0.145, cos * 0.55 + sin * 0.07),
            ],
            color,
        );
    }
    it.turned(
        (at(0.0, 0.0, 0.0), Vec3::Y),
        &[(0.0, 0.03), (0.03, 0.08), (0.1, 0.09)],
        14,
        GLOW,
    );
}

/// A long tube in a white tray.
pub(crate) fn long_tube_lamp(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.04, 0.0, 1.2, 0.05, 0.14]]);
    two_sided(
        it,
        &[
            at(-0.6, 0.04, -0.07),
            at(0.6, 0.04, -0.07),
            at(0.6, 0.015, -0.1),
            at(-0.6, 0.015, -0.1),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.6, 0.04, 0.07),
            at(0.6, 0.04, 0.07),
            at(0.6, 0.015, 0.1),
            at(-0.6, 0.015, 0.1),
        ],
        color,
    );
    rods(it, 0.016, GLOW, &[[-0.57, 0.018, 0.0, 0.57, 0.018, 0.0]]);
    boxes(
        it,
        WHITE,
        &[
            [0.58, 0.0, 0.0, 0.03, 0.045, 0.05],
            [-0.58, 0.0, 0.0, 0.03, 0.045, 0.05],
        ],
    );
    settle(it);
}

/// Two tubes behind a wire guard.
pub(crate) fn two_tubes_in_a_cage(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.07, 0.0, 1.2, 0.05, 0.3]]);
    rods(
        it,
        0.018,
        GLOW,
        &[
            [-0.56, 0.045, 0.07, 0.56, 0.045, 0.07],
            [-0.56, 0.045, -0.07, 0.56, 0.045, -0.07],
        ],
    );
    rods(
        it,
        0.005,
        color,
        &[
            [-0.58, 0.008, 0.07, 0.58, 0.008, 0.07],
            [-0.58, 0.008, -0.07, 0.58, 0.008, -0.07],
        ],
    );
    for (x, _, _) in each(7, 1) {
        it.pipe(
            &[
                at(x * 0.18, 0.07, -0.14),
                at(x * 0.18, 0.005, -0.1),
                at(x * 0.18, 0.005, 0.1),
                at(x * 0.18, 0.07, 0.14),
            ],
            0.005,
            6,
            color,
        );
    }
}

/// A chandelier of crystal and candles.
pub(crate) fn crystal_chandelier(it: &mut Solid, color: Color) {
    cans(
        it,
        color,
        &[[0.0, 0.62, 0.0, 0.07, 0.03], [0.0, 0.5, 0.0, 0.008, 0.13]],
    );
    upright(
        it,
        at(0.0, 0.2, 0.0),
        &[
            (0.0, 0.02),
            (0.05, 0.06),
            (0.1, 0.03),
            (0.2, 0.05),
            (0.3, 0.015),
        ],
        10,
        color,
    );
    for (sin, cos, _) in turns(8) {
        it.pipe(
            &[
                at(0.0, 0.24, 0.0),
                at(sin * 0.14, 0.18, cos * 0.14),
                at(sin * 0.28, 0.25, cos * 0.28),
            ],
            0.009,
            6,
            color,
        );
        pegs(it, CREAM, &[[sin * 0.28, 0.26, cos * 0.28, 0.01, 0.06]]);
        beads(
            it,
            GLOW,
            &[[sin * 0.28, 0.34, cos * 0.28, 0.02, 0.045, 0.02]],
        );
        beads(
            it,
            PANE,
            &[
                [sin * 0.28, 0.2, cos * 0.28, 0.025, 0.05, 0.025],
                [sin * 0.17, 0.14, cos * 0.17, 0.022, 0.045, 0.022],
                [sin * 0.07, 0.08, cos * 0.07, 0.022, 0.05, 0.022],
            ],
        );
    }
    beads(it, PANE, &[[0.0, 0.035, 0.0, 0.05, 0.07, 0.05]]);
}

/// An iron ring with candles on chains.
pub(crate) fn iron_ring_of_candles(it: &mut Solid, color: Color) {
    rings(it, Vec3::Y, (0.34, 0.018), color, &[[0.0, 0.06, 0.0]]);
    rods(
        it,
        0.006,
        color,
        &[
            [0.24, 0.07, 0.24, 0.0, 0.5, 0.0],
            [-0.24, 0.07, 0.24, -0.0, 0.5, 0.0],
            [0.24, 0.07, -0.24, 0.0, 0.5, -0.0],
            [-0.24, 0.07, -0.24, -0.0, 0.5, -0.0],
        ],
    );
    cans(it, color, &[[0.0, 0.5, 0.0, 0.05, 0.04]]);
    for (sin, cos, _) in turns(8) {
        cans(it, color, &[[sin * 0.34, 0.07, cos * 0.34, 0.03, 0.012]]);
        cans(it, CREAM, &[[sin * 0.34, 0.08, cos * 0.34, 0.014, 0.07]]);
        beads(
            it,
            GLOW,
            &[[sin * 0.34, 0.17, cos * 0.34, 0.018, 0.045, 0.018]],
        );
    }
    settle(it);
}

/// A wide tin shade on a cord.
pub(crate) fn big_tin_shade(it: &mut Solid, color: Color) {
    cans(
        it,
        DARK,
        &[[0.0, 0.42, 0.0, 0.05, 0.02], [0.0, 0.24, 0.0, 0.005, 0.18]],
    );
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.22),
            (0.02, 0.21),
            (0.1, 0.15),
            (0.16, 0.06),
            (0.24, 0.035),
        ],
        20,
        color,
    );
    it.turned(
        (at(0.0, 0.01, 0.0), Vec3::Y),
        &[(0.0, 0.2), (0.005, 0.1)],
        16,
        CREAM,
    );
    it.ball(at(0.0, 0.03, 0.0), at(0.1, 0.1, 0.1), 10, &|_| GLOW);
    settle(it);
}

/// Three small shades on a bar.
pub(crate) fn row_of_small_shades(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.4, 0.0, 0.8, 0.03, 0.06]]);
    for (x, _, _) in each(3, 1) {
        let x = x * 0.32;
        cans(it, DARK, &[[x, 0.16, 0.0, 0.004, 0.24]]);
        upright(
            it,
            at(x, 0.0, 0.0),
            &[(0.0, 0.1), (0.06, 0.085), (0.14, 0.025), (0.17, 0.02)],
            14,
            color,
        );
        it.ball(at(x, 0.02, 0.0), at(0.06, 0.06, 0.06), 8, &|_| GLOW);
    }
    settle(it);
}

/// A lamp of woven cane.
pub(crate) fn wicker_lamp(it: &mut Solid, color: Color) {
    cans(
        it,
        DARK,
        &[[0.0, 0.46, 0.0, 0.05, 0.02], [0.0, 0.3, 0.0, 0.005, 0.16]],
    );
    for (sin, cos, _) in turns(14) {
        it.pipe(
            &[
                at(sin * 0.06, 0.33, cos * 0.06),
                at(sin * 0.2, 0.24, cos * 0.2),
                at(sin * 0.22, 0.12, cos * 0.22),
                at(sin * 0.12, 0.0, cos * 0.12),
            ],
            0.007,
            6,
            color,
        );
    }
    rings(it, Vec3::Y, (0.2, 0.008), color, &[[0.0, 0.24, 0.0]]);
    rings(it, Vec3::Y, (0.22, 0.008), color, &[[0.0, 0.12, 0.0]]);
    rings(it, Vec3::Y, (0.12, 0.009), color, &[[0.0, 0.0, 0.0]]);
    it.ball(at(0.0, 0.16, 0.0), at(0.12, 0.14, 0.12), 9, &|_| GLOW);
    settle(it);
}

/// A shade of coloured glass.
pub(crate) fn coloured_glass_lamp(it: &mut Solid, color: Color) {
    cans(
        it,
        BRASS,
        &[[0.0, 0.42, 0.0, 0.05, 0.02], [0.0, 0.24, 0.0, 0.008, 0.18]],
    );
    for level in 0..3_u8 {
        let (low, high) = (f32::from(level) * 0.07, f32::from(level) * 0.07 + 0.068);
        let (wide, less) = (
            0.24 - f32::from(level) * 0.06,
            0.24 - f32::from(level + 1) * 0.06,
        );
        for (number, tone) in [
            color, RED, LAMPSHADE, color, YELLOW, GREEN, color, LAMPSHADE, RED, color, YELLOW,
            LAMPSHADE,
        ]
        .into_iter()
        .enumerate()
        {
            let (a, b) = (
                (number as f32 + f32::from(level)) * TAU / 12.0,
                (number as f32 + f32::from(level) + 0.94) * TAU / 12.0,
            );
            two_sided(
                it,
                &[
                    at(a.sin() * wide, low, a.cos() * wide),
                    at(b.sin() * wide, low, b.cos() * wide),
                    at(b.sin() * less, high, b.cos() * less),
                    at(a.sin() * less, high, a.cos() * less),
                ],
                tone,
            );
        }
    }
    rings(it, Vec3::Y, (0.24, 0.006), BRASS, &[[0.0, 0.0, 0.0]]);
    cans(it, BRASS, &[[0.0, 0.2, 0.0, 0.07, 0.04]]);
    it.ball(at(0.0, 0.07, 0.0), at(0.08, 0.08, 0.08), 8, &|_| GLOW);
    settle(it);
}

/// Small lamps on a rail.
pub(crate) fn row_of_spotlights(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.17, 0.0, 1.2, 0.03, 0.04]]);
    for (x, _, number) in each(4, 1) {
        let x = x * 0.3;
        let lean = if number % 2 == 0 { -0.5 } else { 0.5 };
        cans(it, color, &[[x, 0.12, 0.0, 0.012, 0.05]]);
        it.turned(
            (at(x, 0.12, 0.0), at(0.2 * lean, -1.0, lean)),
            &[(-0.02, 0.03), (0.0, 0.042), (0.1, 0.042)],
            11,
            color,
        );
        it.turned(
            (
                at(x + 0.018 * lean, 0.027, lean * 0.09),
                at(0.2 * lean, -1.0, lean),
            ),
            &[(0.0, 0.036), (0.004, 0.034)],
            11,
            GLOW,
        );
    }
    settle(it);
}

/// A flat square lamp for offices.
pub(crate) fn square_of_light(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.012, 0.0, 0.62, 0.03, 0.62]]);
    plain(it, GLOW, &[[0.0, 0.004, 0.0, 0.54, 0.01, 0.54]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 0.012, 0.012, 0.56],
            [0.0, 0.0, 0.0, 0.56, 0.012, 0.012],
        ],
    );
    settle(it);
}

/// Bulbs at the ends of many arms.
pub(crate) fn star_of_bulbs(it: &mut Solid, color: Color) {
    cans(
        it,
        color,
        &[[0.0, 0.5, 0.0, 0.05, 0.02], [0.0, 0.3, 0.0, 0.008, 0.2]],
    );
    it.ball(at(0.0, 0.25, 0.0), at(0.12, 0.12, 0.12), 10, &|_| color);
    for (way, _) in at_each(14) {
        let end = at(0.0, 0.25, 0.0) + way * 0.2;
        rod(it, at(0.0, 0.25, 0.0), end, 0.006, color);
        orb(it, end + way * 0.02, at(0.05, 0.05, 0.05), 6, GLOW);
    }
    settle(it);
}

/// A lantern of glass and iron.
pub(crate) fn lantern_on_a_chain(it: &mut Solid, color: Color) {
    hoops(
        it,
        Vec3::X,
        (0.018, 0.004),
        color,
        &[[0.0, 0.41, 0.0], [0.0, 0.47, 0.0]],
    );
    hoops(it, Vec3::Z, (0.018, 0.004), color, &[[0.0, 0.44, 0.0]]);
    cans(it, color, &[[0.0, 0.5, 0.0, 0.05, 0.02]]);
    upright(
        it,
        at(0.0, 0.28, 0.0),
        &[(0.0, 0.15), (0.08, 0.05), (0.11, 0.02)],
        4,
        color,
    );
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.1), (0.02, 0.12), (0.03, 0.1)],
        4,
        color,
    );
    for (sin, cos, _) in turns(4) {
        rods(
            it,
            0.008,
            color,
            &[[sin * 0.1, 0.02, cos * 0.1, sin * 0.14, 0.29, cos * 0.14]],
        );
    }
    upright(
        it,
        at(0.0, 0.03, 0.0),
        &[(0.0, 0.085), (0.25, 0.125)],
        4,
        LANTERN_GLASS,
    );
    settle(it);
}

/// A wide drum of cloth with a lamp in it.
pub(crate) fn drum_of_cloth(it: &mut Solid, color: Color) {
    cans(
        it,
        STEEL,
        &[[0.0, 0.44, 0.0, 0.05, 0.02], [0.0, 0.22, 0.0, 0.005, 0.22]],
    );
    it.turned(
        (at(0.0, 0.0, 0.0), Vec3::Y),
        &[(0.0, 0.25), (0.22, 0.25), (0.22, 0.24), (0.0, 0.24)],
        22,
        LAMPSHADE,
    );
    rings(
        it,
        Vec3::Y,
        (0.25, 0.007),
        color,
        &[[0.0, 0.004, 0.0], [0.0, 0.216, 0.0]],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.1, 0.0, 0.012, 0.012, 0.49],
            [0.0, 0.1, 0.0, 0.49, 0.012, 0.012],
        ],
    );
    it.ball(at(0.0, 0.1, 0.0), at(0.09, 0.09, 0.09), 8, &|_| GLOW);
    settle(it);
}

/// One bulb on a cord.
pub(crate) fn bare_bulb_on_a_cord(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.4, 0.0, 0.04, 0.03]]);
    rods(it, 0.005, color, &[[0.0, 0.1, 0.0, 0.0, 0.4, 0.0]]);
    cans(it, color, &[[0.0, 0.07, 0.0, 0.02, 0.06]]);
    it.ball(at(0.0, 0.04, 0.0), at(0.07, 0.085, 0.07), 10, &|_| GLOW);
    settle(it);
}

/// A lamp of paper petals.
pub(crate) fn petals_of_paper(it: &mut Solid, color: Color) {
    cans(
        it,
        color,
        &[[0.0, 0.46, 0.0, 0.05, 0.02], [0.0, 0.3, 0.0, 0.005, 0.17]],
    );
    it.ball(at(0.0, 0.17, 0.0), at(0.14, 0.14, 0.14), 9, &|_| GLOW);
    for (way, number) in at_each(26) {
        let middle = at(0.0, 0.17, 0.0);
        let out = middle + way * 0.2;
        let aside = way.cross(Vec3::Y).normalize_or(Vec3::X) * 0.06;
        two_sided(
            it,
            &[
                middle + way * 0.08,
                out - aside,
                out + way * 0.03,
                out + aside,
            ],
            shade(if number % 3 == 0 { LAMPSHADE } else { color }, 1.0),
        );
    }
    settle(it);
}
