//! High thin cloud: streaks of ice far above the weather, that are white by day and catch
//! the red of the sun after it has set on the ground.

use super::TileInbox;
use super::clouds::{PIXELS, noise, noise_at};
use crate::ClientPorts;
use crate::errands::{self, Pictures};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, smoothstep};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort, TextureFormat, TextureHandle,
};
use ow_port_telemetry::Severity;
use ow_sky::{SkyLight, WorldTime};
use ow_weather::high_cloud;
use std::f64::consts::TAU;

/// How high they are, in metres above the ellipsoid.
const HEIGHT_M: f64 = 8_500.0;
/// The distance at which the pattern repeats, in metres.
const REPEAT_M: f64 = 34_000.0;
/// How many times as long as they are wide the streaks are.
const STREAKS: f64 = 4.0;
/// How fast they go east, in metres per second: the wind up there.
const DRIFT_M_S: f64 = 22.0;
/// The distances from the middle of the disc at which its rings lie, in metres, and how
/// much is seen of them there.
const RINGS: [(f64, f32); 7] = [
    (0.0, 1.0),
    (8_000.0, 1.0),
    (18_000.0, 1.0),
    (32_000.0, 0.9),
    (50_000.0, 0.65),
    (70_000.0, 0.3),
    (92_000.0, 0.0),
];
const CORNERS: u32 = 48;
const EARTH_M: f64 = 6_371_000.0;
/// How much of the sky behind them they hide at the most, by day and at sunset.
const SHOWS: (f64, f64) = (0.5, 0.85);
/// How much further round the Earth the sun is still seen from up there, in radians.
const SEES_FURTHER_RAD: f64 = 0.051;
/// Their colour for each height of the sun as it is seen from up there, in radians, linear as
/// on screen, from the day to the night.
const COLORS: [(f64, [f32; 3]); 7] = [
    (0.30, [0.97, 0.98, 1.0]),
    (0.14, [1.0, 0.92, 0.80]),
    (0.075, [1.0, 0.70, 0.42]),
    (0.040, [0.98, 0.42, 0.24]),
    (0.010, [0.78, 0.24, 0.22]),
    (-0.035, [0.26, 0.15, 0.22]),
    (-0.12, [0.012, 0.015, 0.028]),
];
/// How many steps the colour and how much is seen of them are drawn in.
const STEPS: f32 = 50.0;
/// Light does not shine off them.
const ROUGH: f32 = 1.0;
/// The height of the eye from which they are not drawn, in metres.
const SEEN_BELOW_M: f64 = 8_000.0;

/// The wisps over the eye.
#[derive(Debug)]
pub(super) struct Wisps {
    mesh: Option<MeshHandle>,
    pictures: Pictures,
    texture: Option<TextureHandle>,
    surface: Option<([i32; 4], MaterialHandle, InstanceHandle)>,
    frame: Option<LocalFrame>,
    failed: bool,
}

impl Default for Wisps {
    fn default() -> Self {
        Self {
            mesh: None,
            pictures: Pictures::of(errands::WISPS),
            texture: None,
            surface: None,
            frame: None,
            failed: false,
        }
    }
}

/// Their colour with the sun at a height in radians over the ground.
fn color(sun_rad: f64) -> [f32; 3] {
    let sun = sun_rad + SEES_FURTHER_RAD;
    let mut from = COLORS[0];
    for to in COLORS {
        if sun >= to.0 {
            let t = ((from.0 - sun) / (from.0 - to.0).max(1e-9)).clamp(0.0, 1.0) as f32;
            return std::array::from_fn(|at| from.1[at] + (to.1[at] - from.1[at]) * t);
        }
        from = to;
    }
    from.1
}

/// How much is seen of them at the most, 0 to 1, where there is as much as `there_is` of
/// them, the weather's clouds cover `cloud` of the sky, and the sun is so high in radians.
fn shows(there_is: f64, cloud: f64, sun_rad: f64) -> f64 {
    let sun = sun_rad + SEES_FURTHER_RAD;
    let low = smoothstep(0.35, 0.10, sun);
    let most = SHOWS.0 + (SHOWS.1 - SHOWS.0) * low;
    there_is.sqrt() * most * (1.0 - smoothstep(0.6, 0.98, cloud))
}

