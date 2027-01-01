//! Rocks, wood and plants that grow by themselves and in beds.

use super::bits::{
    COCOA, CREAM, CRUST, EARTH, LEAF, LINEN, WALNUT, YELLOW, blades, cube, each, fan, leaf, orb,
    petal, petal_flat, ring, rod, ruffle, settle, slab, stone, thick_leaf, turned, turns, upright,
};
use super::{WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// A large rock.
pub(crate) fn field_stone(it: &mut Solid, color: Color) {
    stone(it, at(0.0, 0.5, 0.0), at(1.7, 1.15, 1.3), 1, color);
    stone(
        it,
        at(0.75, 0.16, 0.45),
        at(0.5, 0.4, 0.45),
        4,
        shade(color, 0.9),
    );
    stone(
        it,
        at(-0.7, 0.1, 0.55),
        at(0.3, 0.24, 0.3),
        7,
        shade(color, 1.1),
    );
    settle(it);
}

/// A group of rocks.
pub(crate) fn rock_group(it: &mut Solid, color: Color) {
    for (x, y, z, size, seed) in [
        (-0.45, 0.32, 0.1, 0.9, 2_u8),
        (0.4, 0.22, 0.2, 0.7, 5),
        (0.05, 0.14, -0.42, 0.5, 8),
        (0.7, 0.08, -0.25, 0.28, 3),
        (-0.25, 0.07, -0.55, 0.22, 6),
    ] {
        stone(
            it,
            at(x, y, z),
            at(size, size * 0.8, size * 0.85),
            seed,
            shade(color, 0.85 + 0.06 * f32::from(seed % 5)),
        );
    }
    settle(it);
}

/// A mossy rock.
pub(crate) fn mossy_rock(it: &mut Solid, color: Color) {
    stone(it, at(0.0, 0.33, 0.0), at(1.0, 0.75, 0.9), 9, color);
    for (x, z, size) in [
        (0.0_f32, 0.0_f32, 0.62),
        (0.22, 0.14, 0.4),
        (-0.2, -0.16, 0.44),
    ] {
        orb(
            it,
            at(x, 0.56 - 0.25 * (x.abs() + z.abs()), z),
            at(size, 0.24, size),
            10,
            [0.1, 0.2, 0.03, 1.0],
        );
    }
    blades(it, at(0.42, 0.0, -0.3), 8, (0.16, 0.24), 0.03, LEAF);
    settle(it);
}

/// A pile of flat stones.
pub(crate) fn cairn(it: &mut Solid, color: Color) {
    let mut y = 0.0;
    for (number, (size, high)) in (0_u8..).zip([
        (0.5, 0.13),
        (0.42, 0.11),
        (0.35, 0.1),
        (0.27, 0.09),
        (0.2, 0.08),
        (0.14, 0.07),
        (0.08, 0.06),
    ]) {
        let aside = if number % 2 == 0 { 0.012 } else { -0.014 };
        orb(
            it,
            at(aside, y + high * 0.5, aside * 0.6),
            at(size, high, size * 0.84),
            12,
            shade(color, 0.75 + 0.1 * f32::from(number * 3 % 5)),
        );
        y += high * 0.93;
    }
    settle(it);
}

/// A fallen log.
pub(crate) fn fallen_log(it: &mut Solid, color: Color) {
    it.turned(
        (at(-1.1, 0.24, 0.0), Vec3::X),
        &[(0.0, 0.25), (0.5, 0.26), (1.4, 0.23), (2.2, 0.2)],
        13,
        color,
    );
    for (x, r) in [(-1.108, 0.235), (1.096, 0.185)] {
        it.turned(
            (at(x, 0.24, 0.0), Vec3::X),
            &[(0.0, r), (0.012, r)],
            13,
            WOOD,
        );
    }
    it.turned(
        (at(-1.112, 0.24, 0.0), Vec3::X),
        &[(0.0, 0.1), (0.01, 0.1)],
        11,
        CRUST,
    );
    rod(it, at(0.3, 0.35, 0.05), at(0.48, 0.72, 0.16), 0.05, color);
    rod(it, at(-0.4, 0.3, -0.1), at(-0.5, 0.45, -0.38), 0.045, color);
    for (x, size) in [(-0.7, 0.16), (-0.55, 0.12), (0.7, 0.14)] {
        orb(
            it,
            at(x, 0.36, -0.2),
            at(size, 0.035, size),
            9,
            [0.5, 0.3, 0.12, 1.0],
        );
    }
    orb(
        it,
        at(0.1, 0.43, 0.04),
        at(0.7, 0.12, 0.3),
        9,
        [0.1, 0.2, 0.03, 1.0],
    );
    settle(it);
}

/// A tree stump with an axe cut.
pub(crate) fn tree_stump(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.34), (0.1, 0.27), (0.42, 0.24)],
        15,
        color,
    );
    upright(
        it,
        at(0.0, 0.42, 0.0),
        &[(0.0, 0.235), (0.012, 0.23)],
        15,
        WOOD,
    );
    for (r, lift) in [(0.17, 0.434), (0.1, 0.436), (0.04, 0.438)] {
        ring(it, at(0.0, lift, 0.0), Vec3::Y, r, 0.004, CRUST);
    }
    for (sin, cos, number) in turns(5) {
        let long = 0.42 + 0.06 * f32::from(number % 3);
        it.pipe(
            &[
                at(sin * 0.2, 0.14, cos * 0.2),
                at(sin * 0.32, 0.05, cos * 0.32),
                at(sin * long, 0.02, cos * long),
            ],
            0.05,
            7,
            color,
        );
    }
    settle(it);
}

