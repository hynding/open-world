//! A large mesh of a tile in pieces that a renderer packs more tightly.

use crate::steps::Step;
use ow_built::BuiltMesh;
use ow_math::{DVec3, Vec3};
use ow_port_render::{MeshData, MeshPacker, MeshPacking, ReadyMesh};

/// The most vertices a piece has: as many as short indices reach.
const MOST_VERTICES: usize = MeshPacking::MOST_FOR_SHORT_INDICES;
/// How many times a mesh is halved at the most.
const MOST_HALVINGS: u32 = 6;

/// The mesh as it is when it has few enough vertices for short indices, or else in halves by
/// where its triangles are, until every piece has. All keep the centre of the whole.
pub(crate) fn in_pieces(mesh: BuiltMesh) -> Vec<BuiltMesh> {
    in_pieces_about(mesh, &[])
}

/// The same, with what stands about some places in pieces of their own: each is a point in
/// Earth-centred metres and how far about it, in metres. A renderer places the corners of a
/// piece by shares of the box around it, so in the mesh of a whole tile they move by some
/// millimetres. That shows on small things a step away, such as a picture on a wall.
pub(crate) fn in_pieces_about(mesh: BuiltMesh, places: &[Spot]) -> Vec<BuiltMesh> {
    let mut cutting = Cutting::of(mesh, places.to_vec());
    let mut pieces = Vec::new();
    while !cutting.is_done() {
        pieces.extend(cutting.go_on());
    }
    pieces
}

/// A place in Earth-centred metres, and how far about it, in metres.
pub(crate) type Spot = (DVec3, f64);

/// A mesh that is being cut in pieces, a little at a time: a large one takes some milliseconds
/// for each time it is halved.
pub(crate) struct Cutting(Vec<(BuiltMesh, Cut)>);

/// What is to be done next to a part of a mesh that is being cut.
enum Cut {
    /// Taking out what stands about these places.
    About(std::vec::IntoIter<Spot>),
    /// Halving, so many times at the most.
    Halve(u32),
    /// Taking out one of the halves and then the other, by which triangles are in the second.
    Take(Vec<bool>, Half, u32),
}

#[derive(Clone, Copy, PartialEq)]
enum Half {
    First,
    Second,
}

impl Cutting {
    /// Begins to cut a mesh, with what stands about some places in pieces of their own.
    pub(crate) fn of(mesh: BuiltMesh, places: Vec<Spot>) -> Self {
        Self(vec![(mesh, Cut::About(places.into_iter()))])
    }

    /// Whether every piece has been given.
    pub(crate) fn is_done(&self) -> bool {
        self.0.is_empty()
    }

    /// Cuts once, and gives the next piece if that was all there was to it.
    pub(crate) fn go_on(&mut self) -> Option<BuiltMesh> {
        let (mesh, cut) = self.0.pop()?;
        match cut {
            Cut::About(mut places) => {
                let Some(place) = places.next() else {
                    return self.halve(mesh, MOST_HALVINGS);
                };
                let (within, beyond) = about(mesh, place);
                self.0.push((beyond, Cut::About(places)));
                self.0
                    .extend(within.map(|within| (within, Cut::Halve(MOST_HALVINGS))));
                None
            }
            Cut::Halve(times) => self.halve(mesh, times),
            Cut::Take(is_second, half, times) => {
                let triangles = mesh.indices.as_chunks::<3>().0.iter().zip(&is_second);
                let chosen =
                    triangles.filter(|(_, is_second)| **is_second == (half == Half::Second));
                let part = part_of(&mesh, chosen.map(|(one, _)| one));
                if half == Half::First {
                    self.0
                        .push((mesh, Cut::Take(is_second, Half::Second, times)));
                }
                self.0.push((part, Cut::Halve(times - 1)));
                None
            }
        }
    }

    fn halve(&mut self, mesh: BuiltMesh, times: u32) -> Option<BuiltMesh> {
        if mesh.positions.len() <= MOST_VERTICES || times == 0 {
            return Some(mesh);
        }
        let is_second = second_half(&mesh);
        self.0
            .push((mesh, Cut::Take(is_second, Half::First, times)));
        None
    }
}

