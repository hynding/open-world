//! Turning a terrain tile into a mesh on the curved Earth.

use crate::TerrainTile;
use crate::cut::cut_openings;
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
    cut_openings(&mut mesh, tile);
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
    fn the_height_of_the_mesh_is_that_of_its_triangles() {
        let tile = bumpy(TileId::new(15, 11_200, 22_500).unwrap(), 9);
        let mesh = build_mesh(&tile, 0.0, 1.0);
        let bounds = tile.id().bounds();
        for triangle in mesh.indices.chunks(3) {
            let corners = [triangle[0], triangle[1], triangle[2]].map(|index| vertex(&mesh, index));
            let middle = Geodetic::from_ecef((corners[0] + corners[1] + corners[2]) / 3.0);
            let height_m = tile.mesh_height_m(
                (middle.longitude_rad - bounds.west_rad) / bounds.width_rad(),
                (middle.latitude_rad - bounds.south_rad) / bounds.height_rad(),
            );
            assert!(
                (height_m - middle.height_m).abs() < 0.02,
                "{height_m} {middle:?}"
            );
        }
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

/// The water over a tile.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterMesh {
    /// The water's surface, flat, its picture coordinates running from 0
    /// to 1 across the tile, east and north.
    pub surface: TerrainMesh,
    /// How deep the water is under each vertex, in metres; negative over
    /// dry ground.
    pub depths_m: Vec<f32>,
}

/// Builds the flat water surface over the parts of a tile that lie under
/// water, or `None` when the whole tile is dry.
///
/// The surface stands at `level_m` metres above the ellipsoid. It is made of
/// square cells `cell_samples` samples across, at least 1, and a cell is included when any
/// ground in or around it is lower than `level_m + reach_m`, so the water
/// runs a little way under the shore and the ground rising through it
/// draws the water's edge. Picture coordinates are metres east and north
/// of the tile's south-west corner, for anything that wants to move a
/// pattern across the water.
pub fn build_water_mesh(
    tile: &TerrainTile,
    level_m: f64,
    reach_m: f64,
    cell_samples: u16,
) -> Option<WaterMesh> {
    water_mesh(tile, level_m, (None, reach_m), cell_samples)
}

/// Builds the water surface over what more of a tile lies under water when the sea comes
/// up to `reach_m` metres over `level_m`, or `None` when that is nothing.
///
/// It is made as [`build_water_mesh`] makes the surface for the reach `had_m`, in metres,
/// and holds every cell that one leaves out, so the two join and nowhere overlap. With no
/// `had_m` there is no such surface, and it holds all there is.
pub fn build_flood_mesh(
    tile: &TerrainTile,
    level_m: f64,
    (had_m, reach_m): (Option<f64>, f64),
    cell_samples: u16,
) -> Option<WaterMesh> {
    water_mesh(tile, level_m, (had_m, reach_m), cell_samples)
}

/// The water over the cells with ground lower than `level_m` and the second reach, but for
/// those with ground lower than it and the first.
fn water_mesh(
    tile: &TerrainTile,
    level_m: f64,
    (had_m, reach_m): (Option<f64>, f64),
    cell_samples: u16,
) -> Option<WaterMesh> {
    let cell_samples = i32::from(cell_samples.max(1));
    let samples = i32::from(tile.samples());
    let (low, _) = tile.height_range_m();
    if f64::from(low) >= level_m + reach_m {
        return None;
    }
    let bounds = tile.id().bounds();
    let cells = ((samples - 1) / cell_samples).max(1);
    let side = (cells + 1) as u32;
    // Which cells hold water: any sample in the cell, or one step outside
    // it, low enough.
    let wet_to = |reach_m: f64, cell_column: i32, cell_row: i32| {
        let first_column = cell_column * cell_samples;
        let first_row = cell_row * cell_samples;
        let last_column = if cell_column == cells - 1 {
            samples - 1
        } else {
            first_column + cell_samples
        };
        let last_row = if cell_row == cells - 1 {
            samples - 1
        } else {
            first_row + cell_samples
        };
        (first_row - 1..=last_row + 1).any(|row| {
            (first_column - 1..=last_column + 1)
                .any(|column| f64::from(tile.height_m(column, row)) < level_m + reach_m)
        })
    };
    let wet = |column: i32, row: i32| {
        wet_to(reach_m, column, row) && !had_m.is_some_and(|had_m| wet_to(had_m, column, row))
    };
    let mut center_position = bounds.center();
    center_position.height_m = level_m;
    let center = center_position.to_ecef();
    let mut mesh = TerrainMesh {
        center,
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        indices: Vec::new(),
        radius_m: 0.0,
    };
    let mut depths_m = Vec::new();
    // Every corner is made, so cells share vertices; only wet cells get
    // triangles.
    for row in 0..=cells {
        let v = f64::from((row * cell_samples).min(samples - 1)) / f64::from(samples - 1);
        let v = if row == cells { 1.0 } else { v };
        let latitude = bounds.south_rad + bounds.height_rad() * v;
        for column in 0..=cells {
            let u = f64::from((column * cell_samples).min(samples - 1)) / f64::from(samples - 1);
            let u = if column == cells { 1.0 } else { u };
            let longitude = bounds.west_rad + bounds.width_rad() * u;
            let position = Geodetic::new(latitude, longitude, level_m);
            let point = position.to_ecef();
            mesh.push(
                point - center,
                ow_geo::LocalFrame::at(position).up,
                [u as f32, v as f32],
            );
            let sample = |cell: i32| {
                if cell == cells {
                    samples - 1
                } else {
                    cell * cell_samples
                }
            };
            let ground_m = f64::from(tile.height_m(sample(column), sample(row)));
            depths_m.push((level_m - ground_m) as f32);
        }
    }
    for row in 0..cells {
        for column in 0..cells {
            if !wet(column, row) {
                continue;
            }
            let a = row as u32 * side + column as u32;
            let (b, c, d) = (a + 1, a + side + 1, a + side);
            mesh.indices.extend([a, b, c, a, c, d]);
        }
    }
    (!mesh.indices.is_empty()).then_some(WaterMesh {
        surface: mesh,
        depths_m,
    })
}

