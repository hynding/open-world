//! The light of the lit lens of each traffic light, which is as bright by night as by day.

use crate::ClientPorts;
use crate::play::lamps::{Shows, shown_by};
use crate::signal_mesh::signal_light_mesh;
use ow_math::DVec3;
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle, RenderError, RenderPort,
};
use ow_session::{Appearance, NetId, Snapshot, StandIn};
use std::collections::{BTreeMap, BTreeSet};

/// How far from the eye lenses are lit, in metres.
const SEEN_WITHIN_M: f64 = 400.0;

/// The lit lenses of the traffic lights near the eye.
#[derive(Debug, Default)]
pub(crate) struct SignalLayer {
    lit: BTreeMap<NetId, (Shows, InstanceHandle)>,
    meshes: BTreeMap<Shows, MeshHandle>,
    material: Option<MaterialHandle>,
}

impl SignalLayer {
    /// Lights what the traffic lights of `snapshot` near `eye` show.
    pub(crate) fn update(&mut self, ports: &mut ClientPorts, snapshot: &Snapshot, eye: DVec3) {
        let render = ports.render.as_mut();
        let mut seen = BTreeSet::new();
        for entity in &snapshot.entities {
            let Appearance::Figure {
                kind: StandIn::TrafficLight,
                size,
                color,
                ground_drop,
                ..
            } = entity.appearance
            else {
                continue;
            };
            let shows = shown_by(color);
            if shows.lamp.is_none() || entity.transform.translation.distance(eye) > SEEN_WITHIN_M {
                continue;
            }
            seen.insert(entity.id);
            if self.lit.get(&entity.id).is_some_and(|lit| lit.0 == shows) {
                continue;
            }
            if let Some((_, instance)) = self.lit.remove(&entity.id) {
                let _ = render.despawn_instance(instance);
            }
            // One that cannot be drawn is left out: the lens itself is there.
            if let Ok(desc) = self.desc(render, shows, (size.y, -ground_drop))
                && let Ok(instance) = render.spawn_instance(InstanceDesc {
                    transform: entity.transform,
                    ..desc
                })
            {
                self.lit.insert(entity.id, (shows, instance));
            }
        }
        self.lit.retain(|id, (_, instance)| {
            let stays = seen.contains(id);
            if !stays {
                let _ = render.despawn_instance(*instance);
            }
            stays
        });
    }

    fn desc(
        &mut self,
        render: &mut dyn RenderPort,
        shows: Shows,
        (high_m, floor): (f32, f32),
    ) -> Result<InstanceDesc, RenderError> {
        // All of them are as high.
        let mesh = match self.meshes.get(&shows) {
            Some(mesh) => *mesh,
            None => {
                let mesh = render.create_mesh(signal_light_mesh(high_m, floor, shows))?;
                self.meshes.insert(shows, mesh);
                mesh
            }
        };
        let material = match self.material {
            Some(material) => material,
            None => {
                let material = render.create_material(MaterialDesc {
                    unlit: true,
                    ..MaterialDesc::default()
                })?;
                self.material = Some(material);
                material
            }
        };
        let mut desc = InstanceDesc::new(mesh, material, ow_math::Transform::IDENTITY);
        desc.casts_shadows = false;
        Ok(desc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::lamps::lamp_color;
    use ow_math::{Transform, Vec3};
    use ow_session::ReplicatedEntity;
    use ow_traffic::Lamp;

    #[test]
    fn one_lens_is_lit_and_none_without_power() {
        let mut ports = ClientPorts::null();
        let mut layer = SignalLayer::default();
        let mut shows = |lamp: Option<Lamp>| {
            let snapshot = Snapshot {
                tick: 1,
                entities: vec![ReplicatedEntity {
                    id: NetId(7),
                    transform: Transform::IDENTITY,
                    appearance: Appearance::Figure {
                        kind: StandIn::TrafficLight,
                        size: Vec3::new(0.4, 5.6, 0.4),
                        color: lamp_color(Shows::new(lamp, false)),
                        ground_drop: 2.8,
                        dents: ow_session::Dents::NONE,
                    },
                    guise: None,
                }],
            };
            layer.update(&mut ports, &snapshot, DVec3::ZERO);
            (ports.render.stats().instances, layer.meshes.len())
        };
        assert_eq!(shows(Some(Lamp::Red)), (1, 1));
        assert_eq!(shows(Some(Lamp::Green)), (1, 2));
        assert_eq!(shows(Some(Lamp::Green)), (1, 2));
        assert_eq!(shows(None), (0, 2));
    }
}
