//! The clouds of the whole globe, as they are seen from space.
//!
//! They are a made-up day of weather in the places where the Earth has its clouds: thick over
//! the rising air by the equator, thin over the deserts on both sides of it, and wound into
//! storms in the middle latitudes. The clouds over the ground, which `clouds` draws, are those
//! of the weather there; these fade out before the eye is among them.

use crate::ClientPorts;
use ow_geo::Geodetic;
use ow_math::{DVec3, Quat, SeededRng, Transform, smoothstep};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, RenderError, RenderPort,
    TextureData, TextureFormat,
};
use ow_port_telemetry::Severity;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The height of the eye in metres from which they begin to be seen, and are in full.
const SEEN_FROM_M: (f64, f64) = (90_000.0, 400_000.0);
/// How high they are drawn, in metres: over the highest mountains.
const HEIGHT_M: f64 = 12_000.0;
/// Which made-up day it is.
const DAY: u64 = 20;
/// The picture of them, in pixels: the whole globe, north at the top.
const WIDTH: usize = 1_024;
const ROWS: usize = 512;
/// How many rows of the picture are made in one frame.
const ROWS_A_FRAME: usize = 6;
/// The pieces of the globe they lie on, round it and from pole to pole.
const ROUND: u32 = 128;
const DOWN: u32 = 64;
/// How long they take to go once round the Earth with the wind, in seconds.
const ONCE_ROUND_S: f64 = 16.0 * 86_400.0;
/// They are moved when they have turned so far, in radians.
const TURNS_RAD: f64 = 0.0005;
/// The most they hide of what is under them, 0 to 1, and in how many steps they come and go.
const SOLID: f32 = 0.9;
const STEPS: f64 = 24.0;
/// How rough they are to light: all of it.
const ROUGH: f32 = 1.0;

/// The side of the block of numbers the noise is made of. A power of two.
const BLOCK: usize = 32;
/// How many storms there are, how far from the equator their middles are and how wide they
/// are, in radians, and how far they have wound the clouds up, in radians.
const STORMS: usize = 22;
const STORM_LATITUDE: (f64, f64) = (0.61, 1.08);
const STORM_WIDE: (f64, f64) = (0.10, 0.24);
const STORM_WINDS: f64 = 3.4;
/// How much larger than the globe the noise is laid on it, that which bends it, and the fine
/// one over it; how far it is bent, and how much the fine one counts.
const SCALE: f64 = 3.2;
const BEND_SCALE: f64 = 2.3;
const FINE_SCALE: f64 = 26.0;
const BENDS: f64 = 2.2;
const FINE_COUNTS: f64 = 0.22;
/// Clouds lie more along the parallels than across them: how much finer they are across.
const FLAT: f64 = 1.7;
/// How many times finer detail is added to each of the three.
const OCTAVES: (u32, u32, u32) = (7, 4, 4);
/// How much finer each addition is than the one before, and how much less it counts.
const FINER: f64 = 2.07;
const FAINTER: f64 = 0.55;
/// Where the noise becomes cloud where there is no cover, how much sooner in full cover, and
/// over how much of it the edge of a cloud goes.
const CLOUD_FROM: f64 = 0.68;
const COVER_COUNTS: f64 = 0.36;
const EDGE: f64 = 0.17;
/// The cover there is everywhere, and what is added in bands round latitudes: the latitude and
/// the half width of each band in degrees, and its share.
const COVER: f64 = 0.24;
const BANDS: [(f64, f64, f64); 5] = [
    // The rising air a little north of the equator.
    (6.0, 9.0, 0.34),
    // The storms of both middle latitudes.
    (52.0, 17.0, 0.36),
    (-52.0, 17.0, 0.42),
    // Low cloud at the poles.
    (85.0, 20.0, 0.20),
    (-85.0, 20.0, 0.20),
];
/// What a storm adds at its middle.
const STORM_COVER: f64 = 0.12;

/// A storm that winds up the clouds round it.
#[derive(Debug, Clone, Copy)]
struct Storm {
    /// The direction of its middle from that of the Earth.
    middle: DVec3,
    wide: f64,
    /// How far it has wound them, in radians, less than zero against the clock.
    winds: f64,
}

/// What the picture is made from.
#[derive(Debug)]
struct Pattern {
    block: Vec<f64>,
    storms: Vec<Storm>,
}

