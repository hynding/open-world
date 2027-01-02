//! Heaped clouds in the distance: white heads over the hills of a warm afternoon, and the
//! towers of a thunderstorm with their flat tops, lit from within when lightning strikes.
//!
//! Which there are, `ow_weather` says. Each is a picture on a flat piece that faces the eye,
//! as far off as the cloud is, so that hills stand before it. The picture is worked out from
//! balls heaped on balls with the sun where it is, a little of one cloud a frame, and again
//! only when the cloud has grown or the sun or the eye has moved on.

use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3, smoothstep};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort, TextureData, TextureFormat, TextureHandle,
};
use ow_port_telemetry::Severity;
use ow_sky::SkyLight;
use ow_weather::{Coast, Tower, Weather, towers_near};

/// The farthest and the nearest that one is drawn, in metres, and the most at one time.
const WITHIN_M: f64 = 48_000.0;
const NEAREST_M: f64 = 6_000.0;
const MOST: usize = 14;
/// The height of the eye above which they are not drawn, in metres: from among them they
/// would be seen to be flat.
const SEEN_BELOW_M: f64 = 1_100.0;
/// The share of the sky under cloud from which the layer overhead begins to hide them, and
/// from which it does.
const HIDDEN_COVER: (f64, f64) = (0.86, 0.97);
/// How many pixels a picture has to each side.
const SIDE: usize = 176;
/// How wide the picture is, in heights of the cloud, and how much of the picture's height
/// the cloud takes up at most.
const PICTURE_WIDE: f32 = 2.0;
const FILLS: f32 = 0.93;
/// How often it is looked which there are, in seconds.
const LOOKS_EVERY_S: f64 = 2.0;
/// A picture is made anew when the cloud has grown by this share, when the sun or the eye
/// has gone round it so far, in radians, or when its light has changed by so much.
const GROWS_SHARE: f64 = 0.06;
const TURNS_RAD: f32 = 0.12;
const LIGHT_STEPS: f32 = 14.0;
/// How many steps of brightness a cloud is given.
const LEVEL_STEPS: f32 = 64.0;
/// How many balls a cloud is heaped from at first, and how many smaller ones each has on it,
/// for two sizes of those.
const COLUMNS: usize = 6;
const FIRST: usize = 5;
const SMALLER: [usize; 2] = [8, 6];
/// How many balls are put into a picture in a frame: a cloud has some 1,700. Then so many rows of
/// it are coloured in a frame.
const BALLS_A_FRAME: usize = 150;
const ROWS_A_FRAME: usize = 16;
/// How much smaller those are.
const SMALLER_SHARE: (f64, f64) = (0.3, 0.58);
/// How much brighter a cloud in sun is than the haze at the horizon.
const BRIGHTER: f32 = 1.8;
/// How much light its shaded side has, against the brightest there is.
const SHADED: f32 = 0.56;
/// How high the sun is, in radians, when it lights them red, and when they are white.
const RED_RAD: (f64, f64) = (0.0, 0.3);
const RED: [f32; 3] = [1.0, 0.5, 0.27];
/// The sun lights their heads for a while after it has set: until it is so low, in radians.
const LIT_RAD: (f64, f64) = (-0.07, 0.01);
/// How much of a cloud the haze before it hides: at the distance one sees, this is the
/// exponent.
const HAZE: f64 = 0.22;
/// How much nearer than it is one counts as when it is put in order with the layer of cloud
/// overhead, as a share: that reaches to the horizon, behind it.
const NEARER: f32 = 0.002;
/// How bright a cloud gets when lightning strikes in it, and its colour then.
const FLASH: [f32; 3] = [0.86, 0.9, 1.0];
/// Mixed into a cloud's own number.
const SALT: u64 = 0x6865_6170;

/// One ball of a cloud, in heights of the cloud, its foot in the middle of the underside:
/// to the right, up, and toward the eye.
#[derive(Debug, Clone, Copy)]
struct Ball {
    at: Vec3,
    radius: f32,
}

/// What a picture was made for.
#[derive(Debug, Clone, Copy, PartialEq)]
struct MadeFor {
    tall_m: f64,
    anvil: f64,
    /// The direction to the sun, as the picture has right, up and toward the eye.
    sun: Vec3,
    /// The lit and the shaded colour in steps.
    colors: [i32; 6],
}

