//! What stands at a filling station beside its pumps.

use super::bits::{
    BASIN, BLUE, BRASS, CONCRETE, DARK, GREEN, ORANGE, RED, YELLOW, each, gay, settle, turned,
    two_sided, upright,
};
use super::fits::{board_up, boxes, cans, labels, orbs, rings, rods, shelving};
use super::parts::{BARK, strewn, words};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A tall sign with fuel prices.
pub(crate) fn fuel_price_sign(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 1.9, 0.35, 0.7]]);
    boxes(
        it,
        STEEL,
        &[
            [0.7, 0.35, 0.0, 0.16, 4.9, 0.2],
            [-0.7, 0.35, 0.0, 0.16, 4.9, 0.2],
        ],
    );
    boxes(it, color, &[[0.0, 4.0, 0.0, 1.9, 1.2, 0.3]]);
    it.turned(
        (at(0.0, 4.6, -0.15), -Vec3::Z),
        &[(0.0, 0.42), (0.02, 0.42)],
        20,
        WHITE,
    );
    it.turned(
        (at(0.0, 4.4, -0.17), -Vec3::Z),
        &[(0.0, 0.2), (0.012, 0.2)],
        16,
        color,
    );
    two_sided(
        it,
        &[
            at(-0.17, 4.5, -0.183),
            at(0.17, 4.5, -0.183),
            at(0.0, 4.9, -0.183),
        ],
        color,
    );
    for (number, price) in ["459", "479", "499"].into_iter().enumerate() {
        let y = 3.55 - number as f32 * 0.56;
        boxes(it, DARK, &[[0.0, y - 0.24, 0.0, 1.66, 0.48, 0.26]]);
        words(it, at(-0.3, y, -0.136), 0.34, price, GLOW);
        labels(
            it,
            [WHITE, YELLOW, GREEN][number],
            &[[0.55, y, -0.133, 0.4, 0.3]],
        );
    }
}

/// A machine for air and water.
pub(crate) fn air_and_water_post(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.8, 0.12, 0.7]]);
    boxes(it, color, &[[0.0, 0.12, 0.0, 0.56, 1.3, 0.42]]);
    boxes(it, WHITE, &[[0.0, 1.42, 0.0, 0.6, 0.12, 0.46]]);
    words(it, at(0.0, 1.2, -0.214), 0.2, "AIR", WHITE);
    labels(it, DARK, &[[0.0, 0.92, -0.212, 0.3, 0.14]]);
    labels(it, STEEL, &[[0.15, 0.7, -0.212, 0.1, 0.1]]);
    rings(
        it,
        Vec3::X,
        (0.17, 0.016),
        RUBBER,
        &[[0.31, 0.8, 0.0], [0.34, 0.8, 0.0], [0.37, 0.8, 0.0]],
    );
    rings(
        it,
        Vec3::X,
        (0.15, 0.014),
        BLUE,
        &[[-0.31, 0.75, 0.0], [-0.34, 0.75, 0.0]],
    );
    it.pipe(
        &[
            at(0.37, 0.63, 0.0),
            at(0.42, 0.4, -0.1),
            at(0.36, 0.2, -0.24),
            at(0.2, 0.14, -0.3),
        ],
        0.014,
        6,
        RUBBER,
    );
    it.bar(at(0.2, 0.14, -0.3), at(0.12, 0.14, -0.33), 0.022, 8, BRASS);
    settle(it);
}

/// A bucket and wipers for car windows.
pub(crate) fn window_wash_stand(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.34, 0.75, 0.3]]);
    boxes(it, shade(color, 0.7), &[[0.0, 0.75, 0.0, 0.38, 0.05, 0.34]]);
    it.turned(
        (at(-0.07, 0.8, 0.0), Vec3::Y),
        &[(0.0, 0.1), (0.16, 0.12), (0.16, 0.1), (0.05, 0.09)],
        12,
        IRON,
    );
    cans(it, BASIN, &[[-0.07, 0.86, 0.0, 0.09, 0.05]]);
    rods(
        it,
        0.011,
        WOOD,
        &[
            [-0.07, 0.9, 0.0, -0.17, 1.35, 0.05],
            [-0.05, 0.9, 0.02, 0.03, 1.3, 0.06],
        ],
    );
    boxes(
        it,
        RUBBER,
        &[
            [-0.17, 1.34, 0.05, 0.24, 0.05, 0.05],
            [0.03, 1.3, 0.06, 0.22, 0.05, 0.05],
        ],
    );
    boxes(it, WHITE, &[[0.12, 0.8, 0.0, 0.1, 0.22, 0.2]]);
    labels(it, BLUE, &[[0.12, 0.93, -0.103, 0.07, 0.08]]);
    labels(it, WHITE, &[[0.0, 0.45, -0.153, 0.22, 0.26]]);
}

