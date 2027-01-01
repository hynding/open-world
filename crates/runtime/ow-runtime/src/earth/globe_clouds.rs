//! The clouds of the whole globe, as they are seen from space.
//!
//! They are a made-up day of weather in the places where the Earth has its clouds: thick over
//! the rising air by the equator, thin over the deserts on both sides of it, and wound into
//! storms in the middle latitudes. The clouds over the ground, which `clouds` draws, are those
//! of the weather there; these fade out before the eye is among them.

use crate::ClientPorts;
use crate::earth::TileInbox;
use crate::errands;
use ow_geo::Geodetic;
use ow_math::{DVec3, Quat, SeededRng, Transform, smoothstep};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort, TextureData, TextureFormat, TextureHandle,
};
use ow_port_task::TaskId;
use ow_port_telemetry::Severity;
use ow_wire::{ByteReader, ByteWriter};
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
/// In how many strips from north to south a picture is made, each by a helper of its own.
const STRIPS: usize = 8;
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
/// How urgent the strips are: after what somebody stands on, and before the rest.
const CLOUDS_PRIORITY: f32 = errands::SOUNDS_PRIORITY / 2.0;
/// How rough they are to light: all of it.
const ROUGH: f32 = 1.0;

/// Below how high an eye the clouds round it have a finer picture of their own, in metres, and
/// how far from a pole that is made, in radians: near one it would go all the way round.
const NEAR_BELOW_M: f64 = 2.5e6;
const NEAR_TO_RAD: f64 = 1.2;
/// The side of that picture in pixels.
const NEAR_PIXELS: usize = 1_024;
/// How many pieces of the globe it covers from its middle to the north and the south, and how
/// many of them at its edge it goes over into the picture of the globe in.
const NEAR_PIECES: u32 = 4;
const NEAR_FADES: u32 = 2;
/// It is made anew when the eye is so many pieces from its middle.
const NEAR_LEFT_PIECES: f64 = 1.0;
/// What is added in it: how fine that begins and in how many steps it becomes finer, down to
/// what its pixels can show; how much less each counts than the one before, how much it counts
/// in all, how far it is bent, and how much larger than itself that which bends it is.
const GRAIN_SCALE: f64 = 290.0;
const GRAIN_OCTAVES: u32 = 3;
const GRAIN_FAINTER: f64 = 0.62;
const GRAIN_COUNTS: f64 = 0.34;
const GRAIN_BENDS: f64 = 1.8;
const GRAIN_BEND_SCALE: f64 = 0.23;
/// How each step of it is turned against the one before, so that no rows of dots come of the
/// block of numbers: about an axis that is none of its own, in radians.
const GRAIN_AXIS: DVec3 = DVec3::new(0.48, 0.6, 0.64);
const GRAIN_TURNS_RAD: f64 = 1.1;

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
#[derive(Debug, Default)]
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

    /// The finest detail, from -0.5 to 0.5.
    fn grain(&self, at: DVec3) -> f64 {
        // Not wound up by the storms, which would draw it out into threads.
        let bend = |aside: f64| {
            let from = at * GRAIN_BEND_SCALE + DVec3::new(aside, aside, aside);
            self.detailed(from, 2) - 0.5
        };
        let mut at = at + DVec3::new(bend(3.0), bend(17.0), bend(29.0)) * GRAIN_BENDS;
        let (sin, cos) = GRAIN_TURNS_RAD.sin_cos();
        let (mut sum, mut weights, mut weight) = (0.0, 0.0, 1.0);
        for _ in 0..GRAIN_OCTAVES {
            at = at * cos
                + GRAIN_AXIS.cross(at) * sin
                + GRAIN_AXIS * (GRAIN_AXIS.dot(at) * (1.0 - cos));
            sum += (self.noise(at) - 0.5) * weight;
            weights += weight;
            weight *= GRAIN_FAINTER;
            at *= FINER;
        }
        sum / weights
    }

    /// How solid the cloud is in a direction from the middle of the Earth, 0 to 1, with the
    /// detail that only an eye near by sees if it `is_near`.
    fn solid(&self, up: DVec3, is_near: bool) -> f64 {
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
        let grain = if is_near {
            self.grain(up * GRAIN_SCALE)
        } else {
            0.0
        };
        let cloud = coarse + (fine - 0.5) * FINE_COUNTS + grain * GRAIN_COUNTS;
        smoothstep(from, from + EDGE, cloud)
    }

    /// One row of the picture of an area or of the whole globe, counted from the north: how solid
    /// the cloud is at each of its pixels.
    fn row(&self, area: Option<Area>, row: usize) -> impl Iterator<Item = u8> + '_ {
        let (width, rows) = size_of(area);
        let down = (row as f64 + 0.5) / rows as f64;
        let latitude_rad = area.map_or(FRAC_PI_2 - down * PI, |area| area.latitude_rad(down));
        let (up, out) = latitude_rad.sin_cos();
        (0..width).map(move |column| {
            let round = (column as f64 + 0.5) / width as f64;
            let east_rad = area.map_or(round * TAU - PI, |area| area.longitude_rad(round));
            let (sin, cos) = east_rad.sin_cos();
            let solid = self.solid(DVec3::new(out * cos, out * sin, up), area.is_some());
            (solid * 255.0).round() as u8
        })
    }
}

