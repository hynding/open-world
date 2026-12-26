//! The headlights and tail lights of what drives, after dark and in the rain.
//!
//! Nothing of them is sent: whatever has moved of late has its engine running and its
//! lights on. Every vehicle near enough shows its lamps with a glow round them, all in
//! one mesh; the few nearest throw real light on the road.

use super::flames::across;
use crate::ClientPorts;
use crate::bike_mesh::MOTORCYCLE_FROM_M;
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, LightDesc, LightHandle, LightKind, MaterialDesc, MaterialHandle,
    MeshData, MeshHandle, RenderPort,
};
use ow_session::{Appearance, NetId, Snapshot, StandIn};
use std::collections::BTreeMap;
use std::f32::consts::TAU;

/// Lights are on while the sun is lower than this, in radians, or it rains at least so
/// hard, in millimetres an hour.
const ON_BELOW_RAD: f64 = 0.05;
const ON_IN_RAIN_MM_H: f64 = 0.4;
/// How far from the eye lamps are seen, in metres.
const SEEN_WITHIN_M: f64 = 1_000.0;
/// How long a vehicle keeps its lights on after it last moved, in seconds, and how far
/// it has to go to count as moving, in metres: a parked one that is bumped does not.
const ON_FOR_S: f64 = 60.0;
const MOVES_M: f64 = 3.0;
/// How many vehicles throw real light on the road, and how near they have to be, in
/// metres.
const BEAMS: usize = 5;
const BEAMS_WITHIN_M: f64 = 110.0;
/// The light of both headlamps together: its power in lumens, as if it went every way,
/// how far it reaches in metres, half the angle of its cone and how far down it points,
/// both in radians.
const BEAM_LUMENS: f32 = 160_000.0;
const BEAM_REACH_M: f32 = 55.0;
const BEAM_CONE_RAD: f32 = 0.6;
const BEAM_DOWN_RAD: f64 = 0.09;
/// Colours, as linear red, green and blue.
const HEAD: [f32; 3] = [1.0, 0.93, 0.78];
const TAIL: [f32; 3] = [1.0, 0.03, 0.02];
/// How wide a lamp and the glow round it are, from their middle, in metres, for
/// headlights and tail lights.
const LAMP_M: (f32, f32) = (0.1, 0.08);
const GLOW_M: (f32, f32) = (0.7, 0.32);
/// How much of what is behind it the glow hides next to the lamp; and at a share of the
/// way to its edge, how much of that is left.
const GLOW_HIDES: f32 = 0.3;
const GLOW_FADES: (f32, f32) = (0.4, 0.12);
/// Lamps never look smaller than this, in radians, or they would flicker far away.
const LEAST_RAD: f32 = 0.001_5;
/// How far a lamp is drawn before the glass, in metres.
const BEFORE_GLASS_M: f32 = 0.08;
/// How many sides a lamp has.
const SIDES: usize = 14;

/// Where the lamps of a vehicle are, in shares of its width, height and length: how
/// far the headlamps are from the middle and how high, and the same for the tail
/// lights.
struct Lamps {
    head: (f32, f32),
    tail: (f32, f32),
}

/// The lamps of something, if it has any.
fn lamps_of(kind: StandIn, size: Vec3) -> Option<Lamps> {
    let (head, tail) = match kind {
        StandIn::Car
        | StandIn::PoliceCar
        | StandIn::PoliceCarHurrying
        | StandIn::PoliceCarThere => ((0.34, 0.36), (0.37, 0.5)),
        StandIn::Bus => ((0.38, 0.22), (0.42, 0.3)),
        StandIn::Ambulance | StandIn::AmbulanceHurrying | StandIn::AmbulanceThere => {
            ((0.35, 0.28), (0.42, 0.28))
        }
        StandIn::FireEngine | StandIn::FireEngineHurrying | StandIn::FireEngineThere => {
            ((0.38, 0.25), (0.42, 0.24))
        }
        StandIn::Bike if size.x >= MOTORCYCLE_FROM_M => ((0.0, 0.68), (0.0, 0.55)),
        _ => return None,
    };
    Some(Lamps { head, tail })
}

