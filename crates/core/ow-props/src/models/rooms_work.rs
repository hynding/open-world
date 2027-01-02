//! To rest on and to work at.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, RED, WALNUT, YELLOW, cube, cushion, drum, each, label, orb, rod,
    settle, slab, turned, turns,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A chair for a player.
pub(crate) fn gaming_chair(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(5) {
        rod(
            it,
            at(0.0, 0.1, 0.0),
            at(sin * 0.3, 0.07, cos * 0.3),
            0.022,
            IRON,
        );
        orb(it, at(sin * 0.3, 0.035, cos * 0.3), cube(0.07), 8, DARK);
    }
    rod(it, at(0.0, 0.08, 0.0), at(0.0, 0.44, 0.0), 0.028, STEEL);
    cushion(it, at(0.0, 0.5, 0.0), at(0.5, 0.13, 0.52), DARK);
    for x in [-0.24, 0.24] {
        cushion(it, at(x, 0.54, 0.0), at(0.09, 0.13, 0.5), color);
        rod(
            it,
            at(x * 1.25, 0.5, 0.05),
            at(x * 1.3, 0.72, 0.05),
            0.02,
            IRON,
        );
        cushion(it, at(x * 1.3, 0.74, 0.0), at(0.09, 0.045, 0.28), DARK);
    }
    turned(it, at(0.0, 0.93, 0.28), (Vec3::X, 0.16), |it| {
        cushion(it, Vec3::ZERO, at(0.42, 0.86, 0.11), DARK);
        for x in [-0.21, 0.21] {
            cushion(it, at(x, 0.12, -0.03), at(0.11, 0.5, 0.13), color);
            cushion(it, at(x * 0.95, -0.28, -0.03), at(0.09, 0.26, 0.13), color);
        }
        cushion(it, at(0.0, 0.33, -0.07), at(0.26, 0.15, 0.07), color);
        cushion(it, at(0.0, -0.22, -0.07), at(0.3, 0.18, 0.08), color);
    });
    settle(it);
}

/// A corner sofa.
pub(crate) fn corner_sofa(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.2, 0.55), at(2.6, 0.28, 0.9), 0.03, color);
    it.bevelled(at(-0.85, 0.2, -0.45), at(0.9, 0.28, 1.1), 0.03, color);
    cushion(it, at(0.0, 0.55, 0.9), at(2.6, 0.55, 0.22), color);
    cushion(it, at(1.2, 0.42, 0.5), at(0.22, 0.4, 0.95), color);
    cushion(it, at(-1.2, 0.48, 0.1), at(0.22, 0.45, 1.6), color);
    for x in [-0.02, 0.72] {
        cushion(
            it,
            at(x, 0.41, 0.42),
            at(0.72, 0.16, 0.76),
            shade(color, 1.15),
        );
        cushion(
            it,
            at(x, 0.64, 0.72),
            at(0.7, 0.42, 0.18),
            shade(color, 1.15),
        );
    }
    cushion(
        it,
        at(-0.75, 0.41, -0.1),
        at(0.72, 0.16, 1.75),
        shade(color, 1.15),
    );
    for (x, tone) in [(-0.8, YELLOW), (0.9, [0.1, 0.35, 0.38, 1.0])] {
        turned(it, at(x, 0.66, 0.55), (Vec3::X, 0.25), |it| {
            cushion(it, Vec3::ZERO, at(0.4, 0.38, 0.14), tone)
        });
    }
    for (x, z) in [
        (-1.2, -0.9),
        (-0.5, -0.9),
        (1.2, 0.2),
        (1.2, 0.9),
        (-1.2, 0.9),
    ] {
        rod(it, at(x, 0.0, z), at(x, 0.08, z), 0.025, WALNUT);
    }
    settle(it);
}