impl Pattern {
    fn new() -> Self {
        let mut rng = SeededRng::new(DAY);
        let block = (0..BLOCK.pow(3)).map(|_| rng.range(0.0, 1.0)).collect();
        let storms = (0..STORMS).map(|index| {
            let side = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
            let (sin, cos) = (side * rng.range(STORM_LATITUDE.0, STORM_LATITUDE.1)).sin_cos();
            let (sin_east, cos_east) = rng.range(-PI, PI).sin_cos();
            Storm {
                middle: DVec3::new(cos * cos_east, cos * sin_east, sin),
                wide: rng.range(STORM_WIDE.0, STORM_WIDE.1),
                // Round a low the wind goes against the clock in the north.
                winds: side * STORM_WINDS,
            }
        });
        Self {
            storms: storms.collect(),
            block,
        }
    }

    /// Smooth noise from 0 to 1 that repeats after `BLOCK`.
    fn noise(&self, at: DVec3) -> f64 {
        let cell = |x: f64| {
            let whole = x.floor();
            let t = x - whole;
            let whole = (whole as i64).rem_euclid(BLOCK as i64) as usize;
            (whole, (whole + 1) % BLOCK, t * t * (3.0 - 2.0 * t))
        };
        let ((x0, x1, x), (y0, y1, y), (z0, z1, z)) = (cell(at.x), cell(at.y), cell(at.z));
        let read = |x: usize, y: usize, z: usize| {
            let index = (z * BLOCK + y) * BLOCK + x;
            self.block.get(index).copied().unwrap_or(0.0)
        };
        let along = |y: usize, z: usize| {
            let (a, b) = (read(x0, y, z), read(x1, y, z));
            a + (b - a) * x
        };
        let across = |z: usize| {
            let (a, b) = (along(y0, z), along(y1, z));
            a + (b - a) * y
        };
        let (a, b) = (across(z0), across(z1));
        a + (b - a) * z
    }

    /// Noise from 0 to 1 with ever finer detail.
    fn detailed(&self, mut at: DVec3, octaves: u32) -> f64 {
        let (mut sum, mut weights, mut weight) = (0.0, 0.0, 1.0);
        for octave in 0..octaves {
            let aside = f64::from(octave) * 7.3;
            sum += self.noise(at + DVec3::new(aside, aside, aside)) * weight;
            weights += weight;
            weight *= FAINTER;
            at *= FINER;
        }
        sum / weights
    }

    /// How solid the cloud is in a direction from the middle of the Earth, 0 to 1.
    fn solid(&self, up: DVec3) -> f64 {
        let (mut at, mut in_storm) = (up, 0.0_f64);
        for storm in &self.storms {
            let near = (-(at - storm.middle).length_squared() / storm.wide.powi(2)).exp();
            in_storm = in_storm.max(near);
            // Turned about the middle of the storm, the more the nearer.
            let (sin, cos) = (storm.winds * near).sin_cos();
            at = at * cos
                + storm.middle.cross(at) * sin
                + storm.middle * (storm.middle.dot(at) * (1.0 - cos));
        }
        let flat = DVec3::new(at.x, at.y, at.z * FLAT);
        let bend = |aside: f64| {
            let from = flat * BEND_SCALE + DVec3::new(aside, aside, aside);
            self.detailed(from, OCTAVES.1) - 0.5
        };
        let bent = DVec3::new(bend(11.0), bend(23.0), bend(5.0));
        let coarse = self.detailed(flat * SCALE + bent * BENDS, OCTAVES.0);
        let fine = self.detailed(up * FINE_SCALE + bent * 6.0, OCTAVES.2);
        let latitude = up.z.clamp(-1.0, 1.0).asin().to_degrees();
        let bands: f64 = BANDS
            .iter()
            .map(|(middle, wide, share)| share * (-((latitude - middle) / wide).powi(2)).exp())
            .sum();
        let cover = COVER + bands + STORM_COVER * in_storm;
        let from = CLOUD_FROM - COVER_COUNTS * cover;
        smoothstep(from, from + EDGE, coarse + (fine - 0.5) * FINE_COUNTS)
    }