/// The picture of them, as dots of red, green, blue and how solid they are: its side in dots
/// and the dots.
pub(crate) fn wisps_picture() -> (u32, Vec<u8>) {
    let noise = &noise();
    let mut pixels = Vec::with_capacity(PIXELS * PIXELS * 4);
    let across = super::clouds::REPEAT_M / PIXELS as f64;
    for y in 0..PIXELS {
        for x in 0..PIXELS {
            let (east, south) = (x as f64 * across, y as f64 * across);
            // Long banks, bent by a slower pattern, combed into threads.
            let bend = f64::from(noise_at(noise, east, south)) * 1_300.0;
            let bank = noise_at(noise, east + 3_000.0, south + bend);
            let threads = noise_at(noise, east * 1.0, (south + bend) * STREAKS + 1_000.0);
            let bank = ((bank - 0.42) / 0.38).clamp(0.0, 1.0);
            let thread = ((threads - 0.25) / 0.55).clamp(0.0, 1.0);
            let solid = bank * (0.25 + 0.75 * thread) * (0.6 + 0.4 * bank);
            pixels.extend([255, 255, 255, (solid * 255.0) as u8]);
        }
    }
    (PIXELS as u32, pixels)
}

/// The disc they lie on, its middle at the origin.
fn disc() -> MeshData {
    let mut mesh = MeshData::default();
    for (radius_m, solid) in RINGS {
        for corner in 0..CORNERS {
            let (sin, cos) = (f64::from(corner) / f64::from(CORNERS) * TAU).sin_cos();
            let (x, z) = (radius_m * cos, radius_m * sin);
            let drop_m = radius_m * radius_m / (2.0 * EARTH_M);
            mesh.positions.push([x as f32, -drop_m as f32, z as f32]);
            mesh.normals.push([0.0, -1.0, 0.0]);
            mesh.uvs
                .push([(x / REPEAT_M) as f32, (z / REPEAT_M) as f32]);
            mesh.colors.push([1.0, 1.0, 1.0, solid]);
        }
    }
    for ring in 0..RINGS.len() as u32 - 1 {
        for corner in 0..CORNERS {
            let next = (corner + 1) % CORNERS;
            let (a, b) = (ring * CORNERS + corner, ring * CORNERS + next);
            let (c, d) = (a + CORNERS, b + CORNERS);
            mesh.indices.extend([a, c, d, a, d, b]);
        }
    }
    mesh
}

