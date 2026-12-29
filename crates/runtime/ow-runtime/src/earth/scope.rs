//! The dark round edge of what is seen through a telescope.

use crate::ClientPorts;
use crate::car_mesh::push_face;
use ow_math::{Transform, Vec3};
use ow_port_render::{InstanceDesc, InstanceHandle, MaterialDesc, MeshData};
use std::f32::consts::TAU;

/// How much is seen from top to bottom through a telescope, in radians.
pub(super) const SCOPE_LENS_RAD: f64 = 0.11;
/// How much slower the view turns behind one than without, as a share.
pub(super) const SCOPE_TURNS: f64 = 0.13;
/// How far before the eye the edge is drawn, in metres.
const BEFORE_M: f32 = 1.0;
/// The share of the height of the picture that is seen, and how far out the dark reaches, as a
/// multiple of half that height.
const SEEN_SHARE: f32 = 0.96;
const DARK_TO: f32 = 6.0;
const SIDES: usize = 64;
const DARK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// The edge, while somebody looks through a telescope.
#[derive(Debug, Default)]
pub(super) struct ScopeEdge {
    drawn: Option<InstanceHandle>,
    is_shown: bool,
}

/// A dark sheet with a round hole in it, which looks towards +Z.
fn edge_mesh() -> MeshData {
    let mut mesh = MeshData::default();
    let half_m = (SCOPE_LENS_RAD as f32 * 0.5).tan() * BEFORE_M;
    let at = |side: usize, far: f32| {
        let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
        Vec3::new(cos, sin, 0.0) * (half_m * far)
    };
    for side in 0..SIDES {
        let corners = [
            at(side, SEEN_SHARE),
            at(side, DARK_TO),
            at(side + 1, DARK_TO),
            at(side + 1, SEEN_SHARE),
        ];
        push_face(&mut mesh, corners, DARK);
    }
    mesh
}

impl ScopeEdge {
    /// Shows the edge before a camera, or puts it away where there is none.
    pub(super) fn update(&mut self, ports: &mut ClientPorts, camera: Option<Transform>) {
        let render = ports.render.as_mut();
        let Some(camera) = camera else {
            if let Some(instance) = self.drawn.filter(|_| self.is_shown) {
                let _ = render.set_instance_visible(instance, false);
                self.is_shown = false;
            }
            return;
        };
        let ahead = camera.rotation.rotate(-Vec3::Z * BEFORE_M).as_dvec3();
        let place =
            Transform::from_translation(camera.translation + ahead).with_rotation(camera.rotation);
        if let Some(instance) = self.drawn {
            let _ = render.set_instance_transform(instance, place);
            if !self.is_shown {
                let _ = render.set_instance_visible(instance, true);
            }
            self.is_shown = true;
            return;
        }
        let dark = MaterialDesc {
            base_color: DARK,
            roughness: 1.0,
            ..MaterialDesc::default()
        };
        // Without it the view is only less round.
        let (Ok(mesh), Ok(material)) = (
            render.create_mesh(edge_mesh()),
            render.create_material(dark),
        ) else {
            return;
        };
        self.drawn = render
            .spawn_instance(InstanceDesc::new(mesh, material, place))
            .ok();
        self.is_shown = self.drawn.is_some();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edge_goes_when_nobody_looks_through() {
        let mut ports = ClientPorts::null();
        let mut edge = ScopeEdge::default();
        edge.update(&mut ports, None);
        assert_eq!(ports.render.stats().instances, 0);
        for _ in 0..2 {
            edge.update(&mut ports, Some(Transform::IDENTITY));
            assert!(edge.is_shown);
            edge.update(&mut ports, None);
            assert!(!edge.is_shown);
        }
        assert_eq!(ports.render.stats().instances, 1);
        // It is dark all the way to the sides of a wide picture.
        let far = edge_mesh()
            .positions
            .iter()
            .map(|at| at[0])
            .fold(0.0, f32::max);
        assert!(far > (SCOPE_LENS_RAD as f32 * 0.5).tan() * 2.4);
    }
}
