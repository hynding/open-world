//! The water out of fire hoses. Nothing of it is sent: it follows from who holds
//! one and where they stand.

use super::spouts::push_drop;
use crate::ClientPorts;
use crate::body::hand_of;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::{Appearance, Snapshot, StandIn};

/// How far from the eye the water is drawn, in metres.
const SEEN_WITHIN_M: f64 = 400.0;
/// How many drops a jet is drawn with, and how long each is in the air, in seconds.
const DROPS: usize = 170;
const LASTS_S: f64 = 1.05;
/// How fast the water comes out, forward and up, in metres per second.
const LEAVES_M_S: (f32, f32) = (9.6, 6.6);
/// How fast it falls, in metres per second squared.
const GRAVITY_M_S2: f32 = 9.81;
/// How much of its speed goes astray, and how large a drop is when it leaves and at
/// the end, from its middle, in metres.
const STRAYS: f32 = 0.07;
const DROP_M: (f32, f32) = (0.035, 0.13);
/// How far before the hand the nozzle ends, in metres.
const NOZZLE_M: f32 = 0.35;
/// The colour of white water, as linear red, green, blue and alpha.
const WATER: [f32; 4] = [0.82, 0.88, 0.92, 1.0];

/// The jets there are.
#[derive(Debug, Default)]
pub(crate) struct HoseLayer {
    drawn: Vec<(MeshHandle, InstanceHandle)>,
    material: Option<MaterialHandle>,
}

/// The water of a hose held at `hand`, in metres from the feet of whoever holds it,
/// who faces -Z.
fn jet(hand: Vec3, seconds: f64) -> MeshData {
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
        push_drop(&mut mesh, at, DROP_M.0 + (DROP_M.1 - DROP_M.0) * share);
    }
    mesh
}

impl HoseLayer {
    fn material(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            self.material = render
                .create_material(MaterialDesc {
                    base_color: WATER,
                    roughness: 0.6,
                    double_sided: true,
                    ..MaterialDesc::default()
                })
                .ok();
        }
        self.material
    }

    /// Shows the water of everyone in `snapshot` near `eye` who holds a hose, as it
    /// is `seconds` after the start.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        snapshot: &Snapshot,
        eye: DVec3,
        seconds: f64,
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
            let Ok(mesh) = render.create_mesh(jet(hand, seconds)) else {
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
        let mesh = jet(Vec3::new(0.2, 1.0, -0.4), 3.7);
        let far = mesh.positions.iter().map(|at| -at[2]).fold(0.0, f32::max);
        let high = mesh.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        assert!((8.0..13.0).contains(&far), "{far} m far");
        assert!((2.5..5.0).contains(&high), "{high} m high");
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
            layer.update(&mut ports, &snapshot, DVec3::ZERO, 1.0);
            assert_eq!(layer.drawn.len(), jets);
        }
    }
}