impl Wisps {
    /// Shows those there are at a moment over an eye at `eye`, in Earth-centred metres, where
    /// the weather's clouds cover `cloud` of the sky. `None` for a sky without weather, which
    /// has none.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        eye: DVec3,
        time: WorldTime,
        cloud: Option<f64>,
        light: &SkyLight,
    ) {
        // Nobody waits for their picture: they come when it does.
        if self.failed || !self.pictures.are_here(ports, inbox) {
            return;
        }
        if let Err(error) = self.draw(ports.render.as_mut(), eye, time, cloud, light) {
            self.failed = true;
            ports.telemetry.log(
                Severity::Error,
                "sky",
                &format!("high cloud not drawn: {error}"),
            );
        }
    }

    fn clear(&mut self, render: &mut dyn RenderPort) -> Result<(), RenderError> {
        if let Some((_, material, instance)) = self.surface.take() {
            render.despawn_instance(instance)?;
            render.destroy_material(material)?;
        }
        Ok(())
    }

    fn draw(
        &mut self,
        render: &mut dyn RenderPort,
        eye: DVec3,
        time: WorldTime,
        cloud: Option<f64>,
        light: &SkyLight,
    ) -> Result<(), RenderError> {
        let place = Geodetic::from_ecef(eye);
        let sun_rad = light.sun_elevation_rad;
        let shown = cloud
            .filter(|_| place.height_m < SEEN_BELOW_M)
            .map_or(0.0, |cloud| shows(high_cloud(time), cloud, sun_rad));
        // An eclipse takes the light from them as from the sky.
        let kept = light.day_kept() as f32;
        let tint = color(sun_rad).map(|channel| channel * kept);
        let [red, green, blue] = tint.map(|channel| (channel * STEPS).round() as i32);
        let key = [red, green, blue, (shown as f32 * STEPS).round() as i32];
        if key[3] == 0 {
            return self.clear(render);
        }
        let mesh = match self.mesh {
            Some(mesh) => mesh,
            None => *self.mesh.insert(render.create_mesh(disc())?),
        };
        let texture = match self.texture {
            Some(texture) => texture,
            None => {
                let pictures = self.pictures.take([TextureFormat::Rgba8Srgb]);
                let [picture] = pictures.ok_or_else(|| {
                    RenderError::InvalidData("the picture of them is none".to_owned())
                })?;
                *self.texture.insert(render.create_texture(picture)?)
            }
        };
        let frame = match self.frame {
            Some(frame) if frame.to_local(eye).length() < REPEAT_M => frame,
            _ => LocalFrame::at(Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0)),
        };
        self.frame = Some(frame);
        let at = frame.to_local(eye);
        let moved_m = (time.unix_seconds * DRIFT_M_S).rem_euclid(REPEAT_M);
        let over = |eye: f64, moved: f64| ((eye - moved) / REPEAT_M).round() * REPEAT_M + moved;
        // Half a repeat to a side at the most, so that the disc still covers the sky.
        let (east, south) = (over(at.x, moved_m), over(at.z, 0.0));
        let drop_m = (east * east + south * south) / (2.0 * EARTH_M);
        let transform =
            Transform::from_translation(frame.to_world(DVec3::new(east, HEIGHT_M - drop_m, south)))
                .with_rotation(frame.orientation().as_quat());
        let look = [tint[0], tint[1], tint[2], shown as f32];
        if let Some((drawn, material, instance)) = &mut self.surface {
            if *drawn != key {
                render.set_material_look(*material, look, ROUGH)?;
                *drawn = key;
            }
            return render.set_instance_transform(*instance, transform);
        }
        let material = render.create_material(MaterialDesc {
            base_color: look,
            base_color_texture: Some(texture),
            roughness: ROUGH,
            unlit: true,
            // The haze lies far below them.
            beyond_fog: true,
            double_sided: true,
            alpha_blend: true,
            ..MaterialDesc::default()
        })?;
        let instance = render.spawn_instance(InstanceDesc {
            casts_shadows: false,
            ..InstanceDesc::new(mesh, material, transform)
        })?;
        self.surface = Some((key, material, instance));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_sky::sky_light;

    #[test]
    fn they_are_white_by_day_red_after_sunset_and_dark_by_night() {
        let [red, _, blue] = color(0.9);
        assert!((red - blue).abs() < 0.1 && red > 0.9);
        let [red, _, blue] = color(-0.02);
        assert!(red > 2.0 * blue && red > 0.7);
        assert!(color(-0.5).iter().all(|channel| *channel < 0.05));
    }

    #[test]
    fn clouds_below_hide_them_and_no_weather_has_none() {
        assert!(shows(0.8, 0.1, 0.8) > 0.3);
        assert_eq!(shows(0.8, 1.0, 0.8), 0.0);
        assert_eq!(shows(0.0, 0.0, 0.0), 0.0);
        let mut ports = ClientPorts::null();
        let mut wisps = Wisps::default();
        let mut inbox = TileInbox::new();
        let eye = Geodetic::from_degrees(34.0, -118.5, 30.0).to_ecef();
        let mut seen = 0;
        for hour in 0..200 {
            let time =
                WorldTime::from_utc(2024, 9, 4, 0, 0, 0.0).plus_seconds(f64::from(hour) * 3_600.0);
            let light = sky_light(time, eye);
            wisps.update(&mut ports, &mut inbox, eye, time, Some(0.1), &light);
            seen += ports.render.stats().instances;
            wisps.update(&mut ports, &mut inbox, eye, time, None, &light);
            assert_eq!(ports.render.stats().instances, 0);
        }
        assert!((40..180).contains(&seen), "{seen} hours of 200");
        assert!(!wisps.failed);
    }

    #[test]
    fn the_pattern_and_the_disc_are_sound() {
        assert!(disc().validate().is_ok());
        let (side, pixels) = wisps_picture();
        assert_eq!((side as usize).pow(2) * 4, pixels.len());
        let solid = |pixel: &[u8]| f64::from(pixel[3]) / 255.0;
        let share = pixels.chunks(4).map(solid).sum::<f64>() / (PIXELS * PIXELS) as f64;
        assert!((0.08..0.45).contains(&share), "{share}");
    }
}
