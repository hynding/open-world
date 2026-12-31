//! What stands along streets and in parks. Each stands on the ground at zero, with its front
//! away from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

/// Planks that have been out in the weather.
const PLANK: Color = [0.3, 0.17, 0.085, 1.0];
/// Glass, as seen from the street.
const PANE: Color = [0.23, 0.33, 0.37, 1.0];
/// The dark glass over a display.
const SCREEN: Color = [0.015, 0.022, 0.026, 1.0];
/// Concrete.
const CONCRETE: Color = [0.4, 0.39, 0.36, 1.0];
/// The red of signs.
const RED: Color = [0.5, 0.013, 0.018, 1.0];
/// Yellow paint.
const YELLOW: Color = [0.62, 0.41, 0.03, 1.0];

/// The strokes of a letter that [`letters`] can write: the top, the middle and the bottom bar,
/// the upper and the lower half of its left and of its right side, and a stem in the middle.
fn strokes(letter: char) -> [bool; 8] {
    let named = match letter {
        'S' => "tmbLr",
        'T' => "ti",
        'O' => "tbLlRr",
        'P' => "tmLlR",
        'B' => "tmbLlRr",
        'U' => "bLlRr",
        _ => "",
    };
    ['t', 'm', 'b', 'L', 'l', 'R', 'r', 'i'].map(|stroke| named.contains(stroke))
}

/// Writes a word on a side that faces forward, its middle at `middle` and its letters `high`
/// metres high.
fn letters(it: &mut Solid, middle: Vec3, high: f32, word: &str, color: Color) {
    let (wide, thick) = (high * 0.56, high * 0.17);
    let step = wide + high * 0.2;
    let count = word.chars().count() as f32;
    for (number, letter) in word.chars().enumerate() {
        // Whoever reads it looks the other way, so the word runs to their right.
        let x = middle.x + step * ((count - 1.0) * 0.5 - number as f32);
        let bar = |up: f32| (at(0.0, up, 0.0), at(wide, thick, 0.004));
        let side = |out: f32, up: f32| {
            (
                at(out * (wide - thick) * 0.5, up * high * 0.25, 0.0),
                at(thick, high * 0.5, 0.0036),
            )
        };
        let edge = (high - thick) * 0.5;
        let all = [
            bar(edge),
            bar(0.0),
            bar(-edge),
            side(1.0, 1.0),
            side(1.0, -1.0),
            side(-1.0, 1.0),
            side(-1.0, -1.0),
            (Vec3::ZERO, at(thick, high, 0.0036)),
        ];
        for (is_there, (place, size)) in strokes(letter).into_iter().zip(all) {
            if is_there {
                it.block(at(x, middle.y, middle.z) + place, size, color);
            }
        }
    }
}

/// A round foot bolted to the ground.
fn foot(it: &mut Solid, middle: Vec3, radius: f32, color: Color) {
    let rims = [(0.0, radius), (0.014, radius), (0.02, radius * 0.92)];
    it.turned((middle, Vec3::Y), &rims, 10, color);
    for bolt in round(
        middle + Vec3::Y * 0.02,
        Vec3::Y,
        (radius * 0.72, radius * 0.72),
        4,
    ) {
        it.bevelled(bolt + Vec3::Y * 0.006, at(0.018, 0.012, 0.018), 0.003, IRON);
    }
}

pub(crate) fn bench(it: &mut Solid, color: Color) {
    // Slats across two cast ends with arms.
    for (number, z) in [-0.2, -0.105, -0.01, 0.085].into_iter().enumerate() {
        let tone = shade(color, 0.92 + 0.08 * (number % 3) as f32);
        it.bevelled(at(0.0, 0.445, z), at(1.7, 0.032, 0.082), 0.007, tone);
    }
    let leans = Quat::from_axis_angle(Vec3::X, 0.2);
    for (number, (y, z)) in [(0.56, 0.162), (0.675, 0.186), (0.79, 0.21)]
        .into_iter()
        .enumerate()
    {
        let tone = shade(color, 1.0 - 0.07 * (number % 2) as f32);
        it.placed(at(0.0, y, z), leans, |it| {
            it.bevelled(Vec3::ZERO, at(1.7, 0.09, 0.03), 0.007, tone);
        });
    }
    for x in [-0.68, 0.68] {
        let back = [
            at(x, 0.0, 0.25),
            at(x, 0.2, 0.17),
            at(x, 0.42, 0.155),
            at(x, 0.62, 0.198),
            at(x, 0.84, 0.246),
        ];
        it.pipe(&back, 0.021, 6, IRON);
        let front = [
            at(x, 0.0, -0.24),
            at(x, 0.2, -0.19),
            at(x, 0.42, -0.215),
            at(x, 0.58, -0.225),
            at(x, 0.655, -0.18),
            at(x, 0.66, 0.0),
            at(x, 0.63, 0.19),
        ];
        it.pipe(&front, 0.019, 6, IRON);
        it.bar(at(x, 0.412, -0.21), at(x, 0.412, 0.16), 0.017, 6, IRON);
        for z in [-0.24, 0.25] {
            it.bevelled(at(x, 0.01, z), at(0.075, 0.02, 0.05), 0.005, IRON);
        }
    }
}

