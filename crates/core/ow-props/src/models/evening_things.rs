//! What large evenings are furnished with.

use super::bits::{
    BRASS, DARK, corners, cube, drum, each, orb, pull, ring, rod, settle, slab, thick_leaf, turned,
    turns, upright, wheel,
};
use super::parts::{BARK, cloth_table, strewn};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::PARTY_LIGHTS;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// A small stage with lights.
pub(crate) fn party_stage(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.4, 0.0), at(4.0, 0.8, 2.8), 0.02, color);
    it.block(
        at(0.0, 0.803, 0.0),
        at(3.9, 0.02, 2.7),
        [0.2, 0.13, 0.08, 1.0],
    );
    for step in 0..3_u8 {
        slab(
            it,
            at(
                -2.25 - 0.28 * f32::from(step),
                0.5 - 0.2 * f32::from(step),
                0.9,
            ),
            at(0.3, 0.05, 0.9),
            IRON,
        );
        slab(
            it,
            at(
                -2.25 - 0.28 * f32::from(step),
                0.25 - 0.1 * f32::from(step),
                0.9,
            ),
            at(0.05, 0.5 - 0.2 * f32::from(step), 0.8),
            IRON,
        );
    }
    for (x, z) in corners(1.85, 1.25) {
        rod(it, at(x, 0.8, z), at(x, 3.5, z), 0.05, STEEL);
    }
    for z in [-1.25, 1.25] {
        rod(it, at(-1.95, 3.45, z), at(1.95, 3.45, z), 0.05, STEEL);
        rod(it, at(-1.95, 3.2, z), at(1.95, 3.2, z), 0.03, STEEL);
        for (x, _, number) in each(12, 1) {
            let lean = if number % 2 == 0 { 0.16 } else { -0.16 };
            rod(
                it,
                at(x * 0.32 - lean, 3.2, z),
                at(x * 0.32 + lean, 3.45, z),
                0.014,
                STEEL,
            );
        }
    }
    it.block(
        at(0.0, 2.1, 1.3),
        at(3.7, 2.5, 0.03),
        [0.12, 0.02, 0.05, 1.0],
    );
    for (x, _, number) in each(5, 1) {
        turned(it, at(x * 0.75, 3.05, -1.25), (Vec3::X, 0.6), |it| {
            it.turned(
                (at(0.0, -0.16, 0.0), Vec3::Y),
                &[(0.0, 0.1), (0.25, 0.07)],
                10,
                DARK,
            );
            it.turned(
                (at(0.0, -0.155, 0.0), -Vec3::Y),
                &[(0.0, 0.085), (0.01, 0.085)],
                10,
                PARTY_LIGHTS[usize::from(number % 4)],
            );
        });
    }
    for x in [-1.5, 1.5] {
        it.bevelled(at(x, 1.35, -0.95), at(0.5, 1.05, 0.45), 0.02, DARK);
        for (y, radius) in [(1.12, 0.19), (1.58, 0.15)] {
            it.turned(
                (at(x, y, -1.176), -Vec3::Z),
                &[(0.0, radius), (0.012, radius), (0.0, radius * 0.4)],
                16,
                [0.1, 0.1, 0.11, 1.0],
            );
        }
    }
    drum(it, at(0.0, 0.81, -0.8), (0.14, 0.02), IRON);
    rod(it, at(0.0, 0.81, -0.8), at(0.0, 2.25, -0.8), 0.012, IRON);
    orb(it, at(0.0, 2.3, -0.82), at(0.07, 0.1, 0.07), 9, DARK);
}