/// How many pixels a picture has across and down.
fn size_of(area: Option<Area>) -> (usize, usize) {
    area.map_or((WIDTH, ROWS), |_| (NEAR_PIXELS, NEAR_PIXELS))
}

/// What one strip of a picture is made by, as the bytes an errand takes.
fn strip_input(area: Option<Area>, strip: usize) -> Vec<u8> {
    let mut writer = ByteWriter::new();
    writer.u32(strip as u32);
    writer.u8(u8::from(area.is_some()));
    if let Some(area) = area {
        for number in [area.middle.0, area.middle.1, area.wide] {
            writer.u32(number);
        }
    }
    writer.into_bytes()
}

/// Makes one strip of a picture by what [`strip_input`] wrote.
pub(crate) fn cloud_strip(input: &[u8]) -> Option<Vec<u8>> {
    let mut reader = ByteReader::new(input);
    let strip = (reader.u32().ok()? as usize).min(STRIPS);
    let area = match reader.u8().ok()? {
        0 => None,
        _ => {
            let mut next = || reader.u32().ok().filter(|number| *number <= ROUND);
            let middle = (next()?, next()?);
            let wide = next()?;
            Some(Area { middle, wide })
        }
    };
    let pattern = Pattern::new();
    let in_strip = size_of(area).1 / STRIPS;
    let rows = strip * in_strip..(strip + 1) * in_strip;
    Some(rows.flat_map(|row| pattern.row(area, row)).collect())
}

/// A picture on its way.
#[derive(Debug)]
struct Making {
    area: Option<Area>,
    /// The errands it has been sent for with, from the north, and the strips that are back.
    asked: Vec<TaskId>,
    strips: Vec<Option<Vec<u8>>>,
}

impl Making {
    fn of(area: Option<Area>) -> Self {
        Self {
            area,
            asked: Vec::new(),
            strips: vec![None; STRIPS],
        }
    }

    /// Takes in what is back, and returns the picture once all of it is, as dots of red, green,
    /// blue and how solid they are. Where jobs run within the frame it makes a strip a frame.
    fn pixels(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox) -> Option<Vec<u8>> {
        if ports.task.capabilities().runs_inline {
            let strip = self.strips.iter().position(Option::is_none)?;
            let made = cloud_strip(&strip_input(self.area, strip));
            *self.strips.get_mut(strip)? = Some(made.unwrap_or_default());
        } else if self.asked.is_empty() {
            for strip in 0..STRIPS {
                let input = strip_input(self.area, strip);
                let task = ports.task.as_mut();
                let name = errands::GLOBE_CLOUDS;
                let job = errands::send(task, &ports.codec, CLOUDS_PRIORITY, name, input);
                self.asked.push(job);
            }
        } else {
            let asked = &self.asked;
            let of = |job| asked.iter().position(|one| *one == job);
            while let Some((strip, output)) = inbox.take_job(of) {
                if let Some(place) = self.strips.get_mut(strip) {
                    *place = Some(errands::answer(output));
                }
            }
        }
        if self.strips.iter().any(Option::is_none) {
            return None;
        }
        let (width, rows) = size_of(self.area);
        let mut solid: Vec<u8> = self.strips.drain(..).flatten().flatten().collect();
        // A strip that failed is clear sky.
        solid.resize(width * rows, 0);
        Some(
            solid
                .into_iter()
                .flat_map(|solid| [255, 255, 255, solid])
                .collect(),
        )
    }
}

