//! Windows that are seen through, in vehicles that are built with dark glass lying on closed
//! walls: what is right behind each pane is cut away, and its edge is as deep as the wall.

use super::{is_glass, push_face};
use ow_math::Vec3;
use ow_port_render::MeshData;

/// How far behind a pane, and how far before it, a wall is cut away, in metres.
const BEHIND_M: f32 = 0.14;
const BEFORE_M: f32 = 0.03;
/// How much alike a wall and the pane on it face: the cosine of the angle between them.
const LIES_ALONG: f32 = 0.8;
/// How deep the edge round a pane is, in metres, and its colour: rubber and trim.
const EDGE_M: f32 = 0.09;
const EDGE: [f32; 4] = [0.02, 0.02, 0.022, 0.0];
/// Pieces smaller than this are left out, in square metres.
const LEAST_M2: f32 = 2e-5;

/// A corner of a piece of wall: where it is, which way it faces and its colour.
#[derive(Debug, Clone, Copy)]
struct Corner {
    at: Vec3,
    normal: [f32; 3],
    color: [f32; 4],
}

impl Corner {
    /// What is on the way to another.
    fn towards(self, to: Self, share: f32) -> Self {
        let between = |a: f32, b: f32| a + (b - a) * share;
        let mut way = self;
        way.at = self.at.lerp(to.at, share);
        for (one, other) in way.normal.iter_mut().zip(to.normal) {
            *one = between(*one, other);
        }
        for (one, other) in way.color.iter_mut().zip(to.color) {
            *one = between(*one, other);
        }
        way
    }
}

/// A plane, by the way it faces and how far along that it is.
#[derive(Debug, Clone, Copy)]
struct Plane {
    out: Vec3,
    at: f32,
}

impl Plane {
    fn beyond(self, place: Vec3) -> f32 {
        self.out.dot(place) - self.at
    }

    /// Parts a piece into what is beyond the plane and what is not.
    fn parts(self, piece: &[Corner]) -> (Vec<Corner>, Vec<Corner>) {
        let (mut beyond, mut within) = (Vec::new(), Vec::new());
        for (number, corner) in piece.iter().enumerate() {
            let Some(next) = piece.get((number + 1) % piece.len()) else {
                continue;
            };
            let (here, there) = (self.beyond(corner.at), self.beyond(next.at));
            if here >= 0.0 {
                beyond.push(*corner);
            }
            if here <= 0.0 {
                within.push(*corner);
            }
            if here * there < 0.0 {
                let on = corner.towards(*next, here / (here - there));
                beyond.push(on);
                within.push(on);
            }
        }
        (beyond, within)
    }
}

/// How large a flat piece with its corners in order is, in square metres.
fn area_m2(piece: &[Corner]) -> f32 {
    let Some(first) = piece.first() else {
        return 0.0;
    };
    let of = piece.windows(2).map(|pair| match pair {
        [a, b] => (a.at - first.at).cross(b.at - first.at),
        _ => Vec3::ZERO,
    });
    of.fold(Vec3::ZERO, |sum, part| sum + part).length() * 0.5
}

/// A pane: its corners, counter-clockwise from where it is seen, and the way it faces.
struct Pane {
    corners: Vec<Vec3>,
    faces: Vec3,
}

impl Pane {
    /// What is right behind it and a little before it, as the planes round that.
    fn planes(&self) -> Vec<Plane> {
        let middle = self.middle();
        let mut planes: Vec<Plane> = self
            .edges()
            .map(|(a, b)| {
                let out = (b - a).cross(self.faces).normalize_or(Vec3::ZERO);
                Plane {
                    out,
                    at: out.dot(a),
                }
            })
            .collect();
        for (out, far) in [(self.faces, BEFORE_M), (self.faces * -1.0, BEHIND_M)] {
            planes.push(Plane {
                out,
                at: out.dot(middle) + far,
            });
        }
        planes
    }

