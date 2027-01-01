//! What is kept of the sea in a house.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, PANE, RED, WALNUT, YELLOW, cube, cushion, fan, label, orb, oval,
    patch, rod, settle, slab, turned, turns, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// A ship's bell on a stand.
pub(crate) fn ship_bell(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.015, 0.0), at(0.24, 0.03, 0.14), WALNUT);
    it.pipe(
        &[
            at(0.09, 0.02, 0.0),
            at(0.1, 0.25, 0.0),
            at(0.05, 0.33, 0.0),
            at(0.0, 0.34, 0.0),
        ],
        0.01,
        8,
        color,
    );
    it.turned(
        (at(0.0, 0.33, 0.0), -Vec3::Y),
        &[
            (0.0, 0.02),
            (0.02, 0.045),
            (0.09, 0.06),
            (0.15, 0.09),
            (0.16, 0.09),
            (0.15, 0.078),
            (0.05, 0.04),
        ],
        16,
        color,
    );
    orb(it, at(0.0, 0.16, 0.0), cube(0.026), 8, IRON);
    it.pipe(
        &[
            at(0.0, 0.15, 0.0),
            at(0.005, 0.11, -0.01),
            at(0.0, 0.07, 0.0),
        ],
        0.006,
        6,
        CREAM,
    );
}

/// A sextant.
pub(crate) fn sextant(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.012, 0.0), at(0.3, 0.024, 0.16), WALNUT);
    rod(it, at(0.0, 0.02, 0.03), at(0.0, 0.08, 0.03), 0.008, color);
    let arc: Vec<Vec3> = (0..9_u8)
        .map(|step| {
            let (sin, cos) = (-0.62 + 0.155 * f32::from(step)).sin_cos();
            at(sin * 0.2, 0.28 - cos * 0.2, 0.0)
        })
        .collect();
    it.pipe(&arc, 0.009, 7, color);
    for end in [arc[0], arc[8]] {
        rod(it, at(0.0, 0.28, 0.0), end, 0.006, color);
    }
    rod(
        it,
        at(0.0, 0.29, -0.012),
        at(0.045, 0.075, -0.012),
        0.007,
        STEEL,
    );
    slab(it, at(0.045, 0.08, -0.016), at(0.05, 0.024, 0.012), STEEL);
    it.bar(at(0.02, 0.2, -0.03), at(0.13, 0.2, -0.03), 0.013, 10, IRON);
    it.bar(at(0.12, 0.2, -0.03), at(0.15, 0.2, -0.03), 0.018, 10, color);
    slab(it, at(0.0, 0.29, -0.02), at(0.035, 0.045, 0.006), PANE);
    slab(it, at(-0.09, 0.2, -0.02), at(0.006, 0.04, 0.03), PANE);
    slab(it, at(-0.04, 0.18, 0.025), at(0.03, 0.09, 0.03), WALNUT);
}

/// A ship's compass in a box.
pub(crate) fn compass_box(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(0.22, 0.1, 0.22), WALNUT);
    upright(
        it,
        at(0.0, 0.095, 0.0),
        &[(0.0, 0.09), (0.02, 0.09), (0.022, 0.078)],
        20,
        color,
    );
    upright(
        it,
        at(0.0, 0.1, 0.0),
        &[(0.0, 0.076), (0.019, 0.076)],
        20,
        WHITE,
    );
    for (sin, cos, number) in turns(8) {
        let long = if number % 2 == 0 { 0.062 } else { 0.042 };
        it.face(
            &[
                at(0.0, 0.1205, 0.0),
                at(cos * 0.01, 0.1205, -sin * 0.01),
                at(sin * long, 0.1205, cos * long),
            ],
            if number == 0 { RED } else { DARK },
        );
        it.face(
            &[
                at(0.0, 0.1205, 0.0),
                at(sin * long, 0.1205, cos * long),
                at(-cos * 0.01, 0.1205, sin * 0.01),
            ],
            if number == 0 { RED } else { IRON },
        );
    }
    turned(it, at(0.0, 0.2, 0.12), (Vec3::X, 0.25), |it| {
        slab(it, Vec3::ZERO, at(0.22, 0.22, 0.025), WALNUT)
    });
    for x in [-0.07, 0.07] {
        slab(it, at(x, 0.1, 0.112), at(0.03, 0.03, 0.01), color);
    }
    settle(it);
}