/// The pieces of the globe that have a finer picture: those from a middle, counted from the
/// date line to the east and from the north pole, as many to each side and up and down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Area {
    middle: (u32, u32),
    /// How many pieces it reaches to the east and the west.
    wide: u32,
}

/// Where a place on the globe is among its pieces, from the date line and from the north pole.
fn pieces_at(latitude_rad: f64, longitude_rad: f64) -> (f64, f64) {
    let round = (longitude_rad + PI).rem_euclid(TAU) / TAU * f64::from(ROUND);
    (round, (FRAC_PI_2 - latitude_rad) / PI * f64::from(DOWN))
}

/// How much of a picture is seen so many pieces from its middle, where it reaches so many.
fn fades_out(away: u32, reaches: u32) -> f32 {
    (reaches.saturating_sub(away) as f32 / NEAR_FADES as f32).min(1.0)
}

impl Area {
    /// The area round a place, by its latitude and longitude in radians.
    fn round(latitude_rad: f64, longitude_rad: f64) -> Option<Self> {
        if latitude_rad.abs() > NEAR_TO_RAD {
            return None;
        }
        let (round, down) = pieces_at(latitude_rad, longitude_rad);
        let wide = f64::from(NEAR_PIECES) / latitude_rad.cos();
        Some(Self {
            middle: (round.round() as u32 % ROUND, down.round() as u32),
            wide: wide.round() as u32,
        })
    }

    /// Whether a place has come so near its edge that another is needed.
    fn is_left_at(self, latitude_rad: f64, longitude_rad: f64) -> bool {
        let (round, down) = pieces_at(latitude_rad, longitude_rad);
        let half = f64::from(ROUND) * 0.5;
        let aside = (round - f64::from(self.middle.0) + half).rem_euclid(f64::from(ROUND)) - half;
        aside.abs() * latitude_rad.cos() > NEAR_LEFT_PIECES
            || (down - f64::from(self.middle.1)).abs() > NEAR_LEFT_PIECES
    }

    fn latitude_rad(self, share: f64) -> f64 {
        let down = f64::from(self.middle.1) + f64::from(NEAR_PIECES) * (share * 2.0 - 1.0);
        FRAC_PI_2 - down / f64::from(DOWN) * PI
    }

    fn longitude_rad(self, share: f64) -> f64 {
        let round = f64::from(self.middle.0) + f64::from(self.wide) * (share * 2.0 - 1.0);
        round / f64::from(ROUND) * TAU - PI
    }

    /// How much of its picture is seen at a corner of the pieces of the globe, 0 to 1. What is
    /// left is that of the globe.
    fn seen_at(self, round: u32, down: u32) -> f32 {
        let aside = (round % ROUND).abs_diff(self.middle.0);
        let aside = aside.min(ROUND - aside);
        fades_out(aside, self.wide) * fades_out(down.abs_diff(self.middle.1), NEAR_PIECES)
    }

    /// The part of the globe its picture lies on: the same pieces, so that one goes over into
    /// the other without a gap.
    fn mesh(self) -> MeshData {
        let mut mesh = MeshData::default();
        let (across, along) = (self.wide * 2, NEAR_PIECES * 2);
        for down in 0..=along {
            let v = f64::from(down) / f64::from(along);
            for round in 0..=across {
                let u = f64::from(round) / f64::from(across);
                push_corner(
                    &mut mesh,
                    self.latitude_rad(v),
                    self.longitude_rad(u),
                    [u, v],
                );
                let seen = fades_out(round.abs_diff(self.wide), self.wide)
                    * fades_out(down.abs_diff(NEAR_PIECES), NEAR_PIECES);
                mesh.colors.push([1.0, 1.0, 1.0, seen]);
            }
        }
        push_pieces(&mut mesh, across, along);
        mesh
    }
}