/// Three tables that fit together.
pub(crate) fn nested_tables(it: &mut Solid, color: Color) {
    for (x, z, size, high) in [
        (-0.22, 0.12, 0.3, 0.52),
        (0.14, 0.0, 0.25, 0.43),
        (0.42, -0.14, 0.2, 0.35),
    ] {
        drum(
            it,
            at(x, high, z),
            (size, 0.03),
            shade(color, 0.7 + high * 0.6),
        );
        for (sin, cos, _) in turns(3) {
            rod(
                it,
                at(x + sin * size * 0.9, 0.0, z + cos * size * 0.9),
                at(x + sin * size * 0.6, high, z + cos * size * 0.6),
                0.011,
                BRASS,
            );
        }
    }
    drum(it, at(-0.25, 0.55, 0.12), (0.05, 0.09), CREAM);
    settle(it);
}

/// A folding screen.
pub(crate) fn room_divider(it: &mut Solid, color: Color) {
    for number in 0..4_u8 {
        let way = if number % 2 == 0 { 0.38_f32 } else { -0.38 };
        let x = -0.66 + 0.44 * f32::from(number);
        turned(it, at(x, 0.0, 0.0), (Vec3::Y, way), |it| {
            for side in [-0.215, 0.215] {
                slab(it, at(side, 0.88, 0.0), at(0.035, 1.76, 0.035), WALNUT);
            }
            for y in [0.14, 1.72] {
                slab(it, at(0.0, y, 0.0), at(0.43, 0.05, 0.03), WALNUT);
            }
            it.block(at(0.0, 0.93, 0.0), at(0.4, 1.55, 0.008), color);
            for (_, y, _) in each(1, 5) {
                it.block(at(0.0, 0.93 + y * 0.28, 0.0), at(0.4, 0.014, 0.018), WALNUT);
            }
            for x in [-0.07, 0.07] {
                it.block(at(x, 0.93, 0.0), at(0.014, 1.55, 0.018), WALNUT);
            }
        });
    }
    settle(it);
}

/// A desk to stand at.
pub(crate) fn standing_desk(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 1.05, 0.0), at(1.4, 0.035, 0.7), color);
    for x in [-0.55, 0.55] {
        slab(it, at(x, 0.02, 0.0), at(0.08, 0.04, 0.66), IRON);
        slab(it, at(x, 0.35, 0.05), at(0.09, 0.66, 0.07), IRON);
        slab(it, at(x, 0.8, 0.05), at(0.07, 0.5, 0.055), STEEL);
    }
    slab(it, at(0.0, 1.01, 0.05), at(1.1, 0.04, 0.05), IRON);
    for x in [-0.27, 0.27] {
        slab(it, at(x, 1.38, 0.18), at(0.52, 0.31, 0.025), DARK);
        label(it, (x, 1.38), 0.166, (0.49, 0.28), [0.12, 0.3, 0.42, 1.0]);
    }
    rod(it, at(0.0, 1.06, 0.24), at(0.0, 1.42, 0.24), 0.018, IRON);
    slab(it, at(0.0, 1.38, 0.22), at(0.3, 0.04, 0.03), IRON);
    slab(it, at(0.0, 1.075, -0.14), at(0.42, 0.018, 0.14), WHITE);
    slab(it, at(0.3, 1.077, -0.14), at(0.06, 0.025, 0.1), WHITE);
    drum(it, at(-0.5, 1.067, -0.1), (0.04, 0.09), RED);
    label(it, (0.5, 1.02), -0.35, (0.1, 0.03), DARK);
    settle(it);
}

