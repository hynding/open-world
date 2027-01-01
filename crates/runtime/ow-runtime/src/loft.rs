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
    for (number, pair) in ovals.windows(2).enumerate() {
        let [front, back] = pair else { continue };
        let long = (back.z - front.z).max(1e-3);
        for side in 0..SIDES {
            let (one, next) = (round(side), round(side + 1));
            let base = mesh.positions.len() as u32;
            let color = paint(number, ((one.0 + next.0) * 0.5, (one.1 + next.1) * 0.5));
            for (oval, way) in [(front, one), (front, next), (back, next), (back, one)] {
                let here = at(oval, way);
                // Across the oval, and leaning with the way the body widens there.
                let across = Vec3::new(
                    way.0 * oval.half.1.max(1e-3),
                    way.1 * oval.half.0.max(1e-3),
                    0.0,
                )
                .normalize_or(Vec3::Y);
                let widens = (at(back, way) - at(front, way)).dot(across) / long;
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
