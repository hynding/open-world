//! A large mesh of a tile in pieces that a renderer packs more tightly.

use ow_built::BuiltMesh;
use ow_math::{DVec3, Vec3};
use ow_port_render::{MeshData, MeshPacking};

/// The most vertices a piece has: as many as short indices reach.
const MOST_VERTICES: usize = MeshPacking::MOST_FOR_SHORT_INDICES;
/// How many times a mesh is halved at the most.
const MOST_HALVINGS: u32 = 6;

/// The mesh as it is when it has few enough vertices for short indices, or else in halves by
/// where its triangles are, until every piece has. All keep the centre of the whole.
pub(crate) fn in_pieces(mesh: BuiltMesh) -> Vec<BuiltMesh> {
    in_pieces_about(mesh, Vec::new())
}

/// The same, with what stands about some places in pieces of their own, as
/// [`Halving::about`] makes them.
pub(crate) fn in_pieces_about(mesh: BuiltMesh, places: Vec<(DVec3, f64)>) -> Vec<BuiltMesh> {
    let mut halving = Halving::about(mesh, places);
    while !halving.step() {}
    halving.into_pieces()
}

/// A mesh on its way to pieces, for work that has to stop between two frames.
pub(crate) struct Halving {
    /// Places whose surroundings are still to be cut out of `whole`, the last first: each is a
    /// point in Earth-centred metres and how far about it, in metres.
    places: Vec<(DVec3, f64)>,
    whole: Option<BuiltMesh>,
    /// What may still be too large, the last first, and how many times each may be halved.
    waiting: Vec<(BuiltMesh, u32)>,
    pieces: Vec<BuiltMesh>,
}

impl Halving {
    /// The same, with what stands about some places in pieces of their own: each is a point in
    /// Earth-centred metres and how far about it, in metres. A renderer places the corners of a
    /// piece by shares of the box around it, so in the mesh of a whole tile they move by some
    /// millimetres. That shows on small things a step away, such as a picture on a wall.
    pub(crate) fn about(mesh: BuiltMesh, mut places: Vec<(DVec3, f64)>) -> Self {
        places.reverse();
        Self {
            places,
            whole: Some(mesh),
            waiting: Vec::new(),
            pieces: Vec::new(),
        }
    }

    /// Cuts out one place or halves one mesh at the most. Returns whether all is done.
    pub(crate) fn step(&mut self) -> bool {
        if let Some(whole) = self.whole.take() {
            let Some((place, reach_m)) = self.places.pop() else {
                self.waiting.insert(0, (whole, MOST_HALVINGS));
                return self.step();
            };
            let (within, beyond) = cut_out(&whole, (place - whole.center).as_vec3(), reach_m);
            if within.indices.is_empty() {
                self.whole = Some(whole);
            } else {
                self.waiting.insert(0, (within, MOST_HALVINGS));
                self.whole = Some(beyond);
            }
            return false;
        }
        while let Some((mesh, times)) = self.waiting.pop() {
            if mesh.positions.len() <= MOST_VERTICES || times == 0 {
                self.pieces.push(mesh);
                continue;
            }
            let [near, beyond] = halves(&mesh);
            self.waiting.push((beyond, times - 1));
            self.waiting.push((near, times - 1));
            return false;
        }
        true
    }

    /// The pieces that are done, in the order [`in_pieces`] has them.
    pub(crate) fn into_pieces(self) -> Vec<BuiltMesh> {
        self.pieces
    }
}

/// The triangles of a mesh that are wholly within so many metres of a place in it, and the rest.
fn cut_out(mesh: &BuiltMesh, place: Vec3, reach_m: f64) -> (BuiltMesh, BuiltMesh) {
    let near: Vec<bool> = mesh
        .positions
        .iter()
        .map(|at| f64::from(place.distance(Vec3::from_array(*at))) <= reach_m)
        .collect();
    let triangles = mesh.indices.as_chunks::<3>().0;
    let is_within = |triangle: &[u32; 3]| {
        let mut corners = triangle.iter();
        corners.all(|corner| near.get(*corner as usize) == Some(&true))
    };
    (
        part_of(mesh, triangles.iter().filter(|one| is_within(one))),
        part_of(mesh, triangles.iter().filter(|one| !is_within(one))),
    )
}

/// The two halves of a mesh by where its triangles are along its longest side.
fn halves(mesh: &BuiltMesh) -> [BuiltMesh; 2] {
    let triangles = mesh.indices.as_chunks::<3>().0;
    let place = |index: u32| mesh.positions.get(index as usize).copied();
    // By the first corner: a triangle is small beside a tile.
    let corners: Vec<[f32; 3]> = triangles
        .iter()
        .map(|[first, _, _]| place(*first).unwrap_or_default())
        .collect();
    let along = |axis: usize| corners.iter().filter_map(move |corner| corner.get(axis));
    let wide = |axis: usize| {
        let low = along(axis).copied().fold(f32::INFINITY, f32::min);
        along(axis).copied().fold(f32::NEG_INFINITY, f32::max) - low
    };
    let axis = (0..3)
        .max_by(|a, b| wide(*a).total_cmp(&wide(*b)))
        .unwrap_or(0);
    let mut sorted: Vec<f32> = along(axis).copied().collect();
    let half = sorted.len() / 2;
    let middle = *sorted.select_nth_unstable_by(half, f32::total_cmp).1;
    let is_beyond: Vec<bool> = along(axis).map(|at| *at >= middle).collect();
    [false, true].map(|beyond| {
        let chosen = triangles.iter().zip(&is_beyond);
        let chosen = chosen.filter(|(_, is_beyond)| **is_beyond == beyond);
        part_of(mesh, chosen.map(|(one, _)| one))
    })
}

