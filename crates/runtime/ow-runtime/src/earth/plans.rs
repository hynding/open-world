//! The panel that somebody with lumber in the hand is about to put up, drawn where it
//! would go before it does.

use crate::ClientPorts;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle,
};
use ow_session::{Planned, PlannedAs};

/// How much larger than the panel its likeness is, in metres, so that it shows round one
/// that stands there already.
const LARGER_M: f32 = 0.03;
/// The colour of a panel that goes up, of one that does not go there and of one that
/// would come down: linear red, green, blue, and how much of what is behind it it hides.
const PUTS_UP: [f32; 4] = [0.1, 0.45, 1.0, 0.35];
const REFUSED: [f32; 4] = [1.0, 0.08, 0.03, 0.3];
const TAKES_DOWN: [f32; 4] = [1.0, 0.6, 0.05, 0.28];

/// The likeness of the planned panel.
#[derive(Debug, Default)]
pub(super) struct Plans {
    material: Option<MaterialHandle>,
    drawn: Option<(Planned, MeshHandle, InstanceHandle)>,
}

impl Plans {
    /// Draws the panel that is planned by somebody whose feet are at `feet`, if there is one.
    pub fn draw(&mut self, ports: &mut ClientPorts, feet: DVec3, planned: Option<Planned>) {
        let render = ports.render.as_mut();
        let place = planned.map(|planned| {
            Transform::from_translation(feet + planned.to_middle_m.as_dvec3())
                .with_rotation(planned.turned)
        });
        if let (Some((was, _, instance)), Some(planned), Some(place)) =
            (&self.drawn, &planned, place)
            && (was.size_m, was.would) == (planned.size_m, planned.would)
        {
            let _ = render.set_instance_transform(*instance, place);
            return;
        }
        if let Some((_, mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        let (Some(planned), Some(place)) = (planned, place) else {
            return;
        };
        let material = match self.material {
            Some(material) => material,
            None => {
                let made = render.create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    alpha_blend: true,
                    double_sided: true,
                    ..MaterialDesc::default()
                });
                let Ok(made) = made else {
                    return;
                };
                *self.material.insert(made)
            }
        };
        let Ok(mesh) = render.create_mesh(likeness(&planned)) else {
            return;
        };
        match render.spawn_instance(InstanceDesc::new(mesh, material, place)) {
            Ok(instance) => self.drawn = Some((planned, mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }
}

/// A box as large as the panel, in the colour of what would come of it.
fn likeness(planned: &Planned) -> MeshData {
    let color = match planned.would {
        PlannedAs::PutUp => PUTS_UP,
        PlannedAs::Refused => REFUSED,
        PlannedAs::TakenDown => TAKES_DOWN,
    };
    let half = (planned.size_m + Vec3::splat(LARGER_M)) * 0.5;
    let mut mesh = MeshData::default();
    for (out, along) in [
        (Vec3::X, Vec3::Y),
        (Vec3::Y, Vec3::Z),
        (Vec3::Z, Vec3::X),
        (-Vec3::X, Vec3::Z),
        (-Vec3::Y, Vec3::X),
        (-Vec3::Z, Vec3::Y),
    ] {
        let across = out.cross(along);
        let base = mesh.positions.len() as u32;
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let at = out + along * a + across * b;
            mesh.positions
                .push([at.x * half.x, at.y * half.y, at.z * half.z]);
            mesh.normals.push(out.to_array());
            mesh.colors.push(color);
        }
        mesh.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_likeness_is_a_box_round_the_panel_that_faces_out() {
        let planned = Planned {
            size_m: Vec3::new(2.4, 0.1, 2.0),
            would: PlannedAs::PutUp,
            ..Planned::default()
        };
        let mesh = likeness(&planned);
        assert_eq!((mesh.positions.len(), mesh.indices.len()), (24, 36));
        for face in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = face.map(|corner| {
                let [x, y, z] = mesh.positions[corner as usize];
                Vec3::new(x, y, z)
            });
            assert!((b - a).cross(c - a).dot(a) > 0.0);
        }
        let widest = mesh.positions.iter().map(|at| at[0]).fold(0.0, f32::max);
        assert!((widest - (1.2 + LARGER_M * 0.5)).abs() < 1e-5);
    }
}