/// One that is drawn.
#[derive(Debug)]
struct Drawn {
    tower: Tower,
    made: MadeFor,
    texture: TextureHandle,
    material: (MaterialHandle, [i32; 4]),
    instance: InstanceHandle,
}

/// The heaped clouds round the eye.
#[derive(Debug)]
pub(super) struct Towers {
    /// Where the land below ends.
    coast: Coast,
    looked_s: Option<f64>,
    wanted: Vec<Tower>,
    drawn: Vec<Drawn>,
    /// The picture that is being made.
    painting: Option<Painting>,
    mesh: Option<MeshHandle>,
    failed: bool,
}

/// The flat piece a picture is on: one high, its foot at the origin, facing along Z.
fn piece() -> MeshData {
    let half = PICTURE_WIDE * 0.5;
    let corner = |x: f32, y: f32| ([x * half, y, 0.0], [x * 0.5 + 0.5, 1.0 - y]);
    let corners = [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| corner(x, y));
    MeshData {
        positions: corners.map(|corner| corner.0).to_vec(),
        normals: vec![[0.0, 0.0, 1.0]; 4],
        uvs: corners.map(|corner| corner.1).to_vec(),
        indices: vec![0, 1, 2, 0, 2, 3],
        ..MeshData::default()
    }
}

/// The balls a cloud is heaped from.
fn balls(tower: &Tower) -> Vec<Ball> {
    let mut rng = SeededRng::new(tower.seed ^ SALT);
    let mut range = |least: f64, most: f64| rng.range(least, most) as f32;
    let wide = ((tower.half_m / tower.tall_m.max(1.0)) as f32).min(0.8);
    let mut all = Vec::new();
    for column in 0..COLUMNS {
        // The tallest stands near the middle.
        let way = if column % 2 == 0 { 1.0 } else { -1.0 };
        let out = (column as f32 + range(-0.3, 0.3)) / COLUMNS as f32;
        let aside = way * out * wide * 0.8;
        let toward = range(-0.35, 0.35) * wide;
        let tall = (1.0 - 0.75 * out * out) * if column == 0 { 1.0 } else { range(0.72, 1.0) };
        let foot = wide * range(0.34, 0.46);
        for number in 0..FIRST {
            let up = (number as f32 + 0.5) / FIRST as f32;
            // Each column widens again into a head.
            let waist = 1.0 - 0.42 * (up * std::f32::consts::PI * 0.9).sin();
            let radius = (foot * waist).min(tall * 0.4);
            let sway = radius * 0.5;
            let at = Vec3::new(
                aside + range(-1.0, 1.0) * sway,
                (up * (tall - radius * 0.6)).max(radius * 0.3),
                toward + range(-1.0, 1.0) * sway,
            );
            all.push(Ball { at, radius });
        }
    }
    let mut from = 0;
    for smaller in SMALLER {
        let parents = from..all.len();
        from = all.len();
        for parent in parents {
            let Some(parent) = all.get(parent).copied() else {
                continue;
            };
            for _ in 0..smaller {
                // On the side toward the eye, and more on its top than under it.
                let up = range(-0.45, 1.0);
                let round = range(-2.0, 2.0);
                let level = (1.0 - up * up).max(0.0).sqrt();
                let way = Vec3::new(level * round.sin(), up, level * round.cos());
                let radius = parent.radius * range(SMALLER_SHARE.0, SMALLER_SHARE.1);
                all.push(Ball {
                    at: parent.at + way * (parent.radius - radius * 0.35),
                    radius,
                });
            }
        }
    }
    let top = all
        .iter()
        .map(|ball| ball.at.y + ball.radius)
        .fold(0.1, f32::max);
    for ball in &mut all {
        ball.at *= 1.0 / top;
        ball.radius /= top;
    }
    all
}

/// Smooth noise over a plane, 0 to 1, from a table of numbers.
#[derive(Debug)]
struct Noise(Vec<f32>);

impl Noise {
    const SIDE: usize = 64;

    fn of(seed: u64) -> Self {
        let mut rng = SeededRng::new(seed);
        let all = Self::SIDE * Self::SIDE;
        Self((0..all).map(|_| rng.next_f64() as f32).collect())
    }

