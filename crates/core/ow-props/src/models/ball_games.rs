//! Goals, nets, fences and benches of ball games.

use super::bits::{
    BLUE, BRASS, ORANGE, bowl, corners, cube, each, fan, gable, orb, rod, settle, slab, turned,
    turns, two_sided, upright, wheel,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A soccer goal with a net.
pub(crate) fn soccer_goal(it: &mut Solid, color: Color) {
    for x in [-1.83, 1.83] {
        rod(it, at(x, 0.0, 0.0), at(x, 1.83, 0.0), 0.05, color);
        it.pipe(
            &[
                at(x, 1.8, 0.0),
                at(x, 1.78, 0.5),
                at(x, 0.03, 1.4),
                at(x, 0.03, 0.0),
            ],
            0.022,
            6,
            color,
        );
    }
    rod(it, at(-1.87, 1.83, 0.0), at(1.87, 1.83, 0.0), 0.05, color);
    rod(it, at(-1.83, 0.03, 1.4), at(1.83, 0.03, 1.4), 0.022, color);
    let thread = [0.7, 0.72, 0.74, 1.0];
    let back = |up: f32| {
        if up > 1.0 {
            at(0.0, 1.78, (1.5 - up) * 1.0)
        } else {
            at(0.0, 0.03 + 1.75 * up, 1.4 - 0.9 * up)
        }
    };
    for (x, _, _) in each(21, 1) {
        let aside = Vec3::X * (x * 0.18);
        it.bar(back(0.0) + aside, back(1.0) + aside, 0.005, 3, thread);
        it.bar(
            back(1.0) + aside,
            at(0.0, 1.8, 0.0) + aside,
            0.005,
            3,
            thread,
        );
    }
    for step in 1..11_u8 {
        let up = f32::from(step) / 10.0;
        let place = back(up);
        it.bar(
            place - Vec3::X * 1.83,
            place + Vec3::X * 1.83,
            0.005,
            3,
            thread,
        );
        for x in [-1.83, 1.83] {
            it.bar(
                at(x, place.y, place.z),
                at(x, place.y, 0.0),
                0.005,
                3,
                thread,
            );
        }
    }
    for step in 1..7_u8 {
        let share = f32::from(step) / 7.0;
        for x in [-1.83, 1.83] {
            let z = 1.4 * share;
            let high = if z < 0.5 {
                1.78
            } else {
                0.03 + (1.4 - z) / 0.9 * 1.75
            };
            it.bar(at(x, 0.03, z), at(x, high, z), 0.005, 3, thread);
        }
    }
}

/// Goal posts for football.
pub(crate) fn field_goal_posts(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(0.0, 0.0, 1.9),
            at(0.0, 2.2, 1.9),
            at(0.0, 2.75, 1.65),
            at(0.0, 3.0, 1.0),
            at(0.0, 3.05, 0.0),
        ],
        0.1,
        12,
        color,
    );
    rod(it, at(-2.82, 3.05, 0.0), at(2.82, 3.05, 0.0), 0.08, color);
    for x in [-2.82, 2.82] {
        rod(it, at(x, 3.05, 0.0), at(x, 8.5, 0.0), 0.06, color);
        two_sided(
            it,
            &[at(x, 8.45, 0.0), at(x, 8.35, 0.0), at(x + 0.3, 8.4, 0.05)],
            ORANGE,
        );
    }
    upright(it, at(0.0, 0.0, 1.9), &[(0.0, 0.3), (1.8, 0.3)], 16, BLUE);
}