/// A large smoker for meat.
pub(crate) fn barrel_smoker(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.45, 0.95, 0.0), Vec3::X),
        &[(0.0, 0.3), (0.03, 0.34), (1.37, 0.34), (1.4, 0.3)],
        18,
        color,
    );
    it.turned(
        (at(-1.0, 0.72, 0.0), Vec3::X),
        &[(0.0, 0.24), (0.03, 0.27), (0.52, 0.27), (0.55, 0.24)],
        16,
        color,
    );
    rod(it, at(0.75, 1.2, 0.1), at(0.75, 2.05, 0.1), 0.08, color);
    it.turned(
        (at(0.75, 2.1, 0.1), Vec3::Y),
        &[(0.0, 0.12), (0.05, 0.02)],
        12,
        color,
    );
    rod(it, at(0.75, 2.04, 0.1), at(0.75, 2.11, 0.1), 0.012, STEEL);
    pull(it, (-0.15, 0.95), (0.55, 0.95), -0.34, STEEL);
    pull(it, (-0.85, 0.75), (-0.6, 0.75), -0.27, STEEL);
    it.turned(
        (at(0.2, 1.17, -0.25), at(0.0, 0.7, -0.7)),
        &[(0.0, 0.06), (0.03, 0.06)],
        12,
        WHITE,
    );
    for x in [-0.35, 0.8] {
        for z in [-0.22, 0.22] {
            rod(
                it,
                at(x, 0.7, z),
                at(x, if x > 0.0 { 0.15 } else { 0.0 }, z * 1.3),
                0.022,
                color,
            );
        }
    }
    for z in [-0.33, 0.33] {
        wheel(it, at(0.8, 0.17, z), (0.17, 0.05), IRON);
    }
    for (_, z, _) in each(1, 4) {
        slab(
            it,
            at(0.2, 0.75, -0.42 + z * 0.09),
            at(1.2, 0.03, 0.08),
            WOOD,
        );
    }
    for (x, seed) in [(-1.0, 1_u8), (-0.85, 2), (-0.72, 3)] {
        it.turned(
            (at(x, 0.07, -0.3), Vec3::Z),
            &[(0.0, 0.065), (0.5, 0.065)],
            8,
            shade(BARK, 1.0 + 0.2 * f32::from(seed)),
        );
    }
    settle(it);
}

/// A tub of ice and bottles.
pub(crate) fn drinks_tub(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.33),
            (0.03, 0.34),
            (0.3, 0.42),
            (0.32, 0.45),
            (0.34, 0.45),
            (0.34, 0.4),
            (0.27, 0.39),
        ],
        20,
        color,
    );
    for up in [0.1, 0.2] {
        ring(it, at(0.0, up, 0.0), Vec3::Y, 0.34 + up * 0.27, 0.01, color);
    }
    for number in 0..34_u8 {
        let (a, b) = strewn(number);
        let (sin, cos) = (a * TAU).sin_cos();
        let out = b.sqrt() * 0.34;
        turned(
            it,
            at(sin * out, 0.3, cos * out),
            (at(a, 1.0, b), a * 5.0),
            |it| it.block(Vec3::ZERO, cube(0.075), [0.72, 0.82, 0.88, 1.0]),
        );
    }
    for (sin, cos, number) in turns(9) {
        let tone = [
            [0.05, 0.25, 0.08, 1.0],
            [0.25, 0.1, 0.03, 1.0],
            [0.6, 0.05, 0.05, 1.0],
        ][usize::from(number % 3)];
        let foot = at(sin * 0.22, 0.2, cos * 0.22);
        let along = at(sin * 0.35, 1.0, cos * 0.35);
        it.turned(
            (foot, along),
            &[(0.0, 0.035), (0.17, 0.035), (0.23, 0.014), (0.3, 0.014)],
            9,
            tone,
        );
        it.turned(
            (foot + along.normalize_or(Vec3::Y) * 0.29, along),
            &[(0.0, 0.018), (0.02, 0.018)],
            7,
            WHITE,
        );
    }
}

/// A tower of champagne glasses.
pub(crate) fn glass_tower(it: &mut Solid, color: Color) {
    cloth_table(it, (0.9, 0.74, 0.9), WHITE);
    for (row, count) in [4_u8, 3, 2, 1].into_iter().enumerate() {
        for (x, z, _) in each(count, count) {
            let foot = at(x * 0.15, 0.75 + 0.15 * row as f32, z * 0.15);
            it.turned(
                (foot, Vec3::Y),
                &[
                    (0.0, 0.035),
                    (0.005, 0.03),
                    (0.01, 0.006),
                    (0.08, 0.006),
                    (0.1, 0.035),
                    (0.148, 0.068),
                ],
                8,
                color,
            );
        }
    }
}

