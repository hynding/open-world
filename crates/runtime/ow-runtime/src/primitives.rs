//! Unit-sized meshes for the simple solids a snapshot can ask for.

use ow_port_render::MeshData;
use std::f32::consts::{PI, TAU};

/// A box one metre on each side, centred on the origin, with flat faces.
pub fn cuboid_mesh() -> MeshData {
    // Each face: its outward normal and two axes spanning it, chosen so that
    // `u` cross `v` equals the normal and the winding is anticlockwise.
    let faces: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
        ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ];
    let mut mesh = MeshData::default();
    for (normal, u, v) in faces {
        let base = mesh.positions.len() as u32;
        for (su, sv) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
            let corner: [f32; 3] = std::array::from_fn(|i| normal[i] * 0.5 + u[i] * su + v[i] * sv);
            mesh.positions.push(corner);
            mesh.normals.push(normal);
            mesh.uvs.push([su + 0.5, 0.5 - sv]);
        }
        mesh.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    mesh
}

/// A sphere one metre across, centred on the origin. `segments` is the number
/// of divisions around the equator; it is raised to at least 3.
pub fn sphere_mesh(segments: u32) -> MeshData {
    let around = segments.max(3);
    let rings = (around / 2).max(2);
    let mut mesh = MeshData::default();
    for ring in 0..=rings {
        let polar = PI * ring as f32 / rings as f32;
        let (sin_polar, cos_polar) = polar.sin_cos();
        for step in 0..=around {
            let (sin_az, cos_az) = (TAU * step as f32 / around as f32).sin_cos();
            let normal = [sin_polar * cos_az, cos_polar, sin_polar * sin_az];
            mesh.positions.push(normal.map(|n| n * 0.5));
            mesh.normals.push(normal);
            mesh.uvs
                .push([step as f32 / around as f32, ring as f32 / rings as f32]);
        }
    }
    let row = around + 1;
    for ring in 0..rings {
        for step in 0..around {
            let a = ring * row + step;
            let b = a + row;
            mesh.indices.extend([a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    mesh
}

/// A flat square one metre on each side in the XZ plane, facing up.
pub fn plane_mesh() -> MeshData {
    MeshData {
        positions: vec![
            [-0.5, 0.0, -0.5],
            [0.5, 0.0, -0.5],
            [0.5, 0.0, 0.5],
            [-0.5, 0.0, 0.5],
        ],
        normals: vec![[0.0, 1.0, 0.0]; 4],
        uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        colors: Vec::new(),
        indices: vec![0, 2, 1, 0, 3, 2],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::Vec3;

    /// Every triangle's geometric normal must agree with its vertex normals,
    /// which proves the winding faces outwards.
    fn assert_outward(mesh: &MeshData) {
        mesh.validate().unwrap();
        for triangle in mesh.indices.chunks(3) {
            let [a, b, c] =
                [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[triangle[i] as usize]));
            let Some(face) = (b - a).cross(c - a).try_normalize() else {
                continue;
            };
            let vertex_normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
            assert!(
                face.dot(vertex_normal) > 0.5,
                "triangle {triangle:?} faces inwards"
            );
        }
    }

    #[test]
    fn the_cuboid_is_a_closed_unit_box() {
        let mesh = cuboid_mesh();
        assert_outward(&mesh);
        assert_eq!(mesh.triangle_count(), 12);
        let bounds = mesh.bounds().unwrap();
        assert_eq!(
            (bounds.min, bounds.max),
            (Vec3::splat(-0.5), Vec3::splat(0.5))
        );
    }

    #[test]
    fn the_sphere_has_unit_diameter_and_faces_outwards() {
        let mesh = sphere_mesh(24);
        assert_outward(&mesh);
        for p in &mesh.positions {
            assert!((Vec3::from_array(*p).length() - 0.5).abs() < 1e-5);
        }
        assert!(sphere_mesh(0).validate().is_ok());
    }

    #[test]
    fn the_plane_faces_up() {
        assert_outward(&plane_mesh());
    }
}
