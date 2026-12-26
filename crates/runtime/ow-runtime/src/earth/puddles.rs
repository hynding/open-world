//! Puddles on wet streets.
//!
//! Every hollow of a paved street has its place, its shape and how wet it must be to
//! fill, all worked out from where it is: it is the same one after every rain. Puddles
//! spread as the ground gets wetter, are ruffled while it rains, and shrink as it dries.

use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
    Ripple,
};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// How far puddles are drawn from the eye, in metres, and how high over the ground the
/// eye may be before none are.
const SEEN_M: f64 = 70.0;
const SEEN_FROM_M: f64 = 60.0;
/// The side of the squares that may each have one hollow, in metres, and the share of
/// them that do.
const SQUARE_M: f64 = 7.0;
const HOLLOWS_SHARE: f64 = 0.4;
/// The metres in a radian of latitude, near enough to lay squares by.
const METRES_PER_RAD: f64 = 6_371_009.0;
/// How far the edge of a full puddle is from its middle, in metres, and how much longer
/// than wide it may be.
const REACHES_M: (f64, f64) = (0.45, 1.7);
const LONGER: (f64, f64) = (1.0, 2.2);
/// Ground wetter than this has the first puddles, and wetter than that has all of them,
/// from 0 to 1, and how much wetter it gets while one fills.
const FILLS_FROM: (f64, f64) = (0.3, 0.7);
const FILLS_OVER: f64 = 0.25;
/// Ground that falls more than this over the length of a puddle holds none, as a share.
const LEVEL_WITHIN: f64 = 0.035;
/// How high over the ground the water lies, in metres, and how much nearer the eye it is
/// taken to be than it is: more than a road and the markings on it.
const LIES_M: f64 = 0.1;
const DEPTH_BIAS_FRACTION: f32 = 0.005;
/// How many corners the edge of a puddle has, and how far in from it the water is as
/// deep as it gets, as a share.
const CORNERS: u32 = 22;
const DEEP_WITHIN: f64 = 0.8;
/// The colour of water lying on asphalt, and how much of the ground it hides, and how
/// rough it is.
const WATER: [f32; 4] = [0.012, 0.014, 0.016, 0.82];
const ROUGHNESS: f32 = 0.045;
/// How much of the sky water mirrors to an eye straight above it, and how fast that
/// grows as the eye looks along it: Schlick's account of it.
const MIRRORS_LEAST: f64 = 0.02;
const MIRRORS_POWER: i32 = 5;
/// The most of the ground that the mirrored sky hides, and the share of it that is left
/// while rain ruffles the water.
const MIRRORS_MOST: f64 = 0.8;
const MIRRORS_RUFFLED: f64 = 0.75;
/// How much higher than the water its mirroring is drawn, in metres, and how much
/// nearer the eye it is taken to be.
const MIRROR_UP_M: f64 = 0.004;
const MIRROR_BIAS_FRACTION: f32 = 0.0055;
/// How far the eye goes before the mirroring is worked out again, in metres, and how
/// many steps of brightness the sky changes in.
const EYE_STEP_M: f64 = 1.0;
const SKY_STEPS: f32 = 48.0;
/// The rings that rain makes: turns in a metre east and south, how steep, and how long
/// each takes, in seconds.
const RINGS: [([f32; 2], f32, f32); 4] = [
    ([3.1, 1.2], 0.07, 0.31),
    ([-1.6, 3.4], 0.06, 0.27),
    ([-3.9, -2.2], 0.05, 0.23),
    ([2.0, -4.4], 0.05, 0.21),
];
/// Rain harder than this ruffles them, in millimetres an hour.
const RUFFLED_FROM_MM_H: f64 = 0.1;
/// How many new squares are looked at in a frame.
const LOOKED_AT_ONCE: usize = 24;
/// How many steps a puddle grows in, and how often they are drawn again at most, in
/// seconds.
const GROWS_IN: f64 = 16.0;
const DRAWN_EVERY_S: f64 = 0.4;
/// How often squares without a hollow are looked at again, in seconds: the street there
/// may not have come yet.
const LOOKS_AGAIN_S: f64 = 4.0;

/// The height of the ground at a latitude and longitude in radians, in metres above
/// the ellipsoid, where it is known.
type GroundM<'a> = &'a dyn Fn(f64, f64) -> Option<f64>;

