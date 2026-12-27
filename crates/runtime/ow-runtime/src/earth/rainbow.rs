//! The rainbow: a bow round the point opposite the sun, where there are drops in the air and
//! the sun gets through to them.

use crate::ClientPorts;
use ow_geo::Geodetic;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_sky::SkyLight;
use ow_weather::Weather;
use std::f64::consts::TAU;

/// How far off it is drawn, in metres: before the hills, and behind what is near.
const AT_M: f64 = 2_500.0;
/// The bow from its inside to its outside: how far from the point opposite the sun, in
/// degrees, the colour, linear, and how much of what is behind it that covers. The inside of
/// it is a little brighter than the sky.
const BOW: [(f64, [f32; 3], f32); 9] = [
    (24.0, [1.0, 1.0, 1.0], 0.0),
    (39.6, [1.0, 1.0, 1.0], 0.07),
    (40.4, [0.35, 0.12, 0.85], 0.3),
    (40.9, [0.08, 0.25, 1.0], 0.42),
    (41.3, [0.05, 0.85, 0.35], 0.46),
    (41.7, [1.0, 0.95, 0.08], 0.5),
    (42.1, [1.0, 0.42, 0.03], 0.5),
    (42.5, [1.0, 0.08, 0.04], 0.42),
    (43.1, [0.9, 0.05, 0.05], 0.0),
];
/// The second one outside it, which is fainter and the other way round.
const SECOND: [(f64, [f32; 3], f32); 6] = [
    (49.6, [0.9, 0.05, 0.05], 0.0),
    (50.5, [1.0, 0.1, 0.04], 0.14),
    (51.5, [1.0, 0.85, 0.08], 0.16),
    (52.4, [0.05, 0.8, 0.4], 0.14),
    (53.4, [0.1, 0.25, 1.0], 0.12),
    (54.8, [0.4, 0.12, 0.85], 0.0),
];
/// Of how many parts a whole circle of it is made.
const ROUND: usize = 96;
/// It fades out from this height above the level to this far below it, as the sine of the
/// angle.
const FADES: (f64, f64) = (0.0, -0.05);
/// How much rain makes it as bright as it gets, in millimetres an hour.
const RAIN_MM_H: f64 = 0.3;
/// The share of the sky with clouds at which the sun no longer gets through to it, and at
/// which it does so freely.
const CLOUDS: (f64, f64) = (0.93, 0.6);
/// The sun has to be this high, in radians.
const SUN_RAD: (f64, f64) = (0.01, 0.06);
/// What sees to it that it is drawn after the clouds: the drops that make it are nearer than
/// they are. As a fraction of how far off it is.
const BEFORE_CLOUDS: f32 = 0.005;
/// How much its place and its brightness change before it is drawn anew.
const TURNS_RAD: f64 = 0.002;
const STEP: f32 = 0.02;

/// How bright a rainbow is, from 0 for none to 1, with the sun so high, in radians.
fn brightness(weather: &Weather, sun_rad: f64) -> f32 {
    let ramp = |value: f64, (from, to): (f64, f64)| ((value - from) / (to - from)).clamp(0.0, 1.0);
    let drops = ramp(weather.rain_mm_h, (0.0, RAIN_MM_H));
    (drops * ramp(weather.cloud_cover, CLOUDS) * ramp(sun_rad, SUN_RAD)) as f32
}

/// Both bows round `opposite`, a direction from the eye, with `up` the way up there, one
/// metre from the eye.
fn bows(opposite: DVec3, up: DVec3, brightness: f32) -> MeshData {
    let mut mesh = MeshData::default();
    let aside = opposite.cross(up).normalize_or(DVec3::X);
    let over = aside.cross(opposite).normalize_or(up);
    for bow in [&BOW[..], &SECOND[..]] {
        let first = mesh.positions.len() as u32;
        for (away_deg, [red, green, blue], shows) in bow {
            let (sin_away, cos_away) = away_deg.to_radians().sin_cos();
            for part in 0..=ROUND {
                let (sin, cos) = (part as f64 / ROUND as f64 * TAU).sin_cos();
                let way = opposite * cos_away + (over * cos + aside * sin) * sin_away;
                let high = ((way.dot(up) - FADES.1) / (FADES.0 - FADES.1)).clamp(0.0, 1.0);
                mesh.positions.push(way.as_vec3().to_array());
                let shows = shows * brightness * high as f32;
                mesh.colors.push([*red, *green, *blue, shows]);
            }
        }
        let across = ROUND as u32 + 1;
        for ring in 0..bow.len() as u32 - 1 {
            for part in 0..ROUND as u32 {
                let at = first + ring * across + part;
                mesh.indices.extend([
                    at,
                    at + 1,
                    at + across + 1,
                    at,
                    at + across + 1,
                    at + across,
                ]);
            }
        }
    }
    mesh.normals = vec![[0.0, 1.0, 0.0]; mesh.positions.len()];
    mesh
}

/// What is drawn of it.
#[derive(Debug)]
struct Drawn {
    mesh: MeshHandle,
    instance: InstanceHandle,
    opposite: DVec3,
    brightness: f32,
}