/// Adds a corner of the globe the clouds lie on, with its place in their picture.
fn push_corner(mesh: &mut MeshData, latitude_rad: f64, longitude_rad: f64, [u, v]: [f64; 2]) {
    let at = Geodetic::new(latitude_rad, longitude_rad, HEIGHT_M).to_ecef();
    mesh.positions.push(at.as_vec3().to_array());
    let up = at.try_normalize().unwrap_or(DVec3::Z);
    mesh.normals.push(up.as_vec3().to_array());
    mesh.uvs.push([u as f32, v as f32]);
}

/// Adds the pieces between rows of corners, so many round and so many down.
fn push_pieces(mesh: &mut MeshData, across: u32, along: u32) {
    let row = across + 1;
    for down in 0..along {
        for round in 0..across {
            let (a, b) = (down * row + round, (down + 1) * row + round);
            mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
}

/// The globe they lie on, round the middle of the Earth, without what is seen in a finer picture.
fn globe(near: Option<Area>) -> MeshData {
    let mut mesh = MeshData::default();
    for down in 0..=DOWN {
        let v = f64::from(down) / f64::from(DOWN);
        for round in 0..=ROUND {
            let u = f64::from(round) / f64::from(ROUND);
            push_corner(&mut mesh, FRAC_PI_2 - v * PI, u * TAU - PI, [u, v]);
            let seen = near.map_or(0.0, |area| area.seen_at(round, down));
            mesh.colors.push([1.0, 1.0, 1.0, 1.0 - seen]);
        }
    }
    push_pieces(&mut mesh, ROUND, DOWN);
    mesh
}

/// The clouds as they are drawn.
#[derive(Debug)]
struct Drawn {
    texture: TextureHandle,
    material: MaterialHandle,
    mesh: MeshHandle,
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
    /// The picture is on its way.
    Making(Making),
    Made(Drawn),
    /// They could not be drawn, and are not tried again.
    Failed,
}

/// The finer picture of what is round the eye.
#[derive(Debug, Default)]
struct Near {
    /// The one on its way.
    making: Option<Making>,
    drawn: Option<(Area, Drawn)>,
}

/// The clouds of the globe.
#[derive(Debug, Default)]
pub(super) struct GlobeClouds {
    state: State,
    near: Near,
}

/// How much of them is seen by an eye so high, 0 to 1.
fn seen_from(height_m: f64) -> f64 {
    smoothstep(SEEN_FROM_M.0, SEEN_FROM_M.1, height_m)
}

fn color(step: i32) -> [f32; 4] {
    [1.0, 1.0, 1.0, (f64::from(step) / STEPS) as f32 * SOLID]
}

/// Draws a picture of so many pixels across on a part of the globe. `repeat` is whether it meets
/// itself where it has gone round.
fn draw(
    render: &mut dyn RenderPort,
    (width, pixels, repeat): (usize, Vec<u8>, bool),
    on: MeshData,
) -> Result<Drawn, RenderError> {
    let texture = render.create_texture(TextureData {
        width: width as u32,
        height: (pixels.len() / (width * 4)) as u32,
        format: TextureFormat::Rgba8Srgb,
        pixels,
        repeat,
    })?;
    let material = render.create_material(MaterialDesc {
        base_color: color(0),
        base_color_texture: Some(texture),
        roughness: ROUGH,
        alpha_blend: true,
        beyond_fog: true,
        ..MaterialDesc::default()
    })?;
    let mesh = render.create_mesh(on)?;
    let instance = render.spawn_instance(InstanceDesc {
        casts_shadows: false,
        ..InstanceDesc::new(mesh, material, Transform::default())
    })?;
    Ok(Drawn {
        texture,
        material,
        mesh,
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

impl Drawn {
    fn erase(self, render: &mut dyn RenderPort) -> Result<(), RenderError> {
        render.despawn_instance(self.instance)?;
        render.destroy_mesh(self.mesh)?;
        render.destroy_material(self.material)?;
        render.destroy_texture(self.texture)
    }

    /// Lays it on another part of the globe.
    fn lay_on(&mut self, render: &mut dyn RenderPort, on: MeshData) -> Result<(), RenderError> {
        let mesh = render.create_mesh(on)?;
        let instance = render.spawn_instance(InstanceDesc {
            casts_shadows: false,
            ..InstanceDesc::new(mesh, self.material, Transform::default())
        })?;
        render.despawn_instance(std::mem::replace(&mut self.instance, instance))?;
        // It is turned and hidden anew.
        (self.looks.1, self.is_visible) = (0.0, true);
        render.destroy_mesh(std::mem::replace(&mut self.mesh, mesh))
    }
}

impl Near {
    /// Makes the finer picture for an eye over a place of the clouds as they lie before they
    /// turn, by its latitude and longitude in radians. `globe_drawn` are the others, which then
    /// leave its area out.
    fn update(
        &mut self,
        (ports, inbox): (&mut ClientPorts, &mut TileInbox),
        globe_drawn: &mut Drawn,
        (height_m, latitude_rad, longitude_rad): (f64, f64, f64),
    ) -> Result<(), RenderError> {
        if self.making.is_none() {
            if height_m > NEAR_BELOW_M || seen_from(height_m) <= 0.0 {
                return Ok(());
            }
            let is_here = |(area, _): &(Area, Drawn)| !area.is_left_at(latitude_rad, longitude_rad);
            if self.drawn.as_ref().is_some_and(is_here) {
                return Ok(());
            }
            let area = Area::round(latitude_rad, longitude_rad);
            self.making = area.map(|area| Making::of(Some(area)));
        }
        let Some(making) = &mut self.making else {
            return Ok(());
        };
        let Some((area, pixels)) = making.area.zip(making.pixels(ports, inbox)) else {
            return Ok(());
        };
        self.making = None;
        let render = ports.render.as_mut();
        let drawn = draw(render, (NEAR_PIXELS, pixels, false), area.mesh())?;
        globe_drawn.lay_on(render, globe(Some(area)))?;
        match self.drawn.replace((area, drawn)) {
            Some((_, before)) => before.erase(render),
            None => Ok(()),
        }
    }
}

impl GlobeClouds {
    /// Shows them to an eye at a place, at a time in seconds since 1970.
    /// `is_shown` is whether there are to be any. They are made the first time an eye is in space.
    pub(super) fn update(
        &mut self,
        (ports, inbox): (&mut ClientPorts, &mut TileInbox),
        eye: Geodetic,
        unix_s: f64,
        is_shown: bool,
    ) {
        let height_m = eye.height_m;
        let seen = if is_shown { seen_from(height_m) } else { 0.0 };
        let result = match &mut self.state {
            State::Unmade if seen > 0.0 => {
                self.state = State::Making(Making::of(None));
                Ok(())
            }
            State::Unmade | State::Failed => Ok(()),
            State::Making(making) => match making.pixels(ports, inbox) {
                Some(pixels) => draw(ports.render.as_mut(), (WIDTH, pixels, true), globe(None))
                    .map(|drawn| self.state = State::Made(drawn)),
                None => Ok(()),
            },
            State::Made(drawn) => {
                let turned = (unix_s / ONCE_ROUND_S).rem_euclid(1.0) * TAU;
                let over = (height_m, eye.latitude_rad, eye.longitude_rad - turned);
                let near = self.near.update((ports, inbox), drawn, over);
                let render = ports.render.as_mut();
                near.and_then(|()| drawn.update(render, seen, turned))
                    .and_then(|()| match &mut self.near.drawn {
                        Some((_, near)) => near.update(render, seen, turned),
                        None => Ok(()),
                    })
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
                sum += pattern.solid(DVec3::new(out * cos, out * sin, up), false);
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
            let row: Vec<u8> = pattern.row(None, row).collect();
            assert_eq!(row.len(), WIDTH);
            // The step there is one like those between any other two neighbours.
            let steps = row.windows(2).map(|two| two[0].abs_diff(two[1]));
            let apart = row[0].abs_diff(row[WIDTH - 1]);
            assert!(apart <= steps.max().unwrap(), "{apart}");
        }
    }

    #[test]
    fn the_finer_picture_goes_over_into_that_of_the_globe_without_a_gap() {
        for (latitude_deg, longitude_deg) in [(34.0, -118.5), (-60.0, 179.0)] {
            let at = Geodetic::from_degrees(latitude_deg, longitude_deg, 0.0);
            let area = Area::round(at.latitude_rad, at.longitude_rad).unwrap();
            assert!(!area.is_left_at(at.latitude_rad, at.longitude_rad));
            let (near, globe) = (area.mesh(), globe(Some(area)));
            assert!(near.validate().is_ok() && globe.validate().is_ok());
            for (at, color) in near.positions.iter().zip(&near.colors) {
                let apart = |other: &[f32; 3]| {
                    let squares = at.iter().zip(other).map(|(a, b)| (a - b).powi(2));
                    squares.sum::<f32>().sqrt()
                };
                let index = (globe.positions.iter()).position(|other| apart(other) < 20.0);
                let index = index.expect("the globe has no corner there");
                assert!((globe.colors[index][3] + color[3] - 1.0).abs() < 1e-6);
            }
            assert!(near.colors.iter().any(|color| color[3] == 1.0));
            let left_out = globe.colors.iter().filter(|color| color[3] < 1.0).count();
            assert!(left_out as u32 >= (area.wide * 2 - 1) * (NEAR_PIECES * 2 - 1));
        }
        assert!(Area::round(1.4, 0.0).is_none(), "too near the pole");
    }

    #[test]
    fn they_lie_over_the_mountains_and_are_seen_only_from_space() {
        let mesh = globe(None);
        assert!(mesh.validate().is_ok());
        for [x, y, z] in &mesh.positions {
            let at = DVec3::new(f64::from(*x), f64::from(*y), f64::from(*z));
            assert!((Geodetic::from_ecef(at).height_m - HEIGHT_M).abs() < 5.0);
        }
        assert_eq!(seen_from(20_000.0), 0.0);
        assert_eq!(seen_from(9.0e6), 1.0);
    }

    #[test]
    fn they_are_made_in_strips_and_hidden_on_the_way_down() {
        let mut ports = ClientPorts::null();
        let mut inbox = TileInbox::new();
        let mut clouds = GlobeClouds::default();
        let over = |height_m: f64| Geodetic::from_degrees(34.0, -118.5, height_m);
        clouds.update((&mut ports, &mut inbox), over(5_000.0), 0.0, true);
        assert!(matches!(clouds.state, State::Unmade));
        for _ in 0..STRIPS + 2 {
            clouds.update((&mut ports, &mut inbox), over(9.0e6), 0.0, true);
        }
        let State::Made(drawn) = &clouds.state else {
            panic!("they are not made");
        };
        assert!(drawn.is_visible && drawn.looks.0 == STEPS as i32);
        assert!(clouds.near.making.is_none(), "nobody is near");
        clouds.update((&mut ports, &mut inbox), over(5_000.0), 0.0, true);
        assert!(matches!(&clouds.state, State::Made(drawn) if !drawn.is_visible));
        // From lower down what is round the eye gets a picture of its own, and another one when
        // the eye has gone on.
        let drawn = ports.render.stats();
        for (place, longitude_deg) in [(1, -118.5), (2, -100.0)] {
            let over = Geodetic::from_degrees(34.0, longitude_deg, 4.5e5);
            for _ in 0..STRIPS + 2 {
                clouds.update((&mut ports, &mut inbox), over, 0.0, true);
            }
            let (area, near) = clouds.near.drawn.as_ref().expect("no finer picture");
            assert!(near.is_visible && !area.is_left_at(over.latitude_rad, over.longitude_rad));
            let now = ports.render.stats();
            assert_eq!(now.instances, drawn.instances + 1, "place {place}");
            assert_eq!(now.meshes, drawn.meshes + 1, "place {place}");
            assert_eq!(now.textures, drawn.textures + 1, "place {place}");
        }
    }
}
