//! The sun, the moon, the planets and the stars as they are seen in the sky.
//!
//! Behind them is the sky itself, pale along the horizon, deep overhead and red
//! round a low sun. They are drawn round the eye, farther off than anything
//! else. Everything is where it really is at the moment, and as bright as the
//! night, the lights of the city and the clouds let it be.

use super::rim::RimFor;
use crate::ClientPorts;
use ow_geo::Geodetic;
use ow_math::{DVec3, Transform, Vec3, smoothstep};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort,
};
use ow_sky::{
    MOON_RADIUS_M, Meteor, Planet, SkyLight, Star, WorldTime, earth_fixed, earth_shade,
    greenwich_rad, meteors, moon, stars,
};

/// How far off they are drawn, as a share of how far anything is.
const AT_SHARE: f64 = 0.95;
/// The same for the sky behind them.
const SKY_AT_SHARE: f64 = 0.98;
/// Into how many parts the sky is cut round the eye, and from a little below
/// the level to overhead.
const SKY_ROUND: usize = 48;
const SKY_RINGS: usize = 26;
/// How far below the level it goes, as the sine of the angle.
const SKY_FROM: f64 = -0.35;
/// How much a colour of the light changes, from 0 to 1, and how far the sun and
/// the place go, in radians, before the sky is drawn anew.
const SKY_COLOR_STEP: f32 = 0.004;
const SKY_TURNS_RAD: f64 = 0.004;
/// How large the sun is from the Earth: its radius, in radians.
const SUN_RADIUS_RAD: f64 = 0.004_65;
/// The rings of light the air makes round the sun: the radius of each as a
/// multiple of the sun's, and how much of it covers the sky.
const SUN_HALO: [(f32, f32); 6] = [
    (1.0, 1.0),
    (1.35, 0.5),
    (3.0, 0.24),
    (8.0, 0.10),
    (18.0, 0.035),
    (36.0, 0.0),
];
/// The same round a full moon.
const MOON_HALO: [(f32, f32); 4] = [(1.02, 0.16), (2.0, 0.07), (4.0, 0.025), (8.0, 0.0)];
/// The glow of the sun's own air, that is seen while the moon covers all of it: the
/// radius of each ring as a multiple of the moon's, and how much of it covers the
/// sky. It comes out over the last of the sun that is covered.
const CORONA: [(f32, f32); 5] = [
    (1.0, 0.85),
    (1.12, 0.5),
    (1.6, 0.2),
    (2.6, 0.06),
    (4.5, 0.0),
];
const CORONA_FROM: f64 = 0.985;
/// The colour of the moon in the shadow of the Earth, which is lit by all the
/// sunsets round it, and how much of it covers the sky.
const SHADED_MOON: [f32; 3] = [0.62, 0.20, 0.09];
const SHADED_SHOWS: f32 = 0.55;
/// How many corners the moon has where it stands before the sun.
const BEFORE_SUN_ROUND: usize = 64;
/// How many corners each ring has.
const ROUND: usize = 32;
/// The faintest stars that are seen on a clear night over the lights of a city,
/// as a magnitude, where there are no lights, and from above the air.
const CITY_LIMIT: f64 = 4.5;
const DARK_LIMIT: f64 = 6.0;
const SPACE_LIMIT: f64 = 6.1;
/// The light of a city's lamps on the air over it, along the horizon, as linear
/// red, green and blue on screen; how fast it fades with the sine of the height;
/// and how many times as bright a full cover of cloud makes it.
const TOWN_GLOW: [f32; 3] = [0.050, 0.032, 0.015];
const TOWN_GLOW_FADES: f64 = 4.0;
const TOWN_GLOW_ON_CLOUD: f64 = 2.5;
/// The faintest seen by day, which no star is brighter than.
const DAY_LIMIT: f64 = -7.0;
/// How far above the horizon the sun is when the sky begins to darken for the
/// stars, and how far below when it is dark, in radians.
const STARS_BETWEEN_RAD: (f64, f64) = (-0.28, 0.02);
/// How many magnitudes a full moon and a full cover of cloud take off.
const MOON_TAKES: f64 = 1.0;
const CLOUD_TAKES: f64 = 7.0;
/// How many magnitudes the air overhead takes off, for each time as much of it
/// that is looked through.
const AIR_TAKES: f64 = 0.22;
/// The heights between which the air ends, in metres.
const AIR_ENDS_M: (f64, f64) = (12_000.0, 90_000.0);
/// How far below the level a star may still be seen in the air, as the sine of
/// the angle: over the edge of a hill.
const BELOW_LEVEL: f64 = -0.12;
/// How wide a faint star is drawn, in pixels from its middle to its edge, and
/// how much more for each magnitude it is brighter.
const STAR_PX: f64 = 1.25;
const WIDER_PX: f64 = 0.42;
const WIDEST_PX: f64 = 4.0;
/// How wide the streak of a faint meteor is at its head, in pixels from its middle to its edge,
/// how much more for each magnitude it is brighter, and of what colour it is.
const METEOR_PX: f64 = 0.9;
const METEOR_WIDER_PX: f64 = 0.2;
const METEOR: [f32; 3] = [0.86, 0.95, 1.0];
/// How far the sky turns, in radians, how much the limit changes, in
/// magnitudes, how much the lens does, as a share, and how far the eye moves,
/// in metres, before the stars are drawn anew.
const TURNS_RAD: f64 = 0.002;
const LIMIT_STEP: f64 = 0.12;
const LENS_STEP: f64 = 0.1;
const MOVED_M: f64 = 10_000.0;