    fn middle(&self) -> Vec3 {
        let sum = self.corners.iter().fold(Vec3::ZERO, |sum, at| sum + *at);
        sum * (1.0 / self.corners.len().max(1) as f32)
    }

    fn edges(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        let next = self.corners.iter().cycle().skip(1);
        self.corners.iter().copied().zip(next.copied())
    }
}

/// Adds a flat pane that faces `toward`, one of the ways along the axes, where a box about
/// `middle` so large has that side.
pub(crate) fn push_pane(
    mesh: &mut MeshData,
    (middle, size): (Vec3, Vec3),
    toward: Vec3,
    color: [f32; 4],
) {
    let face = middle + toward.mul_elements(size) * 0.5;
    let right = Vec3::Y.cross(toward).mul_elements(size) * 0.5;
    let up = Vec3::Y * (size.y * 0.5);
    push_face(
        mesh,
        [
            face - right - up,
            face + right - up,
            face + right + up,
            face - right + up,
        ],
        color,
    );
}

/// The panes of a mesh. Two triangles side by side in the same plane are one pane.
fn panes_of(mesh: &MeshData) -> Vec<Pane> {
    let place = |index: u32| {
        let at = mesh.positions.get(index as usize);
        at.copied().map_or(Vec3::ZERO, Vec3::from_array)
    };
    let faces = |[a, b, c]: [u32; 3]| {
        (place(b) - place(a))
            .cross(place(c) - place(a))
            .normalize_or(Vec3::ZERO)
    };
    let of_glass = |triangle: &[u32; 3]| {
        triangle.iter().all(|index| {
            let color = mesh.colors.get(*index as usize);
            color.copied().is_some_and(is_glass)
        })
    };
    let mut panes: Vec<Pane> = Vec::new();
    let mut before: Option<[u32; 3]> = None;
    for triangle in mesh.indices.as_chunks::<3>().0 {
        if !of_glass(triangle) {
            before = None;
            continue;
        }
        let out = faces(*triangle);
        // The second half of a face of four corners is a, c, d after a, b, c.
        if let Some([a, b, c]) = before
            && triangle[0] == a
            && triangle[1] == c
            && faces([a, b, c]).dot(out) > 0.999
            && let Some(pane) = panes.last_mut()
        {
            pane.corners.push(place(triangle[2]));
            before = None;
            continue;
        }
        panes.push(Pane {
            corners: triangle.map(place).to_vec(),
            faces: out,
        });
        before = Some(*triangle);
    }
    panes
}

/// Cuts away what is right behind and before the windows of a mesh, and gives each opening an
/// edge. Everything that lies across a window or farther in stays.
pub(crate) fn open_windows(mesh: &mut MeshData) {
    for pane in panes_of(mesh) {
        cut(mesh, &pane.planes(), &|out| {
            out.dot(pane.faces).abs() >= LIES_ALONG
        });
        let deep = pane.faces * -EDGE_M;
        for (a, b) in pane.edges().collect::<Vec<_>>() {
            push_face(mesh, [a, b, b + deep, a + deep], EDGE);
        }
    }
}

/// Takes out what of the walls of a mesh is within a box, by its lowest and highest corner.
pub(super) fn hollow_out(mesh: &mut MeshData, low: Vec3, high: Vec3) {
    let planes: Vec<Plane> = [Vec3::X, Vec3::Y, Vec3::Z]
        .into_iter()
        .flat_map(|way| {
            let back = way * -1.0;
            [
                Plane {
                    out: way,
                    at: way.dot(high),
                },
                Plane {
                    out: back,
                    at: back.dot(low),
                },
            ]
        })
        .collect();
    cut(mesh, &planes, &|_| true);
}

