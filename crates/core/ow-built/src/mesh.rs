//! Turning a built tile into triangles.

use crate::polygon::{signed_area_m2, triangulate};
use crate::{Building, BuiltTile, GeoPoint, Road, RoadKind, Roof, Tree, TreeKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;

/// How far a road surface is drawn above the baked ground height, in
/// metres, so that it is not level with the ground it lies on.
pub const ROAD_LIFT_M: f64 = 0.25;
/// The sharpest a road corner is widened to keep its width, as a multiple
/// of the half width. Sharper corners are cut off instead of spiking.
const MAX_MITER: f64 = 2.5;
/// The number of sides of a tree's crown.
const CROWN_SIDES: usize = 6;
/// The number of sides of a tree's trunk.
const TRUNK_SIDES: usize = 3;

/// Triangles for part of a built tile.
///
/// Positions are metres relative to `center`, in the Earth-centred frame's
/// orientation, so the mesh is placed by translation alone. Colour is
/// carried on the vertices, so one plain material draws the whole mesh.
/// Faces are flat: the triangles of one wall or one flat roof share their
/// corners, and no vertex is shared between faces that meet at an edge.
/// Roads and trees share vertices along their length and around their
/// crowns, to keep their meshes small.
#[derive(Debug, Clone, PartialEq)]
pub struct BuiltMesh {
    /// The point the positions are relative to, in Earth-centred metres.
    pub center: DVec3,
    /// Vertex positions relative to `center`, in metres.
    pub positions: Vec<[f32; 3]>,
    /// Unit normals, one per vertex.
    pub normals: Vec<[f32; 3]>,
    /// Linear colours, one per vertex.
    pub colors: Vec<[f32; 4]>,
    /// Triangles as triples of vertex indices, counter-clockwise from outside.
    pub indices: Vec<u32>,
}

impl BuiltMesh {
    fn new(tile: &BuiltTile) -> Self {
        Self {
            center: tile.id.bounds().center().to_ecef(),
            positions: Vec::new(),
            normals: Vec::new(),
            colors: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// True when there is nothing to draw.
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// The number of triangles.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    fn triangle(&mut self, corners: [DVec3; 3], color: [f32; 4]) {
        let [a, b, c] = corners;
        let Some(normal) = (b - a).cross(c - a).try_normalize() else {
            // A triangle with no area draws nothing.
            return;
        };
        let normal = normal.as_vec3().to_array();
        for corner in corners {
            let Ok(index) = u32::try_from(self.positions.len()) else {
                return;
            };
            self.positions
                .push((corner - self.center).as_vec3().to_array());
            self.normals.push(normal);
            self.colors.push(color);
            self.indices.push(index);
        }
    }

    /// Adds one vertex that triangles may share, and returns its index.
    /// `None` when the mesh is full.
    fn vertex(&mut self, position: DVec3, normal: DVec3, color: [f32; 4]) -> Option<u32> {
        let index = u32::try_from(self.positions.len()).ok()?;
        self.positions
            .push((position - self.center).as_vec3().to_array());
        self.normals
            .push(normal.normalize_or(DVec3::Y).as_vec3().to_array());
        self.colors.push(color);
        Some(index)
    }

    /// Adds a triangle between vertices already in the mesh.
    fn join(&mut self, corners: [Option<u32>; 3]) {
        if let [Some(a), Some(b), Some(c)] = corners {
            self.indices.extend([a, b, c]);
        }
    }

    /// A flat four-cornered face whose two triangles share its corners.
    fn quad(&mut self, corners: [DVec3; 4], color: [f32; 4]) {
        let [a, b, c, d] = corners;
        // The normal comes from whichever half has area, so a face with
        // two corners together is still drawn.
        let Some(normal) = (b - a)
            .cross(c - a)
            .try_normalize()
            .or_else(|| (c - a).cross(d - a).try_normalize())
        else {
            return;
        };
        let [a, b, c, d] = corners.map(|corner| self.vertex(corner, normal, color));
        self.join([a, b, c]);
        self.join([a, c, d]);
    }
}

/// Whether a size is a usable positive number (rejects zero, negatives and NaN).
fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

/// An sRGB colour as the linear colour a renderer lights.
fn linear(color: [u8; 3], brightness: f32) -> [f32; 4] {
    let channel = |value: u8| {
        let v = f32::from(value) / 255.0;
        let linear = if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        };
        (linear * brightness).clamp(0.0, 1.0)
    };
    [channel(color[0]), channel(color[1]), channel(color[2]), 1.0]
}

/// A number from 0 to 1 that depends only on a place, for small natural
/// differences between neighbours that are the same on every machine.
fn variation(point: GeoPoint) -> f32 {
    let mut bits = point.longitude_deg.to_bits() ^ point.latitude_deg.to_bits().rotate_left(29);
    bits ^= bits >> 33;
    bits = bits.wrapping_mul(0xff51_afd7_ed55_8ccd);
    bits ^= bits >> 33;
    (bits >> 40) as f32 / (1_u64 << 24) as f32
}

/// A frame on the ground at a point, and a way to place local points in it.
struct Site {
    frame: LocalFrame,
}

impl Site {
    fn at(point: GeoPoint, height_m: f64) -> Self {
        Self {
            frame: LocalFrame::at(Geodetic::from_degrees(
                point.latitude_deg,
                point.longitude_deg,
                height_m,
            )),
        }
    }

    /// Metres east and north of the site, and metres above it.
    fn local(&self, point: GeoPoint, height_m: f64) -> (f64, f64, f64) {
        let local = self.frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, height_m).to_ecef(),
        );
        (local.x, -local.z, local.y)
    }

    /// The Earth-centred position of a point given in metres east, north
    /// and up from the site.
    fn world(&self, east: f64, north: f64, up: f64) -> DVec3 {
        self.frame.to_world(DVec3::new(east, up, -north))
    }
}