/// How far the sun or the moon goes, in radians, before it is drawn anew: a
/// tenth of a pixel or so.
const LIGHTS_MOVE_RAD: f64 = 0.000_1;

/// The dark plains of the moon as they are seen with its north up: how far each
/// is to the right and up and its radius, as shares of the moon's.
const PLAINS: [(f32, f32, f32); 9] = [
    (0.78, 0.30, 0.15),
    (0.28, 0.45, 0.22),
    (0.47, 0.15, 0.26),
    (0.72, -0.08, 0.18),
    (0.53, -0.25, 0.13),
    (-0.22, 0.52, 0.34),
    (-0.65, 0.22, 0.36),
    (-0.58, -0.40, 0.15),
    (-0.25, -0.33, 0.24),
];

/// Something drawn in the sky.
type Drawn = (MeshHandle, InstanceHandle);

/// What the stars were last drawn for.
#[derive(Debug, Clone, Copy)]
struct For {
    turned_rad: f64,
    limit: f64,
    pixel_rad: f64,
    eye: DVec3,
}

/// What the sky was last drawn for: its light, what is overhead, and how much
/// cloud and air there is.
#[derive(Debug, Clone, Copy)]
struct SkyFor {
    light: SkyLight,
    up: DVec3,
    cloud: f64,
    air: f64,
    /// How brightly a town lights the air, 0 to 1.
    town: f64,
}

impl SkyFor {
    fn is_like(&self, other: &Self) -> bool {
        let near = |a: [f32; 3], b: [f32; 3]| {
            a.into_iter()
                .zip(b)
                .all(|(a, b)| (a - b).abs() < SKY_COLOR_STEP)
        };
        near(self.light.sky_color, other.light.sky_color)
            && near(self.light.haze_color, other.light.haze_color)
            && self.light.sun_direction.distance(other.light.sun_direction) < SKY_TURNS_RAD
            && self.up.distance(other.up) < SKY_TURNS_RAD
            && (self.cloud - other.cloud).abs() < 0.02
            && (self.air - other.air).abs() < 0.01
            && (self.town - other.town).abs() < 0.04
    }
}

/// What something is drawn as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layer {
    /// The sky itself, with nothing to be seen through it. Were it blended, a
    /// renderer might draw it over what stands in it.
    Sky,
    /// What stands in the sky and lets it through.
    InTheSky,
}

/// How the sky is looked at.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Looks {
    /// Where the eye is, in Earth-centred metres.
    pub eye: DVec3,
    /// How far off anything is drawn, in metres.
    pub far_m: f64,
    /// How much of the view a pixel takes, in radians.
    pub pixel_rad: f64,
    /// The share of the sky that is under cloud, from the ground.
    pub cloud: f64,
    /// How much light the lamps of a town give around the eye, 0 to 1.
    pub town: f64,
    /// The time everybody shares, in seconds, that tells when shooting stars come.
    pub seconds: f64,
    /// Whether the eye is under the sea, from where nothing of it is seen.
    pub is_under_sea: bool,
}

/// The counts of what is drawn of the sky.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HeavensStats {
    /// Meshes drawn, each once: the sky, the rim of the air, the stars, the sun
    /// and the moon, as far as they are to be seen.
    pub meshes: usize,
    /// Materials they are drawn with.
    pub materials: usize,
}

/// The sun, the moon, the planets and the stars.
#[derive(Debug, Default)]
pub(crate) struct HeavensLayer {
    sky: Option<Drawn>,
    sky_for: Option<SkyFor>,
    rim: Option<Drawn>,
    rim_for: Option<RimFor>,
    all: Vec<Star>,
    stars: Option<Drawn>,
    stars_for: Option<For>,
    meteors: Option<Drawn>,
    sun: Option<Drawn>,
    moon: Option<Drawn>,
    /// Where the sun and the moon were, how much cloud there was and how much
    /// air when those two were drawn.
    lights_for: Option<(DVec3, DVec3, f64, f64)>,
    /// The material of what stands in the sky, and of the sky itself.
    material: Option<MaterialHandle>,
    sky_material: Option<MaterialHandle>,
}

/// How much of the air there is over a height, 1 on the ground to 0 in space.
fn in_air(height_m: f64) -> f64 {
    1.0 - smoothstep(AIR_ENDS_M.0, AIR_ENDS_M.1, height_m)
}