/// A tennis net.
pub(crate) fn tennis_net(it: &mut Solid, color: Color) {
    for x in [-3.2, 3.2] {
        rod(
            it,
            at(x, 0.0, 0.0),
            at(x, 1.07, 0.0),
            0.045,
            [0.04, 0.16, 0.1, 1.0],
        );
        orb(it, at(x, 1.08, 0.0), cube(0.1), 9, BRASS);
    }
    let high = |x: f32| 0.91 + 0.14 * (x / 3.2) * (x / 3.2);
    let place = |step: u8| -3.2 + 6.4 * f32::from(step) / 40.0;
    for step in 0..41_u8 {
        let x = place(step);
        it.bar(at(x, 0.03, 0.0), at(x, high(x), 0.0), 0.006, 3, color);
    }
    for row in 0..8_u8 {
        let share = 0.03 + f32::from(row) * 0.125;
        for part in 0..4_u8 {
            let (a, b) = (place(part * 10), place(part * 10 + 10));
            it.bar(
                at(a, high(a) * share, 0.0),
                at(b, high(b) * share, 0.0),
                0.006,
                3,
                color,
            );
        }
    }
    for step in 0..8_u8 {
        let (a, b) = (place(step * 5), place(step * 5 + 5));
        let (top_a, top_b) = (high(a), high(b));
        for z in [-0.012, 0.012] {
            it.face_from(
                at(a, top_a - 0.03, -z * 5.0),
                &[
                    at(a, top_a - 0.07, z),
                    at(b, top_b - 0.07, z),
                    at(b, top_b, z),
                    at(a, top_a, z),
                ],
                WHITE,
            );
        }
    }
    slab(it, at(0.0, 0.45, 0.0), at(0.05, 0.9, 0.03), WHITE);
}

/// A high chair for a tennis umpire.
pub(crate) fn umpire_chair(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.45, 0.5) {
        rod(it, at(x, 0.0, z), at(x * 0.62, 1.55, z * 0.5), 0.025, color);
    }
    for step in 0..5_u8 {
        let up = 0.25 + 0.27 * f32::from(step);
        let share = up / 1.55;
        let (x, z) = (0.45 * (1.0 - 0.38 * share), -0.5 * (1.0 - 0.5 * share));
        slab(it, at(0.0, up, z), at(x * 2.0, 0.03, 0.1), WOOD);
    }
    slab(it, at(0.0, 1.57, 0.0), at(0.62, 0.05, 0.56), WOOD);
    for up in [1.75, 1.9, 2.05] {
        slab(it, at(0.0, up, 0.27), at(0.58, 0.1, 0.025), WOOD);
    }
    for x in [-0.29, 0.29] {
        it.pipe(&[at(x, 1.55, 0.28), at(x, 2.9, 0.3)], 0.018, 7, color);
        it.pipe(
            &[at(x, 1.58, -0.24), at(x, 1.82, -0.24), at(x, 1.84, 0.26)],
            0.018,
            7,
            color,
        );
    }
    slab(it, at(0.0, 1.85, -0.27), at(0.62, 0.02, 0.24), WOOD);
    gable(it, at(0.0, 2.88, 0.05), (0.95, 0.2, 0.9), WHITE);
    settle(it);
}

/// A tall fence behind home plate.
pub(crate) fn batting_backstop(it: &mut Solid, color: Color) {
    let posts = [
        at(-3.0, 0.0, -1.3),
        at(-1.2, 0.0, 0.0),
        at(1.2, 0.0, 0.0),
        at(3.0, 0.0, -1.3),
    ];
    for post in posts {
        rod(it, post, post + Vec3::Y * 3.6, 0.045, color);
    }
    for pair in posts.windows(2) {
        let &[a, b] = pair else { continue };
        for up in [1.0, 2.3, 3.55] {
            rod(it, a + Vec3::Y * up, b + Vec3::Y * up, 0.025, color);
        }
        let (along, long) = ((b - a).normalize_or(Vec3::X), (b - a).length());
        let middle = (a + b) * 0.5;
        turned(
            it,
            middle + Vec3::Y * 0.5,
            (Vec3::Y, -along.z.atan2(along.x)),
            |it| slab(it, Vec3::ZERO, at(long, 0.95, 0.06), [0.05, 0.16, 0.1, 1.0]),
        );
        for step in 0..15_u8 {
            for turn in [false, true] {
                let from = -2.5 + f32::from(step) * 0.34;
                let (low, high) = (from.max(0.0), (from + 2.5).min(long));
                if high > low {
                    let place = |x: f32| {
                        a + along * (if turn { long - x } else { x }) + Vec3::Y * (1.02 + x - from)
                    };
                    it.bar(place(low), place(high), 0.006, 3, color);
                }
            }
        }
    }
}

