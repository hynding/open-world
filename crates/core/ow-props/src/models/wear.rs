//! What is worn, and bags that go with it. A hat has its front toward -Z.

use super::{IRON, RUBBER, STEEL, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};

/// A shape turned about Y and then pressed into an oval, longer from front to back.
fn oval(it: &mut Solid, foot: f32, rims: &[(f32, f32)], long: f32, color: Color) {
    let from = it.positions.len();
    it.turned((at(0.0, foot, 0.0), Vec3::Y), rims, 24, color);
    for position in it.positions.iter_mut().skip(from) {
        position[2] *= long;
    }
}

pub(crate) fn sun_hat(it: &mut Solid, color: Color) {
    // The brim dips at its edge; the crown is woven in rings with a band round its foot.
    let brim = [
        (0.0, 0.192),
        (0.012, 0.2),
        (0.016, 0.198),
        (0.03, 0.1),
        (0.03, 0.085),
        (0.018, 0.1),
    ];
    oval(it, -0.065, &brim, 1.05, color);
    let ring = |step: u16| {
        let share = f32::from(step) / 10.0;
        let out = 0.098 * (1.0 - share.powi(5)) + if step.is_multiple_of(2) { 0.0015 } else { 0.0 };
        (0.024 + 0.106 * share, out.max(0.03))
    };
    let crown: Vec<_> = (0..=10).map(ring).collect();
    oval(it, -0.065, &crown, 1.12, shade(color, 1.05));
    let band = [(0.03, 0.101), (0.052, 0.1005)];
    oval(it, -0.065, &band, 1.12, [0.12, 0.04, 0.03, 1.0]);
}

pub(crate) fn cycle_helmet(it: &mut Solid, color: Color) {
    // Ribs of shell from front to back, with dark vents between them.
    let dome = |scale: f32, up: f32| at(0.225 * scale, 0.16 * up, 0.295 * scale);
    let foot = -0.045;
    let half_ball = |it: &mut Solid, size: Vec3, color: &dyn Fn(Vec3) -> Color| {
        let from = it.positions.len();
        it.ball(
            at(0.0, foot, 0.0),
            at(size.x, size.y * 1.6, size.z),
            28,
            color,
        );
        for position in it.positions.iter_mut().skip(from) {
            position[1] = position[1].max(foot - 0.035 + 0.05 * position[2].abs());
        }
    };
    let dark = RUBBER;
    let (stripe, trim) = (color, shade(color, 0.45));
    half_ball(it, dome(0.94, 0.94), &|_| dark);
    half_ball(it, dome(1.0, 1.0), &|way| {
        if way.y < 0.02 { trim } else { stripe }
    });
    for (x, z, long) in [
        (0.0, -0.05, 0.1),
        (0.0, 0.07, 0.08),
        (-0.05, -0.02, 0.12),
        (0.05, -0.02, 0.12),
        (-0.082, 0.02, 0.09),
        (0.082, 0.02, 0.09),
    ] {
        let (sx, sz): (f32, f32) = (x / 0.1125, z / 0.1475);
        let up = foot + 0.128 * (1.0 - sx * sx - sz * sz).max(0.0).sqrt();
        let turned = Quat::from_rotation_z(-sx * 0.95) * Quat::from_rotation_x(sz * 0.55);
        it.placed(at(x, up, z), turned, |it| {
            it.ball(Vec3::ZERO, at(0.022, 0.006, long), 8, &|_| dark);
        });
    }
    for side in [-1.0_f32, 1.0] {
        let strap = [
            at(side * 0.1, -0.07, -0.02),
            at(side * 0.098, -0.082, 0.0),
            at(side * 0.1, -0.07, 0.03),
        ];
        it.pipe(&strap, 0.003, 5, IRON);
    }
}