/// The faintest star that is seen, as a magnitude.
fn faintest(light: &SkyLight, lit_moon: f64, height_m: f64, (cloud, town): (f64, f64)) -> f64 {
    let day = smoothstep(
        STARS_BETWEEN_RAD.0,
        STARS_BETWEEN_RAD.1,
        light.sun_elevation_rad,
    ) * light.day_kept();
    let night = DARK_LIMIT + (CITY_LIMIT - DARK_LIMIT) * town.clamp(0.0, 1.0);
    let below =
        night + (DAY_LIMIT - night) * day - MOON_TAKES * lit_moon.powi(2) - CLOUD_TAKES * cloud;
    let air = in_air(height_m);
    SPACE_LIMIT + (below - SPACE_LIMIT) * air
}

/// Two unit vectors across a direction: to the right of someone who looks along
/// it with the north of the sky up, and up.
fn across(toward: DVec3) -> (Vec3, Vec3) {
    let right = toward.cross(DVec3::Z).try_normalize().unwrap_or(DVec3::X);
    (right.as_vec3(), right.cross(toward).as_vec3())
}

fn push_vertex(mesh: &mut MeshData, at: Vec3, toward: Vec3, color: [f32; 4]) -> u32 {
    let index = mesh.positions.len() as u32;
    mesh.positions.push([at.x, at.y, at.z]);
    mesh.normals.push([-toward.x, -toward.y, -toward.z]);
    mesh.colors.push(color);
    index
}

/// Adds rings round a direction, each with its radius in radians and its share
/// of the colour, and fills them, the first one from its middle.
fn push_rings(
    mesh: &mut MeshData,
    toward: DVec3,
    rings: impl Iterator<Item = (f32, f32)>,
    corners: usize,
    (color, fills): ([f32; 3], bool),
) {
    let (right, up) = across(toward);
    let toward = toward.as_vec3();
    let [red, green, blue] = color;
    let mut last: Option<u32> = None;
    for (radius, share) in rings {
        let color = [red, green, blue, share];
        let middle = (last.is_none() && fills).then(|| push_vertex(mesh, toward, toward, color));
        let first = mesh.positions.len() as u32;
        for corner in 0..corners {
            let turn = corner as f32 / corners as f32 * std::f32::consts::TAU;
            let out = right * (turn.cos() * radius) + up * (turn.sin() * radius);
            push_vertex(mesh, toward + out, toward, color);
        }
        for corner in 0..corners as u32 {
            let next = (corner + 1) % corners as u32;
            if let Some(last) = last {
                mesh.indices
                    .extend([last + corner, first + corner, first + next]);
                mesh.indices
                    .extend([last + corner, first + next, last + next]);
            } else if let Some(middle) = middle {
                mesh.indices.extend([middle, first + corner, first + next]);
            }
        }
        last = Some(first);
    }
}

/// What the lamps of a town add to the sky at a height, given as its sine, as linear
/// red, green and blue on screen.
fn town_glow(sky: &SkyFor, height: f64) -> [f32; 3] {
    let day = smoothstep(
        STARS_BETWEEN_RAD.0,
        STARS_BETWEEN_RAD.1,
        sky.light.sun_elevation_rad,
    );
    let cloud = 1.0 + (TOWN_GLOW_ON_CLOUD - 1.0) * sky.cloud;
    let share = sky.town * (1.0 - day) * cloud * (-height.max(0.0) * TOWN_GLOW_FADES).exp();
    TOWN_GLOW.map(|channel| channel * share as f32)
}

/// The sky itself, on a sphere of 1 m round the eye.
fn sky_mesh(sky: &SkyFor) -> MeshData {
    let mut mesh = MeshData::default();
    // Where the air thins out there is black behind it.
    let air = sky.air as f32;
    let east = DVec3::Z.cross(sky.up).try_normalize().unwrap_or(DVec3::X);
    let north = sky.up.cross(east);
    for ring in 0..=SKY_RINGS {
        // Closer together along the horizon, where the colour changes most.
        let share = ring as f64 / SKY_RINGS as f64;
        let height = match ring {
            // The first closes it underfoot.
            0 => -1.0,
            _ => SKY_FROM + (1.0 - SKY_FROM) * share.powf(1.6),
        };
        let out = (1.0 - height * height).max(0.0).sqrt();
        let glow = town_glow(sky, height);
        for corner in 0..SKY_ROUND {
            let turn = corner as f64 / SKY_ROUND as f64 * std::f64::consts::TAU;
            let toward = east * (turn.sin() * out) + north * (turn.cos() * out) + sky.up * height;
            let clear = sky.light.sky_toward(toward, sky.up, 1.0 - sky.cloud);
            let [red, green, blue] = std::array::from_fn(|at| clear[at] + glow[at]);
            let toward = toward.as_vec3();
            push_vertex(
                &mut mesh,
                toward,
                toward,
                [red * air, green * air, blue * air, 1.0],
            );
        }
    }
    let round = SKY_ROUND as u32;
    for ring in 0..SKY_RINGS as u32 {
        for corner in 0..round {
            let next = (corner + 1) % round;
            let (low, high) = (ring * round, (ring + 1) * round);
            mesh.indices.extend([low + corner, low + next, high + next]);
            mesh.indices
                .extend([low + corner, high + next, high + corner]);
        }
    }
    mesh
}