    fn at(&self, x: f32, y: f32) -> f32 {
        let (left, top) = (x.floor(), y.floor());
        let eased = |t: f32| t * t * (3.0 - 2.0 * t);
        let (s, t) = (eased(x - left), eased(y - top));
        let corner = |right: i32, down: i32| {
            let side = Self::SIDE as i32;
            let (column, row) = (left as i32 + right, top as i32 + down);
            let index = row.rem_euclid(side) * side + column.rem_euclid(side);
            self.0.get(index as usize).copied().unwrap_or(0.5)
        };
        let near = corner(0, 0) + (corner(1, 0) - corner(0, 0)) * s;
        let far = corner(0, 1) + (corner(1, 1) - corner(0, 1)) * s;
        near + (far - near) * t
    }

    /// The same with finer noise on it, -1 to 1.
    fn rough(&self, x: f32, y: f32) -> f32 {
        let sum = self.at(x, y) * 0.5
            + self.at(x * 2.1 + 7.0, y * 2.1) * 0.3
            + self.at(x * 4.3, y * 4.3 + 11.0) * 0.2;
        sum * 2.0 - 1.0
    }
}

/// What the picture of a cloud has at a pixel.
#[derive(Debug, Clone, Copy)]
struct Seen {
    /// How much it hides, 0 to 1.
    hides: f32,
    /// How near the eye the nearest ball is there.
    near: f32,
    /// How much sunlight falls on it, 0 to 1.
    lit: f32,
}

/// The same numbers, each the mean of those round it in a square of the picture, where there
/// is cloud.
fn blurred(seen: &[Seen], reach: usize) -> Vec<f32> {
    // Sums from the corner, of the numbers and of how many there are.
    let wide = SIDE + 1;
    let mut sums = vec![(0.0_f32, 0.0_f32); wide * wide];
    for row in 0..SIDE {
        let mut along = (0.0, 0.0);
        for column in 0..SIDE {
            let one = seen[row * SIDE + column];
            if one.hides > 0.0 {
                along = (along.0 + one.near, along.1 + 1.0);
            }
            let over = sums[row * wide + column + 1];
            sums[(row + 1) * wide + column + 1] = (over.0 + along.0, over.1 + along.1);
        }
    }
    (0..SIDE * SIDE)
        .map(|index| {
            let (row, column) = (index / SIDE, index % SIDE);
            let (top, left) = (row.saturating_sub(reach), column.saturating_sub(reach));
            let (end, right) = ((row + reach).min(SIDE), (column + reach).min(SIDE));
            let at = |row: usize, column: usize| sums[row * wide + column];
            let (a, b, c, d) = (at(end, right), at(top, right), at(end, left), at(top, left));
            (a.0 - b.0 - c.0 + d.0) / (a.1 - b.1 - c.1 + d.1).max(1.0)
        })
        .collect()
}

/// Metres to the right of a column of a picture, and up from a row, in heights of the cloud.
fn right_of(column: usize) -> f32 {
    ((column as f32 + 0.5) / SIDE as f32 - 0.5) * PICTURE_WIDE / FILLS
}

fn up_of(row: usize) -> f32 {
    (1.0 - (row as f32 + 0.5) / SIDE as f32) / FILLS
}

/// A picture of a cloud that is being made, some balls of it a frame.
#[derive(Debug)]
struct Painting {
    tower: Tower,
    made: MadeFor,
    /// Its lit and its shaded colour.
    colors: [[f32; 3]; 2],
    noise: Noise,
    /// How rough a ball's rim is at each pixel, which is the same for all balls. Not a number where
    /// it has not been asked for.
    rims: Vec<f32>,
    balls: Vec<Ball>,
    /// How many of them are in the picture already.
    done: usize,
    seen: Vec<Seen>,
    /// How deep it lies round each pixel, close by and farther round, once all balls are in.
    around: Option<[Vec<f32>; 2]>,
    /// The colours of the rows that are finished.
    pixels: Vec<u8>,
}