pub(crate) fn litter_bin(it: &mut Solid, color: Color) {
    let up = |y: f32| (at(0.0, y, 0.0), Vec3::Y);
    let inner = [(0.0, 0.19), (0.7, 0.21)];
    it.turned(up(0.03), &inner, 14, shade(color, 0.3));
    // Slats of steel round a drum, held by three hoops.
    for place in round(at(0.0, 0.38, 0.0), Vec3::Y, (0.232, 0.232), 18) {
        let turn = Quat::from_axis_angle(Vec3::Y, place.x.atan2(place.z));
        it.placed(place, turn, |it| {
            it.block(Vec3::ZERO, at(0.052, 0.7, 0.01), color);
        });
    }
    for y in [0.045, 0.39, 0.715] {
        let ring = [(0.0, 0.222), (0.0, 0.248), (0.034, 0.248), (0.034, 0.222)];
        for pair in ring.windows(2) {
            if let [low, high] = pair {
                it.band(up(y), (*low, *high), 18, shade(color, 0.75));
            }
        }
    }
    for foot in round(at(0.0, 0.02, 0.0), Vec3::Y, (0.17, 0.17), 4) {
        it.bevelled(foot, at(0.05, 0.05, 0.05), 0.006, IRON);
    }
    // A lid on four short posts, open all round to throw things in.
    for post in round(at(0.0, 0.8, 0.0), Vec3::Y, (0.2, 0.2), 4) {
        it.bar(post - Vec3::Y * 0.06, post + Vec3::Y * 0.05, 0.013, 6, IRON);
    }
    let lid = [
        (0.0, 0.262),
        (0.018, 0.272),
        (0.036, 0.262),
        (0.08, 0.19),
        (0.105, 0.09),
        (0.11, 0.0),
    ];
    it.turned(up(0.84), &lid, 18, shade(color, 0.85));
    it.bevelled(
        at(0.0, 0.42, -0.243),
        at(0.13, 0.13, 0.012),
        0.003,
        shade(WHITE, 0.9),
    );
}

pub(crate) fn hydrant(it: &mut Solid, color: Color) {
    let up = |y: f32| (at(0.0, y, 0.0), Vec3::Y);
    let body = [
        (0.0, 0.15),
        (0.035, 0.15),
        (0.045, 0.11),
        (0.1, 0.1),
        (0.42, 0.1),
        (0.47, 0.115),
        (0.475, 0.138),
        (0.5, 0.138),
    ];
    it.turned(up(0.0), &body, 14, color);
    let top = shade(color, 1.15);
    let bonnet = [
        (0.0, 0.138),
        (0.022, 0.138),
        (0.03, 0.118),
        (0.09, 0.105),
        (0.14, 0.07),
        (0.165, 0.034),
    ];
    it.turned(up(0.506), &bonnet, 14, top);
    it.turned(up(0.668), &[(0.0, 0.032), (0.08, 0.026)], 5, top);
    for (y, out) in [(0.042, 0.13), (0.506, 0.124)] {
        for bolt in round(at(0.0, y, 0.0), Vec3::Y, (out, out), 8) {
            it.turned(
                (bolt - Vec3::Y * 0.015, Vec3::Y),
                &[(0.0, 0.011), (0.04, 0.011)],
                6,
                shade(color, 0.6),
            );
        }
    }
    // A cap for a hose on either side and the large one to the front, each on its chain.
    let cap = |it: &mut Solid, way: Vec3, reach: f32, radius: f32| {
        let rims = [
            (0.08, radius * 0.86),
            (reach - 0.045, radius * 0.86),
            (reach - 0.043, radius * 1.06),
            (reach - 0.012, radius * 1.06),
            (reach - 0.01, radius * 0.45),
            (reach, radius * 0.45),
        ];
        it.turned((at(0.0, 0.37, 0.0), way), &rims, 10, top);
        let from = at(0.0, 0.34, 0.0) + way * (reach - 0.03) - Vec3::Y * (radius * 0.7);
        let to = at(0.0, 0.2, 0.0) + way * 0.1;
        let middle = (from + to) * 0.5 - Vec3::Y * 0.04;
        it.pipe(&[from, middle, to], 0.0055, 4, IRON);
    };
    cap(it, Vec3::X, 0.17, 0.052);
    cap(it, -Vec3::X, 0.17, 0.052);
    cap(it, -Vec3::Z, 0.19, 0.074);
}

