//! What is set into a street or stands at its edge.

use super::bits::{
    CONCRETE, CREAM, DARK, EARTH, LEAF, RED, YELLOW, blades, drum, each, label, ring, rod, settle,
    slab, turned, turns, upright,
};
use super::parts::{SAGE, crown, frame_flat, words};
use super::{IRON, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A speed hump.
pub(crate) fn speed_hump(it: &mut Solid, color: Color) {
    let path = [
        (-0.9, 0.0),
        (-0.6, 0.05),
        (-0.25, 0.085),
        (0.25, 0.085),
        (0.6, 0.05),
        (0.9, 0.0),
    ];
    for (x, _, number) in each(6, 1) {
        let (from, to) = ((x - 0.5) * 0.6, (x + 0.5) * 0.6);
        for (step, pair) in path.windows(2).enumerate() {
            let &[a, b] = pair else { continue };
            let is_marked = step != 2 && (usize::from(number) + step / 3) % 2 == 0;
            let tone = if is_marked { WHITE } else { color };
            it.face_from(
                at(x * 0.6, -1.0, 0.0),
                &[
                    at(from, a.1, a.0),
                    at(to, a.1, a.0),
                    at(to, b.1, b.0),
                    at(from, b.1, b.0),
                ],
                tone,
            );
        }
    }
    for side in [-1.8_f32, 1.8] {
        let end: Vec<Vec3> = path.iter().map(|(z, y)| at(side, *y, *z)).collect();
        it.face_from(Vec3::ZERO, &end, color);
    }
    it.face_from(
        at(0.0, 1.0, 0.0),
        &[
            at(-1.8, 0.0, -0.9),
            at(1.8, 0.0, -0.9),
            at(1.8, 0.0, 0.9),
            at(-1.8, 0.0, 0.9),
        ],
        color,
    );
}

/// A block that stops wheels.
pub(crate) fn wheel_stop(it: &mut Solid, color: Color) {
    let ends = [(-0.1, 0.0), (0.1, 0.0), (0.06, 0.11), (-0.06, 0.11)];
    turned(it, Vec3::ZERO, (Vec3::Y, FRAC_PI_2), |it| {
        it.plate(Vec3::ZERO, &ends, 1.8, (color, color));
    });
    for x in [-0.6, 0.0, 0.6] {
        it.block(at(x, 0.055, -0.082), at(0.28, 0.07, 0.01), YELLOW);
    }
    for x in [-0.72, 0.72] {
        drum(it, at(x, 0.105, 0.0), (0.02, 0.012), IRON);
    }
}

/// A drain in the gutter.
pub(crate) fn street_drain(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.02, 0.0), at(1.0, 0.04, 0.6), CONCRETE);
    it.block(at(0.0, 0.041, 0.0), at(0.84, 0.006, 0.44), DARK);
    frame_flat(it, 0.05, (0.9, 0.5), 0.05, color);
    for (x, _, _) in each(9, 1) {
        slab(it, at(x * 0.088, 0.05, 0.0), at(0.03, 0.025, 0.42), color);
    }
    slab(it, at(0.0, 0.05, 0.0), at(0.82, 0.02, 0.03), color);
}

/// A manhole cover.
pub(crate) fn manhole_cover(it: &mut Solid, color: Color) {
    upright(it, Vec3::ZERO, &[(0.0, 0.42), (0.02, 0.41)], 24, CONCRETE);
    upright(it, Vec3::ZERO, &[(0.0, 0.36), (0.03, 0.355)], 24, color);
    for (radius, count) in [(0.28, 18_u8), (0.2, 12), (0.12, 8)] {
        for (sin, cos, _) in turns(count) {
            it.block(
                at(sin * radius, 0.034, cos * radius),
                at(0.045, 0.01, 0.045),
                shade(color, 1.7),
            );
        }
    }
    drum(it, at(0.0, 0.03, 0.0), (0.05, 0.01), shade(color, 1.7));
}

