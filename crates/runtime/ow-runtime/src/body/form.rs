//! Round forms with folds in them, for bodies and what they wear.

use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// A ring of a form: its height, how far behind the axis its middle is, and half its width and
/// its depth, in metres.
pub(super) type Ring = (f32, f32, f32, f32);

/// What is of a place on a form its own: how much farther out it is, in metres, and how bright,
/// as a share.
pub(super) type Own = (f32, f32);

/// A place that is as the rings have it.
pub(super) const PLAIN: Own = (0.0, 1.0);

/// Where a place on a form is: its height in metres, and the way out from the axis there, whose
/// parts to the right and behind are from -1 to 1.
#[derive(Debug, Clone, Copy)]
pub(super) struct Place {
    pub(super) up_m: f32,
    pub(super) right: f32,
    pub(super) behind: f32,
}

impl Place {
    /// How far round the axis it is, in radians from the right towards behind.
    pub(super) fn turned_rad(&self) -> f32 {
        self.behind.atan2(self.right)
    }

    /// How far it is from one height to another, as a share from 0 to 1, with a soft start and
    /// end.
    pub(super) fn between(&self, from_m: f32, to_m: f32) -> f32 {
        eased((self.up_m - from_m) / (to_m - from_m))
    }
}

/// A share from 0 to 1 with a soft start and end.
pub(super) fn eased(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// A value on the smooth line through four that are as far apart, a share of the way from the
/// second to the third.
fn between([before, from, to, after]: [f32; 4], share: f32) -> f32 {
    let (squared, cubed) = (share * share, share * share * share);
    0.5 * (2.0 * from
        + (to - before) * share
        + (2.0 * before - 5.0 * from + 4.0 * to - after) * squared
        + (3.0 * from - before - 3.0 * to + after) * cubed)
}

/// The rings with `steps - 1` more between each and the next, on smooth lines.
pub(super) fn refined(rings: &[Ring], steps: usize) -> Vec<Ring> {
    let last = rings.len().saturating_sub(1);
    let ring = |index: usize| rings.get(index.min(last)).copied().unwrap_or_default();
    let mut all: Vec<Ring> = (0..last)
        .flat_map(|index| {
            let near = [
                ring(index.saturating_sub(1)),
                ring(index),
                ring(index + 1),
                ring(index + 2),
            ];
            (0..steps).map(move |step| {
                let share = step as f32 / steps as f32;
                let of = |part: fn(&Ring) -> f32| between(near.each_ref().map(part), share);
                let up_m = near[1].0 + (near[2].0 - near[1].0) * share;
                (
                    up_m,
                    of(|ring| ring.1),
                    of(|ring| ring.2).max(0.0),
                    of(|ring| ring.3).max(0.0),
                )
            })
        })
        .collect();
    all.push(ring(last));
    all
}

/// Adds a form round the Y axis through rings from the top down, with as many corners to a ring
/// and as many rings from each to the next as `fine`. `own` says what of each place is its own.
/// Both ends are closed.
pub(super) fn push_form(
    mesh: &mut MeshData,
    (around, steps): (usize, usize),
    rings: &[Ring],
    color: [f32; 4],
    own: impl Fn(Place) -> Own,
) {
    let turned = |corner: usize| corner as f32 / around as f32 * TAU;
    push_form_of(mesh, (around, steps), rings, turned, |at, place| {
        let (out_m, bright) = own(place);
        let way = Vec3::new(place.right, 0.0, place.behind);
        let [red, green, blue, alpha] = color;
        let color = [red * bright, green * bright, blue * bright, alpha];
        (at + way * out_m, color)
    });
}

/// The same with the corners of a ring at the angles that `turned` gives, in radians from the
/// right towards behind, and with `made` to give the place in metres and the colour of each
/// vertex.
pub(super) fn push_form_of(
    mesh: &mut MeshData,
    (around, steps): (usize, usize),
    rings: &[Ring],
    turned: impl Fn(usize) -> f32,
    made: impl Fn(Vec3, Place) -> (Vec3, [f32; 4]),
) {
    let rings = refined(rings, steps);
    let (base, first_index) = (mesh.positions.len(), mesh.indices.len());
    let mut push = |(at, color): (Vec3, [f32; 4])| {
        mesh.positions.push(at.to_array());
        mesh.normals.push([0.0, 1.0, 0.0]);
        mesh.uvs.push([0.0, 0.0]);
        mesh.colors.push(color);
    };
    for (up_m, back_m, wide_m, deep_m) in &rings {
        for corner in 0..around {
            let (behind, right) = turned(corner).sin_cos();
            let at = Vec3::new(right * wide_m, *up_m, back_m + behind * deep_m);
            let place = Place {
                up_m: *up_m,
                right,
                behind,
            };
            push(made(at, place));
        }
    }
    let ends = [(rings.first(), 1.0_f32), (rings.last(), -1.0)];
    for (end, way) in ends {
        let (up_m, back_m, wide_m, deep_m) = end.copied().unwrap_or_default();
        let at = Vec3::new(0.0, up_m + way * wide_m.min(deep_m) * 0.3, back_m);
        // The middle of an end is at no side.
        let place = Place {
            up_m,
            right: 0.0,
            behind: 0.0,
        };
        push(made(at, place));
    }
    let (base_index, sides) = (base as u32, around as u32);
    let last = rings.len() as u32 - 1;
    for ring in 0..last {
        for corner in 0..sides {
            let next = (corner + 1) % sides;
            let row = base_index + ring * sides;
            let (a, b) = (row + corner, row + next);
            let (c, d) = (a + sides, b + sides);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    let top = base_index + (last + 1) * sides;
    for corner in 0..sides {
        let next = (corner + 1) % sides;
        mesh.indices
            .extend([top, base_index + next, base_index + corner]);
        let low = base_index + last * sides;
        mesh.indices.extend([top + 1, low + corner, low + next]);
    }
    smooth(mesh, base, first_index);
}

/// Works out the normals of the vertices from one on, out of the triangles from one index on.
pub(super) fn smooth(mesh: &mut MeshData, first_vertex: usize, first_index: usize) {
    let mut sums = vec![Vec3::ZERO; mesh.positions.len().saturating_sub(first_vertex)];
    let at = |index: u32| {
        let own = mesh.positions.get(index as usize).copied();
        Vec3::from_array(own.unwrap_or_default())
    };
    let new = mesh.indices.get(first_index..).unwrap_or_default();
    for corners in new.as_chunks::<3>().0 {
        let [a, b, c] = corners.map(at);
        let turned = (b - a).cross(c - a);
        for corner in corners {
            if let Some(sum) = (*corner as usize)
                .checked_sub(first_vertex)
                .and_then(|index| sums.get_mut(index))
            {
                *sum += turned;
            }
        }
    }
    let own = mesh.normals.iter_mut().skip(first_vertex);
    for (normal, sum) in own.zip(sums) {
        if let Some(way) = sum.try_normalize() {
            *normal = way.to_array();
        }
    }
}

/// How much a normal looks the way each face at it does, at least: the cosine of the angle
/// between them.
const LEAST_ALONG: f32 = 0.05;
/// How many times all faces are gone through to have it so.
const ROUNDS: usize = 4;

/// Has every normal look out of the faces at it. Where a small face stands against large ones,
/// as at the rim of a collar, what they look like together may be the back of the small one,
/// which would be lit from behind.
pub(super) fn light_from_ahead(mesh: &mut MeshData) {
    for _ in 0..ROUNDS {
        let mut is_done = true;
        for corners in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = corners.map(|index| {
                let own = mesh.positions.get(index as usize).copied();
                Vec3::from_array(own.unwrap_or_default())
            });
            let Some(faces) = (b - a).cross(c - a).try_normalize() else {
                continue;
            };
            for corner in corners {
                let own = usize::try_from(*corner).unwrap_or(usize::MAX);
                let Some(normal) = mesh.normals.get_mut(own) else {
                    continue;
                };
                let way = Vec3::from_array(*normal);
                let along = way.dot(faces);
                if along < LEAST_ALONG {
                    is_done = false;
                    let turned = way + faces * (LEAST_ALONG * 1.5 - along);
                    *normal = turned.normalize_or(faces).to_array();
                }
            }
        }
        if is_done {
            return;
        }
    }
}

/// Makes the vertices from one on brighter or darker, each by the share `bright` gives for its
/// place in metres.
pub(super) fn shade(mesh: &mut MeshData, first_vertex: usize, bright: impl Fn(Vec3) -> f32) {
    let own = mesh.colors.iter_mut().zip(&mesh.positions);
    for (color, at) in own.skip(first_vertex) {
        let share = bright(Vec3::from_array(*at));
        for channel in color.iter_mut().take(3) {
            *channel *= share;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RINGS: [Ring; 3] = [
        (0.5, 0.0, 0.1, 0.1),
        (0.2, 0.0, 0.2, 0.2),
        (0.0, 0.0, 0.1, 0.1),
    ];

    #[test]
    fn a_form_goes_through_its_rings_and_looks_outwards() {
        let mut mesh = MeshData::default();
        push_form(&mut mesh, (12, 4), &RINGS, [1.0; 4], |_| PLAIN);
        mesh.validate().unwrap();
        assert_eq!(mesh.positions.len(), 12 * 9 + 2);
        let widest = mesh.positions.iter().map(|at| at[0]).fold(0.0, f32::max);
        assert!((0.2..0.22).contains(&widest), "{widest}");
        for (at, normal) in mesh.positions.iter().zip(&mesh.normals).take(12 * 9) {
            let out = Vec3::new(at[0], 0.0, at[2]).normalize_or(Vec3::Y);
            assert!(out.dot(Vec3::from_array(*normal)) > 0.3);
        }
    }

    #[test]
    fn folds_move_a_form_and_shade_it() {
        let mut mesh = MeshData::default();
        push_form(&mut mesh, (8, 2), &RINGS, [0.5, 0.4, 0.2, 1.0], |place| {
            (0.01 * place.between(0.2, 0.0), 0.5)
        });
        let first = mesh.colors.first().unwrap();
        assert!((first[0] - 0.25).abs() < 1e-6 && (first[3] - 1.0).abs() < 1e-6);
        let low = mesh.positions[8 * 4];
        assert!((low[0] - 0.11).abs() < 1e-5, "{low:?}");
        shade(&mut mesh, 0, |_| 2.0);
        assert!((mesh.colors[0][0] - 0.5).abs() < 1e-6);
    }
}