/// A large box that sells ice.
pub(crate) fn ice_box_outside(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.1, 0.0, 1.7, 1.75, 0.75]]);
    boxes(it, BLUE, &[[0.0, 1.85, 0.0, 1.74, 0.32, 0.78]]);
    words(it, at(0.0, 2.0, -0.396), 0.2, "ICE", WHITE);
    boxes(
        it,
        WHITE,
        &[
            [0.41, 0.2, -0.385, 0.78, 1.55, 0.03],
            [-0.41, 0.2, -0.385, 0.78, 1.55, 0.03],
        ],
    );
    boxes(
        it,
        STEEL,
        &[
            [0.06, 0.8, -0.42, 0.03, 0.4, 0.04],
            [-0.06, 0.8, -0.42, 0.03, 0.4, 0.04],
        ],
    );
    for side in [-0.41_f32, 0.41] {
        words(it, at(side, 1.15, -0.404), 0.22, "ICE", BLUE);
        for number in 0..5_u8 {
            let (x, y) = strewn(number);
            labels(
                it,
                shade(BLUE, 2.5),
                &[[side + x * 0.5 - 0.25, 0.4 + y * 0.45, -0.403, 0.1, 0.1]],
            );
        }
    }
    boxes(
        it,
        IRON,
        &[
            [0.75, 0.0, 0.3, 0.1, 0.1, 0.1],
            [-0.75, 0.0, 0.3, 0.1, 0.1, 0.1],
            [0.75, 0.0, -0.3, 0.1, 0.1, 0.1],
            [-0.75, 0.0, -0.3, 0.1, 0.1, 0.1],
        ],
    );
}

/// A vacuum cleaner for cars.
pub(crate) fn car_vacuum(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.42, 0.12]]);
    cans(it, color, &[[0.0, 0.12, 0.0, 0.27, 0.95]]);
    upright(
        it,
        at(0.0, 1.07, 0.0),
        &[(0.0, 0.28), (0.04, 0.28), (0.2, 0.2), (0.26, 0.08)],
        16,
        STEEL,
    );
    boxes(it, DARK, &[[0.0, 0.7, -0.27, 0.2, 0.26, 0.03]]);
    labels(it, WHITE, &[[0.0, 0.86, -0.288, 0.18, 0.05]]);
    rods(
        it,
        0.03,
        STEEL,
        &[
            [0.0, 1.3, 0.0, 0.0, 2.05, 0.0],
            [0.0, 2.05, 0.0, 0.6, 2.1, 0.0],
        ],
    );
    rods(
        it,
        0.035,
        RUBBER,
        &[
            [0.6, 2.08, 0.0, 0.68, 1.6, -0.05],
            [0.68, 1.6, -0.05, 0.6, 0.8, -0.1],
            [0.6, 0.8, -0.1, 0.5, 0.42, -0.15],
            [0.5, 0.42, -0.15, 0.38, 0.42, -0.17],
            [0.38, 0.42, -0.17, 0.3, 0.85, -0.17],
        ],
    );
    orbs(
        it,
        RUBBER,
        &[
            [0.68, 1.6, -0.05, 0.07, 0.07, 0.07],
            [0.5, 0.42, -0.15, 0.07, 0.07, 0.07],
            [0.38, 0.42, -0.17, 0.07, 0.07, 0.07],
        ],
    );
    words(it, at(0.0, 0.45, -0.275), 0.13, "VAC", DARK);
}