/// The eye, in whole steps along each axis.
type EyeStep = [i64; 3];

/// Whether a place, in Earth-centred metres, is on a road, a path or a pavement.
type IsPaved<'a> = &'a dyn Fn(DVec3) -> bool;

/// A square by its number north and east.
type Square = (i64, i64);

/// A hollow that rain fills.
#[derive(Debug, Clone, PartialEq)]
struct Hollow {
    /// Its middle on the ground, in Earth-centred metres.
    at: DVec3,
    /// Its edge from there when it is full, in metres east and south.
    edge: Vec<(f64, f64)>,
    /// How wet the ground is when it begins to fill, from 0 to 1.
    fills_from: f64,
}

/// The puddles near the eye.
#[derive(Debug, Default)]
pub(crate) struct PuddleLayer {
    squares: BTreeMap<Square, Option<Hollow>>,
    /// The material of still water, of water in the rain, and of the sky in them.
    materials: Option<[MaterialHandle; 3]>,
    /// The water, and the sky mirrored in it.
    drawn: Vec<(MeshHandle, InstanceHandle)>,
    /// What was drawn: how many hollows were known, how wet it was in steps, whether it
    /// rained, where the eye was, and how bright the sky was in steps.
    shown: Option<(usize, u32, bool, EyeStep, [u32; 3])>,
    since_s: f64,
    looked_s: f64,
    /// How many are drawn.
    count: usize,
}

/// The square a place is in, and how far apart squares are in longitude, in radians.
/// Rows of squares are as wide as the ones a hundredth of a degree about them, so that
/// the same place is always in the same square.
fn square_of(latitude_rad: f64, longitude_rad: f64) -> Square {
    let north = (latitude_rad * METRES_PER_RAD / SQUARE_M).floor();
    let east = (longitude_rad / apart_rad(latitude_rad)).floor();
    (north as i64, east as i64)
}

fn apart_rad(latitude_rad: f64) -> f64 {
    let band = (latitude_rad.to_degrees() * 100.0).round() / 100.0;
    SQUARE_M / (METRES_PER_RAD * band.to_radians().cos().max(0.01))
}

/// How full a hollow is on ground this wet, from 0 to 1.
fn fullness(hollow: &Hollow, wetness: f64) -> f64 {
    ((wetness - hollow.fills_from) / FILLS_OVER).clamp(0.0, 1.0)
}

/// The hollow in a square, if it has one.
fn hollow_in(
    square: Square,
    latitude_rad: f64,
    ground_m: GroundM<'_>,
    is_paved: IsPaved<'_>,
) -> Option<Hollow> {
    let seed = (square.0 as u64)
        .wrapping_mul(0x9e37_79b9_7f4a_7c15)
        .wrapping_add(square.1 as u64);
    let mut rng = SeededRng::new(seed);
    if rng.next_f64() >= HOLLOWS_SHARE {
        return None;
    }
    let latitude = (square.0 as f64 + rng.next_f64()) * SQUARE_M / METRES_PER_RAD;
    let longitude = (square.1 as f64 + rng.next_f64()) * apart_rad(latitude_rad);
    let height_m = ground_m(latitude, longitude)?;
    let middle = Geodetic::new(latitude, longitude, height_m);
    let at = middle.to_ecef();
    let frame = LocalFrame::at(middle);
    // Longer one way than the other, with an edge that goes in and out.
    let reach_m = rng.range(REACHES_M.0, REACHES_M.1);
    let longer = rng.range(LONGER.0, LONGER.1).sqrt();
    let (sin, cos) = rng.range(0.0, TAU).sin_cos();
    let waves = [2.0, 3.0, 5.0].map(|turns| (turns, rng.range(0.03, 0.13), rng.range(0.0, TAU)));
    let edge: Vec<(f64, f64)> = (0..CORNERS)
        .map(|corner| {
            let around = f64::from(corner) / f64::from(CORNERS) * TAU;
            let out: f64 = waves
                .iter()
                .map(|(turns, deep, from)| deep * (around * turns + from).sin())
                .sum();
            let far_m = reach_m * (1.0 + out);
            let (along, across) = (around.cos() * far_m * longer, around.sin() * far_m / longer);
            (along * cos - across * sin, along * sin + across * cos)
        })
        .collect();
    let mut is_level = is_paved(at);
    for quarter in edge.iter().step_by(CORNERS as usize / 5) {
        let rim = Geodetic::from_ecef(frame.to_world(DVec3::new(quarter.0, 0.0, quarter.1)));
        let rim_m = ground_m(rim.latitude_rad, rim.longitude_rad)?;
        let falls = (rim_m - height_m).abs() / quarter.0.hypot(quarter.1).max(0.1);
        is_level = is_level && falls < LEVEL_WITHIN && is_paved(rim.to_ecef());
    }
    is_level.then(|| Hollow {
        at,
        edge,
        fills_from: rng.range(FILLS_FROM.0, FILLS_FROM.1),
    })
}

