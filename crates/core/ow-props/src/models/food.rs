//! What is eaten, drunk and carried home from a shop. Every one stands with Y up.

use super::{WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::{Quat, Vec3};

pub(crate) fn bottle(it: &mut Solid, color: Color) {
    let foot = (at(0.0, -0.115, 0.0), Vec3::Y);
    let water = [0.5, 0.68, 0.76, 1.0];
    let body = [
        (0.0, 0.026),
        (0.006, 0.032),
        (0.04, 0.033),
        (0.046, 0.0305),
        (0.052, 0.033),
        (0.075, 0.033),
    ];
    it.turned(foot, &body, 16, water);
    it.turned(foot, &[(0.075, 0.0325), (0.135, 0.0325)], 16, color);
    it.band(foot, ((0.1, 0.0329), (0.112, 0.0329)), 16, WHITE);
    let neck = [
        (0.135, 0.033),
        (0.16, 0.031),
        (0.19, 0.018),
        (0.205, 0.0135),
        (0.212, 0.0135),
    ];
    it.turned(foot, &neck, 16, shade(water, 1.15));
    let cap = [(0.21, 0.0155), (0.228, 0.0155), (0.23, 0.014)];
    it.turned(foot, &cap, 12, WHITE);
}

pub(crate) fn cup(it: &mut Solid, color: Color) {
    let foot = (at(0.0, -0.07, 0.0), Vec3::Y);
    it.turned(foot, &[(0.0, 0.029), (0.125, 0.0415)], 18, WHITE);
    // The sleeve goes round the middle, and the lid has a rim and a hole to drink from.
    it.turned(foot, &[(0.035, 0.0337), (0.092, 0.0395)], 18, color);
    let lid = [
        (0.121, 0.0435),
        (0.127, 0.045),
        (0.131, 0.0435),
        (0.139, 0.036),
        (0.139, 0.03),
        (0.136, 0.028),
    ];
    it.turned(foot, &lid, 18, [0.07, 0.05, 0.04, 1.0]);
    it.bevelled(
        at(0.0, 0.069, -0.033),
        at(0.012, 0.0022, 0.005),
        0.0008,
        [0.0, 0.0, 0.0, 1.0],
    );
}

pub(crate) fn sandwich(it: &mut Solid, color: Color) {
    let half = |grown: f32| {
        let out = 0.064 * grown;
        [
            (-out, -out),
            (out, -out),
            (out * 0.94, -out * 0.88),
            (-out * 0.88, out * 0.94),
            (-out, out),
        ]
    };
    let mut slice = |up: f32, thick: f32, grown: f32, colors: (Color, Color)| {
        it.placed(
            at(0.0, up, 0.0),
            Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
            |it| {
                it.plate(Vec3::ZERO, &half(grown), thick, colors);
            },
        );
    };
    let crumb = [0.8, 0.66, 0.42, 1.0];
    slice(-0.021, 0.017, 1.0, (color, shade(color, 0.55)));
    slice(
        -0.009,
        0.006,
        1.02,
        ([0.75, 0.32, 0.26, 1.0], [0.7, 0.28, 0.22, 1.0]),
    );
    slice(
        -0.003,
        0.005,
        1.0,
        ([0.85, 0.6, 0.12, 1.0], [0.85, 0.6, 0.12, 1.0]),
    );
    slice(
        0.003,
        0.006,
        0.97,
        ([0.6, 0.07, 0.04, 1.0], [0.6, 0.07, 0.04, 1.0]),
    );
    slice(
        0.009,
        0.005,
        1.03,
        ([0.16, 0.42, 0.06, 1.0], [0.12, 0.36, 0.05, 1.0]),
    );
    slice(0.021, 0.018, 1.0, (crumb, shade(color, 0.55)));
}

/// A bag of paper with creased sides, open at the top, from its foot at the origin.
fn paper_bag(it: &mut Solid, (wide, high, deep): (f32, f32, f32), color: Color) {
    let (w, d) = (wide * 0.5, deep * 0.5);
    // Round the bag from the front right; the sides are folded in along their middle.
    let ring = |up: f32, grown: f32, folds: f32| {
        [
            at(w * grown, up, d),
            at(w * grown - folds, up, 0.0),
            at(w * grown, up, -d),
            at(-w * grown, up, -d),
            at(-w * grown + folds, up, 0.0),
            at(-w * grown, up, d),
        ]
    };
    let rings = [
        ring(0.0, 0.97, 0.0),
        ring(high * 0.55, 1.0, d * 0.12),
        ring(high, 0.98, d * 0.35),
    ];
    let tones = [1.0, 0.88, 0.95, 1.0, 0.95, 0.88];
    for pair in rings.windows(2) {
        let [low, high] = pair else { continue };
        for (side, tone) in tones.into_iter().enumerate() {
            let next = (side + 1) % 6;
            let pick =
                |ring: &[Vec3; 6], corner: usize| ring.get(corner).copied().unwrap_or(Vec3::ZERO);
            let outside = [
                pick(low, side),
                pick(low, next),
                pick(high, next),
                pick(high, side),
            ];
            it.face(&outside, shade(color, tone));
            // The inside is a little in from it, and seen from above.
            let inside = outside.map(|corner| at(corner.x * 0.985, corner.y, corner.z * 0.97));
            let [a, b, c, d] = inside;
            it.face(&[d, c, b, a], shade(color, 0.5));
        }
    }
    let [a, b, c, d, e, f] = ring(0.0, 0.97, 0.0);
    it.face(&[f, e, d, c, b, a], shade(color, 0.7));
}

pub(crate) fn fruit_bag(it: &mut Solid, color: Color) {
    it.placed(at(0.0, -0.14, 0.0), Quat::IDENTITY, |it| {
        paper_bag(it, (0.2, 0.22, 0.14), color)
    });
    let fruit = |it: &mut Solid, (x, y, z): (f32, f32, f32), size: f32, tint: Color| {
        let blush = move |way: Vec3| shade(tint, 1.0 + way.x * 0.25);
        it.ball(at(x, y, z), at(size, size * 0.92, size), 12, &blush);
        let top = at(x, y + size * 0.44, z);
        it.bar(
            top,
            top + at(0.003, 0.014, 0.0),
            0.0018,
            5,
            [0.12, 0.07, 0.03, 1.0],
        );
    };
    let (red, green, orange) = (
        [0.6, 0.05, 0.04, 1.0],
        [0.3, 0.5, 0.08, 1.0],
        [0.85, 0.3, 0.02, 1.0],
    );
    fruit(it, (-0.045, 0.07, 0.02), 0.082, red);
    fruit(it, (0.045, 0.078, -0.015), 0.084, orange);
    fruit(it, (0.0, 0.058, -0.03), 0.075, green);
    // Bananas lean out over the side.
    for turn in [-0.1_f32, 0.12] {
        let path = [
            at(-0.02 + turn * 0.1, 0.03, 0.035),
            at(0.0 + turn * 0.12, 0.085, 0.045),
            at(0.022 + turn * 0.14, 0.12, 0.046),
            at(0.045 + turn * 0.16, 0.135, 0.044),
        ];
        it.pipe(&path, 0.0135, 7, [0.85, 0.62, 0.06, 1.0]);
    }
}

pub(crate) fn shopping_bag(it: &mut Solid, color: Color) {
    // It hangs beside whoever carries it, along the way they go.
    let along = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    it.placed(Vec3::ZERO, along, |it| shopping_bag_across(it, color));
}

fn shopping_bag_across(it: &mut Solid, color: Color) {
    it.placed(at(0.0, -0.23, 0.0), Quat::IDENTITY, |it| {
        paper_bag(it, (0.28, 0.33, 0.13), color)
    });
    let pale = shade(color, 1.6);
    it.block(at(0.0, -0.06, -0.0655), at(0.11, 0.05, 0.001), pale);
    it.block(at(0.0, -0.06, 0.0655), at(0.11, 0.05, 0.001), pale);
    for z in [-0.058_f32, 0.058] {
        let handle = [
            at(-0.06, 0.06, z),
            at(-0.055, 0.15, z * 0.7),
            at(-0.03, 0.21, z * 0.3),
            at(0.0, 0.226, z * 0.2),
            at(0.03, 0.21, z * 0.3),
            at(0.055, 0.15, z * 0.7),
            at(0.06, 0.06, z),
        ];
        it.pipe(&handle, 0.004, 5, shade(color, 0.45));
    }
}