pub(crate) fn letter_box(it: &mut Solid, color: Color) {
    for (x, z) in [(-0.21, -0.19), (0.21, -0.19), (-0.21, 0.19), (0.21, 0.19)] {
        it.bevelled(at(x, 0.09, z), at(0.055, 0.18, 0.055), 0.006, color);
        it.bevelled(
            at(x, 0.012, z),
            at(0.085, 0.024, 0.085),
            0.006,
            shade(color, 0.6),
        );
    }
    it.bevelled(at(0.0, 0.57, 0.0), at(0.53, 0.83, 0.48), 0.012, color);
    // The top is half a barrel.
    let mut arch: Vec<(f32, f32)> = (0..=12_u8)
        .map(|step| {
            let (sin, cos) = (f32::from(step) / 12.0 * TAU * 0.5).sin_cos();
            (0.24 * cos, 0.275 * sin)
        })
        .collect();
    arch.push((0.0, -0.02));
    it.placed(
        at(0.0, 0.975, 0.0),
        Quat::from_axis_angle(Vec3::Y, TAU * 0.25),
        |it| it.plate(Vec3::ZERO, &arch, 0.53, (color, color)),
    );
    // The door one pulls down, with its handle, and a label on the front.
    it.placed(
        at(0.0, 1.105, -0.216),
        Quat::from_axis_angle(Vec3::X, 0.52),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.44, 0.17, 0.02), 0.006, shade(color, 0.75));
            it.bevelled(at(0.0, 0.05, -0.02), at(0.3, 0.026, 0.03), 0.008, STEEL);
        },
    );
    let front = -0.241;
    it.block(at(0.0, 0.76, front), at(0.42, 0.13, 0.004), WHITE);
    it.block(
        at(0.0, 0.79, front),
        at(0.34, 0.024, 0.006),
        shade(color, 0.8),
    );
    it.block(at(0.06, 0.75, front), at(0.22, 0.012, 0.006), IRON);
    it.block(at(0.08, 0.725, front), at(0.18, 0.012, 0.006), IRON);
    it.bevelled(
        at(0.0, 0.41, front),
        at(0.42, 0.38, 0.012),
        0.004,
        shade(color, 0.88),
    );
    it.bevelled(at(-0.16, 0.44, -0.25), at(0.03, 0.045, 0.014), 0.004, STEEL);
}

pub(crate) fn parking_meter(it: &mut Solid, color: Color) {
    foot(it, Vec3::ZERO, 0.075, STEEL);
    it.bar(at(0.0, 0.01, 0.0), at(0.0, 1.05, 0.0), 0.028, 10, STEEL);
    let up = (at(0.0, 1.03, 0.0), Vec3::Y);
    let neck = [(0.0, 0.034), (0.03, 0.04), (0.06, 0.055)];
    it.turned(up, &neck, 10, color);
    it.bevelled(at(0.0, 1.17, 0.0), at(0.165, 0.18, 0.11), 0.022, color);
    // A dome with a screen in it.
    let mut dome: Vec<(f32, f32)> = (0..=10_u8)
        .map(|step| {
            let (sin, cos) = (f32::from(step) / 10.0 * TAU * 0.5).sin_cos();
            (0.085 * cos, 0.15 * sin)
        })
        .collect();
    dome.push((0.0, -0.01));
    it.plate(at(0.0, 1.25, 0.0), &dome, 0.092, (color, shade(color, 1.4)));
    let glass: Vec<(f32, f32)> = dome.iter().map(|(x, y)| (x * 0.76, y * 0.76)).collect();
    it.plate(at(0.0, 1.262, 0.0), &glass, 0.1, (SCREEN, SCREEN));
    it.block(
        at(0.0, 1.29, -0.051),
        at(0.07, 0.032, 0.003),
        [0.3, 0.42, 0.28, 1.0],
    );
    let front = -0.056;
    it.block(at(-0.04, 1.2, front), at(0.022, 0.045, 0.006), STEEL);
    it.block(at(-0.04, 1.2, front), at(0.004, 0.03, 0.009), RUBBER);
    it.block(at(0.035, 1.205, front), at(0.055, 0.035, 0.006), WHITE);
    for x in [0.02, 0.05] {
        it.block(
            at(x, 1.155, front),
            at(0.02, 0.018, 0.012),
            [0.05, 0.35, 0.1, 1.0],
        );
    }
    it.turned(
        (at(0.0, 1.115, -0.05), -Vec3::Z),
        &[(0.0, 0.016), (0.014, 0.014)],
        8,
        STEEL,
    );
}