/// When something was last seen to have gone some way, and where it was then.
#[derive(Debug, Clone, Copy)]
struct Mover {
    at: DVec3,
    moved_s: Option<f64>,
}

/// A vehicle whose lights are on.
struct Shining {
    away_m: f64,
    at: Transform,
    size: Vec3,
    ground_drop: f32,
    lamps: Lamps,
}

/// The lights of the vehicles near the eye.
#[derive(Debug, Default)]
pub(crate) struct HeadlightLayer {
    movers: BTreeMap<NetId, Mover>,
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    beams: Vec<LightHandle>,
}

/// Adds a lamp at `at` in metres from the eye, which shines towards `ahead`.
fn push_lamp(
    mesh: &mut MeshData,
    at: Vec3,
    ahead: Vec3,
    color: [f32; 3],
    (lamp_m, glow_m): (f32, f32),
) {
    let away_m = at.length();
    let to_eye = at * (-1.0 / away_m.max(0.01));
    let facing = ahead.dot(to_eye);
    if facing <= 0.0 {
        return;
    }
    let at = at + to_eye * BEFORE_GLASS_M;
    let lamp_m = lamp_m.max(away_m * LEAST_RAD);
    let glow_m = glow_m * facing * facing + lamp_m;
    let (right, up) = across(at, Vec3::ZERO);
    let [red, green, blue] = color;
    let first = mesh.positions.len() as u32;
    mesh.positions.push(at.to_array());
    mesh.colors.push([red, green, blue, 1.0]);
    // The lamp, sharp at its edge, and the glow, which fades to nothing.
    let hides = GLOW_HIDES * facing;
    let part_m = lamp_m + (glow_m - lamp_m) * GLOW_FADES.0;
    for (radius_m, hides) in [
        (lamp_m, 1.0),
        (lamp_m, hides),
        (part_m, hides * GLOW_FADES.1),
        (glow_m, 0.0),
    ] {
        for side in 0..SIDES {
            let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
            let edge = at + (right * cos + up * sin) * radius_m;
            mesh.positions.push(edge.to_array());
            mesh.colors.push([red, green, blue, hides]);
        }
    }
    let sides = SIDES as u32;
    let ring = |number: u32, side: u32| first + 1 + number * sides + side % sides;
    for side in 0..sides {
        mesh.indices
            .extend([first, ring(0, side), ring(0, side + 1)]);
        for inner in [1, 2] {
            let (a, b) = (ring(inner, side), ring(inner, side + 1));
            let (c, d) = (ring(inner + 1, side), ring(inner + 1, side + 1));
            mesh.indices.extend([a, c, d, a, d, b]);
        }
    }
}

impl Shining {
    /// Where a lamp is, in the vehicle's own frame in metres: `side` is -1, 0 or 1 and
    /// `end` -1 for the front and 1 for the back.
    fn lamp(&self, (across, high): (f32, f32), side: f32, end: f32) -> Vec3 {
        Vec3::new(
            side * across * self.size.x,
            high * self.size.y - self.ground_drop,
            end * self.size.z * 0.5,
        )
    }

    fn push(&self, mesh: &mut MeshData, eye: DVec3) {
        for (place, end, color, lamp_m, glow_m) in [
            (self.lamps.head, -1.0, HEAD, LAMP_M.0, GLOW_M.0),
            (self.lamps.tail, 1.0, TAIL, LAMP_M.1, GLOW_M.1),
        ] {
            let ahead = self.at.rotation.rotate(Vec3::Z * end);
            let sides: &[f32] = if place.0 > 0.0 { &[-1.0, 1.0] } else { &[0.0] };
            for side in sides {
                let lamp = self.at.transform_point(self.lamp(place, *side, end));
                push_lamp(mesh, (lamp - eye).as_vec3(), ahead, color, (lamp_m, glow_m));
            }
        }
    }

