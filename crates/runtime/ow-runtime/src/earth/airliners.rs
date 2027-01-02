//! The airliners and airships over the city as they are seen: each with its lights by night, and those
//! high up with their trails.

use super::flames::across;
use crate::ClientPorts;
use crate::airliners::{
    AirRoute, AirSort, Flight, HALF_SPAN_M, TAILS, airliner_mesh, airship_mesh, earlier, flights,
};
use crate::paraglider_mesh::paraglider_mesh;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use std::collections::BTreeMap;

/// How far off they are drawn, in metres.
const SEEN_WITHIN_M: f64 = 45_000.0;
/// How far off airliners are heard and how far airships, in metres, and how fast sound comes down, in metres per
/// second.
const HEARD_WITHIN_M: f64 = 9_000.0;
const SHIP_HEARD_WITHIN_M: f64 = 1_200.0;
const SOUND_M_S: f64 = ow_sound::SPEED_OF_SOUND_M_S;
/// How far off paragliders are drawn, in metres, the most wind people go up in, in metres per
/// second, and how many looks they have.
const GLIDERS_SEEN_WITHIN_M: f64 = 6_000.0;
const GLIDERS_GUSTS_M_S: f64 = 9.0;
const GLIDERS: usize = 5;
/// They have their lights on with the sun lower than this, in radians.
const LIT_BELOW_RAD: f64 = 0.03;
/// How often the white lights flash, in seconds, for how long, and how often the red one.
const FLASHES_EVERY_S: f64 = 1.2;
const FLASHES_FOR_S: f64 = 0.09;
const BLINKS_EVERY_S: f64 = 1.5;
/// How large a light is drawn from its middle, as a share of how far off it is.
const LIGHT_SHARE: f32 = 0.0032;
/// How old a trail is where it ends, in seconds, and in how many parts it is drawn.
const TRAIL_S: f64 = 110.0;
const TRAIL_PARTS: usize = 22;
/// A trail begins this long behind, in seconds, is so wide there, in metres, and gets so much
/// wider every second.
const TRAIL_FROM_S: f64 = 0.35;
const TRAIL_M: f32 = 9.0;
const TRAIL_WIDENS_M_S: f32 = 0.75;
/// How much of the sky behind it a fresh trail hides.
const TRAIL_HIDES: f32 = 0.75;

/// The lights of one: where, in metres right, up and back, the colour, and when it is lit.
const LIGHTS: [(Vec3, [f32; 3], Lit); 6] = [
    (
        Vec3::new(-HALF_SPAN_M, 0.7, 5.0),
        [2.4, 0.08, 0.05],
        Lit::Always,
    ),
    (
        Vec3::new(HALF_SPAN_M, 0.7, 5.0),
        [0.06, 2.2, 0.4],
        Lit::Always,
    ),
    (Vec3::new(0.0, 1.4, 20.5), [1.6, 1.6, 1.5], Lit::Always),
    (
        Vec3::new(-HALF_SPAN_M, 0.7, 6.0),
        [5.0, 5.0, 5.5],
        Lit::Flashes,
    ),
    (
        Vec3::new(HALF_SPAN_M, 0.7, 6.0),
        [5.0, 5.0, 5.5],
        Lit::Flashes,
    ),
    (Vec3::new(0.0, -2.2, 0.0), [3.5, 0.08, 0.05], Lit::Blinks),
];

/// The lights of an airship, in the same way.
const SHIP_LIGHTS: [(Vec3, [f32; 3], Lit); 5] = [
    (Vec3::new(-8.5, -2.6, -2.0), [2.4, 0.08, 0.05], Lit::Always),
    (Vec3::new(8.5, -2.6, -2.0), [0.06, 2.2, 0.4], Lit::Always),
    (Vec3::new(0.0, 0.0, 35.2), [1.6, 1.6, 1.5], Lit::Always),
    (Vec3::new(0.0, 7.8, -4.0), [3.5, 0.08, 0.05], Lit::Blinks),
    (Vec3::new(0.0, -9.3, -6.0), [5.0, 5.0, 5.5], Lit::Flashes),
];