/// A heap of branches.
pub(crate) fn branch_heap(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(12) {
        let lift = 0.06 + 0.055 * f32::from(number % 6);
        let long = 0.55 + 0.06 * f32::from(number * 5 % 4);
        let tone = shade(color, 0.75 + 0.14 * f32::from(number % 4));
        rod(
            it,
            at(-sin * long, lift * 0.8, -cos * long),
            at(sin * long, lift * 1.2, cos * long),
            0.03,
            tone,
        );
        rod(
            it,
            at(sin * 0.25, lift, cos * 0.25),
            at(
                sin * 0.42 + cos * 0.16,
                lift + 0.16,
                cos * 0.42 - sin * 0.16,
            ),
            0.014,
            tone,
        );
    }
    settle(it);
}

/// Firewood in a neat stack.
pub(crate) fn firewood(it: &mut Solid, color: Color) {
    for (row, count) in [(0_u8, 9_u8), (1, 8), (2, 9), (3, 8)] {
        for (x, _, number) in each(count, 1) {
            let r = 0.062 + 0.005 * f32::from((number * 3 + row) % 3);
            let (x, y) = (x * 0.136, 0.067 + 0.118 * f32::from(row));
            let long = 0.21 + 0.01 * f32::from((number + row) % 3);
            it.turned(
                (at(x, y, long), -Vec3::Z),
                &[(0.0, r), (long * 2.0, r)],
                8,
                color,
            );
            it.turned(
                (at(x, y, -long + 0.002), -Vec3::Z),
                &[(0.0, r * 0.88), (0.004, r * 0.88)],
                8,
                WOOD,
            );
        }
    }
    for x in [-0.66, 0.66] {
        slab(it, at(x, 0.32, 0.0), at(0.05, 0.64, 0.4), WALNUT);
    }
    settle(it);
}

/// A round bale of hay.
pub(crate) fn hay_bale(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.6, 0.65, 0.0), Vec3::X),
        &[(0.0, 0.58), (0.05, 0.65), (1.15, 0.65), (1.2, 0.58)],
        24,
        color,
    );
    for r in [0.48, 0.3, 0.14] {
        for x in [-0.602, 0.602] {
            ring(it, at(x, 0.65, 0.0), Vec3::X, r, 0.012, shade(color, 0.7));
        }
    }
    for x in [-0.35, 0.0, 0.35] {
        ring(it, at(x, 0.65, 0.0), Vec3::X, 0.65, 0.006, LINEN);
    }
    settle(it);
}