impl PuddleLayer {
    /// How many puddles are drawn.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Shows the puddles about an eye at `eye`, in Earth-centred metres, `dt` seconds
    /// after the last time, on ground that is `wetness` wet, from 0 to 1, while it rains
    /// `rain_mm_h` millimetres an hour, under a sky that has the colour `sky`, linear, as
    /// on screen.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        dt: f64,
        (wetness, rain_mm_h, sky): (f64, f64, [f32; 3]),
        (ground_m, is_paved): (GroundM<'_>, IsPaved<'_>),
    ) {
        let render = ports.render.as_mut();
        self.since_s += dt;
        self.looked_s += dt;
        let place = Geodetic::from_ecef(eye);
        let over_m = ground_m(place.latitude_rad, place.longitude_rad)
            .map_or(f64::MAX, |ground| place.height_m - ground);
        if wetness <= FILLS_FROM.0 || over_m > SEEN_FROM_M {
            self.erase(render);
            self.squares.clear();
            return;
        }
        let here = square_of(place.latitude_rad, place.longitude_rad);
        let reach = (SEEN_M / SQUARE_M).ceil() as i64;
        self.squares.retain(|(north, east), _| {
            (north - here.0).abs() <= reach && (east - here.1).abs() <= reach
        });
        if self.looked_s > LOOKS_AGAIN_S {
            self.looked_s = 0.0;
            self.squares.retain(|_, hollow| hollow.is_some());
        }
        // Those nearest first.
        let mut unknown: Vec<Square> = (-reach..=reach)
            .flat_map(|north| (-reach..=reach).map(move |east| (north, east)))
            .filter(|(north, east)| north * north + east * east <= reach * reach)
            .map(|(north, east)| (here.0 + north, here.1 + east))
            .filter(|square| !self.squares.contains_key(square))
            .collect();
        unknown.sort_by_key(|(north, east)| (north - here.0).pow(2) + (east - here.1).pow(2));
        for square in unknown.into_iter().take(LOOKED_AT_ONCE) {
            let hollow = hollow_in(square, place.latitude_rad, ground_m, is_paved);
            self.squares.insert(square, hollow);
        }
        let is_ruffled = rain_mm_h > RUFFLED_FROM_MM_H;
        let steps = (wetness * GROWS_IN / FILLS_OVER) as u32;
        let hollows = self.squares.values().flatten().count();
        let eye_step = [eye.x, eye.y, eye.z].map(|along| (along / EYE_STEP_M).round() as i64);
        let sky_steps = sky.map(|level| (level * SKY_STEPS) as u32);
        let wanted = (hollows, steps, is_ruffled, eye_step, sky_steps);
        if self.shown != Some(wanted) && self.since_s >= DRAWN_EVERY_S {
            self.since_s = 0.0;
            self.shown = Some(wanted);
            self.draw(render, wetness, is_ruffled, (eye, sky));
        }
    }

    fn erase(&mut self, render: &mut dyn RenderPort) {
        for (mesh, instance) in self.drawn.drain(..) {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        self.shown = None;
        self.count = 0;
    }

    fn water(&mut self, render: &mut dyn RenderPort) -> Option<[MaterialHandle; 3]> {
        if self.materials.is_none() {
            let still = MaterialDesc {
                roughness: ROUGHNESS,
                double_sided: true,
                alpha_blend: true,
                depth_bias_fraction: DEPTH_BIAS_FRACTION,
                ..MaterialDesc::default()
            };
            let in_rain = MaterialDesc {
                ripples: RINGS
                    .iter()
                    .zip(0_u8..)
                    .map(|((turns, steepness, period_s), index)| Ripple {
                        turns: *turns,
                        steepness: *steepness,
                        period_s: *period_s,
                        phase_rad: f32::from(index),
                    })
                    .collect(),
                ..still.clone()
            };
            let mirror = MaterialDesc {
                unlit: true,
                double_sided: true,
                alpha_blend: true,
                depth_bias_fraction: MIRROR_BIAS_FRACTION,
                ..MaterialDesc::default()
            };
            let still = render.create_material(still).ok()?;
            let in_rain = render.create_material(in_rain).ok()?;
            let mirror = render.create_material(mirror).ok()?;
            self.materials = Some([still, in_rain, mirror]);
        }
        self.materials
    }

    /// Draws every hollow there is water in, with the sky in it as `sees` has it: from
    /// where, in Earth-centred metres, and of what colour.
    fn draw(
        &mut self,
        render: &mut dyn RenderPort,
        wetness: f64,
        is_ruffled: bool,
        sees: (DVec3, [f32; 3]),
    ) {
        let shown = self.shown;
        self.erase(render);
        self.shown = shown;
        let full = |hollow: &&Hollow| fullness(hollow, wetness) > 0.0;
        let hollows: Vec<&Hollow> = self.squares.values().flatten().filter(full).collect();
        let Some(first) = hollows.first() else {
            return;
        };
        let frame = LocalFrame::at(Geodetic::from_ecef(first.at));
        let (eye, sky) = (frame.to_local(sees.0), sees.1);
        let left = if is_ruffled { MIRRORS_RUFFLED } else { 1.0 };
        let (mut water, mut mirror) = (MeshData::default(), MeshData::default());
        for hollow in &hollows {
            let full = fullness(hollow, wetness);
            let [red, green, blue, hides] = WATER;
            let deep = hides * (0.5 + 0.5 * full as f32);
            push_puddle(&mut water, &frame, hollow, (full, LIES_M), &|_| {
                [red, green, blue, deep]
            });
            push_puddle(
                &mut mirror,
                &frame,
                hollow,
                (full, LIES_M + MIRROR_UP_M),
                &|at| {
                    let hides = (mirrored(eye - at) * left).min(MIRRORS_MOST) as f32;
                    [sky[0], sky[1], sky[2], hides]
                },
            );
        }
        let count = hollows.len();
        let Some([still, in_rain, sky_in_it]) = self.water(render) else {
            return;
        };
        let at =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        let looks = if is_ruffled { in_rain } else { still };
        for (mesh, material) in [(water, looks), (mirror, sky_in_it)] {
            let Ok(mesh) = render.create_mesh(mesh) else {
                return;
            };
            let mut instance = InstanceDesc::new(mesh, material, at);
            instance.casts_shadows = false;
            match render.spawn_instance(instance) {
                Ok(instance) => {
                    self.drawn.push((mesh, instance));
                    self.count = count;
                }
                Err(_) => {
                    let _ = render.destroy_mesh(mesh);
                }
            }
        }
    }
}

