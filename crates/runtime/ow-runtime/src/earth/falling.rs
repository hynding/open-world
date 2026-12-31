//! Parts of buildings on their way down.
//!
//! A wing, or a small house, that has come down is a heap at once for those who climb it. What is
//! seen is what stood there going down into that heap, faster and faster and leaning out over the
//! street, until the ground has taken all of it. It is one mesh whose place alone changes, so it
//! costs next to nothing for each frame.

use ow_built::ComingDown;
use ow_math::{DQuat, DVec3, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialHandle, MeshData, MeshHandle, RenderPort,
};

/// How fast what falls gathers speed, in metres per second squared: it breaks what is under it
/// on its way, and so is slower than a stone.
const FALLS_M_S2: f64 = 6.5;
/// How long it only leans before it goes down, in seconds.
const LEANS_FOR_S: f64 = 0.3;
/// How far it leans, in radians for each second squared, and the most.
const LEANS_RAD_S2: f64 = 0.03;
const MOST_LEAN_RAD: f64 = 0.16;
/// How far under the ground its top is when nothing more is seen of it, in metres.
const UNDER_M: f64 = 1.0;
/// Farther than this from the eye nobody sees it go down, in metres.
const WITHIN_M: f64 = 3_000.0;
/// The most parts that are drawn on their way down at once.
const MOST: usize = 16;
/// The longest step that is taken at once, in seconds.
const MOST_STEP_S: f64 = 0.25;

/// One of them.
struct Part {
    mesh: MeshHandle,
    instance: InstanceHandle,
    /// Where the middle of the mesh and of its foot were, in Earth-centred metres.
    center: DVec3,
    foot: DVec3,
    leans: DVec3,
    height_m: f64,
    age_s: f64,
}

/// All that are on their way down.
#[derive(Default)]
pub(super) struct Falling {
    parts: Vec<Part>,
}

/// How far a part has gone down after so long, in metres, and how far it leans, in radians.
fn gone(age_s: f64) -> (f64, f64) {
    let falls_s = (age_s - LEANS_FOR_S).max(0.0);
    (
        0.5 * FALLS_M_S2 * falls_s * falls_s,
        (LEANS_RAD_S2 * age_s * age_s).min(MOST_LEAN_RAD),
    )
}

/// Where the mesh of a part is after so long.
fn placed(part: &Part) -> Transform {
    let (down_m, lean_rad) = gone(part.age_s);
    let up = part.foot.normalize_or(DVec3::Y);
    let axis = up.cross(part.leans).normalize_or(DVec3::X);
    let is_straight = part.leans.length() < 0.5;
    let turn = DQuat::from_axis_angle(axis, if is_straight { 0.0 } else { lean_rad });
    let center = part.foot + turn * (part.center - part.foot) - up * down_m;
    Transform::from_translation(center).with_rotation(turn.as_quat())
}

impl Falling {
    /// Has a part of a building begin to come down, for whoever sees it from `eye`.
    pub(super) fn begin(
        &mut self,
        render: &mut dyn RenderPort,
        part: ComingDown,
        material: MaterialHandle,
        eye: DVec3,
    ) {
        if self.parts.len() >= MOST || part.foot.distance(eye) > WITHIN_M {
            return;
        }
        let ComingDown {
            mesh,
            foot,
            height_m,
            leans,
        } = part;
        let center = mesh.center;
        let made = render.create_mesh(MeshData {
            positions: mesh.positions,
            normals: mesh.normals,
            uvs: mesh.uvs,
            colors: mesh.colors,
            indices: mesh.indices,
        });
        let Ok(mesh) = made else {
            return;
        };
        let instance = InstanceDesc::new(mesh, material, Transform::from_translation(center));
        match render.spawn_instance(instance) {
            Ok(instance) => self.parts.push(Part {
                mesh,
                instance,
                center,
                foot,
                leans,
                height_m,
                age_s: 0.0,
            }),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }

    /// Lets all of them fall on for `seconds`, and takes away those that are down.
    pub(super) fn step(&mut self, render: &mut dyn RenderPort, seconds: f64) {
        let seconds = seconds.clamp(0.0, MOST_STEP_S);
        self.parts.retain_mut(|part| {
            part.age_s += seconds;
            if gone(part.age_s).0 > part.height_m + UNDER_M {
                let _ = render.despawn_instance(part.instance);
                let _ = render.destroy_mesh(part.mesh);
                return false;
            }
            let _ = render.set_instance_transform(part.instance, placed(part));
            true
        });
    }

    /// How many are on their way down.
    pub(super) fn count(&self) -> usize {
        self.parts.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ClientPorts;
    use ow_built::{BuiltMesh, BuiltTile};
    use ow_geo::{Geodetic, LocalFrame, TileId};
    use ow_port_render::MaterialDesc;

    fn wing(frame: &LocalFrame, height_m: f64) -> ComingDown {
        let mut mesh = BuiltMesh::new(&BuiltTile::empty(TileId::containing(15, 0.59, -2.07)));
        mesh.center = frame.origin;
        mesh.positions = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        mesh.normals = vec![[0.0, 0.0, 1.0]; 3];
        mesh.uvs = vec![[0.0; 2]; 3];
        mesh.colors = vec![[1.0; 4]; 3];
        mesh.indices = vec![0, 1, 2];
        ComingDown {
            mesh,
            foot: frame.origin,
            height_m,
            leans: frame.direction_to_world(DVec3::X),
        }
    }

    #[test]
    fn a_wing_goes_down_faster_and_faster_and_is_gone() {
        let mut ports = ClientPorts::null();
        let render = ports.render.as_mut();
        let material = render.create_material(MaterialDesc::default()).unwrap();
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 20.0));
        let mut falling = Falling::default();
        falling.begin(render, wing(&frame, 30.0), material, frame.origin);
        // Nobody sees what falls beyond the hills.
        let far = frame.to_world(DVec3::new(5_000.0, 0.0, 0.0));
        falling.begin(render, wing(&frame, 30.0), material, far);
        assert_eq!(falling.count(), 1);
        let mut was_m = 0.0;
        let mut steps_m = Vec::new();
        for _ in 0..20 {
            falling.step(render, 0.1);
            let at = frame.to_local(placed(&falling.parts[0]).translation);
            steps_m.push(was_m - at.y);
            was_m = at.y;
        }
        assert!(steps_m.windows(2).all(|pair| pair[1] >= pair[0] - 1e-6));
        assert!((-12.0..-7.0).contains(&was_m), "{was_m}");
        // Its top goes out over the street.
        let top = placed(&falling.parts[0]).rotation * frame.up.as_vec3();
        assert!(frame.direction_to_local(top.as_dvec3()).x > 0.05);
        for _ in 0..20 {
            falling.step(render, 0.1);
        }
        assert_eq!(falling.count(), 0);
        assert_eq!(render.stats().instances, 0);
    }
}