fn add_building(mesh: &mut BuiltMesh, building: &Building) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    if building.footprint.len() < 3 || !positive(f64::from(building.height_m)) {
        return;
    }
    let base = f64::from(building.base_m);
    let site = Site::at(first, base);
    let mut corners: Vec<(f64, f64)> = building
        .footprint
        .iter()
        .map(|point| {
            let (east, north, _) = site.local(*point, base);
            (east, north)
        })
        .collect();
    if signed_area_m2(&corners) < 0.0 {
        corners.reverse();
    }
    let wall_height = f64::from(building.height_m);
    let tone = 0.92 + 0.16 * variation(first);
    let wall = linear(building.wall_color, tone);
    let roof = linear(building.roof_color, tone);
    let count = corners.len();
    let corner = |index: usize| corners.get(index % count).copied().unwrap_or((0.0, 0.0));
    let bottom = |index: usize| site.world(corner(index).0, corner(index).1, 0.0);
    let top = |index: usize| site.world(corner(index).0, corner(index).1, wall_height);

    for index in 0..count {
        mesh.quad(
            [bottom(index), bottom(index + 1), top(index + 1), top(index)],
            wall,
        );
    }

    let rise = f64::from(building.roof_height_m);
    let shaped = rise > 0.0 && building.roof != Roof::Flat;
    match building.roof {
        Roof::Gabled | Roof::Hipped if shaped && count == 4 => {
            let length = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0).hypot(b.1 - a.1);
            // Start from the corner whose edge is one of the two long sides.
            let start = usize::from(length(corner(0), corner(1)) < length(corner(1), corner(2)));
            let c = |offset: usize| corner(start + offset);
            let t = |offset: usize| top(start + offset);
            let mid = |a: (f64, f64), b: (f64, f64)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            // The ridge runs between the middles of the two short sides.
            let (mut ridge_a, mut ridge_b) = (mid(c(3), c(0)), mid(c(1), c(2)));
            let hipped = building.roof == Roof::Hipped;
            if hipped {
                let run = length(ridge_a, ridge_b);
                let inset = (length(c(1), c(2)) / 2.0).min(run * 0.45);
                if run > 0.0 {
                    let step = (
                        (ridge_b.0 - ridge_a.0) / run * inset,
                        (ridge_b.1 - ridge_a.1) / run * inset,
                    );
                    ridge_a = (ridge_a.0 + step.0, ridge_a.1 + step.1);
                    ridge_b = (ridge_b.0 - step.0, ridge_b.1 - step.1);
                }
            }
            let ra = site.world(ridge_a.0, ridge_a.1, wall_height + rise);
            let rb = site.world(ridge_b.0, ridge_b.1, wall_height + rise);
            mesh.quad([t(0), t(1), rb, ra], roof);
            mesh.quad([t(2), t(3), ra, rb], roof);
            // The ends are wall on a gabled roof and roof on a hipped one.
            let end = if hipped { roof } else { wall };
            mesh.triangle([t(1), t(2), rb], end);
            mesh.triangle([t(3), t(0), ra], end);
        }
        Roof::Pyramid if shaped => {
            let sum = corners
                .iter()
                .fold((0.0, 0.0), |sum, c| (sum.0 + c.0, sum.1 + c.1));
            let apex = site.world(
                sum.0 / count as f64,
                sum.1 / count as f64,
                wall_height + rise,
            );
            for index in 0..count {
                mesh.triangle([top(index), top(index + 1), apex], roof);
            }
        }
        _ => {
            // A flat roof: its triangles share the outline's corners.
            let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
            let ring: Vec<Option<u32>> = (0..count)
                .map(|index| mesh.vertex(top(index), up, roof))
                .collect();
            let pick = |index: usize| ring.get(index).copied().flatten();
            for [a, b, c] in triangulate(&corners) {
                mesh.join([pick(a), pick(b), pick(c)]);
            }
        }
    }
}

