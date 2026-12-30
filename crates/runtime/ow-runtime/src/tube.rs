//! Smooth tubes: what the bodies, necks, legs and tails of animals are drawn from.

use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// A ring of a tube in the plane down the middle of an animal: its height, how far behind
/// the middle it is, half its width and half its depth, in metres.
pub(crate) type Ring = (f32, f32, f32, f32);

/// How a tube is drawn.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tube<'a> {
    /// The rings from one end to the other.
    pub(crate) rings: &'a [Ring],
    /// How many corners each has.
    pub(crate) sides: usize,
    /// What is added to every place: a tube that hangs from a joint is drawn from there.
    pub(crate) moved: Vec3,
}

/// Adds a tube through its rings, each across the way it goes there. Both ends are closed
/// and all of it is smooth. `paint` gives the colour at a place, before it is moved, whose
/// skin faces some way.
pub(crate) fn push_tube(
    mesh: &mut MeshData,
    tube: Tube<'_>,
    paint: impl Fn(Vec3, Vec3) -> [f32; 4],
) {
    let Tube {
        rings,
        sides,
        moved,
    } = tube;
    let (Some(first), Some(last)) = (rings.first(), rings.last()) else {
        return;
    };
    let base = mesh.positions.len() as u32;
    let middle = |ring: &Ring| Vec3::new(0.0, ring.0, ring.1);
    let mut vertex = |at: Vec3, normal: Vec3| {
        mesh.positions.push((at + moved).to_array());
        mesh.normals.push(normal.to_array());
        mesh.colors.push(paint(at, normal));
    };
    let along = |index: usize| {
        let before = &rings[index.saturating_sub(1)];
        let after = &rings[(index + 1).min(rings.len() - 1)];
        let way = middle(after) - middle(before);
        let far = way.length().max(1e-4);
        let widens = ((after.2 + after.3) - (before.2 + before.3)) * 0.5 / far;
        (way * (1.0 / far), widens)
    };
    for (index, ring) in rings.iter().enumerate() {
        let (way, widens) = along(index);
        let across = way.cross(Vec3::X).normalize_or(Vec3::Y);
        let (wide, deep) = (ring.2, ring.3);
        for corner in 0..sides {
            let (sin, cos) = (corner as f32 / sides as f32 * TAU).sin_cos();
            let out = (Vec3::X * (cos * deep) + across * (sin * wide)).normalize_or(Vec3::Y);
            vertex(
                middle(ring) + Vec3::X * (cos * wide) + across * (sin * deep),
                (out - way * widens).normalize_or(out),
            );
        }
    }
    let end = rings.len() - 1;
    for (index, ring, out) in [(0, first, -1.0), (end, last, 1.0)] {
        let way = along(index).0 * out;
        vertex(middle(ring) + way * (ring.2.min(ring.3) * 0.35), way);
    }
    let sides = sides as u32;
    let near = base + end as u32 * sides;
    let ends = near + sides;
    for corner in 0..sides {
        let next = (corner + 1) % sides;
        for ring in 0..end as u32 {
            let (a, b) = (base + ring * sides + corner, base + ring * sides + next);
            let (c, d) = (a + sides, b + sides);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
        mesh.indices.extend([ends, base + next, base + corner]);
        mesh.indices.extend([ends + 1, near + corner, near + next]);
    }
}
