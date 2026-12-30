//! Balls to play with.

use super::RUBBER;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// The curve of a seam that goes twice round a ball of so many metres across, as that of a
/// tennis ball does.
fn seam(across: f32, count: u16) -> Vec<Vec3> {
    let half = across * 0.5;
    (0..count)
        .map(|step| {
            let turn = f32::from(step) / f32::from(count) * TAU;
            let (sin, cos) = turn.sin_cos();
            let (sin_3, cos_3) = (turn * 3.0).sin_cos();
            let twice = (turn * 2.0).sin();
            Vec3::new(3.0 * cos + cos_3, 3.0 * sin - sin_3, 3.46 * twice).normalize_or(Vec3::X)
                * half
        })
        .collect()
}

pub(crate) fn tennis_ball(it: &mut Solid, color: Color) {
    let across = 0.066;
    it.ball(Vec3::ZERO, Vec3::splat(across), 18, &|way| {
        // The felt is uneven.
        let fuzz = (way.x * 23.0).sin() * (way.y * 29.0).sin() * (way.z * 31.0).sin();
        shade(color, 1.0 + fuzz * 0.12)
    });
    it.hoop(&seam(across, 40), 0.0011, 4, [0.8, 0.82, 0.74, 1.0]);
}

pub(crate) fn basketball(it: &mut Solid, color: Color) {
    let across = 0.238;
    it.ball(Vec3::ZERO, Vec3::splat(across), 24, &|way| {
        let grain = (way.x * 61.0).sin() * (way.y * 53.0).sin() * (way.z * 57.0).sin();
        shade(color, 1.0 + grain * 0.1)
    });
    let half = (across * 0.5, across * 0.5);
    for along in [Vec3::X, Vec3::Y] {
        it.hoop(&round(Vec3::ZERO, along, half, 32), 0.0024, 4, RUBBER);
    }
    it.hoop(&seam(across, 48), 0.0024, 4, RUBBER);
}

pub(crate) fn volleyball(it: &mut Solid, color: Color) {
    let across = 0.21;
    // Each of its six sides is three strips, those of one side across those of the next.
    const STEPS: u8 = 6;
    let blue = [0.03, 0.12, 0.42, 1.0];
    let yellow = [0.85, 0.6, 0.05, 1.0];
    let sides = [
        (Vec3::X, Vec3::Y, Vec3::Z, blue),
        (Vec3::Y, Vec3::Z, Vec3::X, yellow),
        (Vec3::Z, Vec3::X, Vec3::Y, blue),
    ];
    let along = |step: u8| (f32::from(step) / f32::from(STEPS) - 0.5) * 2.0;
    for (out, u, v, tint) in sides {
        for end in [-1.0_f32, 1.0] {
            // The other way round on the far side, for the faces to look out.
            let u = u * end;
            for a in 0..STEPS {
                for b in 0..STEPS {
                    let color = if (2..4).contains(&b) { color } else { tint };
                    let base = it.positions.len() as u32;
                    for (a, b) in [(a, b), (a + 1, b), (a + 1, b + 1), (a, b + 1)] {
                        let way = (out * end + u * along(a) + v * along(b)).normalize_or(out);
                        it.positions.push((way * (across * 0.5)).to_array());
                        it.normals.push(way.to_array());
                        it.colors.push(color);
                    }
                    it.indices
                        .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
                }
            }
        }
    }
}

pub(crate) fn beach_ball(it: &mut Solid, color: Color) {
    let across = 0.44;
    const STRIPES: u16 = 6;
    const STEPS: u16 = 4;
    const BANDS: u16 = 12;
    let white = [0.85, 0.85, 0.83, 1.0];
    let tints = [
        color,
        white,
        [0.03, 0.2, 0.62, 1.0],
        white,
        [0.75, 0.05, 0.05, 1.0],
        white,
    ];
    let place = |band: u16, step: u16| {
        let (out, up) = (f32::from(band) / f32::from(BANDS) * TAU * 0.5).sin_cos();
        let (sin, cos) = (f32::from(step) / f32::from(STRIPES * STEPS) * TAU).sin_cos();
        Vec3::new(out * sin, -up, out * cos)
    };
    let mut patch = |low: u16, step: u16, tint: Color| {
        let base = it.positions.len() as u32;
        for (band, step) in [
            (low, step),
            (low, step + 1),
            (low + 1, step + 1),
            (low + 1, step),
        ] {
            let way = place(band, step);
            it.positions.push((way * (across * 0.5)).to_array());
            it.normals.push(way.to_array());
            it.colors.push(tint);
        }
        it.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
    };
    for (stripe, tint) in (0..STRIPES).zip(tints) {
        for step in 0..STEPS {
            for band in 0..BANDS {
                patch(band, stripe * STEPS + step, tint);
            }
        }
    }
    // The caps at either end, over where the stripes meet, and the valve.
    for up in [-1.0_f32, 1.0] {
        let foot = Vec3::Y * (up * (across * 0.5 - 0.0055));
        it.turned(
            (foot, Vec3::Y * up),
            &[(0.0, 0.05), (0.0055, 0.03)],
            14,
            white,
        );
    }
}