/// The stars and the planets that are seen from a place at a moment, on a
/// sphere of 1 m round the eye.
fn stars_mesh(all: &[Star], time: WorldTime, place: Geodetic, looks: For) -> MeshData {
    let mut mesh = MeshData::default();
    let (up, air) = (place.up(), in_air(place.height_m));
    let mut push = |toward: DVec3, magnitude: f64, color: [f32; 3]| {
        let height = toward.dot(up);
        if air > 0.5 && height < BELOW_LEVEL {
            return;
        }
        // Low ones shine through more air.
        let through = 1.0 / (height.max(0.0) + 0.06) - 1.0 / 1.06;
        let seen = looks.limit - magnitude - AIR_TAKES * air * through;
        if seen <= 0.0 {
            return;
        }
        let share = (0.16 + 0.30 * seen).min(1.0) * (seen * 3.0).min(1.0);
        let wide = (STAR_PX + WIDER_PX * seen.max(0.0)).min(WIDEST_PX) * looks.pixel_rad;
        let corners = if seen > 2.0 { 8 } else { 5 };
        let rings = [(0.35, share), (1.0, 0.0)];
        push_rings(
            &mut mesh,
            toward,
            rings
                .into_iter()
                .map(|(radius, share)| (radius * wide as f32, share as f32)),
            corners,
            (color, true),
        );
    };
    for star in all {
        push(earth_fixed(star.toward, time), star.magnitude, star.color);
    }
    for planet in Planet::ALL {
        let (toward, magnitude) = planet.seen(time);
        push(toward, magnitude, planet.color());
    }
    mesh
}

/// Shooting stars as streaks that thin out behind their heads, where the faintest star that is
/// seen has a magnitude, in the same way.
fn meteors_mesh(now: &[Meteor], sees_to: f64, pixel_rad: f64) -> MeshData {
    const PARTS: u32 = 8;
    let mut mesh = MeshData::default();
    for meteor in now {
        let seen = sees_to - meteor.magnitude;
        let along = meteor.head - meteor.tail;
        let Some(aside) = meteor
            .head
            .cross(along)
            .try_normalize()
            .filter(|_| seen > 0.0)
        else {
            continue;
        };
        let bright = (0.2 + 0.25 * seen).min(1.0);
        let wide = ((METEOR_PX + METEOR_WIDER_PX * seen).min(WIDEST_PX)) * pixel_rad;
        let first = mesh.positions.len() as u32;
        let [red, green, blue] = METEOR;
        for part in 0..=PARTS {
            let back = f64::from(part) / f64::from(PARTS);
            let toward = (meteor.head - along * back).normalize_or(meteor.head);
            let share = (bright * (1.0 - back).powf(1.6)) as f32;
            // Pointed at the head as well.
            let half = aside * (wide * (back * 8.0 + 0.2).min(1.0) * (1.0 - 0.75 * back));
            for (side, share) in [(-1.0, 0.0), (0.0, share), (1.0, 0.0)] {
                let at = (toward + half * side).as_vec3();
                push_vertex(&mut mesh, at, toward.as_vec3(), [red, green, blue, share]);
            }
        }
        for part in 0..PARTS {
            for side in 0..2 {
                let at = first + part * 3 + side;
                mesh.indices
                    .extend([at, at + 1, at + 4, at, at + 4, at + 3]);
            }
        }
    }
    mesh
}

/// The disc of the sun and the light round it, in the same way.
fn sun_mesh(light: &SkyLight, air: f64, cloud: f64) -> MeshData {
    let mut mesh = MeshData::default();
    let clear = (1.0 - cloud).max(0.0) as f32;
    let [red, green, blue] = light.sun_color;
    // The disc itself is too bright for its colour to be seen until it is low.
    let pale = 0.55_f32;
    let color = [red, green, blue].map(|c| c + (1.0 - c) * pale);
    push_rings(
        &mut mesh,
        light.sun_direction,
        SUN_HALO
            .into_iter()
            .filter(|(radius, _)| air > 0.02 || *radius < 2.0)
            .map(|(radius, share)| {
                // The light round it goes with the light of it.
                let left = if radius > 1.0 {
                    1.0 - light.sun_covered
                } else {
                    1.0
                };
                (radius * SUN_RADIUS_RAD as f32, share * clear * left)
            }),
        ROUND,
        (color, true),
    );
    mesh
}

