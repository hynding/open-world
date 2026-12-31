//! Smoke as a soft ribbon through the places where it is.

use ow_math::{Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialHandle, MeshData, MeshHandle, RenderPort,
};

/// Smoke at a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Puff {
    pub(super) at: Vec3,
    /// How far it reaches to each side, in metres.
    pub(super) half_m: f32,
    /// How much of what is behind it it hides in its middle, 0 to 1.
    pub(super) hides: f32,
}

/// Where the edge of what is dense of a ribbon is, as a share of its half width, and how much
/// that hides against its middle.
const EDGE: (f32, f32) = (0.55, 0.7);

/// Adds a ribbon through puffs, one after another, that faces an eye.
pub(super) fn push_ribbon(mesh: &mut MeshData, puffs: &[Puff], eye: Vec3, color: [f32; 3]) {
    let first = mesh.positions.len() as u32;
    let [red, green, blue] = color;
    for (number, puff) in puffs.iter().enumerate() {
        let before = puffs.get(number.saturating_sub(1)).unwrap_or(puff);
        let after = puffs.get(number + 1).unwrap_or(puff);
        let along = (after.at - before.at).normalize_or(Vec3::Y);
        let aside = along.cross(eye - puff.at).normalize_or(Vec3::X);
        for (side, share) in [
            (-1.0, 0.0),
            (-EDGE.0, EDGE.1),
            (0.0, 1.0),
            (EDGE.0, EDGE.1),
            (1.0, 0.0),
        ] {
            let at = puff.at + aside * (puff.half_m * side);
            mesh.positions.push(at.to_array());
            mesh.colors.push([red, green, blue, puff.hides * share]);
        }
    }
    for part in 0..(puffs.len() as u32).saturating_sub(1) {
        for side in 0..4 {
            let at = first + part * 5 + side;
            mesh.indices
                .extend([at, at + 1, at + 6, at, at + 6, at + 5]);
        }
    }
}

/// Hands a mesh to the renderer for one frame. What cannot be drawn is left out.
pub(super) fn draw(
    render: &mut dyn RenderPort,
    mesh: MeshData,
    material: MaterialHandle,
    at: Transform,
) -> Option<(MeshHandle, InstanceHandle)> {
    let mesh = render.create_mesh(mesh).ok()?;
    let mut desc = InstanceDesc::new(mesh, material, at);
    desc.casts_shadows = false;
    match render.spawn_instance(desc) {
        Ok(instance) => Some((mesh, instance)),
        Err(_) => {
            let _ = render.destroy_mesh(mesh);
            None
        }
    }
}