impl Painting {
    /// One with nothing in it yet.
    fn of(tower: &Tower, made: MadeFor, colors: [[f32; 3]; 2]) -> Self {
        let empty = Seen {
            hides: 0.0,
            near: 0.0,
            lit: 0.0,
        };
        Self {
            tower: *tower,
            made,
            colors,
            noise: Noise::of(tower.seed),
            rims: vec![f32::NAN; SIDE * SIDE],
            balls: balls(tower),
            done: 0,
            seen: vec![empty; SIDE * SIDE],
            around: None,
            pixels: Vec::with_capacity(SIDE * SIDE * 4),
        }
    }

    /// How wide the cloud is to each side, in heights of it.
    fn half(&self) -> f32 {
        ((self.tower.half_m / self.tower.tall_m.max(1.0)) as f32).clamp(0.1, 0.8)
    }

    /// Adds so many more balls, or once all are in it colours so many more rows.
    fn goes_on(&mut self, balls: usize, rows: usize) {
        let end = self.done.saturating_add(balls).min(self.balls.len());
        if self.done < end {
            for index in self.done..end {
                if let Some(ball) = self.balls.get(index).copied() {
                    self.add(&ball);
                }
            }
            self.done = end;
        } else if self.around.is_none() {
            // What lies deeper than what is round it gets less light from the sky.
            self.around = Some([SIDE / 44, SIDE / 11].map(|reach| blurred(&self.seen, reach)));
        } else {
            self.color(rows);
        }
    }

    /// Whether the picture is finished.
    fn is_done(&self) -> bool {
        self.pixels.len() == SIDE * SIDE * 4
    }

    fn add(&mut self, ball: &Ball) {
        let (half, sun) = (self.half(), self.made.sun);
        // From heights of the cloud to pixels.
        let side = SIDE as f32;
        let column_of = |x: f32| (x * FILLS / PICTURE_WIDE + 0.5) * side;
        let row_of = |y: f32| (1.0 - y * FILLS) * side;
        let reach = ball.radius * 1.25;
        // The side of the whole cloud that it is on, to which the light falls or not.
        let whole = Vec3::new(ball.at.x / half, ball.at.y * 1.5 - 0.6, ball.at.z / half);
        let whole = whole.normalize_or(Vec3::Y);
        let span = |from: f32, to: f32| {
            (from.max(0.0) as usize).min(SIDE)..(to.max(0.0).ceil() as usize).min(SIDE)
        };
        let columns = span(column_of(ball.at.x - reach), column_of(ball.at.x + reach));
        for row in span(row_of(ball.at.y + reach), row_of(ball.at.y - reach)) {
            let up = up_of(row) - ball.at.y;
            for column in columns.clone() {
                let right = right_of(column) - ball.at.x;
                let index = row * SIDE + column;
                let Some(rim) = self.rims.get_mut(index) else {
                    continue;
                };
                if rim.is_nan() {
                    *rim = (self.noise).rough(right_of(column) * 30.0, up_of(row) * 30.0);
                }
                let radius = ball.radius * (1.0 + 0.24 * *rim);
                let out = right.hypot(up) / radius;
                if out >= 1.0 {
                    continue;
                }
                let Some(seen) = self.seen.get_mut(index) else {
                    continue;
                };
                let toward = (1.0 - out * out).sqrt();
                let near = ball.at.z + toward * radius;
                if seen.hides == 0.0 || near > seen.near {
                    let own = Vec3::new(right / radius, up / radius, toward);
                    let normal = (own * 0.62 + whole * 0.5).normalize_or(own);
                    seen.lit = (normal.dot(sun) * 0.75 + 0.42).clamp(0.0, 1.0);
                    seen.near = near;
                }
                // Thin at its rim.
                seen.hides = seen
                    .hides
                    .max(((1.0 - out) * ball.radius * 60.0).clamp(0.01, 1.0));
            }
        }
    }