/// When a light is lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lit {
    Always,
    Flashes,
    Blinks,
}

/// What everything of them is drawn with.
#[derive(Debug, Clone, Copy)]
struct Made {
    meshes: [MeshHandle; TAILS.len()],
    ship: MeshHandle,
    gliders: [MeshHandle; GLIDERS],
    hull: MaterialHandle,
    light: MaterialHandle,
}

/// The airliners there are.
#[derive(Debug, Default)]
pub(super) struct AirlinerLayer {
    drawn: BTreeMap<u64, InstanceHandle>,
    /// The lights and the trails, in one piece made anew for each frame.
    glows: Option<(MeshHandle, InstanceHandle)>,
    made: Option<Made>,
    /// Those that are heard: their numbers, what they are, and where the sound that arrives
    /// now was made.
    heard: Vec<(u64, AirSort, DVec3)>,
}

fn is_lit(lit: Lit, id: u64, seconds: f64) -> bool {
    let since = |every_s: f64| (seconds + (id % 997) as f64 * 0.01).rem_euclid(every_s);
    match lit {
        Lit::Always => true,
        Lit::Flashes => {
            let since_s = since(FLASHES_EVERY_S);
            since_s < FLASHES_FOR_S || (2.0 * FLASHES_FOR_S..3.0 * FLASHES_FOR_S).contains(&since_s)
        }
        Lit::Blinks => since(BLINKS_EVERY_S) < 0.18,
    }
}

/// Adds a round light at a place seen from an eye.
fn push_light(mesh: &mut MeshData, at: Vec3, eye: Vec3, [red, green, blue]: [f32; 3]) {
    let (right, up) = across(at, eye);
    let size_m = at.distance(eye) * LIGHT_SHARE;
    let first = mesh.positions.len() as u32;
    mesh.positions.push(at.to_array());
    mesh.colors.push([red, green, blue, 1.0]);
    for side in 0..8_u32 {
        let (sin, cos) = (side as f32 / 8.0 * std::f32::consts::TAU).sin_cos();
        let corner = at + (right * cos + up * sin) * size_m;
        mesh.positions.push(corner.to_array());
        mesh.colors.push([red, green, blue, 0.0]);
        mesh.indices
            .extend([first, first + side + 1, first + (side + 1) % 8 + 1]);
    }
}

/// Adds the trail through places from the newest to the oldest, `light` its colour.
fn push_trail(mesh: &mut MeshData, places: &[Vec3], eye: Vec3, light: [f32; 3]) {
    let first = mesh.positions.len() as u32;
    let [red, green, blue] = light;
    for (number, at) in places.iter().enumerate() {
        let before = places.get(number.saturating_sub(1)).unwrap_or(at);
        let after = places.get(number + 1).unwrap_or(at);
        let along = (*after - *before).normalize_or(Vec3::X);
        let aside = along.cross(eye - *at).normalize_or(Vec3::Y);
        let age = number as f32 / (places.len().max(2) - 1) as f32;
        let half_m = (TRAIL_M + TRAIL_WIDENS_M_S * age * TRAIL_S as f32) * 0.5;
        let hides = TRAIL_HIDES * (1.0 - age).powf(1.3);
        for (side, hides) in [(-1.0, 0.0), (0.0, hides), (1.0, 0.0)] {
            mesh.positions
                .push((*at + aside * (half_m * side)).to_array());
            mesh.colors.push([red, green, blue, hides]);
        }
    }
    for part in 0..(places.len() as u32).saturating_sub(1) {
        for side in 0..2 {
            let at = first + part * 3 + side;
            mesh.indices
                .extend([at, at + 1, at + 4, at, at + 4, at + 3]);
        }
    }
}