/// The mesh of every building in a tile.
pub fn buildings_mesh(tile: &BuiltTile) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    for building in &tile.buildings {
        add_building(&mut mesh, building);
    }
    mesh
}

fn road_color(kind: RoadKind) -> [u8; 3] {
    match kind {
        RoadKind::Motorway => [92, 92, 96],
        RoadKind::Major => [100, 100, 104],
        RoadKind::Minor => [108, 108, 110],
        RoadKind::Residential => [116, 116, 116],
        RoadKind::Service => [128, 126, 122],
        RoadKind::Path => [176, 164, 140],
        RoadKind::Rail => [96, 84, 76],
        RoadKind::Runway => [84, 84, 88],
    }
}

fn add_road(mesh: &mut BuiltMesh, road: &Road) {
    let Some(first) = road.points.first() else {
        return;
    };
    if road.points.len() < 2 || !positive(f64::from(road.width_m)) {
        return;
    }
    let site = Site::at(first.point, f64::from(first.height_m));
    let line: Vec<(f64, f64, f64)> = road
        .points
        .iter()
        .map(|point| site.local(point.point, f64::from(point.height_m) + ROAD_LIFT_M))
        .collect();
    let half = f64::from(road.width_m) / 2.0;
    let color = linear(road_color(road.kind), 1.0);
    let unit = |from: (f64, f64, f64), to: (f64, f64, f64)| {
        let (east, north) = (to.0 - from.0, to.1 - from.1);
        let length = east.hypot(north);
        (length > 1e-6).then(|| (east / length, north / length))
    };
    // The left and right edge at each point, widened at bends so the road
    // keeps its width.
    let mut edges: Vec<(Option<u32>, Option<u32>)> = Vec::with_capacity(line.len());
    let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
    for (index, here) in line.iter().enumerate() {
        let before = index
            .checked_sub(1)
            .and_then(|i| line.get(i))
            .and_then(|previous| unit(*previous, *here));
        let after = line.get(index + 1).and_then(|next| unit(*here, *next));
        let (direction, widen) = match (before, after) {
            (Some(a), Some(b)) => {
                let sum = (a.0 + b.0, a.1 + b.1);
                let length = sum.0.hypot(sum.1);
                if length < 1e-6 {
                    (b, 1.0)
                } else {
                    let bisector = (sum.0 / length, sum.1 / length);
                    let cosine = (bisector.0 * b.0 + bisector.1 * b.1).max(1.0 / MAX_MITER);
                    (bisector, 1.0 / cosine)
                }
            }
            (Some(only), None) | (None, Some(only)) => (only, 1.0),
            (None, None) => continue,
        };
        // Left of the direction of travel, seen from above.
        let left = (-direction.1 * half * widen, direction.0 * half * widen);
        let left_edge = site.world(here.0 + left.0, here.1 + left.1, here.2);
        let right_edge = site.world(here.0 - left.0, here.1 - left.1, here.2);
        edges.push((
            mesh.vertex(left_edge, up, color),
            mesh.vertex(right_edge, up, color),
        ));
    }
    for pair in edges.windows(2) {
        if let [(left_a, right_a), (left_b, right_b)] = pair {
            mesh.join([*right_a, *right_b, *left_b]);
            mesh.join([*right_a, *left_b, *left_a]);
        }
    }
}

/// The mesh of every road in a tile.
pub fn roads_mesh(tile: &BuiltTile) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    for road in &tile.roads {
        add_road(&mut mesh, road);
    }
    mesh
}

/// A ring of shared vertices around the trunk line at a height and
/// radius, with normals pointing outwards and tilted by `lean` (0 is level,
/// 1 is 45 degrees upwards).
fn ring<const N: usize>(
    mesh: &mut BuiltMesh,
    site: &Site,
    (height, radius, turn, lean): (f64, f64, f64, f64),
    color: [f32; 4],
) -> [Option<u32>; N] {
    let mut vertices = [None; N];
    let centre = site.world(0.0, 0.0, height);
    for (index, vertex) in vertices.iter_mut().enumerate() {
        let angle = turn + std::f64::consts::TAU * index as f64 / N as f64;
        let (east, north) = (angle.cos(), angle.sin());
        let position = site.world(east * radius, north * radius, height);
        let outward = site.world(east, north, height + lean) - centre;
        *vertex = mesh.vertex(position, outward, color);
    }
    vertices
}