/// A ship in a bottle.
pub(crate) fn ship_in_a_bottle(it: &mut Solid, color: Color) {
    for x in [-0.09, 0.07] {
        slab(it, at(x, 0.02, 0.0), at(0.025, 0.04, 0.12), WALNUT);
    }
    for z in [-0.045, 0.045] {
        slab(it, at(-0.01, 0.01, z), at(0.22, 0.02, 0.012), WALNUT);
    }
    for (radius, wide) in [(0.062_f32, 0.0_f32), (0.05, 0.036), (0.036, 0.05)] {
        for z in [-wide, wide] {
            rod(
                it,
                at(-0.14, 0.095 + radius - 0.062, z),
                at(0.09, 0.095 + radius - 0.062, z),
                0.0015,
                PANE,
            );
        }
    }
    for x in [-0.14, -0.06, 0.02, 0.09] {
        it.hoop(
            &round(at(x, 0.097, 0.0), Vec3::X, (0.062, 0.062), 20),
            0.0016,
            4,
            PANE,
        );
    }
    it.turned(
        (at(0.09, 0.097, 0.0), Vec3::X),
        &[
            (0.0, 0.06),
            (0.04, 0.022),
            (0.1, 0.018),
            (0.105, 0.023),
            (0.115, 0.023),
        ],
        14,
        PANE,
    );
    it.turned(
        (at(0.2, 0.097, 0.0), Vec3::X),
        &[(0.0, 0.016), (0.03, 0.019)],
        10,
        WOOD,
    );
    slab(it, at(-0.025, 0.06, 0.0), at(0.2, 0.02, 0.085), BLUE);
    orb(
        it,
        at(-0.025, 0.076, 0.0),
        at(0.14, 0.026, 0.032),
        10,
        color,
    );
    slab(it, at(-0.025, 0.084, 0.0), at(0.11, 0.006, 0.024), WOOD);
    for (x, high) in [(-0.06, 0.05), (-0.025, 0.06), (0.01, 0.048)] {
        rod(it, at(x, 0.085, 0.0), at(x, 0.09 + high, 0.0), 0.0015, WOOD);
        for level in [0.35, 0.75] {
            slab(
                it,
                at(x - 0.004, 0.09 + high * level, 0.0),
                at(0.003, high * 0.34, 0.04 - 0.014 * level),
                WHITE,
            );
        }
    }
    settle(it);
}

/// A large fish on a board.
pub(crate) fn mounted_fish(it: &mut Solid, color: Color) {
    it.plate(at(0.0, 0.3, 0.03), &oval(0.62, 0.28), 0.03, (WALNUT, WOOD));
    turned(it, at(0.02, 0.3, -0.06), (Vec3::Z, 0.12), |it| {
        it.pipe(
            &[
                at(0.42, 0.02, 0.0),
                at(0.3, 0.0, 0.0),
                at(0.15, 0.02, 0.0),
                at(-0.05, 0.05, 0.0),
            ],
            0.03,
            9,
            color,
        );
        orb(it, at(0.02, 0.03, 0.0), at(0.72, 0.2, 0.12), 14, color);
        orb(
            it,
            at(0.02, 0.0, -0.006),
            at(0.66, 0.14, 0.12),
            12,
            [0.55, 0.6, 0.64, 1.0],
        );
        it.turned(
            (at(-0.32, 0.05, 0.0), at(-1.0, 0.12, 0.0)),
            &[(0.0, 0.035), (0.08, 0.016), (0.34, 0.002)],
            8,
            IRON,
        );
        it.plate(
            at(0.0, 0.1, 0.0),
            &[
                (-0.26, 0.02),
                (-0.2, 0.19),
                (-0.08, 0.1),
                (0.24, 0.03),
                (0.2, 0.0),
            ],
            0.008,
            (shade(color, 0.7), color),
        );
        it.plate(
            at(0.43, 0.02, 0.0),
            &[(0.0, 0.0), (0.16, 0.19), (0.07, 0.0), (0.16, -0.19)],
            0.01,
            (color, color),
        );
        it.plate(
            at(-0.16, -0.06, -0.04),
            &[(0.0, 0.04), (0.03, 0.03), (0.13, -0.12)],
            0.008,
            (color, color),
        );
        orb(it, at(-0.27, 0.06, -0.045), cube(0.026), 7, WHITE);
        orb(it, at(-0.272, 0.06, -0.056), cube(0.014), 6, DARK);
    });
    label(it, (0.0, 0.08), 0.01, (0.16, 0.035), BRASS);
    settle(it);
}