/// Home plate with two boxes.
pub(crate) fn home_plate(it: &mut Solid, color: Color) {
    let plate = [
        (-0.216, -0.216),
        (0.216, -0.216),
        (0.216, 0.0),
        (0.0, 0.216),
        (-0.216, 0.0),
    ];
    fan(it, at(0.0, 0.02, 0.0), &plate, 0.04, color);
    for x in [-0.98, 0.98] {
        for z in [-0.9, 0.9] {
            it.block(at(x, 0.01, z), at(1.2, 0.02, 0.07), WHITE);
        }
        for side in [-0.58, 0.58] {
            it.block(at(x + side, 0.01, 0.0), at(0.07, 0.02, 1.8), WHITE);
        }
    }
}

/// A machine that throws baseballs.
pub(crate) fn pitching_machine(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        rod(
            it,
            at(0.0, 0.85, 0.0),
            at(sin * 0.6, 0.0, cos * 0.6),
            0.025,
            IRON,
        );
    }
    it.bevelled(at(0.0, 0.95, 0.05), at(0.26, 0.22, 0.5), 0.03, color);
    for side in [-1.0_f32, 1.0] {
        wheel(it, at(0.0, 1.06 + side * 0.24, -0.12), (0.19, 0.11), WHITE);
        it.turned(
            (at(0.09, 1.06 + side * 0.24, -0.12), Vec3::X),
            &[(0.0, 0.08), (0.2, 0.08)],
            12,
            IRON,
        );
    }
    it.pipe(
        &[
            at(0.0, 1.06, 0.02),
            at(0.0, 1.1, 0.4),
            at(0.0, 1.35, 0.65),
            at(0.0, 1.55, 0.68),
        ],
        0.05,
        9,
        STEEL,
    );
    bowl(it, at(0.0, 1.5, 0.68), (0.22, 0.16), color);
    for (x, z) in [
        (0.0, 0.0),
        (0.08, 0.05),
        (-0.08, 0.04),
        (0.02, -0.09),
        (-0.03, 0.11),
    ] {
        orb(it, at(x, 1.65, 0.68 + z), cube(0.075), 8, WHITE);
    }
    settle(it);
}

/// Rows of benches for watching.
pub(crate) fn grandstand(it: &mut Solid, color: Color) {
    for row in 0..5_u8 {
        let (up, back) = (0.42 + 0.3 * f32::from(row), 0.65 * f32::from(row) - 1.35);
        slab(it, at(0.0, up, back), at(4.5, 0.045, 0.26), color);
        slab(
            it,
            at(0.0, up - 0.24, back + 0.36),
            at(4.5, 0.035, 0.36),
            shade(color, 0.85),
        );
    }
    for (x, _, _) in each(4, 1) {
        let x = x * 1.4;
        rod(it, at(x, 0.06, -1.5), at(x, 0.06, 1.65), 0.03, color);
        rod(it, at(x, 0.1, -1.4), at(x, 1.5, 1.4), 0.03, color);
        for row in 1..5_u8 {
            let (up, back) = (0.4 + 0.3 * f32::from(row), 0.65 * f32::from(row) - 1.35);
            rod(it, at(x, 0.05, back), at(x, up, back), 0.025, color);
        }
        rod(it, at(x, 0.05, 1.6), at(x, 2.45, 1.6), 0.025, color);
    }
    for up in [1.75, 2.1, 2.45] {
        rod(it, at(-2.25, up, 1.6), at(2.25, up, 1.6), 0.02, color);
    }
    settle(it);
}