/// The moon where it stands before the sun, as dark as the sky round them, and the
/// sun's own glow when it covers all of it, from an eye in Earth-centred metres.
fn push_before_sun(mesh: &mut MeshData, time: WorldTime, eye: DVec3, light: &SkyLight, cloud: f64) {
    let away_m = moon(time).position.distance(eye).max(1.0);
    let radius = (MOON_RADIUS_M / away_m) as f32;
    let up = Geodetic::from_ecef(eye).up();
    let sun = light.sun_direction.as_vec3();
    let toward = light.moon_direction.as_vec3();
    let (right, above) = across(light.moon_direction);
    let clear = (1.0 - cloud).max(0.0) as f32;
    let shows = smoothstep(CORONA_FROM, 1.0, f64::from(light.sun_covered)) as f32;
    if shows > 0.0 {
        push_rings(
            mesh,
            light.moon_direction,
            CORONA
                .into_iter()
                .map(|(wide, share)| (wide * radius, share * shows * clear)),
            BEFORE_SUN_ROUND,
            ([0.92, 0.95, 1.0], false),
        );
    }
    let [red, green, blue] = light.sky_toward(light.moon_direction, up, 1.0 - cloud);
    let color = [red, green, blue, 1.0];
    // Only what is before the sun is drawn: beside it the moon is as the sky.
    let edge = (SUN_RADIUS_RAD * 1.02) as f32;
    let corners: Vec<Vec3> = (0..BEFORE_SUN_ROUND)
        .map(|corner| {
            let turn = corner as f32 / BEFORE_SUN_ROUND as f32 * std::f32::consts::TAU;
            let at = toward + (right * turn.cos() + above * turn.sin()) * radius;
            let off = at - sun;
            sun + off * (edge / off.length().max(edge))
        })
        .collect();
    let middle = corners.iter().fold(Vec3::ZERO, |sum, at| sum + *at) / corners.len() as f32;
    let middle = push_vertex(mesh, middle, toward, color);
    let first = middle + 1;
    for at in &corners {
        push_vertex(mesh, *at, toward, color);
    }
    let round = corners.len() as u32;
    for corner in 0..round {
        mesh.indices
            .extend([middle, first + corner, first + (corner + 1) % round]);
    }
}

/// How bright the ground of the moon is at a place on its face.
fn moon_ground(x: f32, y: f32) -> f32 {
    let mut bright = 1.0_f32;
    for (right, up, radius) in PLAINS {
        let away = (x - right).hypot(y - up) / radius;
        bright = bright.min(1.0 - 0.42 * (1.6 - 1.4 * away).clamp(0.0, 1.0));
    }
    bright
}

/// The moon as it is lit, from an eye in Earth-centred metres.
fn moon_mesh(time: WorldTime, eye: DVec3, light: &SkyLight, cloud: f64) -> MeshData {
    const RINGS: usize = 14;
    let mut mesh = MeshData::default();
    if light.sun_covered > 0.0 {
        // It is drawn with the sun, so that it is always in front of it.
        return mesh;
    }
    let now = moon(time);
    let away = now.position - eye;
    let toward = light.moon_direction;
    let radius = (MOON_RADIUS_M / away.length().max(1.0)) as f32;
    let (right, up) = across(toward);
    let sun = light.sun_direction;
    let sun = Vec3::new(
        sun.as_vec3().dot(right),
        sun.as_vec3().dot(up),
        -sun.dot(toward) as f32,
    );
    let air = in_air(Geodetic::from_ecef(eye).height_m);
    // By day it is a pale mark on the blue.
    let day = smoothstep(-0.2, 0.05, light.sun_elevation_rad) * air;
    let clear = ((1.0 - 0.55 * day) * (1.0 - cloud).max(0.0)) as f32;
    let halo = (now.lit_share.powi(3)
        * (1.0 - earth_shade(now.position, time))
        * (1.0 - day)
        * air
        * (1.0 - cloud)) as f32;
    push_rings(
        &mut mesh,
        toward,
        MOON_HALO
            .into_iter()
            .map(|(wide, share)| (wide * radius, share * halo)),
        ROUND,
        ([0.8, 0.86, 1.0], false),
    );
    let far = toward;
    let toward = toward.as_vec3();
    // Its face, seen from the front, with the sun on it.
    let mut face = |x: f32, y: f32| {
        let out = (1.0 - x * x - y * y).max(0.0).sqrt();
        let lit = Vec3::new(x, y, out).dot(sun);
        let lit = smoothstep(-0.03, 0.22, f64::from(lit)) as f32;
        let ground = moon_ground(x, y);
        let at = toward + (right * x + up * y) * radius;
        let there =
            eye + (far + (right * x + up * y).as_dvec3() * f64::from(radius)) * away.length();
        let shade = earth_shade(there, time) as f32;
        let share = (lit + 0.03).min(1.0) * clear * (1.0 - (1.0 - SHADED_SHOWS) * shade);
        let [red, green, blue] = [0, 1, 2].map(|channel| {
            let sunlit = [0.97, 0.95, 0.88][channel];
            (sunlit + (SHADED_MOON[channel] - sunlit) * shade) * ground
        });
        let color = [red, green, blue, share];
        push_vertex(&mut mesh, at, toward, color)
    };
    let middle = face(0.0, 0.0);
    for ring in 1..=RINGS {
        // Closer together near the edge, where the ground turns away.
        let wide = (ring as f32 / RINGS as f32 * std::f32::consts::FRAC_PI_2).sin();
        for corner in 0..ROUND {
            let turn = corner as f32 / ROUND as f32 * std::f32::consts::TAU;
            face(turn.cos() * wide, turn.sin() * wide);
        }
    }
    let round = ROUND as u32;
    for ring in 0..RINGS as u32 {
        let (inner, outer) = (
            middle + 1 + (ring.max(1) - 1) * round,
            middle + 1 + ring * round,
        );
        for corner in 0..round {
            let next = (corner + 1) % round;
            if ring == 0 {
                mesh.indices.extend([middle, outer + corner, outer + next]);
            } else {
                mesh.indices
                    .extend([inner + corner, outer + corner, outer + next]);
                mesh.indices
                    .extend([inner + corner, outer + next, inner + next]);
            }
        }
    }
    mesh
}