    /// Colours so many more rows of the picture, once all balls are in it.
    fn color(&mut self, rows: usize) {
        let Some([fine, broad]) = &self.around else {
            return;
        };
        let (half, sun, tower) = (self.half(), self.made.sun, &self.tower);
        let (noise, [lit, shaded]) = (&self.noise, self.colors);
        let from = self.pixels.len() / 4;
        let seen = self.seen.iter().enumerate().skip(from);
        for (index, seen) in seen.take(rows.saturating_mul(SIDE)) {
            let (right, up) = (right_of(index % SIDE), up_of(index / SIDE));
            let deep = (fine[index] - seen.near) * 5.0 + (broad[index] - seen.near) * 1.6;
            let (mut hides, mut light) = (seen.hides, seen.lit * (1.0 - deep).clamp(0.45, 1.15));
            // Its underside is flat, dark, and a little ragged.
            let ragged = 0.018 * noise.rough(right * 9.0, 2.0);
            hides *= ((up - 0.012 - ragged) * 38.0).clamp(0.0, 1.0);
            light *= 0.35 + 0.65 * (up * 3.0).clamp(0.0, 1.0);
            light += 0.1 * noise.rough(right * 40.0, up * 40.0);
            // The top spreads out flat under the air that is as warm as it is, in streaks.
            if tower.anvil > 0.0 {
                let anvil = tower.anvil as f32;
                let spread = (half * 0.9 + 0.5 * anvil) * (0.85 + 0.3 * noise.at(3.0, 5.0));
                let across = (right - 0.1 * anvil).abs() / spread;
                let streaks = noise.rough(right * 9.0, up * 40.0);
                // Thick over the tower and thinner outward, its top level.
                let thick = 0.085 + 0.17 * (1.0 - across).clamp(0.0, 1.0).powi(2);
                let (top, foot) = (0.985 - 0.03 * across, 0.985 - thick);
                let inside = ((top - up + 0.01 * streaks) * 50.0).clamp(0.0, 1.0)
                    * ((up - foot + 0.035 * streaks) * 22.0).clamp(0.0, 1.0)
                    * ((1.0 - across + 0.16 * streaks) * 3.2).clamp(0.0, 1.0);
                let high = ((up - foot) / thick).clamp(0.0, 1.0);
                let sunward = 0.5 + 0.35 * sun.x * (right / spread).clamp(-1.0, 1.0);
                let flat = 0.5 + 0.45 * high * (0.5 + sunward) + 0.12 * streaks;
                light += (flat - light) * inside * 0.9;
                hides = (hides * ((0.99 - up) * 60.0).clamp(0.0, 1.0)).max(inside * 0.96);
            }
            let light = light.clamp(0.0, 1.0);
            for channel in 0..3 {
                let linear = shaded[channel] + (lit[channel] - shaded[channel]) * light;
                self.pixels.push((srgb(linear) * 255.0) as u8);
            }
            self.pixels.push((hides * 255.0) as u8);
        }
    }

    /// The picture, which is to be finished.
    fn picture(self) -> TextureData {
        TextureData {
            width: SIDE as u32,
            height: SIDE as u32,
            format: TextureFormat::Rgba8Srgb,
            pixels: self.pixels,
            repeat: false,
        }
    }
}

/// A linear colour as a picture holds it, both 0 to 1.
fn srgb(linear: f32) -> f32 {
    let linear = linear.clamp(0.0, 1.0);
    if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}

/// The colour of a cloud's sunlit side and of its shaded one in a light, against how bright
/// the brighter is, with that.
fn colors(light: &SkyLight) -> ([[f32; 3]; 2], f32) {
    let haze = light.haze_color;
    let level = haze[0].max(haze[1]).max(haze[2]).max(1.0e-4);
    let sun = light.sun_elevation_rad;
    let red = smoothstep(RED_RAD.1, RED_RAD.0, sun) as f32;
    let shines = (light.day_kept() * smoothstep(LIT_RAD.0, LIT_RAD.1, sun)) as f32;
    let shaded = haze.map(|channel| channel / level * SHADED);
    let lit = std::array::from_fn(|channel| {
        let sunlit = 1.0 + (RED[channel] - 1.0) * red;
        shaded[channel] + (sunlit - shaded[channel]) * shines
    });
    // Their heads stay light when the land below is dusky.
    let late = 1.0 + 1.5 * red * shines;
    ([lit, shaded], (level * BRIGHTER * late).min(1.0))
}

impl Towers {
    /// None yet, off a coast.
    pub(super) fn off(coast: Coast) -> Self {
        Self {
            coast,
            looked_s: None,
            wanted: Vec::new(),
            drawn: Vec::new(),
            painting: None,
            mesh: None,
            failed: false,
        }
    }

