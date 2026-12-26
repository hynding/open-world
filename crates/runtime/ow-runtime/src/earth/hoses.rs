//! The water out of fire hoses. Nothing of it is sent: it follows from who holds
//! one and where they stand.

use super::flames::{across, lit};
use crate::ClientPorts;
use crate::body::hand_of;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::{Appearance, Snapshot, StandIn};
use std::f32::consts::TAU;

/// How far from the eye the water is drawn, in metres.
const SEEN_WITHIN_M: f64 = 400.0;
/// How many drops a jet is drawn with, and how long each is in the air, in seconds.
const DROPS: usize = 260;
const LASTS_S: f64 = 1.0;
/// How fast the water comes out, forward and up, in metres per second.
const LEAVES_M_S: (f32, f32) = (9.4, 8.6);
/// How fast it falls, in metres per second squared.
const GRAVITY_M_S2: f32 = 9.81;
/// How much of its speed goes astray, and how large a drop is when it leaves and at
/// the end, from its middle, in metres.
const STRAYS: f32 = 0.07;
const DROP_M: (f32, f32) = (0.05, 0.5);
/// How many sides the spray of a drop has.
const SIDES: usize = 6;
/// How much of what is behind it the water hides, as it leaves and at the end.
const HIDES: (f32, f32) = (0.75, 0.07);
/// How far before the hand the nozzle ends, in metres.
const NOZZLE_M: f32 = 0.35;
/// The colour of white water by day, as linear red, green and blue.
const WATER: [f32; 3] = [0.72, 0.79, 0.84];

/// The jets there are.
#[derive(Debug, Default)]
pub(crate) struct HoseLayer {
    drawn: Vec<(MeshHandle, InstanceHandle)>,
    material: Option<MaterialHandle>,
}

/// The water of a hose held at `hand`, in metres from the feet of whoever holds it,
/// who faces -Z, as it looks from `eye`, with so much light as a share of by day.
fn jet(hand: Vec3, eye: Vec3, seconds: f64, lit: f32) -> MeshData {
    let mut mesh = MeshData::default();
    let mut rng = SeededRng::new(DROPS as u64);
    for number in 0..DROPS {
        let share = (number as f64 / DROPS as f64 + seconds / LASTS_S).rem_euclid(1.0) as f32;
        let mut stray = || rng.range(-1.0, 1.0) as f32 * STRAYS;
        let leaves = Vec3::new(
            stray() * LEAVES_M_S.0,
            LEAVES_M_S.1 * (1.0 + stray()),
            -LEAVES_M_S.0 * (1.0 + stray()),
        );
        let age = share * LASTS_S as f32;
        let at = hand + Vec3::new(0.0, 0.0, -NOZZLE_M) + leaves * age
            - Vec3::Y * (0.5 * GRAVITY_M_S2 * age * age);
        let radius_m = DROP_M.0 + (DROP_M.1 - DROP_M.0) * share;
        let hides = HIDES.0 + (HIDES.1 - HIDES.0) * share.sqrt();
        let [r, g, b] = WATER.map(|part| part * lit);
        let (right, up) = across(at, eye);
        let first = mesh.positions.len() as u32;
        mesh.positions.push(at.to_array());
        mesh.colors.push([r, g, b, hides]);
        for side in 0..SIDES {
            let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
            mesh.positions
                .push((at + (right * cos + up * sin) * radius_m).to_array());
            mesh.colors.push([r, g, b, 0.0]);
            let (this, next) = (side as u32 + 1, (side as u32 + 1) % SIDES as u32 + 1);
            mesh.indices.extend([first, first + this, first + next]);
        }
    }
    mesh.normals = vec![[0.0, 1.0, 0.0]; mesh.positions.len()];
    mesh
}

impl HoseLayer {
    fn material(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            self.material = render
                .create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    alpha_blend: true,
                    double_sided: true,
                    ..MaterialDesc::default()
                })
                .ok();
        }
        self.material
    }

    /// Shows the water of everyone in `snapshot` near `eye` who holds a hose, as it
    /// is `seconds` after the start, with the sun `sun_rad` up, in radians.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        snapshot: &Snapshot,
        eye: DVec3,
        seconds: f64,
        sun_rad: f64,
    ) {
        let render = ports.render.as_mut();
        for (mesh, instance) in self.drawn.drain(..) {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        for entity in &snapshot.entities {
            let Appearance::Figure {
                kind: StandIn::Hosing,
                size,
                ..
            } = entity.appearance
            else {
                continue;
            };
            if entity.transform.translation.distance(eye) > SEEN_WITHIN_M {
                continue;
            }
            let Some(material) = self.material(render) else {
                return;
            };
            let hand = hand_of(StandIn::Hosing, size.y);
            let away = (eye - entity.transform.translation).as_vec3();
            let from = entity.transform.rotation.inverse() * away;
            let Ok(mesh) = render.create_mesh(jet(hand, from, seconds, lit(sun_rad))) else {
                continue;
            };
            let mut instance = InstanceDesc::new(mesh, material, entity.transform);
            instance.casts_shadows = false;
            match render.spawn_instance(instance) {
                Ok(instance) => self.drawn.push((mesh, instance)),
                Err(_) => {
                    let _ = render.destroy_mesh(mesh);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::Transform;
    use ow_session::{NetId, ReplicatedEntity};

    #[test]
    fn water_goes_up_and_comes_down_well_ahead() {
        let mesh = jet(
            Vec3::new(0.2, 1.0, -0.4),
            Vec3::new(20.0, 2.0, 5.0),
            3.7,
            1.0,
        );
        let far = mesh.positions.iter().map(|at| -at[2]).fold(0.0, f32::max);
        let high = mesh.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        assert!((8.0..13.0).contains(&far), "{far} m far");
        assert!((3.5..6.0).contains(&high), "{high} m high");
    }

    #[test]
    fn there_is_water_only_while_someone_holds_a_hose() {
        let mut ports = ClientPorts::null();
        let mut layer = HoseLayer::default();
        for (kind, jets) in [(StandIn::Hosing, 1), (StandIn::Person, 0)] {
            let snapshot = Snapshot {
                tick: 1,
                entities: vec![ReplicatedEntity {
                    id: NetId(3),
                    transform: Transform::from_translation(DVec3::ZERO),
                    appearance: Appearance::Figure {
                        kind,
                        size: Vec3::new(0.5, 1.8, 0.3),
                        color: [0.5; 4],
                        ground_drop: 0.0,
                    },
                }],
            };
            layer.update(&mut ports, &snapshot, DVec3::ZERO, 1.0, 0.5);
            assert_eq!(layer.drawn.len(), jets);
        }
    }
}