pub(crate) fn bus_shelter(it: &mut Solid, color: Color) {
    // A frame of round posts under a roof that slopes to the back.
    let (wide, back, front) = (3.3, 0.58, -0.55);
    for x in [-1.6, 0.0, 1.6] {
        it.bar(at(x, 0.0, back), at(x, 2.36, back), 0.038, 9, color);
        foot(it, at(x, 0.0, back), 0.085, STEEL);
    }
    for x in [-1.6, 1.6] {
        let arm = [at(x, 2.2, back), at(x, 2.3, 0.2), at(x, 2.36, front)];
        it.pipe(&arm, 0.028, 7, color);
    }
    it.placed(
        at(0.0, 2.41, -0.02),
        Quat::from_axis_angle(Vec3::X, -0.05),
        |it| {
            it.bevelled(Vec3::ZERO, at(3.4, 0.05, 1.3), 0.012, color);
            it.bevelled(
                at(0.0, -0.005, -0.645),
                at(3.4, 0.13, 0.035),
                0.01,
                [0.045, 0.1, 0.3, 1.0],
            );
        },
    );
    letters(it, at(-1.35, 2.44, -0.685), 0.075, "BUS", WHITE);
    // Panes of glass between rails.
    for x in [-0.8, 0.8] {
        for y in [0.68, 1.62] {
            it.block(at(x, y, back), at(1.48, 0.88, 0.012), PANE);
        }
    }
    for y in [0.21, 1.15, 2.09] {
        it.bar(
            at(-wide * 0.485, y, back),
            at(wide * 0.485, y, back),
            0.018,
            6,
            color,
        );
    }
    // One end has a poster in a case.
    it.bevelled(at(1.6, 1.2, 0.0), at(0.09, 1.75, 0.95), 0.015, color);
    for (x, tint) in [
        (1.553, [0.62, 0.26, 0.04, 1.0]),
        (1.647, [0.03, 0.3, 0.36, 1.0]),
    ] {
        it.block(at(x, 1.2, 0.0), at(0.006, 1.6, 0.8), tint);
        it.block(at(x, 1.42, 0.05), at(0.01, 0.5, 0.45), WHITE);
        it.block(at(x, 0.78, 0.0), at(0.01, 0.09, 0.62), WHITE);
        it.block(at(x, 0.62, 0.08), at(0.01, 0.05, 0.46), WHITE);
    }
    // The timetable, and a seat of three slats.
    it.block(at(-1.1, 1.45, back - 0.02), at(0.4, 0.56, 0.02), WHITE);
    for row in 0..5_u8 {
        let y = 1.64 - 0.09 * f32::from(row);
        it.block(at(-1.1, y, back - 0.032), at(0.32, 0.03, 0.006), IRON);
    }
    for z in [0.14, 0.27, 0.4] {
        it.bevelled(at(-0.15, 0.46, z), at(2.4, 0.034, 0.11), 0.008, PLANK);
    }
    for x in [-1.15, 0.0, 0.85] {
        it.bar(at(x, 0.0, 0.3), at(x, 0.43, 0.3), 0.025, 8, color);
        it.bevelled(at(x, 0.43, 0.27), at(0.05, 0.03, 0.36), 0.006, color);
        foot(it, at(x, 0.0, 0.3), 0.065, STEEL);
    }
}

pub(crate) fn stop_sign(it: &mut Solid, color: Color) {
    // A square post with holes all the way up.
    it.block(at(0.0, 1.32, 0.0), at(0.055, 2.64, 0.055), STEEL);
    for hole in 0..12_u8 {
        let y = 0.2 + 0.14 * f32::from(hole);
        it.block(at(0.0, y, 0.0), at(0.018, 0.018, 0.057), RUBBER);
    }
    let outline = |radius: f32| -> Vec<(f32, f32)> {
        (0..8_u8)
            .map(|corner| {
                let (sin, cos) = ((f32::from(corner) + 0.5) / 8.0 * TAU).sin_cos();
                (radius * cos, radius * sin)
            })
            .collect()
    };
    let middle = at(0.0, 2.3, -0.034);
    it.plate(middle, &outline(0.42), 0.006, (STEEL, STEEL));
    it.plate(
        middle - Vec3::Z * 0.004,
        &outline(0.418),
        0.004,
        (WHITE, WHITE),
    );
    it.plate(
        middle - Vec3::Z * 0.006,
        &outline(0.39),
        0.004,
        (color, color),
    );
    letters(it, middle - Vec3::Z * 0.009, 0.25, "STOP", WHITE);
    for y in [2.08, 2.52] {
        it.turned(
            (at(0.0, y, -0.04), -Vec3::Z),
            &[(0.0, 0.014), (0.01, 0.01)],
            6,
            STEEL,
        );
    }
}