/// A ramp down a curb.
pub(crate) fn curb_ramp(it: &mut Solid, color: Color) {
    let side = [(-0.6, 0.0), (0.6, 0.0), (0.6, 0.15), (0.4, 0.15)];
    turned(it, Vec3::ZERO, (Vec3::Y, -FRAC_PI_2), |it| {
        it.plate(Vec3::ZERO, &side, 1.5, (CONCRETE, CONCRETE));
    });
    turned(it, at(0.0, 0.055, -0.18), (Vec3::X, -0.149), |it| {
        slab(it, Vec3::ZERO, at(1.3, 0.03, 0.55), color);
        for (x, z, _) in each(12, 5) {
            it.block(
                at(x * 0.1, 0.018, z * 0.1),
                at(0.04, 0.012, 0.04),
                shade(color, 1.25),
            );
        }
    });
    settle(it);
}

/// A grate round a street tree.
pub(crate) fn tree_grate(it: &mut Solid, color: Color) {
    frame_flat(it, 0.02, (1.4, 1.4), 0.06, color);
    for (sin, cos, _) in turns(28) {
        rod(
            it,
            at(sin * 0.24, 0.02, cos * 0.24),
            at(sin * 0.66, 0.02, cos * 0.66),
            0.013,
            color,
        );
    }
    for radius in [0.24, 0.45, 0.65] {
        ring(it, at(0.0, 0.02, 0.0), Vec3::Y, radius, 0.016, color);
    }
    settle(it);
}

/// A bench with an advertisement.
pub(crate) fn bus_bench(it: &mut Solid, color: Color) {
    for x in [-0.8, 0.8] {
        slab(it, at(x, 0.22, 0.05), at(0.1, 0.44, 0.5), CONCRETE);
        slab(it, at(x, 0.66, 0.27), at(0.1, 0.5, 0.08), CONCRETE);
    }
    for z in [-0.12, 0.02, 0.16] {
        slab(it, at(0.0, 0.46, z), at(1.9, 0.04, 0.12), WOOD);
    }
    it.bevelled(at(0.0, 0.72, 0.21), at(1.9, 0.44, 0.03), 0.01, color);
    label(it, (0.0, 0.72), 0.192, (1.8, 0.34), CREAM);
    words(it, at(0.1, 0.77, 0.188), 0.13, "SURF LESSONS", color);
    words(it, at(0.1, 0.62, 0.188), 0.06, "555-0142", RED);
}

/// Flexible posts on a strip.
pub(crate) fn road_tubes(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.03, 0.0), at(2.4, 0.06, 0.18), color);
    for (x, _, number) in each(6, 1) {
        it.block(
            at(x * 0.4, 0.062, 0.0),
            at(0.18, 0.006, 0.14),
            if number % 2 == 0 { WHITE } else { YELLOW },
        );
    }
    for (x, _, _) in each(3, 1) {
        let foot = at(x * 0.9, 0.06, 0.0);
        drum(it, foot, (0.07, 0.03), DARK);
        drum(it, foot, (0.042, 0.85), color);
        for up in [0.55, 0.7] {
            it.turned(
                (foot + at(0.0, up, 0.0), Vec3::Y),
                &[(0.0, 0.044), (0.08, 0.044)],
                14,
                WHITE,
            );
        }
    }
}

/// A heavy planter that keeps cars out.
pub(crate) fn planter_barrier(it: &mut Solid, color: Color) {
    let side = [(-0.5, 0.0), (0.5, 0.0), (0.42, 0.62), (-0.42, 0.62)];
    turned(it, Vec3::ZERO, (Vec3::Y, FRAC_PI_2), |it| {
        it.plate(Vec3::ZERO, &side, 2.0, (color, color));
    });
    slab(
        it,
        at(0.0, 0.64, 0.0),
        at(2.06, 0.1, 0.96),
        shade(color, 1.1),
    );
    it.block(at(0.0, 0.69, 0.0), at(1.86, 0.03, 0.76), EARTH);
    for (x, z, number) in each(5, 2) {
        let foot = at(x * 0.36, 0.7, z * 0.34);
        if number % 2 == 0 {
            crown(it, foot + at(0.0, 0.15, 0.0), at(0.4, 0.4, 0.36), 6, LEAF);
        } else {
            blades(it, foot, 12, (0.28, 0.55), 0.035, SAGE);
        }
    }
    for x in [-0.65, 0.65] {
        it.block(at(x, 0.3, -0.465), at(0.3, 0.16, 0.02), YELLOW);
    }
}