/// A desk between screens.
pub(crate) fn office_cubicle(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.7, 0.85), at(1.8, 1.4, 0.05), color);
    for x in [-0.9, 0.9] {
        slab(it, at(x, 0.7, 0.1), at(0.05, 1.4, 1.5), color);
        slab(it, at(x, 1.41, 0.1), at(0.06, 0.03, 1.52), STEEL);
    }
    slab(it, at(0.0, 1.41, 0.85), at(1.8, 0.03, 0.06), STEEL);
    slab(it, at(0.0, 0.73, 0.5), at(1.74, 0.035, 0.66), WOOD);
    slab(it, at(0.62, 0.36, 0.5), at(0.42, 0.7, 0.55), STEEL);
    for y in [0.16, 0.38, 0.6] {
        label(it, (0.62, y), 0.223, (0.36, 0.18), WHITE);
        label(it, (0.62, y + 0.05), 0.219, (0.12, 0.02), DARK);
    }
    slab(it, at(0.0, 1.0, 0.68), at(0.55, 0.34, 0.03), DARK);
    label(it, (0.0, 1.0), 0.663, (0.52, 0.3), [0.1, 0.3, 0.4, 1.0]);
    slab(it, at(0.0, 0.8, 0.7), at(0.06, 0.14, 0.05), IRON);
    slab(it, at(0.0, 0.755, 0.34), at(0.42, 0.016, 0.14), DARK);
    for (x, y, tone) in [
        (-0.55, 1.2, YELLOW),
        (-0.42, 1.14, WHITE),
        (-0.62, 1.05, [0.6, 0.3, 0.4, 1.0]),
        (0.5, 1.15, WHITE),
    ] {
        label(it, (x, y), 0.822, (0.1, 0.1), tone);
    }
    slab(it, at(-0.55, 0.78, 0.5), at(0.24, 0.06, 0.32), WHITE);
    settle(it);
}

/// A flip chart.
pub(crate) fn flip_chart(it: &mut Solid, color: Color) {
    for (x, z) in [(-0.38, -0.25), (0.38, -0.25), (0.0, 0.5)] {
        rod(it, at(x, 0.0, z), at(x * 0.7, 1.9, 0.06), 0.014, STEEL);
    }
    turned(it, at(0.0, 1.4, -0.06), (Vec3::X, 0.12), |it| {
        slab(it, Vec3::ZERO, at(0.72, 1.0, 0.02), color);
        label(it, (0.0, 0.0), -0.014, (0.64, 0.94), WHITE);
        slab(it, at(0.0, 0.47, -0.02), at(0.66, 0.05, 0.03), IRON);
        for (x, high) in [(-0.2, 0.2), (-0.08, 0.32), (0.04, 0.26), (0.16, 0.42)] {
            label(
                it,
                (x, -0.22 + high * 0.5),
                -0.018,
                (0.08, high),
                if high > 0.4 { RED } else { BLUE },
            );
        }
        label(it, (0.0, -0.23), -0.018, (0.5, 0.012), DARK);
        label(it, (-0.05, 0.33), -0.018, (0.4, 0.03), DARK);
        slab(it, at(0.0, -0.51, -0.04), at(0.66, 0.02, 0.07), STEEL);
        for (x, tone) in [(-0.1, RED), (0.0, BLUE), (0.1, DARK)] {
            it.bar(
                at(x, -0.49, -0.045),
                at(x + 0.08, -0.49, -0.045),
                0.009,
                7,
                tone,
            );
        }
    });
    settle(it);
}

/// A small room to telephone in.
pub(crate) fn phone_pod(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.12, 0.47), at(1.05, 2.1, 0.08), 0.02, color);
    for x in [-0.49, 0.49] {
        it.bevelled(at(x, 1.12, 0.02), at(0.08, 2.1, 0.98), 0.02, color);
    }
    it.bevelled(at(0.0, 2.2, 0.0), at(1.06, 0.1, 1.04), 0.02, color);
    slab(it, at(0.0, 0.05, 0.0), at(1.06, 0.1, 1.04), color);
    for (x, y, _) in each(5, 7) {
        label(
            it,
            (x * 0.18, 1.55 + y * 0.15),
            0.426,
            (0.16, 0.13),
            shade(color, 1.6),
        );
    }
    for x in [-0.43, 0.43] {
        slab(it, at(x, 1.12, -0.47), at(0.04, 2.0, 0.04), IRON);
    }
    rod(it, at(0.38, 0.95, -0.5), at(0.38, 1.25, -0.5), 0.012, STEEL);
    slab(it, at(0.2, 1.0, 0.25), at(0.5, 0.04, 0.35), WOOD);
    drum(it, at(-0.12, 0.1, 0.05), (0.19, 0.5), IRON);
    drum(it, at(-0.12, 0.6, 0.05), (0.19, 0.07), YELLOW);
    label(it, (0.0, 2.2), -0.522, (0.3, 0.04), WHITE);
    settle(it);
}