/// Brushes of a car wash.
pub(crate) fn car_wash_arch(it: &mut Solid, color: Color) {
    boxes(
        it,
        STEEL,
        &[
            [1.75, 0.0, 0.0, 0.25, 2.9, 0.6],
            [-1.75, 0.0, 0.0, 0.25, 2.9, 0.6],
        ],
    );
    boxes(it, color, &[[0.0, 2.7, 0.0, 3.75, 0.5, 0.7]]);
    words(it, at(0.0, 2.95, -0.356), 0.3, "CAR WASH", WHITE);
    for x in [-1.25_f32, 1.25] {
        cans(it, BLUE, &[[x, 0.25, 0.0, 0.1, 2.0]]);
        for level in 0..9_u8 {
            let tone = if level % 2 == 0 { RED } else { BLUE };
            it.turned(
                (at(x, 0.3 + f32::from(level) * 0.215, 0.0), Vec3::Y),
                &[(0.0, 0.12), (0.03, 0.36), (0.16, 0.36), (0.19, 0.12)],
                14,
                tone,
            );
        }
    }
    for (x, _, number) in each(11, 1) {
        let tone = if number % 2 == 0 { BLUE } else { RED };
        boxes(it, tone, &[[x * 0.15, 1.75, 0.2, 0.11, 0.95, 0.02]]);
    }
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 3.9, 0.05, 1.5]]);
    boxes(
        it,
        YELLOW,
        &[
            [1.45, 0.05, -0.5, 0.08, 0.12, 0.5],
            [-1.45, 0.05, -0.5, 0.08, 0.12, 0.5],
        ],
    );
}

/// A stand with motor oil.
pub(crate) fn oil_can_shelf(it: &mut Solid, color: Color) {
    shelving(it, (1.0, 1.5, 0.42), 4, color);
    boxes(it, color, &[[0.0, 1.5, 0.0, 1.04, 0.22, 0.46]]);
    words(it, at(0.0, 1.61, -0.233), 0.15, "OIL", WHITE);
    for level in 0..3_u8 {
        let y = board_up(1.5, 4, level);
        for (x, _, number) in each(6, 1) {
            let tone = gay(number / 2 + level);
            boxes(it, tone, &[[x * 0.15, y, -0.04, 0.11, 0.22, 0.2]]);
            boxes(
                it,
                DARK,
                &[[x * 0.15 - 0.02, y + 0.22, -0.04, 0.035, 0.03, 0.035]],
            );
            labels(it, WHITE, &[[x * 0.15, y + 0.1, -0.143, 0.07, 0.09]]);
        }
    }
}

/// Bundles of firewood for sale.
pub(crate) fn firewood_stand(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.62, 0.0, 0.0, 0.05, 1.5, 0.5],
            [-0.62, 0.0, 0.0, 0.05, 1.5, 0.5],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.0, 0.1, 0.0, 1.24, 0.04, 0.5],
            [0.0, 0.74, 0.0, 1.24, 0.04, 0.5],
            [0.0, 1.46, 0.0, 1.28, 0.05, 0.54],
        ],
    );
    labels(it, WHITE, &[[0.0, 1.36, -0.26, 0.8, 0.18]]);
    words(it, at(0.0, 1.36, -0.266), 0.12, "WOOD", RED);
    for (x, y, bundle) in each(3, 2) {
        let (x, y) = (x * 0.39, 0.3 + (y + 0.5) * 0.64);
        for (u, v, number) in each(3, 3) {
            let turn = f32::from(number + bundle) * 0.3;
            turned(
                it,
                at(x + u * 0.11, y + v * 0.11, 0.0),
                (Vec3::Z, turn),
                |it| {
                    it.turned(
                        (at(0.0, 0.0, -0.2), Vec3::Z),
                        &[(0.0, 0.062), (0.4, 0.062)],
                        5,
                        if number % 2 == 0 {
                            color
                        } else {
                            shade(BARK, 1.6)
                        },
                    );
                },
            );
        }
        boxes(it, ORANGE, &[[x, y - 0.175, -0.1, 0.35, 0.35, 0.01]]);
    }
}