/// The part of a mesh about a place, if there is any, and the rest of it.
fn about(mesh: BuiltMesh, (place, reach_m): Spot) -> (Option<BuiltMesh>, BuiltMesh) {
    let place = (place - mesh.center).as_vec3();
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
    if !triangles.iter().any(is_within) {
        return (None, mesh);
    }
    let within = part_of(&mesh, triangles.iter().filter(|one| is_within(one)));
    let beyond = part_of(&mesh, triangles.iter().filter(|one| !is_within(one)));
    (Some(within), beyond)
}

/// Which triangles of a mesh are in its second half along the way it is longest.
fn second_half(mesh: &BuiltMesh) -> Vec<bool> {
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
    along(axis).map(|at| *at >= middle).collect()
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

/// A piece of a mesh made ready for the renderer, with the place it is measured from in
/// Earth-centred metres.
pub(crate) struct ReadyPiece {
    pub(crate) center: DVec3,
    pub(crate) mesh: ReadyMesh,
}

/// How the meshes of a tile are made ready.
#[derive(Clone, Copy)]
pub(crate) struct Packing {
    packer: MeshPacker,
    within_m: f32,
}

impl Packing {
    /// For the tiles of a level.
    pub(crate) fn of(packer: MeshPacker, level: u8) -> Self {
        Self {
            packer,
            within_m: rough_m(level),
        }
    }

    /// Makes one piece ready, or `None` when there is nothing in it.
    pub(crate) fn ready(self, piece: BuiltMesh) -> Option<ReadyPiece> {
        (!piece.is_empty()).then(|| ReadyPiece {
            center: piece.center,
            mesh: (self.packer)(data_of(piece), self.within_m),
        })
    }

    /// Cuts several surfaces in pieces and makes those ready, a step for each cut and each
    /// piece, and goes on with `next`. Those of a surface with nothing in it are none.
    pub(crate) fn ready_all<P: Copy + Send + 'static, T: 'static>(
        self,
        surfaces: Vec<(P, Cutting)>,
        next: impl FnOnce(ReadySurfaces<P>) -> Step<T> + Send + 'static,
    ) -> Step<T> {
        let ready = surfaces.iter().map(|(which, _)| (*which, Vec::new()));
        let ready = ready.collect();
        let left: Vec<Cutting> = surfaces.into_iter().map(|(_, cutting)| cutting).collect();
        self.cut_on(left.into_iter().enumerate(), None, ready, next)
    }

    fn cut_on<P: Send + 'static, T: 'static>(
        self,
        mut left: std::iter::Enumerate<std::vec::IntoIter<Cutting>>,
        now: Option<(usize, Cutting)>,
        mut ready: ReadySurfaces<P>,
        next: impl FnOnce(ReadySurfaces<P>) -> Step<T> + Send + 'static,
    ) -> Step<T> {
        Step::more(move || {
            let now = now.filter(|(_, cutting)| !cutting.is_done());
            let Some((at, mut cutting)) = now.or_else(|| left.next()) else {
                return next(ready);
            };
            if let Some(piece) = cutting.go_on()
                && let Some((_, pieces)) = ready.get_mut(at)
            {
                pieces.extend(self.ready(piece));
            }
            self.cut_on(left, Some((at, cutting)), ready, next)
        })
    }
}

/// Surfaces whose pieces are ready.
pub(crate) type ReadySurfaces<P> = Vec<(P, Vec<ReadyPiece>)>;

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
    fn a_very_large_mesh_is_cut_a_step_at_a_time() {
        let whole = squares(60_000);
        let mut cutting = Cutting::of(whole.clone(), Vec::new());
        let (mut steps, mut pieces) = (0, Vec::new());
        while !cutting.is_done() {
            pieces.extend(cutting.go_on());
            steps += 1;
        }
        // Three halvings of three steps each, and a look at each of the four pieces.
        assert_eq!((steps, pieces.len()), (13, 4));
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