    /// How many are drawn.
    pub(super) fn count(&self) -> usize {
        self.drawn.len()
    }

    /// How high over the sea the tallest that is drawn reaches, in metres.
    pub(super) fn tallest_m(&self) -> f64 {
        let tops = self.drawn.iter().map(|one| one.tower);
        tops.map(|tower| tower.base_m + tower.tall_m)
            .fold(0.0, f64::max)
    }

    /// Shows those round an eye at `eye`, in Earth-centred metres, `seconds` into the clock,
    /// with the sun in the direction `toward_sun` and so much of the sky lit by a flash, 0
    /// to 1. No weather has none.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        seconds: f64,
        weather: Option<&Weather>,
        (light, toward_sun, flash): (&SkyLight, Option<DVec3>, f32),
    ) {
        if self.failed {
            return;
        }
        let place = Geodetic::from_ecef(eye);
        // Under a full cover of cloud none of them is seen.
        let weather =
            weather.filter(|now| place.height_m < SEEN_BELOW_M && now.cloud_cover < HIDDEN_COVER.1);
        let looks = self
            .looked_s
            .is_none_or(|looked_s| (seconds - looked_s).abs() >= LOOKS_EVERY_S);
        if let Some(weather) = weather.filter(|_| looks) {
            self.looked_s = Some(seconds);
            self.look(weather, place, seconds, light.sun_elevation_rad);
        } else if weather.is_none() {
            self.looked_s = None;
            self.wanted.clear();
        }
        let sun = toward_sun.unwrap_or_else(|| eye.normalize_or(DVec3::Y));
        let sees_m = weather.map_or(1.0, |weather| weather.visibility_m.max(500.0));
        let cover = weather.map_or(1.0, |weather| weather.cloud_cover);
        let clear = smoothstep(HIDDEN_COVER.1, HIDDEN_COVER.0, cover);
        let render = ports.render.as_mut();
        if let Err(error) = self.draw(render, eye, (sees_m, clear), (light, sun, flash)) {
            self.failed = true;
            ports.telemetry.log(
                Severity::Error,
                "sky",
                &format!("heaped clouds not drawn: {error}"),
            );
        }
    }

    fn look(&mut self, weather: &Weather, place: Geodetic, seconds: f64, sun_rad: f64) {
        let coast = &self.coast;
        let frame = LocalFrame::at(place);
        let heaping = |east_m: f64, north_m: f64| {
            let there = Geodetic::from_ecef(frame.to_world(DVec3::new(east_m, 0.0, -north_m)));
            let inland_m = coast.inland_m(there.latitude_rad, there.longitude_rad);
            weather.heaping((east_m, north_m), inland_m, sun_rad)
        };
        let here = (place.latitude_rad, place.longitude_rad);
        self.wanted = towers_near(here, WITHIN_M, seconds, &heaping);
        self.wanted
            .retain(|tower| tower.away_m.0.hypot(tower.away_m.1) > NEAREST_M + tower.half_m);
        self.wanted.truncate(MOST);
    }

    fn draw(
        &mut self,
        render: &mut dyn RenderPort,
        eye: DVec3,
        (sees_m, clear): (f64, f64),
        (light, sun, flash): (&SkyLight, DVec3, f32),
    ) -> Result<(), RenderError> {
        let wanted = &self.wanted;
        let (stay, go): (Vec<Drawn>, Vec<Drawn>) = self
            .drawn
            .drain(..)
            .partition(|one| wanted.iter().any(|tower| tower.seed == one.tower.seed));
        self.drawn = stay;
        for one in go {
            render.despawn_instance(one.instance)?;
            render.destroy_material(one.material.0)?;
            render.destroy_texture(one.texture)?;
        }
        let is_wanted = |one: &Painting| wanted.iter().any(|tower| tower.seed == one.tower.seed);
        self.painting = self.painting.take().filter(is_wanted);
        if self.wanted.is_empty() {
            return Ok(());
        }
        if let Some(one) = self.painting.as_mut() {
            one.goes_on(BALLS_A_FRAME, ROWS_A_FRAME);
        }
        let mesh = match self.mesh {
            Some(mesh) => mesh,
            None => *self.mesh.insert(render.create_mesh(piece())?),
        };
        let (colors, level) = colors(light);
        for tower in &self.wanted {
            let (latitude_rad, longitude_rad) = tower.place_rad;
            let foot = Geodetic::new(latitude_rad, longitude_rad, tower.base_m).to_ecef();
            let frame = LocalFrame::at_ecef(foot);
            let to_eye = frame.to_local(eye);
            let yaw = to_eye.x.atan2(to_eye.z);
            let turned = frame.orientation() * ow_math::DQuat::from_rotation_y(yaw);
            let sun = (turned.inverse() * sun).as_vec3();
            let steps = |color: [f32; 3]| color.map(|c| (c * LIGHT_STEPS).round() as i32);
            let ([a, b, c], [d, e, f]) = (steps(colors[0]), steps(colors[1]));
            let wants = MadeFor {
                tall_m: tower.tall_m,
                anvil: tower.anvil,
                sun,
                colors: [a, b, c, d, e, f],
            };
            let found = self
                .drawn
                .iter()
                .position(|one| one.tower.seed == tower.seed);
            let is_right = found.and_then(|at| self.drawn.get(at)).is_some_and(|one| {
                (one.made.tall_m - wants.tall_m).abs() < wants.tall_m * GROWS_SHARE
                    && (one.made.anvil - wants.anvil).abs() < 0.08
                    && (one.made.sun - wants.sun).length() < TURNS_RAD
                    && one.made.colors == wants.colors
            });
            let tall = tower.tall_m as f32 / FILLS;
            let at = Transform::from_translation(foot)
                .with_rotation(turned.as_quat())
                .with_scale(Vec3::splat(tall));
            // The haze before it, and how far it has come or gone.
            let away_m = to_eye.length();
            let shows = clear * tower.share * (-HAZE * away_m / sees_m).exp();
            let inside = flash * if tower.anvil > 0.0 { 1.0 } else { 0.35 };
            let look = |channel: usize| level + (FLASH[channel] - level).max(0.0) * inside;
            let look = [look(0), look(1), look(2), shows as f32];
            let key = look.map(|channel| (channel * LEVEL_STEPS).round() as i32);
            if !is_right && self.painting.is_none() {
                self.painting = Some(Painting::of(tower, wants, colors));
            }
            let is_ready = |one: &&Painting| one.is_done() && one.tower.seed == tower.seed;
            if self.painting.as_ref().filter(is_ready).is_some()
                && let Some(painting) = self.painting.take()
            {
                let made = painting.made;
                let texture = render.create_texture(painting.picture())?;
                let material = render.create_material(MaterialDesc {
                    base_color: look,
                    base_color_texture: Some(texture),
                    roughness: 1.0,
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    beyond_fog: true,
                    depth_bias_fraction: NEARER,
                    ..MaterialDesc::default()
                })?;
                let instance = render.spawn_instance(InstanceDesc {
                    casts_shadows: false,
                    ..InstanceDesc::new(mesh, material, at)
                })?;
                let new = Drawn {
                    tower: *tower,
                    made,
                    texture,
                    material: (material, key),
                    instance,
                };
                if let Some(one) = found.and_then(|at| self.drawn.get_mut(at)) {
                    let old = std::mem::replace(one, new);
                    render.despawn_instance(old.instance)?;
                    render.destroy_material(old.material.0)?;
                    render.destroy_texture(old.texture)?;
                } else {
                    self.drawn.push(new);
                }
            } else if let Some(one) = found.and_then(|at| self.drawn.get_mut(at)) {
                one.tower = *tower;
                render.set_instance_transform(one.instance, at)?;
                if one.material.1 != key {
                    render.set_material_look(one.material.0, look, 1.0)?;
                    one.material.1 = key;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_sky::{WorldTime, sky_light};
    use ow_weather::Horizon;

    fn eye() -> DVec3 {
        Geodetic::from_degrees(34.008, -118.499, 4.0).to_ecef()
    }

    fn storm() -> Weather {
        Weather {
            visibility_m: 40_000.0,
            horizon: Horizon::along(std::f64::consts::PI * 1.5, |toward_m| {
                let storm = smoothstep(9_000.0, 15_000.0, toward_m);
                (12.0 * storm, 2.0 * storm)
            }),
            ..Weather::fair()
        }
    }

    fn grown() -> Tower {
        Tower {
            place_rad: (0.59, -2.07),
            away_m: (0.0, 20_000.0),
            base_m: 1_150.0,
            tall_m: 9_000.0,
            half_m: 4_500.0,
            anvil: 1.0,
            share: 1.0,
            seed: 7,
        }
    }

    fn picture(tower: &Tower, sun: Vec3, colors: [[f32; 3]; 2]) -> TextureData {
        let made = MadeFor {
            tall_m: tower.tall_m,
            anvil: tower.anvil,
            sun,
            colors: [0; 6],
        };
        let mut painting = Painting::of(tower, made, colors);
        assert!(!painting.is_done());
        // The balls, what lies round them, and the colours.
        for _ in 0..3 {
            assert!(!painting.is_done());
            painting.goes_on(usize::MAX, usize::MAX);
        }
        assert!(painting.is_done());
        painting.picture()
    }

    #[test]
    fn a_storm_has_towers_and_they_go_with_it_and_leave_nothing_behind() {
        let mut ports = ClientPorts::null();
        let mut towers = Towers::off(Coast::sample());
        let light = sky_light(WorldTime::from_utc(2024, 2, 4, 20, 0, 0.0), eye());
        let up = Some(eye().normalize_or(DVec3::Y));
        for step in 0..250 {
            let seconds = 5.0e8 + f64::from(step) * 0.05;
            towers.update(
                &mut ports,
                eye(),
                seconds,
                Some(&storm()),
                (&light, up, 0.0),
            );
        }
        assert!((3..=MOST).contains(&towers.count()), "{}", towers.count());
        assert!(towers.tallest_m() > 6_000.0);
        assert_eq!(ports.render.stats().instances, towers.count());
        towers.update(&mut ports, eye(), 5.0e8, None, (&light, up, 0.0));
        assert_eq!(ports.render.stats().instances, 0);
        assert!(!towers.failed);
    }

    #[test]
    fn a_cloud_is_lighter_toward_the_sun_and_has_a_flat_foot() {
        let white = [[1.0; 3], [0.4; 3]];
        let one = picture(
            &grown(),
            Vec3::new(0.9, 0.3, 0.2).normalize_or(Vec3::Y),
            white,
        );
        assert!(one.validate().is_ok());
        let sum = |columns: std::ops::Range<usize>| {
            let (mut light, mut count) = (0.0, 0.0);
            for row in SIDE / 4..SIDE * 3 / 4 {
                for column in columns.clone() {
                    let at = (row * SIDE + column) * 4;
                    if one.pixels[at + 3] > 200 {
                        light += f64::from(one.pixels[at]);
                        count += 1.0;
                    }
                }
            }
            light / f64::max(count, 1.0)
        };
        assert!(sum(SIDE / 2..SIDE) > sum(0..SIDE / 2) + 8.0);
        let hides = |row: usize| {
            (0..SIDE)
                .filter(|c| one.pixels[(row * SIDE + c) * 4 + 3] > 128)
                .count()
        };
        assert_eq!(hides(SIDE - 1), 0);
        assert!(hides(SIDE - 12) > SIDE / 6);
        // The flat top reaches farther out than the middle of the cloud.
        assert!(hides(SIDE / 9) > hides(SIDE / 3));
    }

    #[test]
    fn a_picture_is_the_same_however_many_frames_it_takes() {
        let (sun, colors) = (
            Vec3::new(0.6, 0.6, 0.5).normalize_or(Vec3::Y),
            [[1.0; 3], [0.4; 3]],
        );
        let at_once = picture(&grown(), sun, colors);
        let made = MadeFor {
            tall_m: 9_000.0,
            anvil: 1.0,
            sun,
            colors: [0; 6],
        };
        let mut painting = Painting::of(&grown(), made, colors);
        let mut frames = 0;
        while !painting.is_done() {
            painting.goes_on(BALLS_A_FRAME, ROWS_A_FRAME);
            frames += 1;
        }
        assert!((10..60).contains(&frames), "{frames}");
        assert!(painting.picture().pixels == at_once.pixels);
    }
}
