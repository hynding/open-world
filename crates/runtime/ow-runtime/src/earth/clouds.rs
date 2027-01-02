//! Clouds, drawn as one layer over the land.
//!
//! A pattern of puffs is made from noise, with as much of it cloud as the
//! weather says, and laid on a wide disc above the camera that follows the
//! curve of the Earth and fades out toward the horizon. The pattern
//! repeats and moves with the wind.

use super::shade::{CloudShade, Overhead, Shades};
use super::sky::{CLOUD_STOPS_SUN, deck_stops};
use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, smoothstep};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort, TextureData, TextureFormat, TextureHandle,
};
use ow_port_telemetry::Severity;
use ow_sky::SkyLight;
use ow_weather::{Horizon, Weather};
use std::f64::consts::TAU;

/// The height of the layer above the ellipsoid, in metres.
pub(super) const HEIGHT_M: f64 = 1_500.0;
/// The distance at which the pattern repeats, in metres.
pub(super) const REPEAT_M: f64 = 9_000.0;
/// The pattern's side, in pixels.
pub(super) const PIXELS: usize = 384;
/// How many puffs lie along the pattern's side at the coarsest, and how
/// many times finer detail is added to them.
const PUFFS: usize = 5;
const FINER: u32 = 5;
/// The distances from the middle of the disc at which its rings lie, in
/// metres, and how solid the layer is there.
const RINGS: [(f64, f32); 8] = [
    (0.0, 1.0),
    (3_000.0, 1.0),
    (7_000.0, 1.0),
    (12_000.0, 0.95),
    (20_000.0, 0.8),
    (32_000.0, 0.5),
    (45_000.0, 0.2),
    (60_000.0, 0.0),
];
/// How many corners each ring has.
const CORNERS: u32 = 40;
/// The radius of the Earth, near enough to bend the disc by, in metres.
const EARTH_M: f64 = 6_371_000.0;
/// How many steps of cover the pattern is made anew for.
const COVER_STEPS: f64 = 12.0;
/// How many steps of brightness the layer is given.
const TINT_STEPS: f32 = 40.0;
/// The most a cloud hides of what is behind it, 0 to 1.
const SOLID: f32 = 0.94;
/// How much of the noise's whole range the edge of a cloud takes up.
const EDGE: f32 = 0.16;
/// How much faster the wind is at the clouds than near the ground.
const WIND_ALOFT: f64 = 1.8;
/// The share of the sunlight a cloud in an almost clear sky stops.
const LONE_CLOUD_STOPS: f64 = 0.65;
/// How much brighter a cloud in sun is than the haze at the horizon.
const BRIGHTER: f32 = 1.35;
/// The colour of clouds that the sun shines on from under them, linear as on screen, how
/// much of it they take, and between which heights of the sun they do, in radians: from
/// where it begins and is whole to where it is still whole and has gone.
const UNDERLIT: [f32; 3] = [1.0, 0.47, 0.26];
const UNDERLIT_SHOWS: f64 = 0.7;
const UNDERLIT_RAD: (f64, f64, f64, f64) = (-0.055, -0.012, 0.02, 0.13);
/// The share of the sky with clouds from which less of the sun gets in under them, and at
/// which none does.
const UNDERLIT_COVER: (f64, f64) = (0.7, 0.95);
/// The height of the eye above which the layer is not drawn, in metres:
/// from there it would be a small patch on a large globe.
const SEEN_BELOW_M: f64 = 25_000.0;

/// The share of its light that a cloud loses where it rains hard, the rain at which most of
/// that is lost, in millimetres per hour, and in how many steps it is drawn.
const RAIN_CLOUD_DARKER: f64 = 0.65;
const RAIN_CLOUD_MM_H: f64 = 2.5;
const RAIN_CLOUD_STEPS: f64 = 20.0;
/// From how far off, in metres, clouds that rain are left to the dark bank that is drawn with
/// their rain, for haze would make them as pale as the others there; and what share of being the
/// darkest is enough for all of a cloud to be left out.
const BANK_FROM_M: (f64, f64) = (3_000.0, 9_000.0);
const RAINS_FULLY: f64 = 0.5;

