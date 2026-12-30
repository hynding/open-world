//! The flashing lights of ambulances, fire engines and police cars, on their way and where
//! they are wanted: red and blue in turn, on
//! the bar over the cab and on the street round it. The lamps of alarms on buildings that ring
//! flash in the same way, in one colour.

use crate::ClientPorts;
use crate::car_mesh::police_lights;
use crate::fire_engine_mesh::fire_engine_lights;
use crate::primitives::{ambulance_lights, push_box};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, LightDesc, LightHandle, LightKind, MaterialDesc, MaterialHandle,
    MeshData, MeshHandle, RenderError, RenderPort,
};
use ow_props::{Prop, is_fire_alarm};
use ow_session::{Appearance, NetId, PrimitiveShape, ReplicatedEntity, Snapshot, StandIn};
use std::collections::{BTreeMap, BTreeSet};

/// How far from the eye they are drawn, in metres.
const SEEN_WITHIN_M: f64 = 1_200.0;
/// How often each side has its turn, in times a second, and how often it
/// flashes in that.
const TURNS_HZ: f64 = 1.6;
/// How long each side glows before the other does, for whoever sees no flashing lights, in
/// seconds.
const CALM_TURN_S: f64 = 2.0;
const FLASHES: f64 = 3.0;
/// The share of a flash in which it is lit.
const LIT_SHARE: f64 = 0.6;
/// The colours of the left and the right half, as linear red, green and blue.
const COLORS: [[f32; 3]; 2] = [[1.0, 0.05, 0.03], [0.06, 0.18, 1.0]];
/// How much larger than the glass the light is drawn, as a multiple.
const GLARE: f32 = 1.06;
/// What a flash throws on the street: its power in lumens, how far it reaches
/// in metres, and how far over the bar it is taken to be, in metres.
const POWER_LUMENS: f32 = 60_000.0;
const REACH_M: f32 = 30.0;
const OVER_BAR_M: f32 = 0.5;

/// How often the lamp of an alarm flashes, in times a second, and the share of that in which it
/// is lit.
const ALARM_HZ: f64 = 1.3;
const ALARM_LIT_SHARE: f64 = 0.35;
/// Where that lamp is from the middle of its box and half its size, in metres.
const ALARM_LAMP_M: Vec3 = Vec3::new(0.0, 0.06, -0.03);
const ALARM_HALF_M: Vec3 = Vec3::new(0.05, 0.05, 0.035);

/// The lights of one ambulance.
#[derive(Debug, Default)]
struct Beacon {
    /// Which half is lit, and what it is drawn with.
    lit: Option<(usize, InstanceHandle)>,
    light: Option<LightHandle>,
}

/// The lights of the ambulances near the eye.
#[derive(Debug, Default)]
pub(super) struct BeaconLayer {
    beacons: BTreeMap<NetId, Beacon>,
    box_mesh: Option<MeshHandle>,
    materials: [Option<MaterialHandle>; 2],
}

/// Which half of a bar is lit at a time in seconds, if either is. Calm, one half always
/// is, and they change places slowly.
fn lit_at(seconds: f64, calm: bool) -> Option<usize> {
    if calm {
        return Some(usize::from((seconds / CALM_TURN_S).rem_euclid(2.0) >= 1.0));
    }
    let turns = seconds * TURNS_HZ;
    let half = (turns * 2.0).rem_euclid(2.0);
    let flash = (half.fract() * FLASHES).fract();
    (flash < LIT_SHARE).then_some(usize::from(half >= 1.0))
}

impl Beacon {
    fn goes_dark(&mut self, render: &mut dyn RenderPort) {
        if let Some((_, instance)) = self.lit.take() {
            let _ = render.despawn_instance(instance);
        }
        if let Some(light) = self.light.take() {
            let _ = render.despawn_light(light);
        }
    }
}

