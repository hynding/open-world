//! Rounded bodies drawn through a row of ovals: the fuselage of a jet or of a large
//! helicopter.

use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// How many sides a body has all round.
const SIDES: usize = 20;

/// One oval across a body.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Oval {
    /// Where it is: how far along, in metres, behind the balance point being positive.
    pub(crate) z: f32,
    /// Half its width and half its height, in metres.
    pub(crate) half: (f32, f32),
    /// How high its middle is over the balance point, in metres.
    pub(crate) up: f32,
}

/// An oval `half` metres in half its width and half its height.
pub(crate) const fn oval(z: f32, half: (f32, f32), up: f32) -> Oval {
    Oval { z, half, up }
}

/// The ovals of a body at some places along it, in metres, on smooth lines through `ovals`.
pub(crate) fn smoothed(ovals: &[Oval], along: impl IntoIterator<Item = f32>) -> Vec<Oval> {
    let Some(last) = ovals.len().checked_sub(1) else {
        return Vec::new();
    };
    let of = |index: usize| {
        let own = ovals.get(index.min(last)).copied();
        own.unwrap_or(oval(0.0, (0.0, 0.0), 0.0))
    };
    let between = |z: f32| {
        let before = ovals.partition_point(|own| own.z <= z).saturating_sub(1);
        let before = before.min(last.saturating_sub(1));
        let (from, to) = (of(before), of(before + 1));
        let long = (to.z - from.z).max(1e-4);
        let share = ((z - from.z) / long).clamp(0.0, 1.0);
        let (square, cube) = (share * share, share * share * share);
        let part = |part: fn(&Oval) -> f32| {
            // How it changes at a place is how it does from the one before to the one after.
            let slope = |index: usize| {
                let (a, b) = (of(index.saturating_sub(1)), of(index + 1));
                (part(&b) - part(&a)) / (b.z - a.z).max(1e-4) * long
            };
            part(&from) * (2.0 * cube - 3.0 * square + 1.0)
                + slope(before) * (cube - 2.0 * square + share)
                + part(&to) * (3.0 * square - 2.0 * cube)
                + slope(before + 1) * (cube - square)
        };
        let half = (part(|own| own.half.0), part(|own| own.half.1));
        oval(z, (half.0.max(0.0), half.1.max(0.0)), part(|own| own.up))
    };
    along.into_iter().map(between).collect()
}

/// Where along `ovals` to draw a body so that it looks round: `steps` places for each piece that
/// is shorter than `long_m` metres, and the ends of the others.
pub(crate) fn places_along(ovals: &[Oval], steps: u8, long_m: f32) -> Vec<f32> {
    let pieces = ovals.windows(2).flat_map(|pair| {
        let (from, to) = match pair {
            [from, to] => (from.z, to.z),
            _ => (0.0, 0.0),
        };
        let steps = if to - from < long_m { steps.max(1) } else { 1 };
        (0..steps).map(move |step| from + (to - from) * f32::from(step) / f32::from(steps))
    });
    pieces.chain(ovals.last().map(|own| own.z)).collect()
}