/// The clouds over the camera.
#[derive(Debug, Default)]
pub struct CloudLayer {
    mesh: Option<MeshHandle>,
    /// How that is shaded; empty for all alike.
    shaded: Vec<u8>,
    /// The noise the patterns are cut from, once made.
    noise: Vec<f32>,
    /// The step of cover drawn, and its pattern.
    pattern: Option<(i32, TextureHandle)>,
    /// The step of cover and the tint drawn, with the surface.
    surface: Option<((i32, [i32; 3]), MaterialHandle, InstanceHandle)>,
    frame: Option<LocalFrame>,
    /// How far the pattern has moved, in metres east and south, kept
    /// within one repeat.
    moved_m: (f64, f64),
    shades: Shades,
    /// The level of the noise above which there is cloud, for the step of
    /// cover drawn.
    level: f32,
    failed: bool,
}

/// Smooth noise that repeats, from 0 to 1, with a value for each pixel.
pub(super) fn noise() -> Vec<f32> {
    let mut sum = vec![0.0_f32; PIXELS * PIXELS];
    let mut weight = 1.0;
    for finer in 0..FINER {
        let cells = PUFFS << finer;
        let mut rng = SeededRng::new(0x636c_6f75 + u64::from(finer));
        let corner: Vec<f32> = (0..cells * cells).map(|_| rng.next_f64() as f32).collect();
        let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
        for y in 0..PIXELS {
            let v = y as f32 / PIXELS as f32 * cells as f32;
            let (row, t) = (v as usize, smooth(v.fract()));
            for x in 0..PIXELS {
                let u = x as f32 / PIXELS as f32 * cells as f32;
                let (column, s) = (u as usize, smooth(u.fract()));
                let at = |dx: usize, dy: usize| {
                    corner[(row + dy) % cells * cells + (column + dx) % cells]
                };
                let near = at(0, 0) + (at(1, 0) - at(0, 0)) * s;
                let far = at(0, 1) + (at(1, 1) - at(0, 1)) * s;
                sum[y * PIXELS + x] += (near + (far - near) * t) * weight;
            }
        }
        weight *= 0.5;
    }
    let (least, most) = sum
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let range = (most - least).max(1e-6);
    sum.iter().map(|v| (v - least) / range).collect()
}

/// The level that so much of the noise is above, for a share of 0 to 1.
fn level_of(noise: &[f32], cover: f64) -> f32 {
    let mut sorted = noise.to_vec();
    sorted.sort_by(f32::total_cmp);
    let clear = ((1.0 - cover.clamp(0.0, 1.0)) * (sorted.len() - 1) as f64) as usize;
    if cover >= 0.99 {
        -EDGE * 2.0
    } else {
        sorted.get(clear).copied().unwrap_or(1.0)
    }
}