fn take_down(render: &mut dyn RenderPort, drawn: &mut Option<Drawn>) {
    if let Some((mesh, instance)) = drawn.take() {
        let _ = render.despawn_instance(instance);
        let _ = render.destroy_mesh(mesh);
    }
}

impl HeavensLayer {
    /// What is drawn now.
    pub(crate) fn stats(&self) -> HeavensStats {
        let meshes = [
            self.sky,
            self.rim,
            self.stars,
            self.meteors,
            self.sun,
            self.moon,
        ];
        let materials = [self.material, self.sky_material];
        HeavensStats {
            meshes: meshes.into_iter().flatten().count(),
            materials: materials.into_iter().flatten().count(),
        }
    }

    /// Draws them as they are at `time`, in `light` that has come through the
    /// weather.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        time: WorldTime,
        light: &SkyLight,
        looks: Looks,
    ) {
        let render = ports.render.as_mut();
        if looks.is_under_sea {
            self.take_all_down(render);
            return;
        }
        let place = Geodetic::from_ecef(looks.eye);
        let air = in_air(place.height_m);
        let round_eye = Transform {
            scale: Vec3::ONE * (looks.far_m * AT_SHARE) as f32,
            ..Transform::from_translation(looks.eye)
        };
        let cloud = looks.cloud.clamp(0.0, 1.0) * air;
        let sky = SkyFor {
            light: *light,
            up: place.up(),
            cloud,
            air,
            town: looks.town,
        };
        let behind = Transform {
            scale: Vec3::ONE * (looks.far_m * SKY_AT_SHARE) as f32,
            ..round_eye
        };
        if self.sky_for.is_some_and(|then| then.is_like(&sky)) {
            if let Some((_, instance)) = self.sky {
                let _ = render.set_instance_transform(instance, behind);
            }
        } else {
            take_down(render, &mut self.sky);
            self.sky_for = Some(sky);
            if air > 0.0 {
                self.sky = self
                    .put_up(render, sky_mesh(&sky), behind, Layer::Sky)
                    .unwrap_or_default();
            }
        }
        let rim = RimFor::new(looks.eye, light.sun_direction, air);
        if self.rim_for.is_some_and(|then| then.is_like(&rim)) {
            if let Some((_, instance)) = self.rim {
                let _ = render.set_instance_transform(instance, round_eye);
            }
        } else {
            take_down(render, &mut self.rim);
            self.rim_for = Some(rim);
            self.rim = self
                .put_up(render, rim.mesh(), round_eye, Layer::InTheSky)
                .unwrap_or_default();
        }
        // What cannot be drawn is left out: the rest of the sky is there.
        let _ = self.draw_stars(render, time, light, (place, cloud), &looks, round_eye);
        take_down(render, &mut self.meteors);
        // Without air there is nothing for them to burn in.
        let sees_to = self.stars_for.map_or(DAY_LIMIT, |then| then.limit);
        if air > 0.5 && sees_to > 0.0 {
            let now = meteors(time, place.up(), looks.seconds);
            self.meteors = self
                .put_up(
                    render,
                    meteors_mesh(&now, sees_to, looks.pixel_rad),
                    round_eye,
                    Layer::InTheSky,
                )
                .unwrap_or_default();
        }
        // From the ground nothing below the level is seen.
        let is_up = |toward: DVec3| air < 0.5 || toward.dot(place.up()) > BELOW_LEVEL;
        let still = self.lights_for.is_some_and(|(sun, moon, under, through)| {
            sun.distance(light.sun_direction) < LIGHTS_MOVE_RAD
                && moon.distance(light.moon_direction) < LIGHTS_MOVE_RAD
                && (under - cloud).abs() < 0.01
                && (through - air).abs() < 0.01
        });
        if still {
            for (_, instance) in [self.sun, self.moon].into_iter().flatten() {
                let _ = render.set_instance_transform(instance, round_eye);
            }
            return;
        }
        self.lights_for = Some((light.sun_direction, light.moon_direction, cloud, air));
        take_down(render, &mut self.sun);
        if is_up(light.sun_direction) {
            let mut mesh = sun_mesh(light, air, cloud);
            if light.sun_covered > 0.0 {
                push_before_sun(&mut mesh, time, looks.eye, light, cloud);
            }
            self.sun = self
                .put_up(render, mesh, round_eye, Layer::InTheSky)
                .unwrap_or_default();
        }
        take_down(render, &mut self.moon);
        if is_up(light.moon_direction) {
            let mesh = moon_mesh(time, looks.eye, light, cloud);
            self.moon = self
                .put_up(render, mesh, round_eye, Layer::InTheSky)
                .unwrap_or_default();
        }
    }

    fn take_all_down(&mut self, render: &mut dyn RenderPort) {
        take_down(render, &mut self.sky);
        self.sky_for = None;
        take_down(render, &mut self.rim);
        self.rim_for = None;
        take_down(render, &mut self.stars);
        take_down(render, &mut self.meteors);
        take_down(render, &mut self.sun);
        take_down(render, &mut self.moon);
        self.stars_for = None;
        self.lights_for = None;
    }

    fn draw_stars(
        &mut self,
        render: &mut dyn RenderPort,
        time: WorldTime,
        light: &SkyLight,
        (place, cloud): (Geodetic, f64),
        looks: &Looks,
        round_eye: Transform,
    ) -> Result<(), RenderError> {
        let moon = moon(time);
        let lit_moon = moon.lit_share * (1.0 - earth_shade(moon.position, time));
        let now = For {
            turned_rad: greenwich_rad(time),
            limit: faintest(light, lit_moon, place.height_m, (cloud, looks.town)),
            pixel_rad: looks.pixel_rad,
            eye: looks.eye,
        };
        let is_as_drawn = self.stars_for.is_some_and(|then| {
            (now.turned_rad - then.turned_rad).abs() < TURNS_RAD
                && (now.limit - then.limit).abs() < LIMIT_STEP
                && (now.pixel_rad / then.pixel_rad - 1.0).abs() < LENS_STEP
                && now.eye.distance(then.eye) < MOVED_M
        });
        if is_as_drawn {
            if let Some((_, instance)) = self.stars {
                render.set_instance_transform(instance, round_eye)?;
            }
            return Ok(());
        }
        if self.all.is_empty() {
            self.all = stars();
        }
        take_down(render, &mut self.stars);
        self.stars_for = Some(now);
        let mesh = stars_mesh(&self.all, time, place, now);
        self.stars = self.put_up(render, mesh, round_eye, Layer::InTheSky)?;
        Ok(())
    }

    fn put_up(
        &mut self,
        render: &mut dyn RenderPort,
        mesh: MeshData,
        at: Transform,
        layer: Layer,
    ) -> Result<Option<Drawn>, RenderError> {
        if mesh.indices.is_empty() {
            return Ok(None);
        }
        let kept = match layer {
            Layer::Sky => &mut self.sky_material,
            Layer::InTheSky => &mut self.material,
        };
        let material = match *kept {
            Some(material) => material,
            None => {
                let material = render.create_material(MaterialDesc {
                    unlit: true,
                    alpha_blend: layer == Layer::InTheSky,
                    double_sided: true,
                    beyond_fog: true,
                    ..MaterialDesc::default()
                })?;
                *kept = Some(material);
                material
            }
        };
        let mesh = render.create_mesh(mesh)?;
        let mut desc = InstanceDesc::new(mesh, material, at);
        desc.casts_shadows = false;
        match render.spawn_instance(desc) {
            Ok(instance) => Ok(Some((mesh, instance))),
            Err(error) => {
                let _ = render.destroy_mesh(mesh);
                Err(error)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_sky::sky_light;

    fn looks(height_m: f64) -> Looks {
        Looks {
            eye: Geodetic::from_degrees(34.0, -118.5, height_m).to_ecef(),
            far_m: 100_000.0,
            pixel_rad: 0.0015,
            cloud: 0.0,
            town: 1.0,
            seconds: 0.0,
            is_under_sea: false,
        }
    }

    /// How many things are drawn at a moment.
    fn drawn(time: WorldTime, looks: Looks) -> (usize, bool) {
        let mut ports = ClientPorts::null();
        let mut layer = HeavensLayer::default();
        let light = sky_light(time, looks.eye);
        layer.update(&mut ports, time, &light, looks);
        layer.update(&mut ports, time, &light, looks);
        (ports.render.stats().instances, layer.stars.is_some())
    }

    #[test]
    fn stars_are_out_at_night_and_the_sun_by_day() {
        // Midnight and noon in Los Angeles, with a new moon.
        let night = WorldTime::from_utc(2024, 9, 3, 7, 0, 0.0);
        let noon = WorldTime::from_utc(2024, 9, 3, 20, 0, 0.0);
        assert_eq!(drawn(night, looks(30.0)), (2, true));
        // The sky, the sun, and the new moon beside it.
        assert_eq!(drawn(noon, looks(30.0)), (3, false));
        // From space they are there all day long.
        assert!(drawn(noon, looks(400_000.0)).1);
        // Under the sea, and under cloud, there are none.
        let under = Looks {
            is_under_sea: true,
            ..looks(-5.0)
        };
        assert_eq!(drawn(night, under), (0, false));
        let dull = Looks {
            cloud: 1.0,
            ..looks(30.0)
        };
        assert!(!drawn(night, dull).1);
    }

    #[test]
    fn shooting_stars_are_streaks_over_the_night_sky() {
        let night = WorldTime::from_utc(2024, 8, 12, 11, 0, 0.0);
        let looks = looks(30.0);
        let up = Geodetic::from_ecef(looks.eye).up();
        let drawn = |sees_to: f64| {
            (0..6_000)
                .map(|step| meteors(night, up, f64::from(step) * 0.1))
                .map(|now| meteors_mesh(&now, sees_to, looks.pixel_rad))
                .filter(|mesh| !mesh.indices.is_empty())
                .count()
        };
        let (city, dark) = (drawn(CITY_LIMIT), drawn(DARK_LIMIT));
        assert!(city > 5 && dark > city, "{city} and {dark}");
        assert_eq!(drawn(DAY_LIMIT), 0);
    }

    #[test]
    fn the_moon_goes_before_the_sun_and_into_the_shadow_of_the_earth() {
        let time = WorldTime::from_utc(2024, 4, 8, 18, 42, 30.0);
        let eye = Geodetic::from_degrees(32.78, -96.80, 150.0).to_ecef();
        let light = sky_light(time, eye);
        assert!(moon_mesh(time, eye, &light, 0.0).indices.is_empty());
        let mut mesh = MeshData::default();
        push_before_sun(&mut mesh, time, eye, &light, 0.0);
        // The glow round it, and the moon itself, as dark as the sky.
        let glows = mesh.colors.iter().filter(|c| c[0] > 0.9).count();
        assert_eq!(glows, CORONA.len() * BEFORE_SUN_ROUND);
        assert!(mesh.colors.last().is_some_and(|c| c[2] < 0.3 && c[3] > 0.9));
        // The stars come out.
        assert!(faintest(&light, 0.0, 150.0, (0.0, 1.0)) > 0.0);

        let time = WorldTime::from_utc(2025, 3, 14, 6, 59, 0.0);
        let eye = looks(30.0).eye;
        let red = |time: WorldTime| {
            let mesh = moon_mesh(time, eye, &sky_light(time, eye), 0.0);
            let last = mesh.colors[mesh.colors.len() - 1];
            last[0] / last[2]
        };
        assert!(red(time) > 4.0);
        assert!(red(time.plus_seconds(4.0 * 3_600.0)) < 1.3);
    }

    #[test]
    fn the_stars_come_out_and_the_sky_darkens_where_no_lamps_burn() {
        let time = WorldTime::from_utc(2024, 9, 3, 8, 0, 0.0);
        let light = sky_light(time, looks(30.0).eye);
        let seen = |town: f64| {
            let limit = faintest(&light, 0.0, 30.0, (0.0, town));
            ow_sky::stars()
                .iter()
                .filter(|star| star.magnitude < limit)
                .count()
        };
        assert!(seen(0.0) > 3 * seen(1.0), "{} {}", seen(0.0), seen(1.0));
        let horizon = |town: f64, cloud: f64| {
            let place = Geodetic::from_ecef(looks(30.0).eye);
            let sky = SkyFor {
                light,
                up: place.up(),
                cloud,
                air: 1.0,
                town,
            };
            town_glow(&sky, 0.05)[0]
        };
        assert_eq!(horizon(0.0, 1.0), 0.0);
        assert!(horizon(1.0, 0.0) > 0.03 && horizon(1.0, 1.0) > 2.0 * horizon(1.0, 0.0));
    }

    #[test]
    fn the_moon_is_lit_from_the_side_of_the_sun() {
        // A first quarter in the evening: the sun has set in the west, to the
        // right of the moon for someone who looks south.
        let time = WorldTime::from_utc(2024, 9, 11, 3, 0, 0.0);
        let eye = looks(30.0).eye;
        let light = sky_light(time, eye);
        let mesh = moon_mesh(time, eye, &light, 0.0);
        let (right, _) = across(light.moon_direction);
        let toward = light.moon_direction.as_vec3();
        let (mut west, mut east) = (0.0, 0.0);
        for (at, color) in mesh.positions.iter().zip(&mesh.colors) {
            let side = (Vec3::new(at[0], at[1], at[2]) - toward).dot(right);
            if side > 0.002 {
                west += color[3];
            } else if side < -0.002 {
                east += color[3];
            }
        }
        assert!(west > 5.0 * east, "{west} {east}");
    }
}