#[cfg(test)]
mod water_tests {
    use super::*;
    use ow_geo::TileId;

    fn tile_with(height: impl Fn(i32, i32) -> f32) -> TerrainTile {
        let id = TileId::containing(15, 0.5935, -2.0682);
        let samples = 33_i32;
        let mut heights = Vec::new();
        for row in -1..=samples {
            for column in -1..=samples {
                heights.push(height(column, row));
            }
        }
        TerrainTile::new(id, samples as u16, heights, Vec::new()).unwrap()
    }

    #[test]
    fn dry_land_has_no_water() {
        assert!(build_water_mesh(&tile_with(|_, _| 12.0), 0.0, 0.3, 4).is_none());
    }

    #[test]
    fn open_sea_is_covered_edge_to_edge_at_sea_level() {
        let tile = tile_with(|_, _| -8.0);
        let water = build_water_mesh(&tile, 0.0, 0.3, 4).unwrap().surface;
        // 33 samples make 8 cells a side.
        assert_eq!(water.indices.len(), 8 * 8 * 6);
        assert_eq!(water.positions.len(), 9 * 9);
        // Every vertex stands on the ellipsoid, and its normal points up.
        for (position, normal) in water.positions.iter().zip(&water.normals) {
            let point = water.center
                + DVec3::new(
                    f64::from(position[0]),
                    f64::from(position[1]),
                    f64::from(position[2]),
                );
            let height = Geodetic::from_ecef(point).height_m;
            assert!(height.abs() < 0.01, "{height}");
            let up = point.normalize_or(DVec3::Z);
            let dot = f64::from(normal[0]) * up.x
                + f64::from(normal[1]) * up.y
                + f64::from(normal[2]) * up.z;
            assert!(dot > 0.999);
        }
        // Triangles face up: counter-clockwise seen from above.
        let corner = |index: u32| {
            let p = water.positions[index as usize];
            DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))
        };
        let (a, b, c) = (
            corner(water.indices[0]),
            corner(water.indices[1]),
            corner(water.indices[2]),
        );
        assert!(
            (b - a)
                .cross(c - a)
                .dot(water.center.normalize_or(DVec3::Z))
                > 0.0
        );
    }

    #[test]
    fn a_shore_gets_water_only_on_its_wet_side_and_a_little_under_the_beach() {
        // Sea in the west, rising steadily to land in the east.
        let tile = tile_with(|column, _| (column - 10) as f32);
        let water = build_water_mesh(&tile, 0.0, 0.3, 4).unwrap().surface;
        // Columns of samples 0..=10 are at or below sea level; cells are 4
        // samples wide, so cells 0, 1 and 2 are wet and the rest dry.
        assert_eq!(water.indices.len(), 3 * 8 * 6);
        // Raising the sea floods more.
        let higher = build_water_mesh(&tile, 6.0, 0.3, 4).unwrap().surface;
        assert!(higher.indices.len() > water.indices.len());
    }

    #[test]
    fn a_flood_lies_over_just_what_the_sea_did_not() {
        let tile = tile_with(|column, _| (column - 10) as f32);
        let count = |mesh: Option<WaterMesh>| mesh.map_or(0, |mesh| mesh.surface.indices.len());
        let sea = count(build_water_mesh(&tile, 0.0, 0.3, 4));
        let all = count(build_water_mesh(&tile, 0.0, 6.3, 4));
        assert_eq!(count(build_flood_mesh(&tile, 0.0, (None, 6.3), 4)), all);
        assert_eq!(
            count(build_flood_mesh(&tile, 0.0, (Some(0.3), 6.3), 4)),
            all - sea
        );
        // Land that is under the sea as it is has nothing more to be flooded.
        assert!(build_flood_mesh(&tile, 0.0, (Some(0.3), 0.3), 4).is_none());
    }
}