/// How solid the cloud is where the noise has this value, 0 to 1.
fn solid_at(value: f32, level: f32) -> f32 {
    let t = ((value - level + EDGE * 0.5) / EDGE).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The noise at a point of the pattern, in metres east and south.
pub(super) fn noise_at(noise: &[f32], east_m: f64, south_m: f64) -> f32 {
    let side = PIXELS as f64;
    let pixel = |m: f64| (m / REPEAT_M).rem_euclid(1.0) * side - 0.5;
    let (x, y) = (pixel(east_m), pixel(south_m));
    let at = |dx: f64, dy: f64| {
        let column = (x + dx).floor().rem_euclid(side) as usize;
        let row = (y + dy).floor().rem_euclid(side) as usize;
        noise.get(row * PIXELS + column).copied().unwrap_or(0.0)
    };
    let (s, t) = ((x - x.floor()) as f32, (y - y.floor()) as f32);
    let near = at(0.0, 0.0) + (at(1.0, 0.0) - at(0.0, 0.0)) * s;
    let far = at(0.0, 1.0) + (at(1.0, 1.0) - at(0.0, 1.0)) * s;
    near + (far - near) * t
}

/// The pattern whose clouds are where the noise is above `level`.
fn pattern(noise: &[f32], level: f32) -> TextureData {
    let mut pixels = Vec::with_capacity(noise.len() * 4);
    for value in noise {
        let solid = solid_at(*value, level) * SOLID;
        // The thick of a cloud lets less light through.
        let thick = ((value - level) / (1.0 - level).max(0.2)).clamp(0.0, 1.0);
        let shade = ((1.0 - 0.28 * thick) * 255.0) as u8;
        pixels.extend([shade, shade, shade, (solid * 255.0) as u8]);
    }
    TextureData {
        width: PIXELS as u32,
        height: PIXELS as u32,
        format: TextureFormat::Rgba8Srgb,
        pixels,
        repeat: true,
    }
}

/// How bright each corner of the disc is, in steps, for an eye so far east and south of its
/// middle, in metres: clouds that rain are the darker ones. Empty where all are alike.
fn shaded(horizon: &Horizon, (east_m, south_m): (f64, f64)) -> Vec<u8> {
    if horizon.is_dry() {
        return Vec::new();
    }
    let bright = |east_m: f64, north_m: f64| {
        let rain = horizon.rain_mm_h(east_m, north_m);
        1.0 - RAIN_CLOUD_DARKER * (1.0 - (-rain / RAIN_CLOUD_MM_H).exp())
    };
    // The light has what the rain here does in it already.
    let here = bright(0.0, 0.0);
    corners()
        .map(|(x, z, _)| {
            let there = (bright(x - east_m, south_m - z) / here).min(1.0);
            (there * RAIN_CLOUD_STEPS).round() as u8
        })
        .collect()
}

/// The corners of the disc, ring by ring: how far each is east and south of its middle, in
/// metres, and how solid the layer is there.
fn corners() -> impl Iterator<Item = (f64, f64, f32)> {
    RINGS.into_iter().flat_map(|(radius_m, solid)| {
        (0..CORNERS).map(move |corner| {
            let angle = f64::from(corner) / f64::from(CORNERS) * TAU;
            (radius_m * angle.cos(), radius_m * angle.sin(), solid)
        })
    })
}

/// The disc the pattern lies on, its middle at the origin, shaded as [`shaded`] says.
fn disc(shaded: &[u8]) -> MeshData {
    let mut mesh = MeshData::default();
    for (index, (x, z, solid)) in corners().enumerate() {
        let drop_m = (x * x + z * z) / (2.0 * EARTH_M);
        mesh.positions.push([x as f32, -drop_m as f32, z as f32]);
        mesh.normals.push([0.0, -1.0, 0.0]);
        mesh.uvs
            .push([(x / REPEAT_M) as f32, (z / REPEAT_M) as f32]);
        let bright = shaded
            .get(index)
            .map_or(1.0, |step| (f64::from(*step) / RAIN_CLOUD_STEPS) as f32);
        let rains = (1.0 - bright) / (RAIN_CLOUD_DARKER * RAINS_FULLY) as f32;
        let far = smoothstep(BANK_FROM_M.0, BANK_FROM_M.1, ow_math::hypot(x, z)) as f32;
        let solid = solid * (1.0 - rains.clamp(0.0, 1.0) * far);
        mesh.colors.push([bright, bright, bright, solid]);
    }
    for ring in 0..RINGS.len() as u32 - 1 {
        for corner in 0..CORNERS {
            let next = (corner + 1) % CORNERS;
            let (a, b) = (ring * CORNERS + corner, ring * CORNERS + next);
            let (c, d) = (a + CORNERS, b + CORNERS);
            // Seen from below.
            mesh.indices.extend([a, c, d, a, d, b]);
        }
    }
    mesh
}

/// The colour of cloud in this light, linear, as on screen: grey under a
/// full cover, near white in sun, and taking on the sun's colour when it
/// is low.
fn tint(light: &SkyLight, cover: f64) -> [f32; 3] {
    let haze = light.haze_color;
    let level = haze[0].max(haze[1]).max(haze[2]) * BRIGHTER;
    // A sun near the horizon shines on them from below, for a while after it has set.
    let sun = light.sun_elevation_rad;
    let low = smoothstep(UNDERLIT_RAD.0, UNDERLIT_RAD.1, sun)
        * smoothstep(UNDERLIT_RAD.3, UNDERLIT_RAD.2, sun);
    let gaps = smoothstep(UNDERLIT_COVER.1, UNDERLIT_COVER.0, cover);
    let kept = (light.day_kept() * low * gaps * UNDERLIT_SHOWS) as f32;
    std::array::from_fn(|channel| {
        let sunlit = level * (0.6 + 0.4 * light.sun_color[channel]);
        let by_day = (sunlit * 0.75 + haze[channel] * 0.25).clamp(0.0, 1.0);
        by_day + (UNDERLIT[channel] - by_day) * kept
    })
}

impl CloudLayer {
    /// A clear sky.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows the clouds of a weather over an eye at `eye`, in Earth-centred
    /// metres, `elapsed_seconds` after the last time and in the light
    /// `light`. No weather is a clear sky.
    pub fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        elapsed_seconds: f64,
        weather: Option<&Weather>,
        light: &SkyLight,
    ) {
        if self.failed {
            return;
        }
        if let Err(error) = self.draw(ports.render.as_mut(), eye, elapsed_seconds, weather, light) {
            self.failed = true;
            ports.telemetry.log(
                Severity::Error,
                "sky",
                &format!("clouds not drawn: {error}"),
            );
        }
    }

    /// What the clouds drawn last do to a light in the direction `toward` for an
    /// eye at `eye`, in Earth-centred metres, `elapsed_seconds` after the last
    /// time. `None` where they do nothing of their own.
    pub fn shade(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        toward: DVec3,
        elapsed_seconds: f64,
    ) -> Option<CloudShade> {
        if self.failed {
            return None;
        }
        let (noise, level) = (&self.noise, self.level);
        let cover = self.surface.as_ref().map_or(0.0, |((step, _), ..)| {
            (f64::from(*step) / COVER_STEPS).clamp(0.0, 1.0)
        });
        // Single clouds are thinner than a sky full of them.
        let most =
            LONE_CLOUD_STOPS + (CLOUD_STOPS_SUN - LONE_CLOUD_STOPS) * cover + deck_stops(cover);
        let stops = |east_m: f64, south_m: f64| {
            most * f64::from(solid_at(noise_at(noise, east_m, south_m), level))
        };
        let drawn = self
            .surface
            .as_ref()
            .zip(self.frame)
            .map(|(((step, _), ..), frame)| Overhead {
                stops: &stops,
                average: 1.0 - most * cover,
                key: *step,
                frame,
                moved_m: self.moved_m,
                repeat_m: REPEAT_M,
                height_m: HEIGHT_M,
            });
        let render = ports.render.as_mut();
        match self
            .shades
            .update(render, drawn.as_ref(), eye, toward, elapsed_seconds)
        {
            Ok(shade) => shade,
            Err(error) => {
                self.failed = true;
                ports.telemetry.log(
                    Severity::Error,
                    "sky",
                    &format!("shadows of clouds not drawn: {error}"),
                );
                None
            }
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
        elapsed_seconds: f64,
        weather: Option<&Weather>,
        light: &SkyLight,
    ) -> Result<(), RenderError> {
        let place = Geodetic::from_ecef(eye);
        let seen = weather.filter(|_| place.height_m < SEEN_BELOW_M);
        let step = seen.map_or(0, |weather| {
            (weather.cloud_cover.clamp(0.0, 1.0) * COVER_STEPS).round() as i32
        });
        let Some(weather) = seen.filter(|_| step > 0) else {
            return self.clear(render);
        };
        let texture = match self.pattern {
            Some((drawn, texture)) if drawn == step => texture,
            old => {
                if self.noise.is_empty() {
                    self.noise = noise();
                }
                self.clear(render)?;
                if let Some((_, texture)) = old {
                    render.destroy_texture(texture)?;
                }
                let cover = f64::from(step) / COVER_STEPS;
                self.level = level_of(&self.noise, cover);
                let texture = render.create_texture(pattern(&self.noise, self.level))?;
                self.pattern = Some((step, texture));
                texture
            }
        };

        let frame = match self.frame {
            Some(frame) if frame.to_local(eye).length() < REPEAT_M * 4.0 => frame,
            _ => LocalFrame::at(Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0)),
        };
        self.frame = Some(frame);
        let seconds = elapsed_seconds.clamp(0.0, 1.0) * WIND_ALOFT;
        self.moved_m = (
            (self.moved_m.0 + weather.wind_east_m_s * seconds).rem_euclid(REPEAT_M),
            (self.moved_m.1 - weather.wind_north_m_s * seconds).rem_euclid(REPEAT_M),
        );
        // The disc stands whole repeats from where it is measured from, so
        // that the pattern stays put while the disc keeps over the camera.
        let at = frame.to_local(eye);
        let over = |eye: f64, moved: f64| ((eye - moved) / REPEAT_M).round() * REPEAT_M + moved;
        let (east, south) = (over(at.x, self.moved_m.0), over(at.z, self.moved_m.1));
        let shaded = shaded(&weather.horizon, (at.x - east, at.z - south));
        let mesh = match self.mesh {
            Some(mesh) if shaded == self.shaded => mesh,
            old => {
                self.clear(render)?;
                if let Some(old) = old {
                    render.destroy_mesh(old)?;
                }
                let mesh = render.create_mesh(disc(&shaded))?;
                self.shaded = shaded;
                *self.mesh.insert(mesh)
            }
        };
        let drop_m = (east * east + south * south) / (2.0 * EARTH_M);
        let transform =
            Transform::from_translation(frame.to_world(DVec3::new(east, HEIGHT_M - drop_m, south)))
                .with_rotation(frame.orientation().as_quat());

        let color = tint(light, weather.cloud_cover);
        let key = (
            step,
            color.map(|channel| (channel * TINT_STEPS).round() as i32),
        );
        match &self.surface {
            Some((drawn, _, instance)) if *drawn == key => {
                render.set_instance_transform(*instance, transform)?;
            }
            _ => {
                self.clear(render)?;
                let material = render.create_material(MaterialDesc {
                    base_color: [color[0], color[1], color[2], 1.0],
                    base_color_texture: Some(texture),
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    ..MaterialDesc::default()
                })?;
                let instance = render.spawn_instance(InstanceDesc {
                    casts_shadows: false,
                    ..InstanceDesc::new(mesh, material, transform)
                })?;
                self.surface = Some((key, material, instance));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_sky::{WorldTime, sky_light};

    #[test]
    fn as_much_of_the_pattern_is_cloud_as_the_weather_says() {
        let noise = noise();
        for cover in [0.1, 0.5, 0.9] {
            let pattern = pattern(&noise, level_of(&noise, cover));
            assert!(pattern.validate().is_ok());
            let solid = pattern
                .pixels
                .chunks(4)
                .filter(|pixel| f32::from(pixel[3]) > SOLID * 127.5)
                .count();
            let share = solid as f64 / noise.len() as f64;
            assert!((share - cover).abs() < 0.03, "{share} for {cover}");
        }
        let full = pattern(&noise, level_of(&noise, 1.0));
        assert!(full.pixels.chunks(4).all(|pixel| pixel[3] > 230));
    }

    #[test]
    fn the_pattern_repeats_without_a_seam() {
        let noise = noise();
        let row = PIXELS / 3;
        let across = (noise[row * PIXELS] - noise[row * PIXELS + PIXELS - 1]).abs();
        assert!(across < 0.08, "{across}");
    }

    #[test]
    fn the_layer_comes_and_goes_with_the_weather_and_leaves_nothing_behind() {
        let mut ports = ClientPorts::null();
        let mut clouds = CloudLayer::new();
        let eye = Geodetic::from_degrees(34.0, -118.5, 30.0).to_ecef();
        let light = sky_light(WorldTime::from_utc(2024, 9, 4, 20, 0, 0.0), eye);
        for cover in [0.0, 0.3, 0.7, 1.0, 0.3] {
            let weather = Weather {
                cloud_cover: cover,
                ..Weather::fair()
            };
            clouds.update(&mut ports, eye, 0.1, Some(&weather), &light);
            assert_eq!(ports.render.stats().instances, u32::from(cover > 0.0) as _);
        }
        clouds.update(&mut ports, eye, 0.1, None, &light);
        assert_eq!(ports.render.stats().instances, 0);
        assert!(!clouds.failed);
    }

    #[test]
    fn a_sun_that_has_just_set_reddens_loose_cloud_and_not_a_full_cover() {
        let eye = Geodetic::from_degrees(34.0, -118.5, 30.0).to_ecef();
        let at = |minute: u32| sky_light(WorldTime::from_utc(2024, 9, 13, 2, minute, 0.0), eye);
        let red = |color: [f32; 3]| color[0] - color[2];
        let after = at(6);
        assert!(after.sun_elevation_rad < 0.0);
        assert!(red(tint(&after, 0.3)) > red(tint(&after, 1.0)) + 0.2);
        let noon = sky_light(WorldTime::from_utc(2024, 9, 4, 20, 0, 0.0), eye);
        assert_eq!(tint(&noon, 0.3), tint(&noon, 1.0));
    }

    #[test]
    fn the_disc_is_a_sound_mesh() {
        assert!(disc(&[]).validate().is_ok());
    }

    #[test]
    fn clouds_that_rain_are_darker_and_the_others_stay_as_they_are() {
        // Rain from 10 km on to the west.
        let horizon = Horizon::along(TAU * 0.75, |toward_m| {
            (if toward_m > 9_000.0 { 8.0 } else { 0.0 }, 0.0)
        });
        assert!(shaded(&Horizon::NONE, (0.0, 0.0)).is_empty());
        let shades = shaded(&horizon, (0.0, 0.0));
        let disc = disc(&shades);
        assert!(disc.validate().is_ok());
        for (position, color) in disc.positions.iter().zip(&disc.colors) {
            if position[0] < -15_000.0 {
                assert!(color[0] < 0.6, "{position:?} {color:?}");
            } else if position[0] > -5_000.0 {
                assert_eq!(color[0], 1.0);
            }
        }
    }
}