impl AirlinerLayer {
    /// Those that are heard: their numbers, what they are, and where the sound that arrives now was made,
    /// which is behind where they are seen.
    pub(super) fn heard(&self) -> &[(u64, AirSort, DVec3)] {
        &self.heard
    }

    /// How many are drawn.
    pub(super) fn count(&self) -> usize {
        self.drawn.len()
    }

    /// Shows those on `routes` near `eye` as they are `seconds` into the time everybody
    /// shares, at an hour of the day in gusts of so many metres per second, with the sun `sun_rad` up, in radians, and light of a
    /// colour on what is high up.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        routes: &[AirRoute],
        eye: DVec3,
        (seconds, hour, gusts_m_s): (f64, f64, f64),
        (sun_rad, light): (f64, [f32; 3]),
    ) {
        let render = ports.render.as_mut();
        if let Some((mesh, instance)) = self.glows.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        let near: Vec<(&AirRoute, Flight)> = routes
            .iter()
            .enumerate()
            .flat_map(|(number, route)| {
                let all = flights(route, number as u64, seconds, hour).into_iter();
                all.map(move |flight| (route, flight))
            })
            .filter(|(_, flight)| {
                let away_m = flight.at.distance(eye);
                match flight.sort {
                    AirSort::Airliner | AirSort::Airship => away_m < SEEN_WITHIN_M,
                    AirSort::Paraglider => {
                        away_m < GLIDERS_SEEN_WITHIN_M && gusts_m_s < GLIDERS_GUSTS_M_S
                    }
                }
            })
            .collect();
        self.drawn.retain(|id, instance| {
            let stays = near.iter().any(|(_, flight)| flight.id == *id);
            if !stays {
                let _ = render.despawn_instance(*instance);
            }
            stays
        });
        self.heard = near
            .iter()
            .filter_map(|(route, flight)| {
                let away_m = flight.at.distance(eye);
                let from = earlier(route, flight, away_m / SOUND_M_S)?;
                let within_m = match flight.sort {
                    AirSort::Airliner => HEARD_WITHIN_M,
                    AirSort::Airship => SHIP_HEARD_WITHIN_M,
                    AirSort::Paraglider => return None,
                };
                (away_m < within_m).then_some((flight.id, flight.sort, from))
            })
            .collect();
        if near.is_empty() {
            return;
        }
        let Some(made) = self.made(render) else {
            return;
        };
        let frame = LocalFrame::at(Geodetic::from_ecef(eye));
        let mut glows = MeshData::default();
        for (route, flight) in &near {
            let up = flight.at.normalize_or(DVec3::Y);
            let rotation =
                DQuat::look_to(flight.ahead, up) * DQuat::from_rotation_z(-flight.leans_rad);
            let place = Transform::from_translation(flight.at).with_rotation(rotation.as_quat());
            match self.drawn.get(&flight.id) {
                Some(instance) => {
                    let _ = render.set_instance_transform(*instance, place);
                }
                None => {
                    let airline = (flight.id >> 8) as usize % TAILS.len();
                    let mesh = match flight.sort {
                        AirSort::Airliner => made.meshes[airline],
                        AirSort::Airship => made.ship,
                        AirSort::Paraglider => made.gliders[(flight.id >> 8) as usize % GLIDERS],
                    };
                    let mut desc = InstanceDesc::new(mesh, made.hull, place);
                    desc.casts_shadows = false;
                    // One that cannot be drawn is left out.
                    if let Ok(instance) = render.spawn_instance(desc) {
                        self.drawn.insert(flight.id, instance);
                    }
                }
            }
            if flight.leaves_trail {
                let places: Vec<Vec3> = (0..=TRAIL_PARTS)
                    .map_while(|part| {
                        // Finer where it is fresh.
                        let share = part as f64 / TRAIL_PARTS as f64;
                        let ago_s = TRAIL_FROM_S + share * share * TRAIL_S;
                        earlier(route, flight, ago_s)
                    })
                    .map(|at| frame.to_local(at).as_vec3())
                    .collect();
                push_trail(&mut glows, &places, Vec3::ZERO, light);
            }
            if sun_rad < LIT_BELOW_RAD {
                let lights: &[(Vec3, [f32; 3], Lit)] = match flight.sort {
                    AirSort::Airliner => &LIGHTS,
                    AirSort::Airship => &SHIP_LIGHTS,
                    AirSort::Paraglider => &[],
                };
                for (at, color, lit) in lights {
                    if is_lit(*lit, flight.id, seconds) {
                        let at = frame.to_local(place.transform_point(*at)).as_vec3();
                        push_light(&mut glows, at, Vec3::ZERO, *color);
                    }
                }
            }
        }
        if glows.indices.is_empty() {
            return;
        }
        glows.normals = vec![[0.0, 1.0, 0.0]; glows.positions.len()];
        let at =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        if let Ok(mesh) = render.create_mesh(glows) {
            let mut desc = InstanceDesc::new(mesh, made.light, at);
            desc.casts_shadows = false;
            match render.spawn_instance(desc) {
                Ok(instance) => self.glows = Some((mesh, instance)),
                Err(_) => drop(render.destroy_mesh(mesh)),
            }
        }
    }

    /// What they are drawn with, made when first needed.
    fn made(&mut self, render: &mut dyn RenderPort) -> Option<Made> {
        if self.made.is_none() {
            let mut meshes = [MeshHandle(0); TAILS.len()];
            for (mesh, tail) in meshes.iter_mut().zip(TAILS) {
                *mesh = render.create_mesh(airliner_mesh(tail)).ok()?;
            }
            let ship = render.create_mesh(airship_mesh()).ok()?;
            let mut gliders = [MeshHandle(0); GLIDERS];
            for (mesh, number) in gliders.iter_mut().zip(0..) {
                *mesh = render.create_mesh(paraglider_mesh(number)).ok()?;
            }
            let hull = render
                .create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    roughness: 0.4,
                    ..MaterialDesc::default()
                })
                .ok()?;
            let light = render
                .create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    ..MaterialDesc::default()
                })
                .ok()?;
            self.made = Some(Made {
                meshes,
                ship,
                gliders,
                hull,
                light,
            });
        }
        self.made
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn those_over_the_city_are_drawn_and_go_again() {
        let route = AirRoute {
            sort: AirSort::Airliner,
            points: vec![
                Geodetic::from_degrees(34.05, -118.8, 10_000.0),
                Geodetic::from_degrees(34.02, -118.2, 10_000.0),
            ],
            speed_m_s: 230.0,
            every_s: 60.0,
            share: 1.0,
            leaves_trails: true,
        };
        let mut ports = ClientPorts::null();
        let mut layer = AirlinerLayer::default();
        let eye = Geodetic::from_degrees(34.01, -118.5, 10.0).to_ecef();
        let routes = [route];
        let noon = (1.0, [1.0; 3]);
        for frame in 0..200 {
            let now = (9_000.0 + f64::from(frame), 12.0, 4.0);
            layer.update(&mut ports, &routes, eye, now, noon);
            assert!(layer.count() >= 2, "{} drawn", layer.count());
            // And one more for the trails.
            assert!(ports.render.stats().instances <= layer.count() + 1);
        }
        layer.update(&mut ports, &[], eye, (9_300.0, 12.0, 4.0), noon);
        assert_eq!(ports.render.stats().instances, 0);
    }

    #[test]
    fn its_nose_points_where_it_goes_and_its_wings_are_level() {
        let rotation = DQuat::look_to(DVec3::X, DVec3::Y);
        assert!(rotation.rotate(DVec3::Z * -1.0).distance(DVec3::X) < 1e-9);
        assert!(rotation.rotate(DVec3::Y).distance(DVec3::Y) < 1e-9);
        let flashes = (0..240)
            .filter(|step| is_lit(Lit::Flashes, 5, f64::from(*step) * 0.01))
            .count();
        assert!((20..60).contains(&flashes), "{flashes}");
    }
}