impl BeaconLayer {
    /// Lights those of `snapshot` near `eye` as they are at `seconds`, without flashing if
    /// they are to be `calm`.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        snapshot: &Snapshot,
        eye: DVec3,
        (seconds, calm): (f64, bool),
    ) {
        let render = ports.render.as_mut();
        let mut seen = BTreeSet::new();
        for entity in &snapshot.entities {
            if entity.transform.translation.distance(eye) > SEEN_WITHIN_M {
                continue;
            }
            if let Appearance::Primitive {
                shape: PrimitiveShape::Prop(Prop::AlarmBox),
                color,
                ..
            } = entity.appearance
            {
                seen.insert(entity.id);
                let phase_s = entity.id.0 as f64 * 0.37;
                let is_lit = calm || ((seconds + phase_s) * ALARM_HZ).fract() < ALARM_LIT_SHARE;
                let side = usize::from(!is_fire_alarm(color));
                let bar = ([ALARM_LAMP_M; 2], ALARM_HALF_M);
                let _ = self.flash(render, entity, bar, is_lit.then_some(side));
                continue;
            }
            let Appearance::Figure {
                kind:
                    kind @ (StandIn::AmbulanceHurrying
                    | StandIn::AmbulanceThere
                    | StandIn::FireEngineHurrying
                    | StandIn::FireEngineThere
                    | StandIn::PoliceCarHurrying
                    | StandIn::PoliceCarThere),
                size,
                ground_drop,
                ..
            } = entity.appearance
            else {
                continue;
            };
            seen.insert(entity.id);
            // No two of them flash together.
            let now = lit_at(seconds + entity.id.0 as f64 * 0.37, calm);
            // A light that cannot be drawn is left out: the ambulance is there.
            let bar = match kind {
                StandIn::PoliceCarHurrying | StandIn::PoliceCarThere => {
                    police_lights(size, ground_drop)
                }
                StandIn::FireEngineHurrying | StandIn::FireEngineThere => {
                    fire_engine_lights(size, ground_drop)
                }
                _ => ambulance_lights(size, ground_drop),
            };
            let _ = self.flash(render, entity, bar, now);
        }
        self.beacons.retain(|id, beacon| {
            let stays = seen.contains(id);
            if !stays {
                beacon.goes_dark(render);
            }
            stays
        });
    }

    fn flash(
        &mut self,
        render: &mut dyn RenderPort,
        entity: &ReplicatedEntity,
        (halves, half): ([Vec3; 2], Vec3),
        now: Option<usize>,
    ) -> Result<(), RenderError> {
        let beacon = self.beacons.entry(entity.id).or_default();
        let Some(side) = now else {
            beacon.goes_dark(render);
            return Ok(());
        };
        let (Some(at), Some([red, green, blue])) = (halves.get(side), COLORS.get(side)) else {
            return Ok(());
        };
        let place = Transform {
            translation: entity.transform.transform_point(*at),
            scale: half * GLARE,
            ..entity.transform
        };
        let above = *at + Vec3::Y * OVER_BAR_M;
        let light = LightDesc {
            kind: LightKind::Point {
                power_lumens: POWER_LUMENS,
                range_m: REACH_M,
            },
            color: [*red, *green, *blue],
            transform: Transform::from_translation(entity.transform.transform_point(above)),
            shadows_to_m: 0.0,
            mask: None,
        };
        if let Some((_, instance)) = beacon.lit.filter(|(lit, _)| *lit == side) {
            render.set_instance_transform(instance, place)?;
        } else {
            beacon.goes_dark(render);
            let mesh = match self.box_mesh {
                Some(mesh) => mesh,
                None => {
                    let mut cube = MeshData::default();
                    push_box(&mut cube, Vec3::ZERO, Vec3::ONE, [1.0; 4]);
                    *self.box_mesh.insert(render.create_mesh(cube)?)
                }
            };
            let material = match self.materials.get(side).copied().flatten() {
                Some(material) => material,
                None => {
                    let made = render.create_material(MaterialDesc {
                        base_color: [*red, *green, *blue, 1.0],
                        unlit: true,
                        ..MaterialDesc::default()
                    })?;
                    if let Some(kept) = self.materials.get_mut(side) {
                        *kept = Some(made);
                    }
                    made
                }
            };
            let mut desc = InstanceDesc::new(mesh, material, place);
            desc.casts_shadows = false;
            beacon.lit = Some((side, render.spawn_instance(desc)?));
        }
        match beacon.light {
            Some(handle) => render.update_light(handle, light),
            None => {
                beacon.light = Some(render.spawn_light(light)?);
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_half_of_the_bar_has_its_turn_and_it_goes_dark_with_the_siren() {
        let sides: Vec<_> = (0..200)
            .map(|step| lit_at(f64::from(step) * 0.01, false))
            .collect();
        for expected in [None, Some(0), Some(1)] {
            assert!(sides.contains(&expected), "{expected:?}");
        }
        // Calm, it is never dark, and changes once in two seconds.
        let calm: Vec<_> = (0..1000)
            .map(|step| lit_at(f64::from(step) * 0.01, true))
            .collect();
        assert!(!calm.contains(&None));
        let changes = calm.windows(2).filter(|pair| pair[0] != pair[1]).count();
        assert_eq!(changes, 4);
        let mut ports = ClientPorts::null();
        let mut layer = BeaconLayer::default();
        let ambulance = |kind: StandIn| Snapshot {
            tick: 1,
            entities: vec![ReplicatedEntity {
                id: NetId(0),
                transform: Transform::IDENTITY,
                appearance: Appearance::Figure {
                    kind,
                    size: Vec3::new(2.3, 2.75, 6.2),
                    color: [1.0; 4],
                    ground_drop: 0.5,
                    dents: ow_session::Dents::NONE,
                },
                guise: None,
            }],
        };
        let mut drawn = |kind: StandIn, seconds: f64| {
            layer.update(&mut ports, &ambulance(kind), DVec3::ZERO, (seconds, false));
            let stats = ports.render.stats();
            (stats.instances, stats.lights)
        };
        assert_eq!(drawn(StandIn::AmbulanceHurrying, 0.01), (1, 1));
        assert_eq!(drawn(StandIn::AmbulanceHurrying, 0.33), (1, 1));
        assert_eq!(drawn(StandIn::AmbulanceThere, 0.33), (1, 1));
        assert_eq!(drawn(StandIn::PoliceCarHurrying, 0.33), (1, 1));
        assert_eq!(drawn(StandIn::FireEngineThere, 0.33), (1, 1));
        assert_eq!(drawn(StandIn::Ambulance, 0.34), (0, 0));
    }
}
