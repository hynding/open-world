//! The light in breaking waves on nights when the sea glows. It lies over the
//! foam of each breaker and goes with it.

use crate::ClientPorts;
use crate::breaker_mesh::breaker_glow_mesh;
use crate::earth::wakes::{GLOW, GLOW_STEPS, glow_step};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle, RenderError, RenderPort,
};
use ow_session::{Appearance, NetId, Snapshot, StandIn};
use std::collections::{BTreeMap, BTreeSet};

/// How far from the eye breakers are lit, in metres.
const SEEN_WITHIN_M: f64 = 900.0;
/// How many steps there are from clear water to white, each with its mesh.
const WHITE_STEPS: f32 = 8.0;

/// The light on one breaker.
#[derive(Debug)]
struct Lit {
    white: u8,
    step: u8,
    instance: InstanceHandle,
}

/// The light on the breakers near the eye.
#[derive(Debug, Default)]
pub(crate) struct GlowLayer {
    lit: BTreeMap<NetId, Lit>,
    meshes: BTreeMap<u8, MeshHandle>,
    materials: BTreeMap<u8, MaterialHandle>,
}

impl GlowLayer {
    /// Lights the breakers of `snapshot` near `eye` by `glow`, from 0 for not
    /// at all to 1.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        snapshot: &Snapshot,
        eye: DVec3,
        glow: f32,
    ) {
        let step = glow_step(glow);
        if step == 0 && self.lit.is_empty() {
            return;
        }
        let render = ports.render.as_mut();
        let mut seen = BTreeSet::new();
        for entity in snapshot.entities.iter().filter(|_| step > 0) {
            let Appearance::Figure {
                kind: StandIn::Breaker,
                size,
                color: [red, ..],
                ..
            } = entity.appearance
            else {
                continue;
            };
            if entity.transform.translation.distance(eye) > SEEN_WITHIN_M {
                continue;
            }
            seen.insert(entity.id);
            let white = (red.clamp(0.0, 1.0) * WHITE_STEPS).round() as u8;
            // A light that cannot be drawn is left out: the wave is there.
            let _ = self.light(render, entity.id, (&entity.transform, size), (white, step));
        }
        self.lit.retain(|id, lit| {
            let stays = seen.contains(id);
            if !stays {
                let _ = render.despawn_instance(lit.instance);
            }
            stays
        });
    }

    fn light(
        &mut self,
        render: &mut dyn RenderPort,
        id: NetId,
        (at, size): (&Transform, Vec3),
        (white, step): (u8, u8),
    ) -> Result<(), RenderError> {
        let at = Transform { scale: size, ..*at };
        if let Some(lit) = self.lit.get(&id) {
            if lit.white == white && lit.step == step {
                return render.set_instance_transform(lit.instance, at);
            }
            let _ = render.despawn_instance(lit.instance);
            self.lit.remove(&id);
        }
        let mesh = match self.meshes.get(&white) {
            Some(mesh) => *mesh,
            None => {
                let red = f32::from(white) / WHITE_STEPS;
                let mesh = render.create_mesh(breaker_glow_mesh([red, 0.2, 0.2, 1.0], GLOW))?;
                self.meshes.insert(white, mesh);
                mesh
            }
        };
        let material = match self.materials.get(&step) {
            Some(material) => *material,
            None => {
                let share = f32::from(step) / f32::from(GLOW_STEPS);
                let material = render.create_material(MaterialDesc {
                    base_color: [1.0, 1.0, 1.0, share],
                    unlit: true,
                    alpha_blend: true,
                    ..MaterialDesc::default()
                })?;
                self.materials.insert(step, material);
                material
            }
        };
        let mut desc = InstanceDesc::new(mesh, material, at);
        desc.casts_shadows = false;
        let instance = render.spawn_instance(desc)?;
        self.lit.insert(
            id,
            Lit {
                white,
                step,
                instance,
            },
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::ReplicatedEntity;

    #[test]
    fn breakers_are_lit_while_the_sea_glows_and_no_longer() {
        let mut ports = ClientPorts::null();
        let mut layer = GlowLayer::default();
        let wave = |red: f32| Snapshot {
            tick: 1,
            entities: vec![ReplicatedEntity {
                id: NetId(4),
                transform: Transform::IDENTITY,
                appearance: Appearance::Figure {
                    kind: StandIn::Breaker,
                    size: Vec3::new(120.0, 1.5, 6.0),
                    color: [red, 0.2, 0.2, 1.0],
                    ground_drop: 0.75,
                    dents: ow_session::Dents::NONE,
                },
                guise: None,
            }],
        };
        let mut goes = |layer: &mut GlowLayer, red: f32, glow: f32| {
            layer.update(&mut ports, &wave(red), DVec3::ZERO, glow);
            ports.render.stats().instances
        };
        assert_eq!(goes(&mut layer, 0.1, 0.0), 0);
        assert_eq!(goes(&mut layer, 0.1, 0.8), 1);
        // It turns white as it breaks, and it is still one wave.
        assert_eq!(goes(&mut layer, 0.9, 0.8), 1);
        assert_eq!(layer.meshes.len(), 2);
        assert_eq!(goes(&mut layer, 0.9, 0.0), 0);
    }
}