/// An agave.
pub(crate) fn agave(it: &mut Solid, color: Color) {
    for (ring_number, (count, out, high)) in (0_u8..).zip([
        (9_u8, 0.62_f32, 0.2_f32),
        (8, 0.5, 0.42),
        (6, 0.32, 0.6),
        (4, 0.13, 0.68),
    ]) {
        for (sin, cos, _) in turns(count) {
            let (sin, cos) = (
                sin + cos * 0.35 * f32::from(ring_number),
                cos - sin * 0.35 * f32::from(ring_number),
            );
            let size = sin.hypot(cos);
            let (sin, cos) = (sin / size, cos / size);
            thick_leaf(
                it,
                at(sin * 0.05, 0.05, cos * 0.05),
                at(sin * out, high, cos * out),
                0.13,
                shade(color, 0.85 + 0.1 * f32::from(ring_number)),
            );
        }
    }
    settle(it);
}

/// A prickly pear.
pub(crate) fn prickly_pear(it: &mut Solid, color: Color) {
    for (x, y, z, size, lean) in [
        (0.0, 0.18, 0.0, 0.36, 0.0),
        (-0.16, 0.46, 0.02, 0.32, 0.5),
        (0.17, 0.48, -0.02, 0.33, -0.45),
        (-0.3, 0.72, 0.04, 0.26, 0.5),
        (0.02, 0.74, 0.0, 0.28, 0.1),
        (0.33, 0.74, -0.04, 0.26, -0.5),
        (0.22, 0.26, 0.18, 0.26, -0.8),
        (-0.2, 0.22, -0.16, 0.26, 0.8),
    ] {
        turned(it, at(x, y, z), (Vec3::Z, lean), |it| {
            orb(
                it,
                Vec3::ZERO,
                at(size * 0.82, size * 1.1, 0.075),
                11,
                color,
            );
            for (dx, dy, _) in each(3, 3) {
                for side in [-0.036, 0.036] {
                    orb(
                        it,
                        at(
                            dx * size * 0.2,
                            dy * size * 0.24,
                            side * (1.0 - 0.25 * f32::hypot(dx, dy)),
                        ),
                        cube(0.011),
                        4,
                        CREAM,
                    );
                }
            }
            if y > 0.6 {
                for dx in [-0.25, 0.0, 0.25] {
                    orb(
                        it,
                        at(dx * size, size * (0.57 - dx.abs() * 0.3), 0.0),
                        at(0.045, 0.07, 0.045),
                        7,
                        [0.6, 0.06, 0.12, 1.0],
                    );
                }
            }
        });
    }
    settle(it);
}

/// Two round cacti.
pub(crate) fn barrel_cactus(it: &mut Solid, color: Color) {
    for (x, z, r) in [(-0.14, 0.03, 0.22), (0.24, -0.06, 0.15)] {
        for (sin, cos, _) in turns(12) {
            it.pipe(
                &[
                    at(x + sin * r * 0.55, 0.01, z + cos * r * 0.55),
                    at(x + sin * r, r * 0.55, z + cos * r),
                    at(x + sin * r * 0.95, r * 1.2, z + cos * r * 0.95),
                    at(x + sin * r * 0.35, r * 1.85, z + cos * r * 0.35),
                ],
                r * 0.17,
                5,
                color,
            );
            for lift in [0.5, 1.0, 1.5] {
                let out = r * (1.17 - 0.25 * (lift - 0.8_f32).powi(2));
                orb(
                    it,
                    at(x + sin * out, r * lift, z + cos * out),
                    cube(0.014),
                    4,
                    CREAM,
                );
            }
        }
        orb(
            it,
            at(x, r * 0.95, z),
            at(r * 1.95, r * 1.9, r * 1.95),
            12,
            shade(color, 0.7),
        );
        for (sin, cos, _) in turns(5) {
            orb(
                it,
                at(x + sin * r * 0.2, r * 1.95, z + cos * r * 0.2),
                at(0.05, 0.05, 0.05),
                6,
                YELLOW,
            );
        }
    }
    settle(it);
}