/// A swan cut out of ice.
pub(crate) fn ice_swan(it: &mut Solid, color: Color) {
    cloth_table(it, (1.1, 0.74, 0.8), WHITE);
    it.bevelled(at(0.0, 0.79, 0.0), at(0.8, 0.1, 0.5), 0.02, color);
    orb(it, at(0.06, 0.99, 0.0), at(0.62, 0.32, 0.34), 14, color);
    it.pipe(
        &[
            at(-0.2, 1.0, 0.0),
            at(-0.33, 1.18, 0.0),
            at(-0.27, 1.38, 0.0),
            at(-0.2, 1.52, 0.0),
            at(-0.27, 1.62, 0.0),
            at(-0.35, 1.6, 0.0),
        ],
        0.045,
        9,
        color,
    );
    orb(it, at(-0.34, 1.61, 0.0), at(0.14, 0.1, 0.09), 9, color);
    it.turned(
        (at(-0.39, 1.59, 0.0), at(-1.0, -0.25, 0.0)),
        &[(0.0, 0.025), (0.1, 0.004)],
        7,
        shade(color, 1.2),
    );
    for side in [-1.0_f32, 1.0] {
        for step in 0..5_u8 {
            let share = f32::from(step);
            let from = at(-0.08 + 0.07 * share, 0.98, side * 0.15);
            thick_leaf(
                it,
                from,
                from + at(0.3, 0.38 - 0.05 * share, side * 0.1),
                0.13,
                shade(color, 0.95 + 0.05 * share),
            );
        }
    }
    thick_leaf(it, at(0.3, 1.0, 0.0), at(0.5, 1.15, 0.0), 0.14, color);
}

/// A red rope between brass posts.
pub(crate) fn velvet_rope_line(it: &mut Solid, color: Color) {
    for x in [-1.3, 0.0, 1.3] {
        upright(
            it,
            at(x, 0.0, 0.0),
            &[
                (0.0, 0.17),
                (0.03, 0.16),
                (0.06, 0.03),
                (0.9, 0.025),
                (0.92, 0.045),
                (0.96, 0.045),
            ],
            14,
            BRASS,
        );
        orb(it, at(x, 1.0, 0.0), cube(0.1), 10, BRASS);
    }
    for from in [-1.3, 0.0] {
        let path: Vec<Vec3> = (0..11_u8)
            .map(|step| {
                let share = f32::from(step) / 10.0;
                at(
                    from + 0.04 + share * 1.22,
                    0.9 - 1.2 * share * (1.0 - share),
                    0.0,
                )
            })
            .collect();
        it.pipe(&path, 0.028, 7, color);
    }
}

/// A red carpet with a welcome mat.
pub(crate) fn red_carpet(it: &mut Solid, color: Color) {
    it.block(at(0.0, 0.008, 0.0), at(1.4, 0.016, 4.0), color);
    for x in [-0.64, 0.64] {
        it.block(at(x, 0.012, 0.0), at(0.05, 0.016, 4.0), BRASS);
    }
    it.turned(
        (at(-0.7, 0.07, 1.98), Vec3::X),
        &[(0.0, 0.07), (1.4, 0.07)],
        12,
        color,
    );
    it.bevelled(at(0.0, 0.022, -1.6), at(0.9, 0.02, 0.5), 0.006, DARK);
}

/// A mirror ball on a stand of lights.
pub(crate) fn dance_lights(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        rod(
            it,
            at(0.0, 0.55, 0.0),
            at(sin * 0.5, 0.0, cos * 0.5),
            0.018,
            color,
        );
    }
    rod(it, at(0.0, 0.3, 0.0), at(0.0, 2.3, 0.0), 0.025, color);
    rod(it, at(-0.75, 2.3, 0.0), at(0.75, 2.3, 0.0), 0.025, color);
    for (x, tone) in [-0.68_f32, -0.4, 0.4, 0.68].into_iter().zip(PARTY_LIGHTS) {
        turned(it, at(x, 2.18, 0.0), (Vec3::X, 0.9), |it| {
            it.turned(
                (at(0.0, -0.14, 0.0), Vec3::Y),
                &[(0.0, 0.09), (0.2, 0.08)],
                12,
                DARK,
            );
            it.turned(
                (at(0.0, -0.135, 0.0), -Vec3::Y),
                &[(0.0, 0.08), (0.01, 0.08)],
                12,
                tone,
            );
        });
    }
    it.ball(at(0.0, 1.9, -0.16), cube(0.36), 14, &|out| {
        let pick = ((out.x * 9.0).floor() + (out.y * 9.0).floor() + (out.z * 9.0).floor()) as i32;
        if pick % 2 == 0 {
            [0.75, 0.78, 0.82, 1.0]
        } else {
            [0.35, 0.37, 0.42, 1.0]
        }
    });
    rod(it, at(0.0, 2.3, 0.0), at(0.0, 2.05, -0.16), 0.006, STEEL);
    settle(it);
}