pub(crate) fn give_way_sign(it: &mut Solid, color: Color) {
    it.block(at(0.0, 1.3, 0.0), at(0.055, 2.6, 0.055), STEEL);
    // Three sides with their corners cut, on the point.
    let outline = |radius: f32| -> Vec<(f32, f32)> {
        (0..6_u8)
            .map(|corner| {
                let side = f32::from(corner / 2);
                let cut = if corner.is_multiple_of(2) { -0.1 } else { 0.1 };
                let (sin, cos) =
                    ((side - 0.25) / 3.0 * TAU + TAU / 12.0 + TAU / 3.0 + cut).sin_cos();
                (radius * cos, radius * sin)
            })
            .collect()
    };
    let middle = at(0.0, 2.5, -0.034);
    it.plate(middle, &outline(0.522), 0.006, (STEEL, STEEL));
    for (out, radius, color) in [
        (0.004, 0.518, WHITE),
        (0.006, 0.498, color),
        (0.008, 0.28, WHITE),
    ] {
        it.plate(
            middle - Vec3::Z * out,
            &outline(radius),
            0.004,
            (color, color),
        );
    }
    for y in [2.36, 2.68] {
        it.turned(
            (at(0.0, y, -0.044), -Vec3::Z),
            &[(0.0, 0.014), (0.01, 0.01)],
            6,
            STEEL,
        );
    }
}

pub(crate) fn bus_stop(it: &mut Solid, color: Color) {
    foot(it, Vec3::ZERO, 0.09, STEEL);
    it.bar(at(0.0, 0.01, 0.0), at(0.0, 2.72, 0.0), 0.03, 10, STEEL);
    it.ball(at(0.0, 2.72, 0.0), at(0.07, 0.06, 0.07), 8, &|_| STEEL);
    // A flag to one side, with a bus on it.
    it.bevelled(at(-0.24, 2.4, 0.0), at(0.42, 0.56, 0.024), 0.004, color);
    for z in [-0.0135, 0.0135] {
        it.block(at(-0.24, 2.4, z), at(0.38, 0.52, 0.003), WHITE);
        it.block(at(-0.24, 2.4, z), at(0.36, 0.5, 0.005), color);
        it.bevelled(at(-0.24, 2.49, z), at(0.2, 0.21, 0.01), 0.004, WHITE);
        it.block(at(-0.24, 2.515, z), at(0.165, 0.085, 0.013), color);
        for x in [-0.175, -0.305] {
            it.block(at(x, 2.376, z), at(0.035, 0.03, 0.01), WHITE);
            it.block(
                at(x + (-0.24 - x) * 0.1, 2.42, z),
                at(0.022, 0.022, 0.013),
                YELLOW,
            );
        }
    }
    letters(it, at(-0.24, 2.245, -0.018), 0.1, "BUS", WHITE);
    // The times, in a case at the height of the eyes.
    it.bevelled(
        at(0.0, 1.45, -0.045),
        at(0.24, 0.42, 0.03),
        0.006,
        shade(color, 0.6),
    );
    it.block(at(0.0, 1.45, -0.061), at(0.2, 0.37, 0.003), WHITE);
    for row in 0..6_u8 {
        let y = 1.59 - 0.05 * f32::from(row);
        it.block(at(0.0, y, -0.063), at(0.16, 0.016, 0.003), IRON);
    }
}

pub(crate) fn drinking_fountain(it: &mut Solid, color: Color) {
    foot(it, Vec3::ZERO, 0.17, shade(color, 0.7));
    let up = |y: f32| (at(0.0, y, 0.0), Vec3::Y);
    let column = [(0.0, 0.13), (0.05, 0.105), (0.6, 0.092), (0.72, 0.12)];
    it.turned(up(0.02), &column, 16, color);
    // A bowl one can look into, with its drain.
    let bowl = [
        (0.0, 0.1),
        (0.05, 0.17),
        (0.13, 0.218),
        (0.15, 0.222),
        (0.155, 0.212),
        (0.14, 0.196),
        (0.09, 0.14),
        (0.075, 0.02),
    ];
    for (number, pair) in bowl.windows(2).enumerate() {
        if let [low, high] = pair {
            let tone = if number < 4 {
                color
            } else {
                shade(color, 1.25)
            };
            it.band(up(0.73), (*low, *high), 20, tone);
        }
    }
    it.turned(up(0.795), &[(0.0, 0.024), (0.012, 0.022)], 8, IRON);
    let spout = [
        at(0.0, 0.84, 0.165),
        at(0.0, 0.925, 0.16),
        at(0.0, 0.942, 0.13),
        at(0.0, 0.93, 0.1),
    ];
    it.pipe(&spout, 0.011, 7, shade(STEEL, 1.3));
    it.turned(
        (at(0.0, 0.82, -0.2), -Vec3::Z),
        &[(0.0, 0.024), (0.022, 0.022)],
        10,
        shade(STEEL, 1.3),
    );
    it.block(
        at(0.0, 0.55, -0.1),
        at(0.09, 0.09, 0.012),
        [0.05, 0.16, 0.42, 1.0],
    );
    it.ball(at(0.0, 0.545, -0.106), at(0.036, 0.05, 0.008), 8, &|_| {
        WHITE
    });
}