fn add_tree(mesh: &mut BuiltMesh, tree: &Tree) {
    let height = f64::from(tree.height_m);
    let radius = f64::from(tree.crown_radius_m);
    if !positive(height) || !positive(radius) {
        return;
    }
    let site = Site::at(tree.point, f64::from(tree.base_m));
    let chance = variation(tree.point);
    let turn = f64::from(chance) * std::f64::consts::TAU;
    let tone = 0.8 + 0.4 * chance;
    let (trunk_top, crown_low, crown_wide, crown_high, leaf) = match tree.kind {
        TreeKind::Broadleaf => (0.35, 0.3, 0.62, 1.0, [58, 92, 44]),
        TreeKind::Conifer => (0.2, 0.18, 0.18, 1.0, [38, 72, 46]),
        TreeKind::Palm => (0.9, 0.84, 0.9, 1.0, [70, 104, 52]),
    };
    let bark = linear([92, 72, 54], tone);
    let leaf = linear(leaf, tone);
    let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);

    // The trunk: a thin three-sided column that tapers a little.
    let trunk_radius = (height * 0.025).max(0.12);
    let foot: [Option<u32>; TRUNK_SIDES] = ring(mesh, &site, (0.0, trunk_radius, turn, 0.0), bark);
    let neck: [Option<u32>; TRUNK_SIDES] = ring(
        mesh,
        &site,
        (height * trunk_top, trunk_radius * 0.7, turn, 0.0),
        bark,
    );
    for index in 0..TRUNK_SIDES {
        let next = (index + 1) % TRUNK_SIDES;
        let pick = |ring: &[Option<u32>; TRUNK_SIDES], i: usize| ring.get(i).copied().flatten();
        mesh.join([pick(&foot, index), pick(&foot, next), pick(&neck, next)]);
        mesh.join([pick(&foot, index), pick(&neck, next), pick(&neck, index)]);
    }
    // The crown: a point below, a wide ring, a point above.
    let wide: [Option<u32>; CROWN_SIDES] =
        ring(mesh, &site, (height * crown_wide, radius, turn, 0.35), leaf);
    let below = mesh.vertex(site.world(0.0, 0.0, height * crown_low), -up, leaf);
    let above = mesh.vertex(site.world(0.0, 0.0, height * crown_high), up, leaf);
    for index in 0..CROWN_SIDES {
        let next = (index + 1) % CROWN_SIDES;
        let pick = |i: usize| wide.get(i).copied().flatten();
        mesh.join([pick(index), pick(next), above]);
        mesh.join([pick(next), pick(index), below]);
    }
}

