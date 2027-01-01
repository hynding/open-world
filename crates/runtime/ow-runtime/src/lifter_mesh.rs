//! How the balloons and the thrusters that hang on things are drawn.

use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// How many cloth gores a balloon is sewn from, and how many pieces each has from the neck to
/// the crown.
const GORES: usize = 12;
const RINGS: usize = 12;
/// How many faces a gore is wide: it bulges between its seams.
const ACROSS: usize = 2;
/// How far the cloth stands out between two seams, as a share of its radius there.
const BULGES: f32 = 0.035;
/// The pale gores between the coloured ones, and the tape round the widest part, linear.
const PALE: [f32; 4] = [0.86, 0.83, 0.74, 1.0];
const TAPE: [f32; 4] = [0.05, 0.07, 0.1, 1.0];
/// The ring at the neck and what a thruster is made of, linear.
const METAL: [f32; 4] = [0.42, 0.44, 0.47, 1.0];
const DARK: [f32; 4] = [0.03, 0.03, 0.035, 1.0];
/// How many sides the tank and the nozzle of a thruster have.
const SIDES: usize = 14;

/// Adds a surface round a line: each ring is a place along `along`, in metres, and a radius.
/// `across` and `up` stand square to it. `paint` gives the colour by the number of the ring
/// and of the side.
fn push_turned(
    mesh: &mut MeshData,
    rings: &[(f32, f32)],
    sides: usize,
    [across, up, along]: [Vec3; 3],
    (from, paint): (Vec3, &dyn Fn(usize, usize) -> [f32; 4]),
) {
    let way = |side: usize| {
        let (sin, cos) = (side as f32 / sides as f32 * TAU).sin_cos();
        across * cos + up * sin
    };
    for (number, pair) in rings.windows(2).enumerate() {
        let &[(from_m, from_r), (to_m, to_r)] = pair else {
            continue;
        };
        // A surface that widens leans back.
        let slope = (to_r - from_r, to_m - from_m);
        for side in 0..sides {
            let base = mesh.positions.len() as u32;
            let color = paint(number, side);
            let corners = [
                (from_m, from_r, side),
                (from_m, from_r, side + 1),
                (to_m, to_r, side + 1),
                (to_m, to_r, side),
            ];
            for (at_m, radius, side) in corners {
                let out = way(side);
                let normal = (out * slope.1 - along * slope.0).normalize_or(out);
                mesh.positions
                    .push((from + along * at_m + out * radius).to_array());
                mesh.normals.push(normal.to_array());
                mesh.colors.push(color);
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
        }
    }
}

/// How wide a balloon is at a share of its height, as a share of half its width: a drop that
/// stands on its tip.
fn profile(up: f32) -> f32 {
    let round = (1.0 - ((up - 0.62) / 0.38).powi(2)).max(0.0).sqrt();
    if up >= 0.62 {
        round
    } else {
        let share = up / 0.62;
        0.07 + 0.93 * (share * std::f32::consts::FRAC_PI_2).sin().powf(1.25)
    }
}

/// Adds a balloon of `size` whose neck is at the origin.
pub(crate) fn push_balloon(mesh: &mut MeshData, size: Vec3, color: [f32; 4]) {
    let sides = GORES * ACROSS;
    let half = size.x * 0.5;
    let at = |ring: usize, side: usize| {
        // The rings stand closer where the cloth bends most.
        let share = ring as f32 / RINGS as f32;
        let up = share + 0.06 * (share * TAU).sin();
        let between = !side.is_multiple_of(ACROSS);
        let out = 1.0 + if between { BULGES } else { -BULGES };
        let (sin, cos) = (side as f32 / sides as f32 * TAU).sin_cos();
        let radius = profile(up.clamp(0.0, 1.0)) * half * out.min(1.0 + BULGES);
        Vec3::new(cos * radius, up * size.y, sin * radius * size.z / size.x)
    };
    let middle = Vec3::Y * (size.y * 0.55);
    for ring in 0..RINGS {
        let is_tape = ring == RINGS / 2;
        for side in 0..sides {
            let base = mesh.positions.len() as u32;
            let paint = match (is_tape, side / ACROSS % 3) {
                (true, _) => TAPE,
                (false, 0) => PALE,
                (false, 1) => color,
                _ => shade(color, 0.55),
            };
            let corners = [
                at(ring, side),
                at(ring + 1, side),
                at(ring + 1, side + 1),
                at(ring, side + 1),
            ];
            for corner in corners {
                let normal = (corner - middle).normalize_or(Vec3::Y);
                mesh.positions.push(corner.to_array());
                mesh.normals.push(normal.to_array());
                mesh.colors.push(paint);
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
        }
    }
    // The ring its line is made fast to.
    let neck = half * 0.1;
    let rings = [
        (-0.05, neck * 0.5),
        (-0.05, neck),
        (0.06, neck),
        (0.06, 0.0),
    ];
    let axes = [Vec3::X, -Vec3::Z, Vec3::Y];
    push_turned(mesh, &rings, 8, axes, (Vec3::ZERO, &|_, _| METAL));
}

/// Adds a thruster of `size`: a fat bottle in two straps on a clamp, with a nozzle behind.
pub(crate) fn push_thruster(mesh: &mut MeshData, size: Vec3, color: [f32; 4]) {
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    let (half, long) = (size.x * 0.5, size.z);
    let tank = half * 0.82;
    let bottle = [
        (-0.5, 0.0),
        (-0.48, 0.4),
        (-0.42, 0.78),
        (-0.34, 0.97),
        (-0.26, 1.0),
        (0.14, 1.0),
        (0.22, 0.95),
        (0.28, 0.7),
        (0.32, 0.36),
    ];
    let bottle = bottle.map(|(z, r)| (z * long, r * tank));
    push_turned(
        mesh,
        &bottle,
        SIDES,
        axes,
        // A pale band tells its two halves apart.
        (Vec3::ZERO, &|ring, _| match ring {
            3 => PALE,
            0 | 1 => shade(color, 0.7),
            _ => color,
        }),
    );
    let nozzle = [(0.3, 0.3), (0.35, 0.26), (0.5, 0.62)].map(|(z, r)| (z * long, r * tank));
    push_turned(mesh, &nozzle, SIDES, axes, (Vec3::ZERO, &|_, _| METAL));
    // The inside of the nozzle, which is seen from behind.
    let inside = [(0.5, 0.6), (0.36, 0.2), (0.355, 0.0)].map(|(z, r)| (z * long, r * tank));
    push_turned(mesh, &inside, SIDES, axes, (Vec3::ZERO, &|_, _| DARK));
    for z in [-0.18, 0.06] {
        let strap = [(-0.022, 1.0), (-0.022, 1.06), (0.022, 1.06), (0.022, 1.0)];
        let strap = strap.map(|(dz, r)| ((z + dz) * long, r * tank));
        push_turned(mesh, &strap, SIDES, axes, (Vec3::ZERO, &|_, _| DARK));
    }
    // Four feet that hold on whichever way it is turned.
    for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let at = Vec3::new(x * half * 0.9, y * half * 0.9, -long * 0.06);
        let wide = |way: f32| if way == 0.0 { 0.16 } else { 0.2 } * size.x;
        push_box(mesh, at, Vec3::new(wide(x), wide(y), long * 0.3), METAL);
    }
}

/// Adds the bright core of the gas that leaves a nozzle: a thin spike along +Z. The cloud
/// about it is drawn apart.
pub(crate) fn push_plume(mesh: &mut MeshData, size: Vec3, color: [f32; 4]) {
    let half = size.x * 0.5;
    let rings = [(0.0, 0.5), (0.12, 0.72), (0.4, 0.42), (1.0, 0.0)];
    // Only the first part of it is thick enough to be seen as a body.
    let rings = rings.map(|(z, r)| (z * size.z * 0.35, r * half));
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    push_turned(mesh, &rings, 10, axes, (Vec3::ZERO, &|_, _| color));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far a mesh reaches along each axis, and whether its faces look outward from its
    /// middle on the whole.
    fn measured(mesh: &MeshData, middle: Vec3) -> ([(f32, f32); 3], f32) {
        assert_eq!(mesh.validate(), Ok(()));
        let reach = [0, 1, 2].map(|axis: usize| {
            let of = mesh.positions.iter().map(|at| at[axis]);
            of.fold((f32::MAX, f32::MIN), |(low, high), v| {
                (low.min(v), high.max(v))
            })
        });
        let place = |index: u32| Vec3::from_array(mesh.positions[index as usize]);
        let (mut out, mut all) = (0.0, 0.0);
        for face in mesh.indices.chunks(3) {
            let [a, b, c] = [place(face[0]), place(face[1]), place(face[2])];
            let normal = (b - a).cross(c - a);
            all += normal.length();
            out += normal.length() * normal.dot((a + b + c) * (1.0 / 3.0) - middle).signum();
        }
        (reach, out / all)
    }

    #[test]
    fn a_balloon_stands_on_its_neck_and_looks_outward() {
        let size = Vec3::new(2.4, 3.0, 2.4);
        let mut mesh = MeshData::default();
        push_balloon(&mut mesh, size, [0.8, 0.2, 0.1, 1.0]);
        let (reach, out) = measured(&mesh, Vec3::Y * 1.6);
        assert!((reach[0].1 - reach[0].0 - size.x).abs() < 0.15, "{reach:?}");
        assert!(reach[1].0 > -0.1 && (reach[1].1 - size.y).abs() < 0.01);
        assert!(out > 0.95, "{out}");
    }

    #[test]
    fn a_thruster_is_as_large_as_it_says_and_its_gas_goes_behind_it() {
        let size = Vec3::new(0.4, 0.4, 0.8);
        let mut mesh = MeshData::default();
        push_thruster(&mut mesh, size, [0.1, 0.5, 0.5, 1.0]);
        let (reach, out) = measured(&mesh, Vec3::ZERO);
        assert!((reach[2].1 - reach[2].0 - size.z).abs() < 0.01, "{reach:?}");
        assert!(reach[0].1 <= size.x * 0.56 && out > 0.6, "{reach:?} {out}");
        let mut gas = MeshData::default();
        push_plume(&mut gas, Vec3::new(0.3, 0.3, 3.0), [1.0; 4]);
        let (reach, _) = measured(&gas, Vec3::Z * 0.3);
        assert!(reach[2].0 >= 0.0 && reach[2].1 > 0.9);
    }
}