/// Adds a body through `ovals`, from the front to the back, around the line `aside` metres to
/// the right of the middle. `square` is 1 for ovals and less for boxes with rounded edges. Each
/// face is painted by what `paint` says of the number of the oval before it and of where round
/// the body it is: how far to the right and how far up, each from -1 to 1.
pub(crate) fn push_loft(
    mesh: &mut MeshData,
    ovals: &[Oval],
    (aside, square): (f32, f32),
    paint: impl Fn(usize, (f32, f32)) -> [f32; 4],
) {
    let round = |side: usize| {
        let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
        let bent = |part: f32| part.abs().powf(square) * part.signum();
        (bent(cos), bent(sin))
    };
    let at = |oval: &Oval, (x, y): (f32, f32)| {
        Vec3::new(aside + oval.half.0 * x, oval.up + oval.half.1 * y, oval.z)
    };
    // How a body widens at an oval is how it does from the one before to the one after.
    let near = |number: usize| {
        let own = |number: usize| ovals.get(number).copied();
        let before = own(number.saturating_sub(1))?;
        Some((before, own(number + 1).or_else(|| own(number))?))
    };
    for (number, pair) in ovals.windows(2).enumerate() {
        let [front, back] = pair else { continue };
        let (at_front, at_back) = (near(number), near(number + 1));
        for side in 0..SIDES {
            let (one, next) = (round(side), round(side + 1));
            let base = mesh.positions.len() as u32;
            let color = paint(number, ((one.0 + next.0) * 0.5, (one.1 + next.1) * 0.5));
            for (oval, way, near) in [
                (front, one, at_front),
                (front, next, at_front),
                (back, next, at_back),
                (back, one, at_back),
            ] {
                let here = at(oval, way);
                // Across the oval, and leaning with the way the body widens there.
                let across = Vec3::new(
                    way.0 * oval.half.1.max(1e-3),
                    way.1 * oval.half.0.max(1e-3),
                    0.0,
                )
                .normalize_or(Vec3::Y);
                let (before, after) = near.unwrap_or((*front, *back));
                let long = (after.z - before.z).max(1e-3);
                let widens = (at(&after, way) - at(&before, way)).dot(across) / long;
                let normal = (across - Vec3::Z * widens).normalize_or(Vec3::Y);
                mesh.positions.push(here.to_array());
                mesh.normals.push(normal.to_array());
                mesh.colors.push(color);
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
        }
    }
    for (end, is_front) in [(ovals.first(), true), (ovals.last(), false)] {
        let Some(oval) = end.filter(|oval| oval.half.0 > 0.01) else {
            continue;
        };
        let base = mesh.positions.len() as u32;
        let number = if is_front { 0 } else { ovals.len() };
        let normal = if is_front { -Vec3::Z } else { Vec3::Z };
        let color = paint(number, (0.0, 0.0));
        for side in 0..SIDES {
            mesh.positions.push(at(oval, round(side)).to_array());
            mesh.normals.push(normal.to_array());
            mesh.colors.push(color);
        }
        for side in 1..SIDES as u32 - 1 {
            let corners = if is_front {
                [0, side + 1, side]
            } else {
                [0, side, side + 1]
            };
            mesh.indices.extend(corners.map(|corner| base + corner));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_smoothed_body_goes_through_its_ovals_and_has_no_dent() {
        let ovals = [
            oval(-2.0, (0.2, 0.2), 0.0),
            oval(-1.0, (0.8, 0.6), 0.1),
            oval(2.0, (1.0, 0.8), 0.2),
        ];
        let places = places_along(&ovals, 4, 2.0);
        assert_eq!(places, [-2.0, -1.75, -1.5, -1.25, -1.0, 2.0]);
        let made = smoothed(&ovals, places);
        assert!((made[4].half.0 - 0.8).abs() < 1e-5 && (made[5].up - 0.2).abs() < 1e-5);
        assert!(made.is_sorted_by(|a, b| a.half.0 <= b.half.0));
    }

    #[test]
    fn its_faces_look_outward() {
        let mut mesh = MeshData::default();
        let ovals = [
            oval(-2.0, (0.2, 0.2), 0.0),
            oval(0.0, (1.0, 0.8), 0.1),
            oval(2.0, (0.4, 0.3), 0.2),
        ];
        push_loft(&mut mesh, &ovals, (3.0, 0.7), |_, _| [1.0; 4]);
        for triangle in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|corner| {
                let index = triangle[corner] as usize;
                Vec3::from_array(mesh.positions[index])
            });
            let normal = (b - a).cross(c - a);
            let told = Vec3::from_array(mesh.normals[triangle[0] as usize]);
            let out = (a + b + c) * (1.0 / 3.0) - Vec3::new(3.0, 0.1, 0.0);
            assert!(normal.dot(told) >= 0.0 && normal.dot(out) > -1e-4);
        }
    }
}
