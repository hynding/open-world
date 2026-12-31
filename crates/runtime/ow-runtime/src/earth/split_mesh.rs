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
    let mut pieces = Vec::new();
    halve(mesh, MOST_HALVINGS, &mut pieces);
    pieces
}

/// The same, with what stands about some places in pieces of their own: each is a point in
/// Earth-centred metres and how far about it, in metres. A renderer places the corners of a
/// piece by shares of the box around it, so in the mesh of a whole tile they move by some
/// millimetres. That shows on small things a step away, such as a picture on a wall.
pub(crate) fn in_pieces_about(mesh: BuiltMesh, places: &[(DVec3, f64)]) -> Vec<BuiltMesh> {
    let mut rest = mesh;
    let mut pieces = Vec::new();
    for (place, reach_m) in places {
        let place = (*place - rest.center).as_vec3();
        let near: Vec<bool> = rest
            .positions
            .iter()
            .map(|at| f64::from(place.distance(Vec3::from_array(*at))) <= *reach_m)
            .collect();
        let triangles = rest.indices.as_chunks::<3>().0;
        let is_within = |triangle: &[u32; 3]| {
            let mut corners = triangle.iter();
            corners.all(|corner| near.get(*corner as usize) == Some(&true))
        };
        let within = part_of(&rest, triangles.iter().filter(|one| is_within(one)));
        if within.indices.is_empty() {
            continue;
        }
        let beyond = part_of(&rest, triangles.iter().filter(|one| !is_within(one)));
        pieces.extend(in_pieces(within));
        rest = beyond;
    }
    pieces.extend(in_pieces(rest));
    pieces
}

fn halve(mesh: BuiltMesh, times: u32, pieces: &mut Vec<BuiltMesh>) {
    if mesh.positions.len() <= MOST_VERTICES || times == 0 {
        pieces.push(mesh);
        return;
    }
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
    for beyond in [false, true] {
        let chosen = triangles.iter().zip(&is_beyond);
        let chosen = chosen.filter(|(_, is_beyond)| **is_beyond == beyond);
        halve(
            part_of(&mesh, chosen.map(|(one, _)| one)),
            times - 1,
            pieces,
        );
    }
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
    fn a_small_mesh_stays_whole() {
        let small = squares(3);
        assert!(in_pieces(small.clone()) == [small]);
        assert_eq!(in_pieces(nothing()).len(), 1);
    }

    #[test]
    fn what_is_about_a_place_has_a_piece_of_its_own() {
        let whole = squares(1_000);
        let place = whole.center + DVec3::new(0.0, 500.0, 0.0);
        let pieces = in_pieces_about(whole.clone(), &[(place, 10.0)]);
        assert_eq!(pieces.len(), 2);
        // Ten squares on either side, of which the last reaches out.
        let near = pieces[0].indices.len() / 6;
        assert!((19..=21).contains(&near), "{near}");
        assert_eq!(corners(&pieces), corners(std::slice::from_ref(&whole)));
        let far = whole.center + DVec3::new(500.0, 0.0, 0.0);
        assert!(in_pieces_about(whole.clone(), &[(far, 10.0)]) == [whole]);
    }

    #[test]
    fn coarser_tiles_may_be_rougher() {
        assert_eq!(rough_m(15), 0.005);
        assert_eq!(rough_m(16), 0.005);
        assert_eq!(rough_m(13), 0.02);
    }
}