/// The mesh of every tree in a tile.
pub fn trees_mesh(tile: &BuiltTile) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    for tree in &tile.trees {
        add_tree(&mut mesh, tree);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use ow_math::Vec3;

    /// The outward direction at the middle of the tile.
    fn up(tile: &BuiltTile) -> Vec3 {
        tile.id.bounds().center().up().as_vec3()
    }

    fn heights(mesh: &BuiltMesh) -> (f64, f64) {
        let mut range = (f64::INFINITY, f64::NEG_INFINITY);
        for position in &mesh.positions {
            let world = mesh.center + Vec3::from_array(*position).as_dvec3();
            let height = Geodetic::from_ecef(world).height_m;
            range = (range.0.min(height), range.1.max(height));
        }
        range
    }

    fn check_sound(mesh: &BuiltMesh) {
        assert_eq!(mesh.positions.len(), mesh.normals.len());
        assert_eq!(mesh.positions.len(), mesh.colors.len());
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(
            mesh.indices
                .iter()
                .all(|i| (*i as usize) < mesh.positions.len())
        );
        for normal in &mesh.normals {
            assert!((Vec3::from_array(*normal).length() - 1.0).abs() < 1e-4);
        }
        assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
    }

    #[test]
    fn a_gabled_house_has_walls_from_the_ground_to_the_ridge() {
        let tile = sample();
        let mesh = buildings_mesh(&tile);
        check_sound(&mesh);
        // Four walls and two slopes of two triangles each, and two gable ends.
        assert_eq!(mesh.triangle_count(), 4 * 2 + 2 * 2 + 2);
        let (low, high) = heights(&mesh);
        assert!((low - 12.5).abs() < 0.01, "{low}");
        assert!((high - 20.5).abs() < 0.01, "{high}");
        // Walls face sideways and the slopes face up and out.
        let up = up(&tile);
        let level = mesh
            .normals
            .iter()
            .filter(|n| Vec3::from_array(**n).dot(up).abs() < 1e-3)
            .count();
        // Four walls of four shared corners each and two gable ends.
        assert_eq!(level, 4 * 4 + 2 * 3);
        assert!(
            mesh.normals
                .iter()
                .all(|n| Vec3::from_array(*n).dot(up) > -1e-3)
        );
    }

    #[test]
    fn every_roof_shape_and_either_winding_gives_outward_faces() {
        let mut tile = sample();
        let template = tile.buildings[0].clone();
        tile.buildings.clear();
        for roof in [Roof::Flat, Roof::Gabled, Roof::Hipped, Roof::Pyramid] {
            for reversed in [false, true] {
                let mut building = template.clone();
                building.roof = roof;
                if reversed {
                    building.footprint.reverse();
                }
                tile.buildings.push(building);
            }
        }
        let mesh = buildings_mesh(&tile);
        check_sound(&mesh);
        let up = up(&tile);
        assert!(
            mesh.normals
                .iter()
                .all(|n| Vec3::from_array(*n).dot(up) > -1e-3),
            "no face of a building on the ground looks down"
        );
        // Every face looks away from the middle of its building.
        let middle = {
            let sum = mesh
                .positions
                .iter()
                .fold(Vec3::ZERO, |sum, p| sum + Vec3::from_array(*p));
            sum * (1.0 / mesh.positions.len() as f32)
        };
        for triangle in mesh.indices.chunks(3) {
            let centre = triangle.iter().fold(Vec3::ZERO, |sum, i| {
                sum + Vec3::from_array(mesh.positions[*i as usize])
            }) * (1.0 / 3.0);
            let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
            assert!(normal.dot(centre - middle) > -0.5, "a face looks inwards");
        }
    }

    #[test]
    fn a_road_is_a_ribbon_of_its_width_lying_face_up_just_above_the_ground() {
        let tile = sample();
        let mesh = roads_mesh(&tile);
        check_sound(&mesh);
        assert_eq!(mesh.triangle_count(), 2 * 2);
        let up = up(&tile);
        assert!(
            mesh.normals
                .iter()
                .all(|n| Vec3::from_array(*n).dot(up) > 0.99)
        );
        let (low, high) = heights(&mesh);
        assert!((low - (12.0 + ROAD_LIFT_M)).abs() < 0.02, "{low}");
        assert!((high - (13.1 + ROAD_LIFT_M)).abs() < 0.02, "{high}");
        // The first cross-section is as wide as the road.
        // Vertices are shared: two for each of the road's three points.
        assert_eq!(mesh.positions.len(), 3 * 2);
        let a = Vec3::from_array(mesh.positions[0]);
        let d = Vec3::from_array(mesh.positions[1]);
        assert!(
            ((a - d).length() - 9.0).abs() < 0.01,
            "{}",
            (a - d).length()
        );
    }

    #[test]
    fn a_tree_stands_on_its_base_and_reaches_its_height() {
        let tile = sample();
        let mesh = trees_mesh(&tile);
        check_sound(&mesh);
        assert_eq!(mesh.triangle_count(), TRUNK_SIDES * 2 + CROWN_SIDES * 2);
        assert_eq!(mesh.positions.len(), TRUNK_SIDES * 2 + CROWN_SIDES + 2);
        let (low, high) = heights(&mesh);
        assert!(
            (low - 12.8).abs() < 0.01 && (high - 26.8).abs() < 0.01,
            "{low} {high}"
        );
    }

    #[test]
    fn broken_items_are_skipped_and_an_empty_tile_gives_empty_meshes() {
        let mut tile = sample();
        tile.buildings[0].footprint.truncate(2);
        tile.roads[0].points.truncate(1);
        tile.trees[0].height_m = f32::NAN;
        assert!(buildings_mesh(&tile).is_empty());
        assert!(roads_mesh(&tile).is_empty());
        assert!(trees_mesh(&tile).is_empty());
        let empty = BuiltTile::empty(tile.id);
        assert!(buildings_mesh(&empty).is_empty());
    }

    #[test]
    fn meshes_are_the_same_every_time() {
        let tile = sample();
        assert_eq!(trees_mesh(&tile), trees_mesh(&tile));
        assert_eq!(buildings_mesh(&tile), buildings_mesh(&tile));
    }
}