    /// The light it throws ahead.
    fn beam(&self) -> LightDesc {
        let nose = self.lamp((0.0, self.lamps.head.1), 0.0, -1.0) - Vec3::Z * 0.1;
        let down = DQuat::from_rotation_x(-BEAM_DOWN_RAD).as_quat();
        LightDesc {
            kind: LightKind::Spot {
                power_lumens: BEAM_LUMENS,
                range_m: BEAM_REACH_M,
                outer_angle_rad: BEAM_CONE_RAD,
            },
            color: HEAD,
            transform: Transform {
                translation: self.at.transform_point(nose),
                rotation: self.at.rotation * down,
                scale: Vec3::ONE,
            },
            shadows_to_m: 0.0,
        }
    }
}

/// What the lights go by.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Outside {
    /// How high the sun would be for the light there is, in radians.
    pub(crate) sun_rad: f64,
    /// How hard it rains, in millimetres an hour.
    pub(crate) rain_mm_h: f64,
}

impl HeadlightLayer {
    /// Shows the lights of the vehicles in `snapshot` for an eye at `eye`, in
    /// Earth-centred metres, `seconds` after the start. `driven` is what the player
    /// sits in or on, whose lights are on at once.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        snapshot: &Snapshot,
        eye: DVec3,
        seconds: f64,
        driven: Option<NetId>,
        outside: Outside,
    ) {
        let render = ports.render.as_mut();
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        let is_on = outside.sun_rad < ON_BELOW_RAD || outside.rain_mm_h > ON_IN_RAIN_MM_H;
        let mut shining = self.running(snapshot, eye, seconds, driven);
        if !is_on {
            shining.clear();
        }
        shining.sort_by(|a, b| a.away_m.total_cmp(&b.away_m));
        let beams: Vec<LightDesc> = shining
            .iter()
            .take_while(|vehicle| vehicle.away_m < BEAMS_WITHIN_M)
            .take(BEAMS)
            .map(Shining::beam)
            .collect();
        self.throw(render, &beams);
        let mut mesh = MeshData::default();
        for vehicle in &shining {
            vehicle.push(&mut mesh, eye);
        }
        if !mesh.indices.is_empty() {
            mesh.normals = vec![[0.0, 1.0, 0.0]; mesh.positions.len()];
            self.show(render, mesh, eye);
        }
    }

    /// The vehicles near the eye whose engines run; forgets those that are gone.
    fn running(
        &mut self,
        snapshot: &Snapshot,
        eye: DVec3,
        seconds: f64,
        driven: Option<NetId>,
    ) -> Vec<Shining> {
        let mut movers = BTreeMap::new();
        let mut running = Vec::new();
        for entity in &snapshot.entities {
            let Appearance::Figure {
                kind,
                size,
                ground_drop,
                ..
            } = entity.appearance
            else {
                continue;
            };
            let at = entity.transform.translation;
            let away_m = at.distance(eye);
            let Some(lamps) = lamps_of(kind, size).filter(|_| away_m < SEEN_WITHIN_M) else {
                continue;
            };
            let mut mover = self
                .movers
                .get(&entity.id)
                .copied()
                .unwrap_or(Mover { at, moved_s: None });
            if mover.at.distance(at) > MOVES_M || driven == Some(entity.id) {
                mover = Mover {
                    at,
                    moved_s: Some(seconds),
                };
            }
            movers.insert(entity.id, mover);
            if mover.moved_s.is_some_and(|at_s| seconds - at_s < ON_FOR_S) {
                running.push(Shining {
                    away_m,
                    at: entity.transform,
                    size,
                    ground_drop,
                    lamps,
                });
            }
        }
        self.movers = movers;
        running
    }

    fn show(&mut self, render: &mut dyn RenderPort, mesh: MeshData, eye: DVec3) {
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
        let Ok(mesh) = render.create_mesh(mesh) else {
            return;
        };
        let mut instance = InstanceDesc::new(mesh, material, Transform::from_translation(eye));
        instance.casts_shadows = false;
        match render.spawn_instance(instance) {
            Ok(instance) => self.drawn = Some((mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }

    /// Has the lights of `beams` and no others.
    fn throw(&mut self, render: &mut dyn RenderPort, beams: &[LightDesc]) {
        for (index, beam) in beams.iter().enumerate() {
            match self.beams.get(index) {
                Some(light) => {
                    let _ = render.update_light(*light, *beam);
                }
                None => {
                    // A renderer without room for another goes on with those it has.
                    let Ok(light) = render.spawn_light(*beam) else {
                        return;
                    };
                    self.beams.push(light);
                }
            }
        }
        for light in self.beams.drain(beams.len().min(self.beams.len())..) {
            let _ = render.despawn_light(light);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::ReplicatedEntity;

    const NIGHT: Outside = Outside {
        sun_rad: -0.5,
        rain_mm_h: 0.0,
    };
    const DAY: Outside = Outside {
        sun_rad: 0.8,
        ..NIGHT
    };

    fn car_at(ahead_m: f64) -> Snapshot {
        Snapshot {
            tick: 1,
            entities: vec![ReplicatedEntity {
                id: NetId(4),
                transform: Transform::from_translation(DVec3::new(0.0, 0.0, -ahead_m)),
                appearance: Appearance::Figure {
                    kind: StandIn::Car,
                    size: Vec3::new(1.8, 1.45, 4.4),
                    color: [0.5; 4],
                    ground_drop: 0.5,
                },
            }],
        }
    }

    /// Whether lamps are drawn, and how many beams there are.
    fn seen(layer: &HeadlightLayer) -> (bool, usize) {
        (layer.drawn.is_some(), layer.beams.len())
    }

    #[test]
    fn whatever_drives_at_night_has_its_lights_on_until_it_has_stood_a_while() {
        let mut ports = ClientPorts::null();
        let mut layer = HeadlightLayer::default();
        let mut look = |ahead_m, seconds, driven, outside| {
            let eye = DVec3::new(3.0, 1.0, 0.0);
            layer.update(&mut ports, &car_at(ahead_m), eye, seconds, driven, outside);
            seen(&layer)
        };
        // One that has only ever stood there is parked, unless the player is in it.
        assert_eq!(look(20.0, 0.0, None, NIGHT), (false, 0));
        assert_eq!(look(21.0, 0.1, None, NIGHT), (false, 0));
        assert_eq!(look(24.0, 0.5, None, NIGHT), (true, 1));
        assert_eq!(look(21.5, 30.0, None, NIGHT), (true, 1));
        assert_eq!(look(21.5, 90.0, None, NIGHT), (false, 0));
        assert_eq!(look(21.5, 91.0, Some(NetId(4)), NIGHT), (true, 1));
        assert_eq!(look(26.0, 92.0, None, DAY), (false, 0));
        let rain = Outside {
            rain_mm_h: 3.0,
            ..DAY
        };
        assert_eq!(look(30.0, 93.0, None, rain), (true, 1));
        // Far away there are lamps and no beam.
        assert_eq!(look(400.0, 94.0, None, NIGHT), (true, 0));
    }

    #[test]
    fn headlights_are_white_from_the_front_and_tail_lights_red_from_behind() {
        let colors_from = |eye_z: f64| {
            let car = Shining {
                away_m: 30.0,
                at: Transform::IDENTITY,
                size: Vec3::new(1.8, 1.45, 4.4),
                ground_drop: 0.5,
                lamps: Lamps {
                    head: (0.34, 0.36),
                    tail: (0.37, 0.5),
                },
            };
            let mut mesh = MeshData::default();
            car.push(&mut mesh, DVec3::new(0.0, 1.0, eye_z));
            mesh.normals = vec![[0.0, 1.0, 0.0]; mesh.positions.len()];
            assert_eq!(mesh.validate(), Ok(()));
            mesh.colors
        };
        let ahead = colors_from(-30.0);
        assert!(!ahead.is_empty() && ahead.iter().all(|color| color[1] > 0.5));
        let behind = colors_from(30.0);
        assert!(!behind.is_empty() && behind.iter().all(|color| color[1] < 0.1));
    }
}
