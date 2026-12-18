//! Turning a terrain tile into a mesh on the curved Earth.

use crate::TerrainTile;
use ow_geo::Geodetic;
use ow_math::DVec3;

/// A terrain tile as triangles.
///
/// Positions are metres relative to `center`, in the Earth-centred frame's
/// orientation, so the mesh is placed by translation alone and keeps full
/// precision anywhere on the globe.
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainMesh {
    /// The point the positions are relative to, in Earth-centred metres.
    pub center: DVec3,
    /// Vertex positions relative to `center`, in metres.
    pub positions: Vec<[f32; 3]>,
    /// Unit surface normals, one per vertex.
    pub normals: Vec<[f32; 3]>,
    /// Picture coordinates, one per vertex: (0, 0) is the north-west corner.
    pub uvs: Vec<[f32; 2]>,
    /// Triangles as triples of vertex indices, counter-clockwise from above.
    pub indices: Vec<u32>,
    /// The distance from `center` to the farthest vertex, in metres.
    pub radius_m: f32,
}

/// The Earth-centred position of every sample of a tile, ring included.
struct Grid {
    side: usize,
    points: Vec<DVec3>,
}

impl Grid {
    fn new(tile: &TerrainTile, exaggeration: f64) -> Self {
        let samples = i32::from(tile.samples());
        let bounds = tile.id().bounds();
        let step = 1.0 / f64::from(samples - 1);
        let side = usize::from(tile.samples()) + 2;
        let mut points = Vec::with_capacity(side * side);
        for row in -1..=samples {
            // The ring may fall beyond a pole; hold it at the pole there.
            let latitude = (bounds.south_rad + bounds.height_rad() * f64::from(row) * step)
                .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
            for column in -1..=samples {
                let longitude = bounds.west_rad + bounds.width_rad() * f64::from(column) * step;
                let height = f64::from(tile.height_m(column, row)) * exaggeration;
                points.push(Geodetic::new(latitude, longitude, height).to_ecef());
            }
        }
        Self { side, points }
    }

    /// The point at a column and row of the tile's own grid (-1 is the ring).
    fn at(&self, column: i32, row: i32) -> DVec3 {
        let index = |value: i32| usize::try_from(value + 1).unwrap_or(0).min(self.side - 1);
        self.points
            .get(index(row) * self.side + index(column))
            .copied()
            .unwrap_or(DVec3::ZERO)
    }
}

/// Builds the mesh for a tile.
///
/// `skirt_m` is how far a wall hangs down from each edge, in metres, to hide
/// the step where this tile meets a coarser or finer neighbour; zero leaves
/// the skirt off. `exaggeration` multiplies every height, and 1 is true scale.
pub fn build_mesh(tile: &TerrainTile, skirt_m: f64, exaggeration: f64) -> TerrainMesh {
    let samples = i32::from(tile.samples());
    let side = samples as u32;
    let grid = Grid::new(tile, exaggeration);
    let (low, high) = tile.height_range_m();
    let mut center_position = tile.id().bounds().center();
    center_position.height_m = f64::from(low + high) / 2.0 * exaggeration;
    let center = center_position.to_ecef();

    let vertex_count = (side * side) as usize + if skirt_m > 0.0 { 4 * side as usize } else { 0 };
    let mut mesh = TerrainMesh {
        center,
        positions: Vec::with_capacity(vertex_count),
        normals: Vec::with_capacity(vertex_count),
        uvs: Vec::with_capacity(vertex_count),
        indices: Vec::with_capacity(((side - 1) * (side - 1) * 6) as usize),
        radius_m: 0.0,
    };
    let step = 1.0 / (samples - 1) as f32;
    for row in 0..samples {
        for column in 0..samples {
            let point = grid.at(column, row);
            let east = grid.at(column + 1, row) - grid.at(column - 1, row);
            let north = grid.at(column, row + 1) - grid.at(column, row - 1);
            // At a pole a whole row is one point and the slope is undefined;
            // straight up is the right answer there.
            let up = point.normalize_or(DVec3::Z);
            let normal = east.cross(north).normalize_or(up);
            mesh.push(
                point - center,
                normal,
                [column as f32 * step, 1.0 - row as f32 * step],
            );
        }
    }
    for row in 0..side - 1 {
        for column in 0..side - 1 {
            let a = row * side + column;
            let (b, c, d) = (a + 1, a + side + 1, a + side);
            mesh.indices.extend([a, b, c, a, c, d]);
        }
    }
    if skirt_m > 0.0 {
        mesh.add_skirts(side, skirt_m);
    }
    mesh
}