pub(crate) fn bicycle_stand(it: &mut Solid, color: Color) {
    let mut path = vec![at(-0.35, 0.0, 0.0), at(-0.35, 0.6, 0.0)];
    for step in 0..=8_u8 {
        let (sin, cos) = (f32::from(step) / 8.0 * TAU * 0.5).sin_cos();
        // A flat top with round shoulders.
        let square = |part: f32| part.signum() * part.abs().powf(0.6);
        path.push(at(
            -0.35 * square(cos),
            0.62 + 0.205 * sin.max(0.0).powf(0.6),
            0.0,
        ));
    }
    path.extend([at(0.35, 0.6, 0.0), at(0.35, 0.0, 0.0)]);
    it.pipe(&path, 0.025, 9, color);
    for x in [-0.35, 0.35] {
        foot(it, at(x, 0.0, 0.0), 0.07, color);
    }
}

pub(crate) fn fuel_pump(it: &mut Solid, color: Color) {
    // The island, with its corners painted, and a post at either end.
    it.bevelled(at(0.0, 0.075, 0.0), at(2.6, 0.15, 1.1), 0.03, CONCRETE);
    for x in [-1.27, 1.27] {
        it.bevelled(at(x, 0.076, 0.0), at(0.07, 0.152, 1.104), 0.03, YELLOW);
    }
    for x in [-1.12, 1.12] {
        it.bar(at(x, 0.1, 0.0), at(x, 1.02, 0.0), 0.07, 12, YELLOW);
        it.ball(at(x, 1.02, 0.0), at(0.14, 0.1, 0.14), 12, &|_| YELLOW);
        it.bar(at(x, 0.8, 0.0), at(x, 0.88, 0.0), 0.0715, 12, WHITE);
    }
    it.bevelled(at(0.0, 0.2, 0.0), at(0.86, 0.12, 0.46), 0.01, IRON);
    it.bevelled(at(0.0, 0.92, 0.0), at(0.9, 1.36, 0.5), 0.025, WHITE);
    it.bevelled(at(0.0, 1.63, 0.0), at(0.94, 0.1, 0.54), 0.02, color);
    it.bevelled(at(0.0, 1.83, 0.0), at(0.98, 0.33, 0.3), 0.03, color);
    for out in [-1.0_f32, 1.0] {
        let z = 0.251 * out;
        it.block(at(0.0, 1.83, 0.151 * out), at(0.8, 0.2, 0.006), WHITE);
        it.block(at(0.0, 1.83, 0.153 * out), at(0.62, 0.07, 0.006), color);
        // Its face: the sums, the grades, the card and the receipt.
        it.bevelled(at(0.0, 1.36, z), at(0.7, 0.36, 0.02), 0.006, SCREEN);
        for y in [1.44, 1.33] {
            it.block(
                at(0.06 * out, y, z + 0.011 * out),
                at(0.4, 0.07, 0.004),
                [0.32, 0.4, 0.3, 1.0],
            );
        }
        for (number, tint) in [[0.03, 0.3, 0.09, 1.0], [0.05, 0.12, 0.4, 1.0], RED]
            .into_iter()
            .enumerate()
        {
            let x = (number as f32 - 1.0) * 0.16;
            it.bevelled(at(x, 1.09, z), at(0.12, 0.11, 0.024), 0.006, tint);
            it.block(at(x, 1.1, z + 0.0125 * out), at(0.07, 0.03, 0.003), WHITE);
        }
        it.bevelled(
            at(-0.36 * out, 1.4, z),
            at(0.1, 0.2, 0.026),
            0.006,
            shade(STEEL, 0.8),
        );
        it.block(
            at(-0.36 * out, 1.35, z + 0.014 * out),
            at(0.06, 0.008, 0.004),
            RUBBER,
        );
        it.bevelled(
            at(0.0, 0.62, z),
            at(0.78, 0.6, 0.012),
            0.004,
            shade(WHITE, 0.86),
        );
        // A nozzle in its holster on either end, on a hose from the top.
        let x = 0.45 * out;
        it.bevelled(at(x, 1.12, 0.0), at(0.07, 0.34, 0.2), 0.012, IRON);
        it.bevelled(
            at(x + 0.06 * out, 1.16, 0.0),
            at(0.05, 0.2, 0.06),
            0.012,
            color,
        );
        let spout = [
            at(x + 0.06 * out, 1.2, -0.02),
            at(x + 0.06 * out, 1.25, -0.06),
            at(x + 0.03 * out, 1.22, -0.12),
        ];
        it.pipe(&spout, 0.013, 6, STEEL);
        let hose = [
            at(x + 0.02 * out, 1.62, 0.12),
            at(x + 0.08 * out, 1.61, 0.13),
            at(x + 0.13 * out, 1.5, 0.13),
            at(x + 0.14 * out, 1.1, 0.13),
            at(x + 0.14 * out, 0.62, 0.12),
            at(x + 0.13 * out, 0.5, 0.09),
            at(x + 0.12 * out, 0.47, 0.05),
            at(x + 0.1 * out, 0.52, 0.015),
            at(x + 0.08 * out, 0.75, 0.0),
            at(x + 0.06 * out, 1.08, 0.0),
        ];
        it.pipe(&hose, 0.017, 7, RUBBER);
    }
}