/// A tall cactus with arms.
pub(crate) fn tall_cactus(it: &mut Solid, color: Color) {
    for (path, r) in [
        (
            vec![
                at(0.0, 0.0, 0.0),
                at(0.0, 1.2, 0.0),
                at(0.0, 2.3, 0.0),
                at(0.0, 2.45, 0.0),
            ],
            0.17_f32,
        ),
        (
            vec![
                at(0.1, 1.0, 0.0),
                at(0.38, 1.04, 0.0),
                at(0.5, 1.2, 0.0),
                at(0.52, 1.85, 0.0),
            ],
            0.1,
        ),
        (
            vec![
                at(-0.1, 1.25, 0.0),
                at(-0.34, 1.29, 0.0),
                at(-0.44, 1.44, 0.0),
                at(-0.46, 2.0, 0.0),
            ],
            0.095,
        ),
    ] {
        it.pipe(&path, r, 11, color);
        if let Some(top) = path.last() {
            orb(it, *top, at(r * 1.96, r * 1.5, r * 1.96), 11, color);
            for (sin, cos, _) in turns(9) {
                let foot = at(
                    top.x + sin * r,
                    if r > 0.15 { 0.0 } else { 1.2 + 0.1 * r },
                    cos * r,
                );
                it.bar(
                    foot,
                    at(top.x + sin * r, top.y, cos * r),
                    0.014,
                    4,
                    shade(color, 1.35),
                );
            }
            for (sin, cos, _) in turns(4) {
                orb(
                    it,
                    at(top.x + sin * r * 0.5, top.y + r * 0.7, cos * r * 0.5),
                    cube(0.06),
                    6,
                    WHITE,
                );
            }
        }
    }
    settle(it);
}

/// Pampas grass.
pub(crate) fn pampas_grass(it: &mut Solid, color: Color) {
    blades(
        it,
        Vec3::ZERO,
        34,
        (0.75, 0.9),
        0.035,
        [0.2, 0.28, 0.08, 1.0],
    );
    for (sin, cos, number) in turns(9) {
        let (out, high) = (
            0.2 + 0.06 * f32::from(number % 3),
            1.55 + 0.13 * f32::from(number * 2 % 5),
        );
        let top = at(sin * out, high, cos * out);
        it.bar(at(sin * 0.05, 0.1, cos * 0.05), top, 0.008, 4, CREAM);
        it.turned(
            (top, at(sin * 0.25, 1.0, cos * 0.25)),
            &[(-0.1, 0.01), (0.05, 0.05), (0.22, 0.06), (0.5, 0.008)],
            7,
            color,
        );
    }
    settle(it);
}

/// Reeds with brown heads.
pub(crate) fn reeds(it: &mut Solid, color: Color) {
    blades(it, Vec3::ZERO, 26, (0.4, 1.2), 0.035, color);
    for (sin, cos, number) in turns(8) {
        let (out, high) = (
            0.1 + 0.06 * f32::from(number % 4),
            1.2 + 0.1 * f32::from(number * 3 % 5),
        );
        it.bar(
            at(sin * out * 0.7, 0.0, cos * out * 0.7),
            at(sin * out, high, cos * out),
            0.007,
            5,
            color,
        );
        upright(
            it,
            at(sin * out, high - 0.02, cos * out),
            &[
                (0.0, 0.01),
                (0.02, 0.022),
                (0.15, 0.022),
                (0.17, 0.006),
                (0.24, 0.003),
            ],
            8,
            COCOA,
        );
    }
    settle(it);
}

/// Water lilies.
pub(crate) fn water_lilies(it: &mut Solid, color: Color) {
    for (x, z, size, turn) in [
        (-0.3, 0.1, 0.24, 0.4_f32),
        (0.18, 0.25, 0.2, 2.0),
        (0.28, -0.16, 0.26, 3.6),
        (-0.16, -0.28, 0.2, 5.0),
        (0.0, 0.0, 0.15, 1.1),
    ] {
        let pad: Vec<(f32, f32)> = (0..15_u8)
            .map(|step| {
                let (sin, cos) = (turn + 0.25 + f32::from(step) * 0.413).sin_cos();
                (sin * size, cos * size)
            })
            .chain([(0.0, 0.0)])
            .collect();
        fan(it, at(x, 0.012, z), &pad, 0.014, [0.07, 0.24, 0.06, 1.0]);
    }
    for (x, z, size) in [(-0.3, 0.1, 0.1), (0.26, -0.12, 0.12)] {
        for (count, out, lift) in [(9_u8, 1.0, 0.35), (7, 0.7, 0.75), (5, 0.35, 0.95)] {
            for (sin, cos, _) in turns(count) {
                leaf(
                    it,
                    at(x + sin * 0.01, 0.03, z + cos * 0.01),
                    at(
                        x + sin * size * out,
                        0.03 + size * lift,
                        z + cos * size * out,
                    ),
                    size * 0.5,
                    color,
                );
            }
        }
        orb(it, at(x, 0.06, z), cube(0.04), 7, YELLOW);
    }
    settle(it);
}