/// Rolled sea charts.
pub(crate) fn sea_chart(it: &mut Solid, color: Color) {
    fan(
        it,
        at(0.0, 0.004, 0.0),
        &[(-0.3, -0.2), (0.3, -0.2), (0.3, 0.2), (-0.3, 0.2)],
        0.006,
        color,
    );
    for x in [-0.3, 0.3] {
        rod(
            it,
            at(x, 0.018, -0.2),
            at(x, 0.018, 0.2),
            0.018,
            shade(color, 0.85),
        );
    }
    patch(it, (0.08, 0.02), 0.0075, (0.3, 0.3), [0.3, 0.45, 0.5, 1.0]);
    patch(
        it,
        (-0.17, 0.04),
        0.0076,
        (0.14, 0.26),
        [0.5, 0.42, 0.2, 1.0],
    );
    for z in [-0.06, 0.03, 0.11] {
        patch(it, (0.08, z), 0.0095, (0.26, 0.003), DARK);
    }
    rod(
        it,
        at(-0.05, 0.03, -0.1),
        at(0.03, 0.02, 0.04),
        0.004,
        BRASS,
    );
    rod(it, at(-0.05, 0.03, -0.1), at(0.1, 0.02, 0.0), 0.004, BRASS);
    orb(it, at(-0.05, 0.032, -0.1), cube(0.018), 7, BRASS);
    it.bar(
        at(-0.25, 0.045, -0.26),
        at(0.25, 0.045, -0.24),
        0.03,
        12,
        color,
    );
    it.turned(
        (at(-0.02, 0.045, -0.2505), Vec3::X),
        &[(0.0, 0.0315), (0.03, 0.0315)],
        12,
        RED,
    );
    settle(it);
}

/// A barometer.
pub(crate) fn barometer(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.17, 0.03), -Vec3::Z),
        &[(0.0, 0.12), (0.035, 0.12), (0.045, 0.105)],
        22,
        color,
    );
    it.turned(
        (at(0.0, 0.17, -0.015), -Vec3::Z),
        &[(0.0, 0.098), (0.006, 0.098)],
        22,
        WHITE,
    );
    it.hoop(
        &round(at(0.0, 0.17, -0.02), Vec3::Z, (0.099, 0.099), 22),
        0.006,
        6,
        BRASS,
    );
    for (sin, cos, number) in turns(12) {
        if cos < 0.9 {
            slab(
                it,
                at(sin * 0.078, 0.17 - cos * 0.078, -0.0225),
                at(0.006, 0.006, 0.003),
                if number % 3 == 0 { RED } else { DARK },
            );
        }
    }
    turned(it, at(0.0, 0.17, -0.025), (Vec3::Z, -0.6), |it| {
        slab(it, at(0.0, 0.025, 0.0), at(0.005, 0.08, 0.003), DARK)
    });
    slab(it, at(0.0, 0.38, 0.012), at(0.09, 0.24, 0.03), color);
    slab(it, at(0.0, 0.38, -0.004), at(0.045, 0.19, 0.004), WHITE);
    rod(it, at(0.0, 0.31, -0.01), at(0.0, 0.45, -0.01), 0.004, RED);
    it.turned(
        (at(0.0, 0.5, 0.012), Vec3::Y),
        &[(0.0, 0.045), (0.02, 0.03), (0.04, 0.02), (0.06, 0.004)],
        10,
        color,
    );
    settle(it);
}

/// A yellow rain hat.
pub(crate) fn oil_skin_hat(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.2),
            (0.008, 0.2),
            (0.03, 0.115),
            (0.09, 0.108),
            (0.14, 0.075),
            (0.155, 0.02),
        ],
        20,
        color,
    );
    turned(it, at(0.0, 0.012, 0.2), (Vec3::X, 0.25), |it| {
        fan(it, Vec3::ZERO, &oval(0.14, 0.1), 0.008, color)
    });
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.1, 0.03, 0.0),
                at(side * 0.16, 0.02, -0.08),
                at(side * 0.12, 0.012, -0.2),
            ],
            0.005,
            5,
            CREAM,
        );
    }
    settle(it);
}

/// A life jacket.
pub(crate) fn life_jacket(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        cushion(
            it,
            at(side * 0.13, 0.26, -0.07),
            at(0.22, 0.48, 0.09),
            color,
        );
        cushion(it, at(side * 0.15, 0.53, 0.0), at(0.11, 0.1, 0.2), color);
        label(it, (side * 0.13, 0.43), -0.117, (0.17, 0.03), WHITE);
    }
    cushion(it, at(0.0, 0.28, 0.09), at(0.46, 0.52, 0.08), color);
    for y in [0.12, 0.3] {
        slab(it, at(0.0, y, -0.118), at(0.48, 0.035, 0.012), DARK);
        slab(it, at(0.0, y, -0.126), at(0.07, 0.05, 0.016), IRON);
        for side in [-1.0_f32, 1.0] {
            slab(it, at(side * 0.245, y, -0.01), at(0.01, 0.035, 0.2), DARK);
        }
    }
    rod(
        it,
        at(0.04, 0.44, -0.12),
        at(0.04, 0.5, -0.12),
        0.01,
        YELLOW,
    );
    settle(it);
}
