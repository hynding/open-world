//! The lights of a festival: the lanterns of the garlands over a street, which shine at night.
//!
//! The garlands themselves are things of the world as others are. That the paper has a light in
//! it is looks alone.

use crate::ClientPorts;
use crate::garland_mesh::{GARLAND_M, push_garland_lights};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, LightDesc, LightKind, MaterialDesc, MaterialHandle, MeshData,
    MeshHandle, RenderPort,
};
use ow_session::{Appearance, Snapshot, StandIn};

/// The lanterns are lit while the sun is lower than this, in radians.
const LIT_BELOW_RAD: f64 = 0.03;
/// How far from the eye garlands shine, in metres.
const WITHIN_M: f64 = 260.0;
/// How many garlands have a real light, and how strong it is and how far it reaches, in lumens
/// and metres.
const LIGHTS: usize = 3;
const LUMENS: f32 = 1_500.0;
const REACH_M: f32 = 14.0;
const WARM: [f32; 3] = [1.0, 0.68, 0.36];

/// A garland: where it hangs and in what colour.
type Garland = (Transform, [f32; 4]);

/// The garlands that shine.
#[derive(Debug, Default)]
pub(crate) struct GarlandLights {
    shown: Vec<Garland>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    material: Option<MaterialHandle>,
}

/// The garlands of the world near an eye, the nearest first.
fn garlands_near(snapshot: &Snapshot, eye: DVec3) -> Vec<Garland> {
    let mut near: Vec<(f64, Garland)> = snapshot
        .entities
        .iter()
        .filter_map(|entity| match entity.appearance {
            Appearance::Figure {
                kind: StandIn::Garland,
                color,
                ..
            } => {
                let away_m = entity.transform.translation.distance(eye);
                Some((away_m, (entity.transform, color)))
            }
            _ => None,
        })
        .filter(|(away_m, _)| *away_m < WITHIN_M)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter().map(|(_, garland)| garland).collect()
}

impl GarlandLights {
    /// How many garlands shine now.
    pub(crate) fn count(&self) -> usize {
        self.shown.len()
    }

    /// Draws the lanterns that are lit, with the sun so high, in radians, and the power on or
    /// off. Returns the lights they give.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        snapshot: &Snapshot,
        eye: DVec3,
        (sun_rad, power_on): (f64, bool),
    ) -> Vec<LightDesc> {
        let mut near = Vec::new();
        if sun_rad < LIT_BELOW_RAD && power_on {
            near = garlands_near(snapshot, eye);
        }
        let lights = near.iter().take(LIGHTS).map(|(at, _)| {
            let below = Vec3::new(0.0, GARLAND_M.y - 1.7, 0.0);
            LightDesc {
                kind: LightKind::Point {
                    power_lumens: LUMENS,
                    range_m: REACH_M,
                },
                color: WARM,
                transform: Transform::from_translation(at.transform_point(below)),
                shadows_to_m: 0.0,
                mask: None,
            }
        });
        let lights = lights.collect();
        // Which is nearest does not matter for how they are drawn.
        let place = |garland: &Garland| garland.0.translation.to_array();
        near.sort_by(|a, b| {
            let pairs = place(a).into_iter().zip(place(b));
            pairs.fold(std::cmp::Ordering::Equal, |order, (a, b)| {
                order.then(a.total_cmp(&b))
            })
        });
        if near != self.shown {
            self.shown = near;
            self.draw(ports.render.as_mut());
        }
        lights
    }

    fn draw(&mut self, render: &mut dyn RenderPort) {
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        let Some((first, _)) = self.shown.first() else {
            return;
        };
        let origin = first.translation;
        let mut mesh = MeshData::default();
        for (at, color) in &self.shown {
            let place = |own: Vec3| (at.transform_point(own) - origin).as_vec3();
            push_garland_lights(&mut mesh, *color, &place);
        }
        if self.material.is_none() {
            self.material = render
                .create_material(MaterialDesc {
                    roughness: 0.75,
                    unlit: true,
                    ..MaterialDesc::default()
                })
                .ok();
        }
        let Some(material) = self.material else {
            return;
        };
        let Ok(mesh) = render.create_mesh(mesh) else {
            return;
        };
        let mut desc = InstanceDesc::new(mesh, material, Transform::from_translation(origin));
        desc.casts_shadows = false;
        match render.spawn_instance(desc) {
            Ok(instance) => self.drawn = Some((mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }
}