pub(crate) fn bollard(it: &mut Solid, color: Color) {
    let up = |y: f32| (at(0.0, y, 0.0), Vec3::Y);
    foot(it, Vec3::ZERO, 0.095, shade(color, 0.7));
    let body = [
        (0.0, 0.066),
        (0.88, 0.066),
        (0.9, 0.074),
        (0.92, 0.074),
        (0.94, 0.062),
        (0.965, 0.045),
        (0.98, 0.0),
    ];
    it.turned(up(0.015), &body, 14, color);
    for y in [0.66, 0.78] {
        it.band(up(y), ((0.0, 0.068), (0.065, 0.068)), 14, WHITE);
        it.band(up(y), ((0.0, 0.066), (0.0, 0.068)), 14, WHITE);
        it.band(up(y), ((0.065, 0.068), (0.065, 0.066)), 14, WHITE);
    }
}

pub(crate) fn vending_machine(it: &mut Solid, color: Color) {
    for (x, z) in [(-0.4, -0.32), (0.4, -0.32), (-0.4, 0.32), (0.4, 0.32)] {
        it.bar(at(x, 0.0, z), at(x, 0.08, z), 0.028, 8, IRON);
    }
    it.bevelled(at(0.0, 0.955, 0.01), at(0.95, 1.79, 0.76), 0.02, color);
    let front = -0.372;
    // The window: shelves of cans in the dark behind it.
    let x = 0.13;
    it.bevelled(at(x, 1.16, front), at(0.62, 1.2, 0.024), 0.008, IRON);
    it.block(at(x, 1.16, front - 0.0105), at(0.56, 1.14, 0.006), SCREEN);
    let cans: [Color; 6] = [
        RED,
        YELLOW,
        [0.03, 0.32, 0.1, 1.0],
        [0.6, 0.6, 0.6, 1.0],
        [0.6, 0.2, 0.02, 1.0],
        [0.03, 0.13, 0.5, 1.0],
    ];
    for shelf in 0..5_usize {
        let y = 0.66 + 0.22 * shelf as f32;
        it.block(at(x, y - 0.012, front - 0.02), at(0.55, 0.014, 0.02), STEEL);
        for slot in 0..6_usize {
            let tint = cans.get((slot / 2 + shelf * 2) % cans.len());
            let place = at(x + 0.09 * (slot as f32 - 2.5), y, front - 0.014);
            let rims = [(0.0, 0.026), (0.012, 0.032), (0.11, 0.032), (0.122, 0.025)];
            it.turned((place, Vec3::Y), &rims, 7, tint.copied().unwrap_or(WHITE));
        }
    }
    // What one pays at, and the flap where the can falls.
    let x = -0.33;
    it.bevelled(at(x, 1.24, front), at(0.2, 0.62, 0.024), 0.006, IRON);
    it.block(
        at(x, 1.47, front - 0.014),
        at(0.13, 0.05, 0.006),
        [0.08, 0.42, 0.5, 1.0],
    );
    for row in 0..4_u8 {
        for column in 0..3_u8 {
            let key = at(
                x + 0.042 * (f32::from(column) - 1.0),
                1.385 - 0.042 * f32::from(row),
                front - 0.014,
            );
            it.bevelled(key, at(0.03, 0.03, 0.01), 0.003, WHITE);
        }
    }
    it.block(at(x, 1.17, front - 0.014), at(0.11, 0.05, 0.008), STEEL);
    it.block(at(x, 1.17, front - 0.017), at(0.08, 0.008, 0.008), RUBBER);
    it.block(at(x, 1.05, front - 0.014), at(0.05, 0.07, 0.02), STEEL);
    it.bevelled(at(0.1, 0.33, front), at(0.56, 0.24, 0.03), 0.01, IRON);
    it.bevelled(
        at(0.1, 0.33, front - 0.012),
        at(0.48, 0.17, 0.016),
        0.006,
        RUBBER,
    );
    it.block(at(0.0, 1.8, front - 0.001), at(0.85, 0.05, 0.01), WHITE);
}