/// Red toadstools.
pub(crate) fn toadstools(it: &mut Solid, color: Color) {
    for (x, z, size) in [
        (0.0, 0.02, 1.0),
        (0.11, -0.04, 0.7),
        (-0.1, -0.05, 0.55),
        (-0.06, 0.1, 0.45),
    ] {
        upright(
            it,
            at(x, 0.0, z),
            &[
                (0.0, 0.022 * size),
                (0.03 * size, 0.018 * size),
                (0.14 * size, 0.014 * size),
            ],
            10,
            CREAM,
        );
        upright(
            it,
            at(x, 0.11 * size, z),
            &[
                (0.0, 0.07 * size),
                (0.012 * size, 0.075 * size),
                (0.04 * size, 0.06 * size),
                (0.065 * size, 0.03 * size),
                (0.072 * size, 0.004),
            ],
            14,
            color,
        );
        for (sin, cos, _) in turns(5) {
            orb(
                it,
                at(x + sin * 0.045 * size, 0.166 * size, z + cos * 0.045 * size),
                at(0.018 * size, 0.01 * size, 0.018 * size),
                5,
                WHITE,
            );
        }
    }
    blades(it, at(0.05, 0.0, 0.09), 7, (0.05, 0.09), 0.012, LEAF);
    settle(it);
}

/// A tumbleweed.
pub(crate) fn tumbleweed(it: &mut Solid, color: Color) {
    for turn in 0..15_u8 {
        let (a, b) = (f32::from(turn) * 0.83, f32::from(turn) * 1.37);
        let axis = at(a.sin() * b.cos(), b.sin(), a.cos() * b.cos());
        let size = 0.36 - 0.016 * f32::from(turn % 7);
        it.hoop(
            &round(at(0.0, 0.38, 0.0), axis, (size, size * 0.92), 13),
            0.008,
            4,
            shade(color, 0.7 + 0.15 * f32::from(turn % 4)),
        );
    }
    settle(it);
}

/// Sunflowers.
pub(crate) fn sunflowers(it: &mut Solid, color: Color) {
    for (x, z, high, turn) in [
        (-0.3, 0.05, 1.5, 0.2),
        (0.05, -0.05, 1.75, -0.1),
        (0.35, 0.08, 1.35, -0.3),
    ] {
        it.pipe(
            &[
                at(x, 0.0, z),
                at(x + 0.02, high * 0.5, z),
                at(x, high, z - 0.03),
            ],
            0.016,
            6,
            LEAF,
        );
        for (y, side) in [(0.4, 1.0), (0.55, -1.0), (0.72, 1.0)] {
            leaf(
                it,
                at(x, high * y, z),
                at(x + side * 0.26, high * y + 0.02, z - 0.08),
                0.18,
                LEAF,
            );
        }
        turned(it, at(x, high, z - 0.05), (Vec3::Y, turn), |it| {
            for (sin, cos, _) in turns(16) {
                petal(
                    it,
                    at(sin * 0.06, cos * 0.06, 0.0),
                    at(sin * 0.17, cos * 0.17, -0.02),
                    0.06,
                    color,
                );
            }
            it.turned(
                (at(0.0, 0.0, 0.015), -Vec3::Z),
                &[(0.0, 0.04), (0.02, 0.085), (0.04, 0.07)],
                14,
                COCOA,
            );
        });
    }
    settle(it);
}