pub(crate) fn cap(it: &mut Solid, color: Color) {
    let crown = [
        (0.0, 0.094),
        (0.03, 0.097),
        (0.07, 0.09),
        (0.095, 0.068),
        (0.11, 0.035),
        (0.115, 0.01),
    ];
    let from = it.positions.len();
    oval(it, -0.058, &crown, 1.05, color);
    for position in it.positions.iter_mut().skip(from) {
        position[2] += 0.045;
    }
    it.turned(
        (at(0.0, 0.055, 0.045), Vec3::Y),
        &[(0.0, 0.011), (0.006, 0.008)],
        10,
        shade(color, 0.6),
    );
    // The peak curves down at its sides.
    let lie = |x: f32, z: f32| at(x, -0.045 - x * x * 2.2, z);
    const ACROSS: i16 = 8;
    let front = |x: f32| -0.05 - 0.092 * (1.0 - (x / 0.088).powi(2)).max(0.0).sqrt();
    for step in 0..ACROSS {
        let place = |step: i16| (f32::from(step) / f32::from(ACROSS) - 0.5) * 0.172;
        let (a, b) = (place(step), place(step + 1));
        let top = [
            lie(a, -0.03),
            lie(b, -0.03),
            lie(b, front(b)),
            lie(a, front(a)),
        ];
        let under = top.map(|corner| corner - Vec3::Y * 0.004);
        let [p, q, r, s] = top;
        let [k, l, m, n] = under;
        it.face(&top, shade(color, 0.85));
        it.face(&[n, m, l, k], shade(color, 0.4));
        it.face(&[s, r, m, n], shade(color, 0.6));
        it.face(&[q, p, k, l], color);
    }
}

/// The outline of something with sleeves, laid flat: how far down the sleeves reach and how
/// wide they are, in metres.
fn with_sleeves(it: &mut Solid, (down, wide): (f32, f32), thick: f32, color: Color) {
    let rim = shade(color, 0.7);
    let trunk = [
        (-0.2, -0.31),
        (0.2, -0.31),
        (0.205, 0.16),
        (0.2, 0.25),
        (0.08, 0.31),
        (0.0, 0.27),
        (-0.08, 0.31),
        (-0.2, 0.25),
        (-0.205, 0.16),
    ];
    it.plate(Vec3::ZERO, &trunk, thick, (color, rim));
    for side in [-1.0_f32, 1.0] {
        let sleeve = [
            (side * 0.19, 0.255),
            (side * 0.23, 0.225),
            (side * 0.325, 0.225 - down),
            (side * (0.325 - wide), 0.225 - down - 0.045),
            (side * 0.19, 0.11),
        ];
        it.plate(
            at(0.0, 0.0, 0.002 * side),
            &sleeve,
            thick * 0.8,
            (shade(color, 0.92), rim),
        );
    }
}

pub(crate) fn jacket(it: &mut Solid, color: Color) {
    with_sleeves(it, (0.42, 0.1), 0.06, color);
    // Quilted: a roll of padding between each two seams.
    for row in 0..7_u8 {
        let up = -0.27 + 0.076 * f32::from(row);
        it.ball(at(0.0, up, 0.0), at(0.4, 0.078, 0.118), 12, &|way| {
            shade(color, 0.85 + way.y.abs() * -0.25 + 0.2)
        });
    }
    it.bevelled(at(0.0, -0.03, -0.056), at(0.012, 0.52, 0.008), 0.002, STEEL);
    let collar = round(at(0.0, 0.275, 0.0), Vec3::Y, (0.085, 0.04), 12);
    it.hoop(&collar, 0.02, 7, shade(color, 0.8));
}

pub(crate) fn shirt(it: &mut Solid, color: Color) {
    with_sleeves(it, (0.12, 0.13), 0.035, color);
    let neck = [
        at(-0.08, 0.3, -0.016),
        at(-0.045, 0.272, -0.02),
        at(0.0, 0.262, -0.021),
        at(0.045, 0.272, -0.02),
        at(0.08, 0.3, -0.016),
    ];
    it.pipe(&neck, 0.006, 5, shade(color, 0.7));
    for up in [-0.295, -0.285] {
        it.block(at(0.0, up, 0.0), at(0.398, 0.002, 0.037), shade(color, 0.6));
    }
    // Folds, where it has been lying.
    for (x, tilt) in [(-0.1, 0.08), (0.09, -0.06)] {
        it.placed(at(x, -0.05, 0.0), Quat::from_rotation_z(tilt), |it| {
            it.ball(Vec3::ZERO, at(0.03, 0.4, 0.05), 8, &|_| shade(color, 0.94));
        });
    }
}