/// How much of the sky level water mirrors, from 0 to 1, to an eye that is `to_eye`
/// from it, in metres, with up along the second axis.
fn mirrored(to_eye: DVec3) -> f64 {
    let steep = (to_eye.y / to_eye.length().max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
    MIRRORS_LEAST + (1.0 - MIRRORS_LEAST) * (1.0 - steep).powi(MIRRORS_POWER)
}

/// Adds the water in one hollow, as `full` as that from 0 to 1 and `lies_m` metres over
/// the ground, to a mesh that lies in `frame`. `paint` gives the colour of the water at a
/// place in that frame, linear, and how much of the ground it hides; at the edge it
/// hides nothing.
fn push_puddle(
    mesh: &mut MeshData,
    frame: &LocalFrame,
    hollow: &Hollow,
    (full, lies_m): (f64, f64),
    paint: &dyn Fn(DVec3) -> [f32; 4],
) {
    let base = mesh.positions.len() as u32;
    let middle = frame.to_local(hollow.at) + DVec3::new(0.0, lies_m, 0.0);
    let mut vertex = |aside: (f64, f64), is_edge: bool| {
        let place = middle + DVec3::new(aside.0, 0.0, aside.1);
        let at: Vec3 = place.as_vec3();
        let [red, green, blue, hides] = paint(place);
        mesh.positions.push(at.to_array());
        mesh.normals.push([0.0, 1.0, 0.0]);
        mesh.uvs.push([at.x, at.z]);
        let hides = if is_edge { 0.0 } else { hides };
        mesh.colors.push([red, green, blue, hides]);
    };
    let spread = full.sqrt();
    vertex((0.0, 0.0), false);
    for (share, is_edge) in [(DEEP_WITHIN, false), (1.0, true)] {
        for (east, south) in &hollow.edge {
            vertex((east * spread * share, south * spread * share), is_edge);
        }
    }
    for corner in 0..CORNERS {
        let next = (corner + 1) % CORNERS;
        let (a, b) = (base + 1 + corner, base + 1 + next);
        let (c, d) = (a + CORNERS, b + CORNERS);
        mesh.indices.extend([base, b, a, a, b, c, b, d, c]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Looks about for as long as it takes to know every square there.
    fn looked(
        layer: &mut PuddleLayer,
        ports: &mut ClientPorts,
        wetness: f64,
        slope: f64,
        paved: bool,
    ) -> usize {
        let start = Geodetic::from_degrees(34.02, -118.49, 12.0);
        let height = move |latitude: f64, _: f64| {
            Some(10.0 + (latitude - start.latitude_rad) * METRES_PER_RAD * slope)
        };
        for _ in 0..30 {
            layer.update(
                ports,
                start.to_ecef(),
                0.5,
                (wetness, 0.0, [0.5; 3]),
                (&height, &|_| paved),
            );
        }
        layer.count()
    }

    #[test]
    fn puddles_come_with_the_rain_and_dry_up() {
        let (mut layer, mut ports) = (PuddleLayer::default(), ClientPorts::null());
        assert_eq!(looked(&mut layer, &mut ports, 0.1, 0.0, true), 0);
        let few = looked(&mut layer, &mut ports, 0.45, 0.0, true);
        let many = looked(&mut layer, &mut ports, 1.0, 0.0, true);
        assert!(few > 10 && many > few * 3 / 2, "{few}, then {many}");
        assert_eq!(looked(&mut layer, &mut ports, 0.45, 0.0, true), few);
        assert_eq!(looked(&mut layer, &mut ports, 0.0, 0.0, true), 0);
        assert_eq!(ports.render.stats().instances, 0);
    }

    #[test]
    fn a_slope_and_soft_ground_hold_none() {
        let (mut layer, mut ports) = (PuddleLayer::default(), ClientPorts::null());
        assert_eq!(looked(&mut layer, &mut ports, 1.0, 0.1, true), 0);
        let mut layer = PuddleLayer::default();
        assert_eq!(looked(&mut layer, &mut ports, 1.0, 0.0, false), 0);
    }

    #[test]
    fn water_mirrors_more_of_the_sky_far_off_than_at_ones_feet() {
        let from = |away_m: f64| mirrored(DVec3::new(away_m, 1.7, 0.0));
        assert!((from(0.0) - MIRRORS_LEAST).abs() < 1e-9);
        assert!(
            from(3.0) < 0.2 && from(20.0) > 0.6,
            "{} {}",
            from(3.0),
            from(20.0)
        );
    }

    #[test]
    fn a_puddle_faces_up_and_lies_level() {
        let place = Geodetic::from_degrees(34.02, -118.49, 10.0);
        let hollow = Hollow {
            at: place.to_ecef(),
            edge: (0..CORNERS)
                .map(|corner| (f64::from(corner) / f64::from(CORNERS) * TAU).sin_cos())
                .map(|(sin, cos)| (cos, sin))
                .collect(),
            fills_from: 0.4,
        };
        let mut mesh = MeshData::default();
        let frame = LocalFrame::at(place);
        push_puddle(&mut mesh, &frame, &hollow, (1.0, LIES_M), &|_| WATER);
        assert_eq!(mesh.validate(), Ok(()));
        for [a, b, c] in mesh.indices.as_chunks::<3>().0 {
            let at = |index: &u32| Vec3::from_array(mesh.positions[*index as usize]);
            assert!((at(b) - at(a)).cross(at(c) - at(a)).y > 0.0);
        }
    }
}
