//! Beams, posts and arches: the small solid pieces that what stands out from a building is put
//! together from.

use crate::mesh::BuiltMesh;
use ow_math::DVec3;

/// A place by a building, by three distances in metres: two on the ground and one up. Seen from
/// above, the second is a quarter turn left of the first.
pub(crate) type At<'a> = &'a dyn Fn(f64, f64, f64) -> DVec3;
/// From one distance to another, in metres.
pub(crate) type Span = (f64, f64);

/// How many flat pieces the curve of an arch is made of.
const ARCH_STEPS: u32 = 6;

/// Adds a beam seen from all sides but from above, with level ends. `rises` gives its underside
/// and its top at a distance along its second direction, so that it may slope that way.
pub(crate) fn add_beam(
    mesh: &mut BuiltMesh,
    at: At<'_>,
    ((x0, x1), (y0, y1)): (Span, Span),
    rises: &dyn Fn(f64) -> Span,
    color: [f32; 4],
) {
    let ((low0, high0), (low1, high1)) = (rises(y0), rises(y1));
    let (a, b, c, d) = (
        at(x0, y0, low0),
        at(x1, y0, low0),
        at(x1, y1, low1),
        at(x0, y1, low1),
    );
    let (e, f, g, h) = (
        at(x0, y0, high0),
        at(x1, y0, high0),
        at(x1, y1, high1),
        at(x0, y1, high1),
    );
    for face in [
        [a, b, f, e],
        [b, c, g, f],
        [c, d, h, g],
        [d, a, e, h],
        [d, c, b, a],
    ] {
        mesh.quad(face, color);
    }
}

/// Adds a block with a top, narrower there than at its foot by `narrows` on each side, in metres.
pub(crate) fn add_post(
    mesh: &mut BuiltMesh,
    at: At<'_>,
    ((x0, x1), (y0, y1)): (Span, Span),
    (low, high): Span,
    narrows: f64,
    color: [f32; 4],
) {
    let foot = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let (u0, u1, v0, v1) = (x0 + narrows, x1 - narrows, y0 + narrows, y1 - narrows);
    let head = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)];
    for side in 0..foot.len() {
        let next = (side + 1) % foot.len();
        let (a, b, c, d) = (foot[side], foot[next], head[next], head[side]);
        mesh.quad(
            [
                at(a.0, a.1, low),
                at(b.0, b.1, low),
                at(c.0, c.1, high),
                at(d.0, d.1, high),
            ],
            color,
        );
    }
    mesh.quad(head.map(|(x, y)| at(x, y, high)), color);
}

/// The corners of a half round, from its right end over the top to its left, about a middle at
/// the height where it springs.
pub(crate) fn half_round(middle: f64, springs: f64, radius: f64) -> impl Iterator<Item = Span> {
    (0..=ARCH_STEPS).map(move |step| {
        let turn = f64::from(step) / f64::from(ARCH_STEPS) * std::f64::consts::PI;
        (middle + radius * turn.cos(), springs + radius * turn.sin())
    })
}

/// Adds a wall `thick` metres thick, along the first direction from `x` and with its outer face
/// at `y`, that has an arch in its middle, `open` metres wide, which springs at `springs`.
pub(crate) fn add_arched_wall(
    mesh: &mut BuiltMesh,
    at: At<'_>,
    ((x0, x1), y, thick): (Span, f64, f64),
    (low, high): Span,
    (open, springs): Span,
    color: [f32; 4],
) {
    let middle = f64::midpoint(x0, x1);
    let radius = (open * 0.5).min(high - springs).max(0.0);
    let (left, right) = (middle - open * 0.5, middle + open * 0.5);
    let curve: Vec<Span> = half_round(middle, springs, radius)
        .map(|(x, up)| (middle + (x - middle) * open * 0.5 / radius.max(1e-6), up))
        .collect();
    // The edge of the opening, from the foot of its right side over the top to its left.
    let mut round = vec![(right, low)];
    round.extend(&curve);
    round.push((left, low));
    let origin = at(0.0, 0.0, 0.0);
    let (ahead, out, up) = (
        at(1.0, 0.0, 0.0) - origin,
        at(0.0, 1.0, 0.0) - origin,
        at(0.0, 0.0, 1.0) - origin,
    );
    // The face looks away from the building, and the back towards it.
    let over = |edge: &Span| (edge.0, high);
    let right_side = [((x1, low), (x1, high)), ((right, low), (right, high))];
    let left_side = [((left, low), (left, high)), ((x0, low), (x0, high))];
    let arch: Vec<(Span, Span)> = curve.iter().map(|edge| (*edge, over(edge))).collect();
    for side in [&right_side[..], &arch, &left_side] {
        let place = |place: Span, y: f64| at(place.0, y, place.1);
        let face = side
            .iter()
            .map(|(low, high)| (place(*low, y), place(*high, y)));
        mesh.ribbon(face, &|_| out, color, &[]);
        let back = side
            .iter()
            .rev()
            .map(|(low, high)| (place(*low, y - thick), place(*high, y - thick)));
        mesh.ribbon(back, &|_| -out, color, &[]);
    }
    // Under the arch and beside it, and the two ends of the wall.
    let under = round
        .iter()
        .map(|place| (at(place.0, y, place.1), at(place.0, y - thick, place.1)));
    let inward = |index: usize| {
        let (x, height) = round.get(index).copied().unwrap_or_default();
        ahead * (middle - x) + up * (springs - height).min(0.0)
    };
    let inward = |index: usize| inward(index).try_normalize().unwrap_or(-up);
    mesh.ribbon(under, &inward, color, &[]);
    for (x, first, second) in [(x0, y, y - thick), (x1, y - thick, y)] {
        mesh.quad(
            [
                at(x, first, low),
                at(x, second, low),
                at(x, second, high),
                at(x, first, high),
            ],
            color,
        );
    }
}
