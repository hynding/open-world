//! The small cross that shows where a throw at a stall is meant to go.

use crate::ClientPorts;
use crate::car_mesh::push_face;
use ow_math::{Transform, Vec3};
use ow_port_render::{InstanceDesc, InstanceHandle, MaterialDesc, MeshData};

/// How far before the eye it is drawn, in metres.
const BEFORE_M: f32 = 0.6;
/// How far from the middle its bars begin and end, and how thick they are, in metres.
const BARS_M: (f32, f32) = (0.0035, 0.011);
const THICK_M: f32 = 0.0015;
/// How much wider the dark behind them is on each side, in metres, so that it is seen before
/// anything.
const EDGE_M: f32 = 0.0007;
const LIGHT: [f32; 4] = [0.95, 0.95, 0.9, 1.0];
const DARK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// The cross, while a player takes aim at a stall.
#[derive(Debug, Default)]
pub(super) struct Cross {
    drawn: Option<InstanceHandle>,
    is_shown: bool,
}

/// Four bars about the middle, which look towards +Z.
fn cross_mesh() -> MeshData {
    let mut mesh = MeshData::default();
    for (edge, z, color) in [(EDGE_M, 0.0, DARK), (0.0, 0.0005, LIGHT)] {
        let (from, to, half) = (BARS_M.0 - edge, BARS_M.1 + edge, THICK_M * 0.5 + edge);
        for (x, y) in [(1.0_f32, 0.0_f32), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
            // Along the bar, and across it to the left of that.
            let at =
                |along: f32, left: f32| Vec3::new(x * along - y * left, y * along + x * left, z);
            let corners = [at(from, -half), at(to, -half), at(to, half), at(from, half)];
            push_face(&mut mesh, corners, color);
        }
    }
    mesh
}

impl Cross {
    /// Shows the cross before a camera, or puts it away where there is none.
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
        let light = MaterialDesc {
            unlit: true,
            ..MaterialDesc::colored([1.0; 4])
        };
        // Without it a throw is only harder.
        let (Ok(mesh), Ok(material)) = (
            render.create_mesh(cross_mesh()),
            render.create_material(light),
        ) else {
            return;
        };
        let mut cross = InstanceDesc::new(mesh, material, place);
        cross.casts_shadows = false;
        self.drawn = render.spawn_instance(cross).ok();
        self.is_shown = self.drawn.is_some();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cross_leaves_its_middle_free_and_goes_with_the_aim() {
        let mesh = cross_mesh();
        assert_eq!(mesh.positions.len(), 8 * 4);
        assert!(mesh.normals.iter().all(|normal| normal[2] > 0.99));
        let nearest = mesh
            .positions
            .iter()
            .map(|at| at[0].hypot(at[1]))
            .fold(f32::MAX, f32::min);
        assert!(nearest > 0.002, "{nearest}");
        let mut ports = ClientPorts::null();
        let mut cross = Cross::default();
        cross.update(&mut ports, None);
        assert_eq!(ports.render.stats().instances, 0);
        for _ in 0..2 {
            cross.update(&mut ports, Some(Transform::IDENTITY));
            assert!(cross.is_shown);
            cross.update(&mut ports, None);
            assert!(!cross.is_shown);
        }
        assert_eq!(ports.render.stats().instances, 1);
    }
}