pub(crate) fn information_board(it: &mut Solid, color: Color) {
    for x in [-0.68, 0.68] {
        it.bevelled(at(x, 0.98, 0.0), at(0.09, 1.96, 0.09), 0.01, PLANK);
        it.bevelled(at(x, 1.82, 0.0), at(0.06, 0.06, 0.4), 0.008, PLANK);
    }
    // A roof of two slopes to keep the rain off it.
    for out in [-1.0_f32, 1.0] {
        it.placed(
            at(0.0, 1.925, 0.115 * out),
            Quat::from_axis_angle(Vec3::X, 0.5 * out),
            |it| {
                it.bevelled(Vec3::ZERO, at(1.62, 0.03, 0.26), 0.006, shade(PLANK, 0.8));
                it.block(
                    at(0.0, 0.013, 0.02 * out),
                    at(1.625, 0.012, 0.03),
                    shade(PLANK, 0.55),
                );
            },
        );
    }
    it.bevelled(at(0.0, 1.3, 0.0), at(1.26, 0.9, 0.05), 0.01, color);
    it.block(at(0.0, 1.27, -0.026), at(1.12, 0.7, 0.004), WHITE);
    it.block(
        at(0.0, 1.68, -0.026),
        at(0.7, 0.06, 0.006),
        shade(WHITE, 0.9),
    );
    // The map: land, sea, paths and where one is.
    let front = -0.029;
    it.block(
        at(0.22, 1.24, front),
        at(0.62, 0.56, 0.004),
        [0.25, 0.42, 0.18, 1.0],
    );
    it.block(
        at(0.45, 1.24, front - 0.0005),
        at(0.16, 0.56, 0.004),
        [0.12, 0.35, 0.55, 1.0],
    );
    let walk = [(0.36, 1.45), (0.2, 1.3), (0.24, 1.16), (0.02, 1.02)];
    for pair in walk.windows(2) {
        if let [(x0, y0), (x1, y1)] = pair {
            let (dx, dy) = (x1 - x0, y1 - y0);
            it.placed(
                at((x0 + x1) * 0.5, (y0 + y1) * 0.5, front - 0.002),
                Quat::from_axis_angle(Vec3::Z, dy.atan2(dx)),
                |it| {
                    it.block(
                        Vec3::ZERO,
                        at(dx.hypot(dy) + 0.012, 0.016, 0.004),
                        [0.75, 0.68, 0.5, 1.0],
                    );
                },
            );
        }
    }
    it.turned(
        (at(0.2, 1.3, front), -Vec3::Z),
        &[(0.0, 0.022), (0.008, 0.022)],
        8,
        RED,
    );
    it.block(at(-0.32, 1.49, front), at(0.32, 0.05, 0.004), color);
    for row in 0..7_u8 {
        let short = if row == 6 { 0.12 } else { 0.0 };
        it.block(
            at(-0.32 + short * 0.5, 1.41 - 0.055 * f32::from(row), front),
            at(0.32 - short, 0.018, 0.004),
            IRON,
        );
    }
}

pub(crate) fn picnic_table(it: &mut Solid, color: Color) {
    let plank = |it: &mut Solid, number: usize, y: f32, z: f32, wide: f32| {
        let tone = shade(color, 0.88 + 0.08 * (number * 2 % 3) as f32);
        it.bevelled(at(0.0, y, z), at(1.8, 0.038, wide), 0.007, tone);
    };
    for number in 0..5 {
        plank(it, number, 0.741, (number as f32 - 2.0) * 0.147, 0.138);
    }
    for side in [-1.0_f32, 1.0] {
        for (number, z) in [0.61, 0.752].into_iter().enumerate() {
            plank(it, number + 1, 0.441, z * side, 0.134);
        }
    }
    let beam = shade(color, 0.72);
    for x in [-0.62, 0.62] {
        it.bevelled(at(x, 0.695, 0.0), at(0.042, 0.055, 0.68), 0.006, beam);
        it.bevelled(at(x, 0.395, 0.0), at(0.042, 0.075, 1.56), 0.006, beam);
        for side in [-1.0_f32, 1.0] {
            // The legs stand apart, as those of a trestle do.
            let (foot, top) = (at(x, 0.0, 0.62 * side), at(x, 0.71, 0.24 * side));
            let way = top - foot;
            let lean = (way.z / way.y).atan();
            it.placed(
                (foot + top) * 0.5 + at(0.042 * x.signum(), 0.0, 0.0),
                Quat::from_axis_angle(Vec3::X, lean),
                |it| {
                    it.bevelled(
                        Vec3::ZERO,
                        at(0.042, way.length() - 0.03, 0.09),
                        0.006,
                        beam,
                    );
                },
            );
            it.bar(
                at(x + 0.03 * x.signum(), 0.395, 0.41 * side),
                at(x + 0.07 * x.signum(), 0.395, 0.41 * side),
                0.012,
                6,
                STEEL,
            );
        }
        it.bar(
            at(x * 0.95, 0.395, 0.0),
            at(x * 0.22, 0.71, 0.0),
            0.018,
            6,
            beam,
        );
    }
}