/// The rainbow, when there is one.
#[derive(Debug, Default)]
pub(super) struct Rainbow {
    drawn: Option<Drawn>,
    material: Option<MaterialHandle>,
}

impl Rainbow {
    /// How bright it is, from 0 to 1.
    pub(super) fn shows(&self) -> f32 {
        self.drawn.as_ref().map_or(0.0, |drawn| drawn.brightness)
    }

    /// Shows it as it is seen from `eye` in a weather; there is none without one.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        light: &SkyLight,
        weather: Option<&Weather>,
    ) {
        let render = ports.render.as_mut();
        let brightness =
            weather.map_or(0.0, |weather| brightness(weather, light.sun_elevation_rad));
        let opposite = light.sun_direction * -1.0;
        let stays = self.drawn.as_ref().is_some_and(|drawn| {
            brightness > 0.0
                && (drawn.brightness - brightness).abs() < STEP
                && drawn.opposite.distance(opposite) < TURNS_RAD
        });
        let at = Transform {
            scale: Vec3::splat(AT_M as f32),
            ..Transform::from_translation(eye)
        };
        if stays {
            if let Some(drawn) = &self.drawn {
                let _ = render.set_instance_transform(drawn.instance, at);
            }
            return;
        }
        if let Some(drawn) = self.drawn.take() {
            let _ = render.despawn_instance(drawn.instance);
            let _ = render.destroy_mesh(drawn.mesh);
        }
        if brightness < STEP {
            return;
        }
        let up = Geodetic::from_ecef(eye).up();
        let Some(material) = self.material(render) else {
            return;
        };
        // One that cannot be drawn is left out.
        let Ok(mesh) = render.create_mesh(bows(opposite, up, brightness)) else {
            return;
        };
        let mut desc = InstanceDesc::new(mesh, material, at);
        desc.casts_shadows = false;
        match render.spawn_instance(desc) {
            Ok(instance) => {
                self.drawn = Some(Drawn {
                    mesh,
                    instance,
                    opposite,
                    brightness,
                });
            }
            Err(_) => drop(render.destroy_mesh(mesh)),
        }
    }

    fn material(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            self.material = render
                .create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    depth_bias_fraction: BEFORE_CLOUDS,
                    ..MaterialDesc::default()
                })
                .ok();
        }
        self.material
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_one_when_the_sun_comes_out_while_it_still_rains() {
        let clearing = Weather {
            rain_mm_h: 1.0,
            cloud_cover: 0.6,
            ..Weather::fair()
        };
        assert!(brightness(&clearing, 0.3) > 0.9);
        let gloomy = Weather {
            cloud_cover: 1.0,
            rain_mm_h: 4.0,
            ..clearing
        };
        assert_eq!(brightness(&gloomy, 0.3), 0.0, "no sun");
        assert_eq!(brightness(&clearing, -0.1), 0.0, "at night");
        assert_eq!(brightness(&Weather::fair(), 0.3), 0.0, "no drops");
    }

    #[test]
    fn it_stands_away_from_the_sun_red_outside_and_not_below_the_level() {
        let (up, sun) = (DVec3::Y, DVec3::new(0.95, 0.3, 0.0).normalize_or(DVec3::X));
        let mesh = bows(sun * -1.0, up, 1.0);
        let mut most_red = (0.0_f64, 0.0_f32);
        for (at, color) in mesh.positions.iter().zip(&mesh.colors) {
            let way = Vec3::from_array(*at).as_dvec3();
            assert!((way.length() - 1.0).abs() < 1e-5);
            assert!(way.y > -0.051 || color[3] == 0.0, "drawn on the ground");
            let away_deg = way.dot(sun * -1.0).clamp(-1.0, 1.0).acos().to_degrees();
            if away_deg < 45.0 && color[0] > 0.9 && color[1] < 0.2 && color[3] > most_red.1 {
                most_red = (away_deg, color[3]);
            }
        }
        assert!((42.3..42.7).contains(&most_red.0), "{most_red:?}");
    }

    #[test]
    fn it_comes_and_goes_without_a_trace() {
        let mut ports = ClientPorts::null();
        let mut rainbow = Rainbow::default();
        let eye = Geodetic::from_degrees(34.01, -118.5, 10.0).to_ecef();
        let light = ow_sky::sky_light(ow_sky::WorldTime::from_utc(2024, 12, 20, 23, 0, 0.0), eye);
        let weather = Weather {
            rain_mm_h: 0.8,
            cloud_cover: 0.6,
            ..Weather::fair()
        };
        rainbow.update(&mut ports, eye, &light, Some(&weather));
        rainbow.update(&mut ports, eye, &light, Some(&weather));
        assert_eq!(ports.render.stats().instances, 1);
        assert!(rainbow.shows() > 0.5);
        rainbow.update(&mut ports, eye, &light, None);
        let stats = ports.render.stats();
        assert_eq!((stats.instances, stats.meshes), (0, 0));
    }
}