/// Tulips.
pub(crate) fn tulips(it: &mut Solid, color: Color) {
    for (x, z, number) in each(5, 3) {
        let (x, z) = (x * 0.13 + 0.02 * f32::from(number % 3), z * 0.14);
        let high = 0.34 + 0.03 * f32::from(number * 7 % 4);
        let tone = [color, shade(color, 1.4), YELLOW, WHITE][usize::from(number * 5 % 4)];
        it.bar(at(x, 0.0, z), at(x, high, z), 0.006, 5, LEAF);
        upright(
            it,
            at(x, high, z),
            &[
                (0.0, 0.008),
                (0.015, 0.026),
                (0.045, 0.029),
                (0.07, 0.018),
                (0.072, 0.01),
            ],
            7,
            tone,
        );
        for side in [-1.0, 1.0] {
            leaf(
                it,
                at(x, 0.01, z),
                at(x + side * 0.07, high * 0.75, z + side * 0.03),
                0.04,
                LEAF,
            );
        }
    }
    settle(it);
}

/// Lavender.
pub(crate) fn lavender(it: &mut Solid, color: Color) {
    blades(
        it,
        Vec3::ZERO,
        24,
        (0.26, 0.3),
        0.014,
        [0.25, 0.32, 0.2, 1.0],
    );
    for (x, z, number) in each(6, 5) {
        let wobble = 0.012 * f32::from(number * 7 % 5);
        let (x, z) = (x * 0.06 + wobble, z * 0.065 - wobble);
        let top = at(x * 1.5, 0.42 + 0.018 * f32::from(number * 3 % 7), z * 1.5);
        it.bar(at(x * 0.4, 0.1, z * 0.4), top, 0.003, 3, LEAF);
        it.turned(
            (top, at(x, 1.0, z)),
            &[(-0.01, 0.006), (0.03, 0.013), (0.09, 0.01), (0.11, 0.002)],
            6,
            color,
        );
    }
    settle(it);
}

/// A hydrangea.
pub(crate) fn hydrangea(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.34, 0.0), at(0.84, 0.64, 0.8), 12, LEAF);
    for (sin, cos, number) in turns(11) {
        let (out, lift) = if number % 2 == 0 {
            (0.38, 0.36)
        } else {
            (0.26, 0.58)
        };
        ruffle(it, at(sin * out, lift, cos * out), 0.12, color);
        leaf(
            it,
            at(sin * 0.3, 0.3, cos * 0.3),
            at(sin * 0.5 + cos * 0.1, 0.22, cos * 0.5 - sin * 0.1),
            0.16,
            LEAF,
        );
    }
    ruffle(it, at(0.0, 0.68, 0.0), 0.13, shade(color, 1.2));
    settle(it);
}

/// A rose bush.
pub(crate) fn rose_bush(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(7) {
        let (out, high) = (
            0.22 + 0.06 * f32::from(number % 3),
            0.62 + 0.09 * f32::from(number * 3 % 4),
        );
        let top = at(sin * out, high, cos * out);
        it.pipe(
            &[
                at(sin * 0.03, 0.0, cos * 0.03),
                at(sin * out * 0.7, high * 0.5, cos * out * 0.7),
                top,
            ],
            0.01,
            5,
            [0.1, 0.16, 0.04, 1.0],
        );
        for (share, side) in [(0.35, 1.0), (0.5, -1.0), (0.65, 1.0), (0.8, -1.0)] {
            let from = at(sin * out * share, high * share, cos * out * share);
            leaf(
                it,
                from,
                from + at(cos * 0.13 * side, 0.03, -sin * 0.13 * side),
                0.08,
                LEAF,
            );
        }
        for (r, lift, n) in [(0.055, 0.0, 6_u8), (0.038, 0.018, 5), (0.018, 0.03, 4)] {
            for (s, c, _) in turns(n) {
                leaf(
                    it,
                    top + at(s * 0.006, lift * 0.5, c * 0.006),
                    top + at(s * r, lift + 0.035, c * r),
                    r * 1.1,
                    color,
                );
            }
        }
        orb(
            it,
            top + at(0.0, 0.02, 0.0),
            cube(0.045),
            7,
            shade(color, 0.7),
        );
    }
    settle(it);
}