/// Some triangles of a mesh with the vertices they need.
fn part_of<'a>(mesh: &BuiltMesh, triangles: impl Iterator<Item = &'a [u32; 3]>) -> BuiltMesh {
    const NONE: u32 = u32::MAX;
    let mut numbers = vec![NONE; mesh.positions.len()];
    let mut part = BuiltMesh {
        center: mesh.center,
        positions: Vec::new(),
        normals: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        indices: Vec::new(),
    };
    for index in triangles.flatten() {
        let at = *index as usize;
        let Some(number) = numbers.get_mut(at) else {
            continue;
        };
        if *number == NONE {
            *number = part.positions.len() as u32;
            part.positions.extend(mesh.positions.get(at));
            part.normals.extend(mesh.normals.get(at));
            part.colors.extend(mesh.colors.get(at));
            part.uvs.extend(mesh.uvs.get(at));
        }
        part.indices.push(*number);
    }
    part
}

/// How far a vertex of a tile of a level may be moved to take less memory, in metres: 5
/// millimetres in the finest, and twice as far in each coarser level, which is drawn from
/// twice as far off.
pub(crate) fn rough_m(level: u8) -> f32 {
    const FINEST: i32 = 15;
    const FINEST_M: f32 = 0.005;
    FINEST_M * 2.0_f32.powi((FINEST - i32::from(level)).max(0))
}

/// The mesh as the renderer takes it.
pub(crate) fn data_of(mesh: BuiltMesh) -> MeshData {
    MeshData {
        positions: mesh.positions,
        normals: mesh.normals,
        uvs: mesh.uvs,
        colors: mesh.colors,
        indices: mesh.indices,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nothing() -> BuiltMesh {
        let id = ow_geo::TileId::containing(15, 0.6, -2.0);
        BuiltMesh::new(&ow_built::BuiltTile::empty(id))
    }

    /// So many flat squares in a row along the second axis.
    fn squares(count: u32) -> BuiltMesh {
        let mut mesh = nothing();
        for at in 0..count {
            let y = at as f32;
            mesh.positions.extend([
                [0.0, y, 0.0],
                [0.5, y, 0.0],
                [0.5, y + 0.5, 0.0],
                [0.0, y + 0.5, 0.0],
            ]);
            mesh.normals.extend([[0.0, 0.0, 1.0]; 4]);
            mesh.colors.extend([[y / count as f32, 0.0, 0.0, 1.0]; 4]);
            let first = at * 4;
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
        }
        mesh
    }

    /// The corners and colours of all triangles, in an order of their own.
    fn corners(meshes: &[BuiltMesh]) -> Vec<String> {
        let mut all: Vec<String> = meshes
            .iter()
            .flat_map(|mesh| {
                mesh.indices.chunks(3).map(|triangle| {
                    let of = |index: &u32| {
                        let at = *index as usize;
                        (mesh.positions[at], mesh.normals[at], mesh.colors[at])
                    };
                    format!("{:?}", triangle.iter().map(of).collect::<Vec<_>>())
                })
            })
            .collect();
        all.sort();
        all
    }

    #[test]
    fn a_large_mesh_comes_in_pieces_with_every_triangle() {
        let whole = squares(20_000);
        let pieces = in_pieces(whole.clone());
        assert_eq!(pieces.len(), 2);
        assert!(
            pieces
                .iter()
                .all(|piece| piece.positions.len() <= MOST_VERTICES)
        );
        let vertices: usize = pieces.iter().map(|piece| piece.positions.len()).sum();
        assert!(vertices <= whole.positions.len() + 4);
        assert_eq!(corners(&pieces), corners(&[whole]));
    }

    #[test]
    fn a_very_large_mesh_is_halved_a_step_at_a_time() {
        let whole = squares(60_000);
        let mut halving = Halving::about(whole.clone(), Vec::new());
        let mut steps = 1;
        while !halving.step() {
            steps += 1;
        }
        assert_eq!(steps, 4, "three halvings and a look at what is left");
        assert!(halving.into_pieces() == in_pieces(whole));
    }

    #[test]
    fn a_small_mesh_stays_whole() {
        let small = squares(3);
        assert!(in_pieces(small.clone()) == [small]);
        assert_eq!(in_pieces(nothing()).len(), 1);
    }

    #[test]
    fn what_is_about_a_place_has_a_piece_of_its_own() {
        let whole = squares(1_000);
        let place = whole.center + DVec3::new(0.0, 500.0, 0.0);
        let pieces = in_pieces_about(whole.clone(), vec![(place, 10.0)]);
        assert_eq!(pieces.len(), 2);
        // Ten squares on either side, of which the last reaches out.
        let near = pieces[0].indices.len() / 6;
        assert!((19..=21).contains(&near), "{near}");
        assert_eq!(corners(&pieces), corners(std::slice::from_ref(&whole)));
        let far = whole.center + DVec3::new(500.0, 0.0, 0.0);
        assert!(in_pieces_about(whole.clone(), vec![(far, 10.0)]) == [whole]);
    }

    #[test]
    fn coarser_tiles_may_be_rougher() {
        assert_eq!(rough_m(15), 0.005);
        assert_eq!(rough_m(16), 0.005);
        assert_eq!(rough_m(13), 0.02);
    }
}