    /// One row of the picture, counted from the north.
    fn row(&self, row: usize) -> impl Iterator<Item = [u8; 4]> + '_ {
        let (up, out) = (FRAC_PI_2 - (row as f64 + 0.5) / ROWS as f64 * PI).sin_cos();
        (0..WIDTH).map(move |column| {
            let (sin, cos) = ((column as f64 + 0.5) / WIDTH as f64 * TAU - PI).sin_cos();
            let solid = self.solid(DVec3::new(out * cos, out * sin, up));
            [255, 255, 255, (solid * 255.0).round() as u8]
        })
    }
}

/// The globe they lie on, round the middle of the Earth.
fn globe() -> MeshData {
    let mut mesh = MeshData::default();
    for down in 0..=DOWN {
        let v = f64::from(down) / f64::from(DOWN);
        for round in 0..=ROUND {
            let u = f64::from(round) / f64::from(ROUND);
            let at = Geodetic::new(FRAC_PI_2 - v * PI, u * TAU - PI, HEIGHT_M).to_ecef();
            mesh.positions.push(at.as_vec3().to_array());
            let up = at.try_normalize().unwrap_or(DVec3::Z);
            mesh.normals.push(up.as_vec3().to_array());
            mesh.uvs.push([u as f32, v as f32]);
        }
    }
    let row = ROUND + 1;
    for down in 0..DOWN {
        for round in 0..ROUND {
            let (a, b) = (down * row + round, (down + 1) * row + round);
            mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    mesh
}

/// The clouds as they are drawn.
#[derive(Debug)]
struct Drawn {
    material: MaterialHandle,
    instance: InstanceHandle,
    /// The step of how solid they are and how far they have turned.
    looks: (i32, f64),
    is_visible: bool,
}

/// How far they have come.
#[derive(Debug, Default)]
enum State {
    /// Nobody has been in space yet.
    #[default]
    Unmade,
    /// So much of the picture is there.
    Making(Box<Pattern>, Vec<u8>),
    Made(Drawn),
    /// They could not be drawn, and are not tried again.
    Failed,
}

/// The clouds of the globe.
#[derive(Debug, Default)]
pub(super) struct GlobeClouds {
    state: State,
}

/// How much of them is seen by an eye so high, 0 to 1.
fn seen_from(height_m: f64) -> f64 {
    smoothstep(SEEN_FROM_M.0, SEEN_FROM_M.1, height_m)
}

fn color(step: i32) -> [f32; 4] {
    [1.0, 1.0, 1.0, (f64::from(step) / STEPS) as f32 * SOLID]
}

fn draw(render: &mut dyn RenderPort, pixels: Vec<u8>) -> Result<Drawn, RenderError> {
    let texture = render.create_texture(TextureData {
        width: WIDTH as u32,
        height: ROWS as u32,
        format: TextureFormat::Rgba8Srgb,
        pixels,
        repeat: true,
    })?;
    let material = render.create_material(MaterialDesc {
        base_color: color(0),
        base_color_texture: Some(texture),
        roughness: ROUGH,
        alpha_blend: true,
        beyond_fog: true,
        ..MaterialDesc::default()
    })?;
    let mesh = render.create_mesh(globe())?;
    let instance = render.spawn_instance(InstanceDesc {
        casts_shadows: false,
        ..InstanceDesc::new(mesh, material, Transform::default())
    })?;
    Ok(Drawn {
        material,
        instance,
        looks: (0, 0.0),
        is_visible: true,
    })
}

impl Drawn {
    fn update(
        &mut self,
        render: &mut dyn RenderPort,
        seen: f64,
        turned_rad: f64,
    ) -> Result<(), RenderError> {
        let step = (seen * STEPS).ceil() as i32;
        if self.is_visible != (step > 0) {
            self.is_visible = step > 0;
            render.set_instance_visible(self.instance, self.is_visible)?;
        }
        if !self.is_visible {
            return Ok(());
        }
        if step != self.looks.0 {
            render.set_material_look(self.material, color(step), ROUGH)?;
            self.looks.0 = step;
        }
        if (turned_rad - self.looks.1).abs() > TURNS_RAD {
            let rotation = Quat::from_rotation_z(turned_rad as f32);
            let transform = Transform {
                rotation,
                ..Transform::default()
            };
            render.set_instance_transform(self.instance, transform)?;
            self.looks.1 = turned_rad;
        }
        Ok(())
    }
}

impl GlobeClouds {
    /// Shows them to an eye so high over the sea, in metres, at a time in seconds since 1970.
    /// `is_shown` is whether there are to be any. The first time an eye is in space they are
    /// made, a little each frame.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        height_m: f64,
        unix_s: f64,
        is_shown: bool,
    ) {
        let seen = if is_shown { seen_from(height_m) } else { 0.0 };
        let render = ports.render.as_mut();
        let result = match &mut self.state {
            State::Unmade if seen > 0.0 => {
                self.state = State::Making(Box::new(Pattern::new()), Vec::new());
                Ok(())
            }
            State::Unmade | State::Failed => Ok(()),
            State::Making(_, _) if seen <= 0.0 => Ok(()),
            State::Making(pattern, pixels) => {
                let done = pixels.len() / (WIDTH * 4);
                for row in done..(done + ROWS_A_FRAME).min(ROWS) {
                    pixels.extend(pattern.row(row).flatten());
                }
                if pixels.len() < WIDTH * ROWS * 4 {
                    return;
                }
                draw(render, std::mem::take(pixels)).map(|drawn| self.state = State::Made(drawn))
            }
            State::Made(drawn) => {
                let turned = (unix_s / ONCE_ROUND_S).rem_euclid(1.0) * TAU;
                drawn.update(render, seen, turned)
            }
        };
        if let Err(error) = result {
            ports.telemetry.log(
                Severity::Warning,
                "clouds",
                &format!("the clouds of the globe cannot be drawn: {error}"),
            );
            self.state = State::Failed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mean cover of the parallels between two latitudes in degrees.
    fn cover(pattern: &Pattern, from: f64, to: f64) -> f64 {
        let (mut sum, mut count) = (0.0, 0.0);
        for step in 0..12 {
            let (up, out) = (from + (to - from) * f64::from(step) / 11.0)
                .to_radians()
                .sin_cos();
            for round in 0..90 {
                let (sin, cos) = (f64::from(round) / 90.0 * TAU).sin_cos();
                sum += pattern.solid(DVec3::new(out * cos, out * sin, up));
                count += 1.0;
            }
        }
        sum / count
    }

    #[test]
    fn deserts_are_clearer_than_the_equator_and_the_stormy_latitudes() {
        let pattern = Pattern::new();
        let desert = cover(&pattern, 18.0, 30.0);
        let stormy = cover(&pattern, -60.0, -45.0);
        assert!(desert < 0.2, "{desert}");
        assert!(cover(&pattern, 0.0, 12.0) > desert);
        assert!(stormy > desert * 2.0 && stormy < 0.9, "{stormy}");
    }

    #[test]
    fn the_picture_meets_itself_where_it_has_gone_round() {
        let pattern = Pattern::new();
        for row in [100, 256, 400] {
            let row: Vec<[u8; 4]> = pattern.row(row).collect();
            assert_eq!(row.len(), WIDTH);
            // The step there is one like those between any other two neighbours.
            let steps = row.windows(2).map(|two| two[0][3].abs_diff(two[1][3]));
            let apart = row[0][3].abs_diff(row[WIDTH - 1][3]);
            assert!(apart <= steps.max().unwrap(), "{apart}");
        }
    }

    #[test]
    fn they_lie_over_the_mountains_and_are_seen_only_from_space() {
        let mesh = globe();
        assert!(mesh.validate().is_ok());
        for [x, y, z] in &mesh.positions {
            let at = DVec3::new(f64::from(*x), f64::from(*y), f64::from(*z));
            assert!((Geodetic::from_ecef(at).height_m - HEIGHT_M).abs() < 5.0);
        }
        assert_eq!(seen_from(20_000.0), 0.0);
        assert_eq!(seen_from(9.0e6), 1.0);
    }

    #[test]
    fn they_are_made_over_some_frames_and_hidden_on_the_way_down() {
        let mut ports = ClientPorts::null();
        let mut clouds = GlobeClouds::default();
        clouds.update(&mut ports, 5_000.0, 0.0, true);
        assert!(matches!(clouds.state, State::Unmade));
        for _ in 0..ROWS.div_ceil(ROWS_A_FRAME) + 2 {
            clouds.update(&mut ports, 9.0e6, 0.0, true);
        }
        let State::Made(drawn) = &clouds.state else {
            panic!("they are not made");
        };
        assert!(drawn.is_visible && drawn.looks.0 == STEPS as i32);
        clouds.update(&mut ports, 5_000.0, 0.0, true);
        assert!(matches!(&clouds.state, State::Made(drawn) if !drawn.is_visible));
    }
}