impl TerrainMesh {
    fn push(&mut self, offset: DVec3, normal: DVec3, uv: [f32; 2]) {
        self.radius_m = self.radius_m.max(offset.length() as f32);
        self.positions
            .push([offset.x as f32, offset.y as f32, offset.z as f32]);
        self.normals
            .push([normal.x as f32, normal.y as f32, normal.z as f32]);
        self.uvs.push(uv);
    }

    /// Hangs a wall from each edge. Each skirt vertex copies the edge vertex
    /// above it, moved towards the centre of the Earth.
    fn add_skirts(&mut self, side: u32, skirt_m: f64) {
        let top = |column: u32, row: u32| row * side + column;
        // Each edge as its top vertices in order, and whether walking that
        // order keeps the outside of the tile on the right-hand side.
        let last = side - 1;
        let edges: [(Vec<u32>, bool); 4] = [
            ((0..side).map(|column| top(column, 0)).collect(), true),
            ((0..side).map(|column| top(column, last)).collect(), false),
            ((0..side).map(|row| top(0, row)).collect(), false),
            ((0..side).map(|row| top(last, row)).collect(), true),
        ];
        for (tops, outside_on_right) in edges {
            let first_bottom = self.positions.len() as u32;
            for &index in &tops {
                let i = index as usize;
                let (Some(position), Some(normal), Some(uv)) = (
                    self.positions.get(i).copied(),
                    self.normals.get(i).copied(),
                    self.uvs.get(i).copied(),
                ) else {
                    continue;
                };
                let offset = DVec3::new(
                    f64::from(position[0]),
                    f64::from(position[1]),
                    f64::from(position[2]),
                );
                let down = (self.center + offset).normalize_or(DVec3::Z) * -skirt_m;
                let normal = DVec3::new(
                    f64::from(normal[0]),
                    f64::from(normal[1]),
                    f64::from(normal[2]),
                );
                self.push(offset + down, normal, uv);
            }
            for (step, pair) in tops.windows(2).enumerate() {
                let (Some(&a), Some(&b)) = (pair.first(), pair.get(1)) else {
                    continue;
                };
                let (a_low, b_low) = (first_bottom + step as u32, first_bottom + step as u32 + 1);
                if outside_on_right {
                    self.indices.extend([a, a_low, b_low, a, b_low, b]);
                } else {
                    self.indices.extend([a, b_low, a_low, a, b, b_low]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::TileId;

    fn vertex(mesh: &TerrainMesh, index: u32) -> DVec3 {
        let p = mesh.positions[index as usize];
        mesh.center + DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))
    }

    fn bumpy(id: TileId, samples: u16) -> TerrainTile {
        let side = usize::from(samples) + 2;
        let bounds = id.bounds();
        let heights = (0..side * side)
            .map(|index| {
                // Height depends only on where the sample is on the globe, so
                // neighbouring tiles agree on their shared edge and ring.
                let step = 1.0 / f64::from(samples - 1);
                let latitude =
                    bounds.south_rad + bounds.height_rad() * ((index / side) as f64 - 1.0) * step;
                let longitude =
                    bounds.west_rad + bounds.width_rad() * ((index % side) as f64 - 1.0) * step;
                (300.0 * (latitude * 4000.0).sin() * (longitude * 3000.0).cos()) as f32
            })
            .collect();
        TerrainTile::new(id, samples, heights, Vec::new()).unwrap()
    }

    #[test]
    fn vertices_sit_at_their_place_on_the_globe() {
        let id = TileId::containing(12, 34.0086_f64.to_radians(), (-118.4986_f64).to_radians());
        let tile = TerrainTile::flat(id, 17, 50.0).unwrap();
        let mesh = build_mesh(&tile, 0.0, 1.0);
        assert_eq!(mesh.positions.len(), 17 * 17);
        assert_eq!(mesh.indices.len(), 16 * 16 * 6);
        let bounds = id.bounds();
        let south_west = Geodetic::from_ecef(vertex(&mesh, 0));
        let north_east = Geodetic::from_ecef(vertex(&mesh, 17 * 17 - 1));
        assert!((south_west.latitude_rad - bounds.south_rad).abs() < 1.0e-8);
        assert!((south_west.longitude_rad - bounds.west_rad).abs() < 1.0e-8);
        assert!((north_east.latitude_rad - bounds.north_rad).abs() < 1.0e-8);
        // 32-bit offsets from the tile's centre keep heights to the centimetre.
        assert!(
            (south_west.height_m - 50.0).abs() < 0.01,
            "{}",
            south_west.height_m
        );
        assert_eq!(mesh.uvs[0], [0.0, 1.0]);
        assert_eq!(mesh.uvs[17 * 17 - 1], [1.0, 0.0]);
    }

    #[test]
    fn triangles_face_away_from_the_earth() {
        let tile = bumpy(TileId::new(9, 175, 352).unwrap(), 9);
        let mesh = build_mesh(&tile, 0.0, 1.0);
        for triangle in mesh.indices.chunks(3) {
            let (a, b, c) = (
                vertex(&mesh, triangle[0]),
                vertex(&mesh, triangle[1]),
                vertex(&mesh, triangle[2]),
            );
            let face = (b - a).cross(c - a);
            assert!(
                face.dot(a) > 0.0,
                "a triangle faces the centre of the Earth"
            );
        }
        for normal in &mesh.normals {
            let length =
                (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
            assert!((length - 1.0).abs() < 1.0e-4);
        }
    }

    #[test]
    fn neighbouring_tiles_meet_exactly_and_are_lit_alike() {
        let west = TileId::new(11, 700, 1411).unwrap();
        let east = TileId::new(11, 701, 1411).unwrap();
        let (a, b) = (
            build_mesh(&bumpy(west, 33), 0.0, 1.0),
            build_mesh(&bumpy(east, 33), 0.0, 1.0),
        );
        for row in 0..33_u32 {
            let on_a = row * 33 + 32;
            let on_b = row * 33;
            assert!(
                vertex(&a, on_a).distance(vertex(&b, on_b)) < 0.02,
                "row {row}"
            );
            let (na, nb) = (a.normals[on_a as usize], b.normals[on_b as usize]);
            let difference = (na[0] - nb[0]).abs() + (na[1] - nb[1]).abs() + (na[2] - nb[2]).abs();
            assert!(difference < 1.0e-3, "row {row}: {na:?} against {nb:?}");
        }
    }

    #[test]
    fn skirts_hang_below_every_edge_and_face_outwards() {
        let tile = bumpy(TileId::new(10, 350, 705).unwrap(), 9);
        let plain = build_mesh(&tile, 0.0, 1.0);
        let skirted = build_mesh(&tile, 40.0, 1.0);
        assert_eq!(skirted.positions.len(), plain.positions.len() + 4 * 9);
        assert_eq!(skirted.indices.len(), plain.indices.len() + 4 * 8 * 6);
        for index in plain.positions.len()..skirted.positions.len() {
            let height = Geodetic::from_ecef(vertex(&skirted, index as u32)).height_m;
            assert!(height < 300.0 - 39.0, "{height}");
        }
        let middle = tile.id().bounds().center().to_ecef();
        for triangle in skirted.indices[plain.indices.len()..].chunks(3) {
            let (a, b, c) = (
                vertex(&skirted, triangle[0]),
                vertex(&skirted, triangle[1]),
                vertex(&skirted, triangle[2]),
            );
            let face = (b - a).cross(c - a);
            assert!(
                face.dot(a - middle) > 0.0,
                "a skirt triangle faces into the tile"
            );
        }
        assert!(skirted.radius_m >= plain.radius_m);
    }

    #[test]
    fn polar_and_hemisphere_tiles_build_without_nonsense() {
        for id in [
            TileId::ROOTS[0],
            TileId::ROOTS[1],
            TileId::new(5, 0, 31).unwrap(),
            TileId::new(5, 63, 0).unwrap(),
        ] {
            let mesh = build_mesh(&TerrainTile::flat(id, 9, 0.0).unwrap(), 1000.0, 1.0);
            assert!(
                mesh.positions
                    .iter()
                    .flatten()
                    .all(|value| value.is_finite())
            );
            assert!(mesh.normals.iter().flatten().all(|value| value.is_finite()));
            assert!(mesh.radius_m.is_finite() && mesh.radius_m > 0.0);
        }
    }

    #[test]
    fn exaggeration_scales_heights() {
        let id = TileId::new(8, 87, 176).unwrap();
        let tile = TerrainTile::flat(id, 5, 100.0).unwrap();
        let mesh = build_mesh(&tile, 0.0, 3.0);
        assert!((Geodetic::from_ecef(vertex(&mesh, 12)).height_m - 300.0).abs() < 0.05);
    }
}