/// Cuts away what is within all the planes of every triangle that is not glass and that faces
/// a way that is `wanted`.
fn cut(mesh: &mut MeshData, planes: &[Plane], wanted: &dyn Fn(Vec3) -> bool) {
    let whole = std::mem::take(&mut mesh.indices);
    for triangle in whole.as_chunks::<3>().0 {
        let corners = triangle.map(|index| {
            let index = index as usize;
            Some(Corner {
                at: Vec3::from_array(*mesh.positions.get(index)?),
                normal: *mesh.normals.get(index)?,
                color: *mesh.colors.get(index)?,
            })
        });
        let [Some(a), Some(b), Some(c)] = corners else {
            continue;
        };
        let out = (b.at - a.at).cross(c.at - a.at).normalize_or(Vec3::ZERO);
        let is_apart = planes
            .iter()
            .any(|plane| [a, b, c].iter().all(|it| plane.beyond(it.at) >= 0.0));
        if is_apart || is_glass(a.color) || !wanted(out) {
            mesh.indices.extend(triangle);
            continue;
        }
        let mut left = vec![a, b, c];
        let mut kept: Vec<Vec<Corner>> = Vec::new();
        for plane in planes {
            let (beyond, within) = plane.parts(&left);
            if area_m2(&beyond) > LEAST_M2 {
                kept.push(beyond);
            }
            left = within;
        }
        if area_m2(&left) <= LEAST_M2 {
            // It only touched the opening.
            mesh.indices.extend(triangle);
            continue;
        }
        for piece in kept {
            let first = mesh.positions.len() as u32;
            for corner in &piece {
                mesh.positions.push(corner.at.to_array());
                mesh.normals.push(corner.normal);
                mesh.colors.push(corner.color);
            }
            for step in 1..piece.len() as u32 - 1 {
                mesh.indices.extend([first, first + step, first + step + 1]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car_mesh::GLASS;
    use crate::primitives::push_box;

    const WALL: [f32; 4] = [0.5, 0.1, 0.1, 1.0];

    /// How much of a mesh in a colour faces a way, in square metres.
    fn faces_m2(mesh: &MeshData, way: Vec3, color: [f32; 4]) -> f32 {
        let of = |index: u32| index as usize;
        let triangles = mesh.indices.as_chunks::<3>().0.iter();
        triangles
            .filter(|it| mesh.colors[of(it[0])] == color)
            .map(|it| {
                let [a, b, c] = it.map(|index| Vec3::from_array(mesh.positions[of(index)]));
                ((b - a).cross(c - a) * 0.5).dot(way).max(0.0)
            })
            .sum()
    }

    #[test]
    fn a_wall_behind_a_pane_has_a_hole_as_large_as_the_pane() {
        let mut mesh = MeshData::default();
        push_box(&mut mesh, Vec3::ZERO, Vec3::new(2.0, 2.0, 4.0), WALL);
        let toward = Vec3::Z * -1.0;
        let pane = (Vec3::new(0.2, 0.3, -2.0), Vec3::new(1.0, 0.8, 0.04));
        push_pane(&mut mesh, pane, toward, GLASS);
        open_windows(&mut mesh);
        assert_eq!(mesh.validate(), Ok(()));
        assert!((faces_m2(&mesh, toward, WALL) - 3.2).abs() < 1e-3);
        assert!((faces_m2(&mesh, toward, GLASS) - 0.8).abs() < 1e-3);
        // The other walls are as they were, and the hole has an edge that faces into it.
        for (way, large) in [(Vec3::Z, 4.0), (Vec3::X, 8.0), (Vec3::Y, 8.0)] {
            assert!((faces_m2(&mesh, way, WALL) - large).abs() < 1e-3);
        }
        assert!((faces_m2(&mesh, Vec3::Y, EDGE) - 1.0 * EDGE_M).abs() < 1e-4);
    }

    #[test]
    fn a_mesh_without_windows_stays_as_it_is() {
        let mut mesh = MeshData::default();
        push_box(&mut mesh, Vec3::ZERO, Vec3::ONE, WALL);
        let before = mesh.clone();
        open_windows(&mut mesh);
        assert_eq!(mesh, before);
    }
}