pub(crate) fn knee_pads(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.1;
        it.ball(at(x, 0.0, 0.0), at(0.15, 0.2, 0.09), 14, &|_| color);
        // A hard cap over the padding, with a ridge, and two straps behind.
        it.ball(at(x, 0.0, -0.026), at(0.105, 0.13, 0.066), 12, &|_| {
            shade(color, 2.4)
        });
        it.bevelled(
            at(x, 0.0, -0.056),
            at(0.02, 0.09, 0.014),
            0.004,
            shade(color, 3.0),
        );
        for up in [-0.05, 0.05] {
            let strap = [
                at(x - 0.062, up, 0.01),
                at(x - 0.052, up, 0.062),
                at(x, up, 0.078),
                at(x + 0.052, up, 0.062),
                at(x + 0.062, up, 0.01),
            ];
            it.pipe(&strap, 0.007, 6, IRON);
        }
    }
}

/// The strap of a bag: from one side over the top to the other, reaching `high`.
fn strap(it: &mut Solid, half: f32, (from, high): (f32, f32), radius: f32, color: Color) {
    let path: Vec<Vec3> = (0..=10_u8)
        .map(|step| {
            let (sin, cos) = (f32::from(step) / 10.0 * std::f32::consts::PI).sin_cos();
            at(
                -cos * half,
                from + (high - from) * sin.max(0.0).powf(0.7),
                0.0,
            )
        })
        .collect();
    it.pipe(&path, radius, 6, color);
}

pub(crate) fn satchel(it: &mut Solid, color: Color) {
    // It hangs beside whoever carries it, along the way they go.
    let along = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    it.placed(Vec3::ZERO, along, |it| satchel_across(it, color));
}

fn satchel_across(it: &mut Solid, color: Color) {
    let dark = shade(color, 0.55);
    it.bevelled(at(0.0, -0.075, 0.0), at(0.34, 0.27, 0.105), 0.02, color);
    // The flap comes over the front, with two buckles.
    it.bevelled(at(0.0, 0.055, 0.0), at(0.352, 0.02, 0.118), 0.008, dark);
    it.bevelled(at(0.0, -0.02, -0.056), at(0.35, 0.16, 0.012), 0.005, dark);
    for x in [-0.09, 0.09] {
        it.bevelled(at(x, -0.09, -0.0625), at(0.024, 0.12, 0.005), 0.001, color);
        it.hoop(
            &round(at(x, -0.1, -0.0655), Vec3::Z, (0.016, 0.013), 8),
            0.0025,
            4,
            [0.6, 0.45, 0.16, 1.0],
        );
    }
    strap(it, 0.17, (-0.03, 0.202), 0.008, dark);
}

pub(crate) fn handbag(it: &mut Solid, color: Color) {
    // Wider at its foot than at its top.
    let half = |grown: f32| (0.15 * grown, 0.062 * grown);
    let rims = [
        (-0.17, half(0.92)),
        (-0.155, half(1.0)),
        (-0.02, half(0.9)),
        (0.03, half(0.72)),
        (0.036, half(0.66)),
    ];
    let ring = |(up, (w, d)): (f32, (f32, f32))| {
        [
            at(w, up, d * 0.6),
            at(w, up, -d * 0.6),
            at(w * 0.88, up, -d),
            at(-w * 0.88, up, -d),
            at(-w, up, -d * 0.6),
            at(-w, up, d * 0.6),
            at(-w * 0.88, up, d),
            at(w * 0.88, up, d),
        ]
    };
    let rings = rims.map(ring);
    for pair in rings.windows(2) {
        let [low, high] = pair else { continue };
        for (side, (a, d)) in low.iter().zip(high).enumerate() {
            let next = (side + 1) % 8;
            let (Some(b), Some(c)) = (low.get(next), high.get(next)) else {
                continue;
            };
            it.face(&[*a, *b, *c, *d], color);
        }
    }
    let [first, .., last] = &rings;
    let foot: Vec<Vec3> = first.iter().rev().copied().collect();
    it.face(&foot, shade(color, 0.6));
    it.face(last, shade(color, 0.4));
    it.bevelled(
        at(0.0, 0.036, 0.0),
        at(0.2, 0.01, 0.014),
        0.003,
        [0.6, 0.45, 0.16, 1.0],
    );
    it.ball(at(0.0, 0.03, -0.045), at(0.024, 0.024, 0.014), 8, &|_| {
        [0.6, 0.45, 0.16, 1.0]
    });
    for z in [-0.03_f32, 0.03] {
        it.placed(at(0.0, 0.0, z), Quat::IDENTITY, |it| {
            strap(it, 0.075, (0.0, 0.163), 0.006, shade(color, 0.6));
        });
    }
}