/// Golden poppies.
pub(crate) fn poppies(it: &mut Solid, color: Color) {
    blades(
        it,
        Vec3::ZERO,
        30,
        (0.34, 0.16),
        0.02,
        [0.2, 0.3, 0.16, 1.0],
    );
    for (x, z, number) in each(4, 4) {
        let (x, z) = (
            x * 0.15 + 0.03 * f32::from(number % 3),
            z * 0.14 + 0.02 * f32::from(number % 2),
        );
        let high = 0.2 + 0.025 * f32::from(number * 5 % 4);
        it.bar(at(x * 0.7, 0.0, z * 0.7), at(x, high, z), 0.003, 4, LEAF);
        for (sin, cos, _) in turns(4) {
            leaf(
                it,
                at(x, high, z),
                at(x + sin * 0.045, high + 0.03, z + cos * 0.045),
                0.055,
                color,
            );
        }
        orb(it, at(x, high + 0.012, z), cube(0.014), 5, YELLOW);
    }
    settle(it);
}

/// Daisies.
pub(crate) fn daisies(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.1, 0.0), at(0.62, 0.24, 0.56), 11, LEAF);
    for (sin, cos, number) in turns(14) {
        let out = 0.08 + 0.065 * f32::from(number * 5 % 4);
        let middle = at(sin * out, 0.3 - out * 0.3, cos * out);
        it.bar(
            at(sin * out * 0.8, 0.1, cos * out * 0.8),
            middle,
            0.003,
            3,
            LEAF,
        );
        for (s, c, _) in turns(8) {
            petal_flat(
                it,
                middle + at(s * 0.01, 0.0, c * 0.01),
                middle + at(s * 0.042, 0.004, c * 0.042),
                0.02,
                color,
            );
        }
        orb(
            it,
            middle + at(0.0, 0.004, 0.0),
            at(0.024, 0.014, 0.024),
            6,
            YELLOW,
        );
    }
    settle(it);
}

/// Calla lilies.
pub(crate) fn calla_lilies(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(9) {
        let (out, high) = (
            0.14 + 0.05 * f32::from(number % 3),
            0.5 + 0.07 * f32::from(number * 2 % 4),
        );
        if number % 3 == 0 {
            for step in 0..2 {
                let shift = 0.1 * step as f32;
                thick_leaf(
                    it,
                    at(sin * 0.03, 0.0, cos * 0.03),
                    at(
                        sin * (out + 0.2) + shift,
                        high * 0.85,
                        cos * (out + 0.2) - shift,
                    ),
                    0.17,
                    LEAF,
                );
            }
        }
        let top = at(sin * out, high, cos * out);
        it.bar(at(sin * 0.03, 0.0, cos * 0.03), top, 0.009, 5, LEAF);
        it.turned(
            (top, at(sin * 0.4, 1.0, cos * 0.4)),
            &[
                (-0.02, 0.01),
                (0.06, 0.022),
                (0.12, 0.055),
                (0.13, 0.06),
                (0.125, 0.045),
                (0.05, 0.01),
            ],
            10,
            color,
        );
        it.turned(
            (top, at(sin * 0.4, 1.0, cos * 0.4)),
            &[(0.02, 0.008), (0.12, 0.006)],
            6,
            YELLOW,
        );
    }
    settle(it);
}

/// Cabbages in a row.
pub(crate) fn cabbages(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.04, 0.0), at(1.2, 0.08, 0.42), EARTH);
    for (x, _, _) in each(3, 1) {
        let x = x * 0.38;
        orb(it, at(x, 0.19, 0.0), cube(0.2), 11, shade(color, 1.35));
        for (count, out, lift) in [(8_u8, 0.19, 0.12), (6, 0.14, 0.22)] {
            for (sin, cos, _) in turns(count) {
                leaf(
                    it,
                    at(x + sin * 0.03, 0.08, cos * 0.03),
                    at(x + sin * out, 0.08 + lift, cos * out),
                    0.17,
                    color,
                );
            }
        }
    }
    settle(it);
}
