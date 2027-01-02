//! Giant kelp off the shore: stems that rise from the sea floor with blades along them,
//! and the brown mats they spread on the water. It grows in patches where the sea is
//! neither too shallow nor too dark, always in the same places.

use crate::ClientPorts;
use crate::sea::{sea_map, swell_trains, waves};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3, hypot};
use ow_ocean::{Ocean, SwellTrain};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
    SeaDesc,
};
use std::f64::consts::{FRAC_PI_2, TAU};

/// How deep the sea is where kelp grows, in metres.
const DEPTH_M: (f64, f64) = (6.0, 19.0);
/// There is at most one plant in a square with sides of so many metres, in this share of
/// the squares of a patch.
const SQUARE_M: f64 = 6.0;
const PLANTED: f64 = 0.45;
/// How wide a patch is, in metres, and the share of the sea floor at the right depth
/// that patches cover.
const PATCH_M: f64 = 170.0;
const PATCHES_SHARE: f64 = 0.3;
/// How far off mats on the water and stems under it are drawn, in metres, and how high
/// above the sea an eye may be to see any.
const MATS_WITHIN_M: f64 = 130.0;
const STEMS_WITHIN_M: f64 = 34.0;
const SEEN_FROM_M: f64 = 90.0;
/// It is looked again what grows about once the eye has gone this far, in metres.
const LOOKED_AFTER_M: f64 = 6.0;
/// While nothing grows about, it is looked again this often, in seconds: the sea floor
/// may not have arrived.
const LOOKED_EVERY_S: f64 = 1.5;
/// How high above the water an eye may be to see stems through it, in metres.
const THROUGH_FROM_M: f64 = 25.0;
/// How many stems a plant has, and how far apart its blades are along each, in metres.
const STEMS: usize = 5;
const BLADES_APART_M: f64 = 0.55;
/// How long and how wide a blade is, in metres, and how thick a stem.
const BLADE_M: (f32, f32) = (0.85, 0.2);
const STEM_M: f32 = 0.035;
/// How far a stem leans from upright as it nears the water, in metres, and how far the
/// swell moves its top, as the material has it, in metres.
const LEANS_M: f64 = 1.6;
const SWAYS_M: f32 = 0.7;
/// How long and wide the strands of a mat are, in metres, how many a plant has, how many
/// pieces each is made of near the eye and further off, and how high it lies on the
/// water, in metres.
const STRAND_M: (f64, f64) = (4.0, 0.1);
const STRANDS: usize = 6;
const PIECES: (usize, usize) = (7, 3);
const LIES_M: f64 = 0.04;
/// How long and wide the blades along a strand are, in metres, and how near the eye they
/// are drawn. Further off a strand is as much wider instead.
const FLOATING_BLADE_M: (f64, f64) = (0.75, 0.17);
const FLOATING_WITHIN_M: f64 = 45.0;
const FAR_WIDER: f64 = 2.6;
/// How much nearer the eye than it is a mat is taken to be, as a share.
const DEPTH_BIAS_FRACTION: f32 = 0.003;
/// How the sea runs, in metres per second east and south.
type Stream = (f64, f64);
/// How fast it runs when kelp trails with it all it does, in metres per second, how far that
/// bends the top of a stem, in metres, and by what share of it it has to change for the stems
/// to be drawn anew.
const TRAILS_M_S: f64 = 0.08;
const STREAM_BENDS_M: f64 = 2.6;
const BENT_ANEW: f64 = 0.12;
/// The colours of a stem, a blade and a mat, as linear red, green and blue.
const STEM: [f32; 3] = [0.16, 0.13, 0.03];
const BLADE: [f32; 3] = [0.24, 0.18, 0.04];
const MAT: [f32; 4] = [0.085, 0.06, 0.018, 1.0];
/// Sets the generator apart from others that go by the same squares.
const SALT: u64 = 0x6B65_6C70;

/// The height of the ground at a latitude and longitude in radians, in metres above the
/// ellipsoid, where it is known.
pub(super) type GroundM<'a> = &'a dyn Fn(f64, f64) -> Option<f64>;

/// One plant.
#[derive(Debug, Clone, Copy)]
struct Plant {
    /// Where it is rooted.
    foot: Geodetic,
    seed: u64,
}

pub(super) type Drawn = (MeshHandle, InstanceHandle);

/// The kelp there is around the eye.
#[derive(Debug, Default)]
pub(crate) struct KelpLayer {
    trains: Vec<SwellTrain>,
    plants: Vec<Plant>,
    /// From where it was last looked what grows about, and when.
    looked: Option<(DVec3, f64)>,
    stems: Option<Drawn>,
    /// How far and which way the sea bent the stems when they were drawn.
    bent: Stream,
    mats: Option<Drawn>,
    materials: Option<(MaterialHandle, MaterialHandle)>,
}

/// A generator for a square of a grid.
pub(super) fn square_rng(row: i64, column: i64, salt: u64) -> SeededRng {
    SeededRng::new(salt ^ (row as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)).fork(column as u64)
}

/// Whether there is a patch at a place on the grid of patches: smooth noise over it.
fn is_in_a_patch(row: f64, column: f64) -> bool {
    let corner = |row: f64, column: f64| square_rng(row as i64, column as i64, !SALT).next_f64();
    let (low_row, low_column) = (row.floor(), column.floor());
    let ease = |x: f64| x * x * (3.0 - 2.0 * x);
    let (up, along) = (ease(row - low_row), ease(column - low_column));
    let mix = |a: f64, b: f64, share: f64| a + (b - a) * share;
    let low = mix(
        corner(low_row, low_column),
        corner(low_row, low_column + 1.0),
        along,
    );
    let high = mix(
        corner(low_row + 1.0, low_column),
        corner(low_row + 1.0, low_column + 1.0),
        along,
    );
    // The mean of four even draws is seldom far from a half.
    mix(low, high, up) > 0.5 + (0.5 - PATCHES_SHARE) * 0.6
}

/// Whether a place, at a latitude and longitude in radians, is in a patch of kelp, where the
/// sea is neither too shallow nor too deep for it.
pub(super) fn is_kelp_at(latitude_rad: f64, longitude_rad: f64) -> bool {
    let band = (latitude_rad.to_degrees() * 10.0).round() / 10.0;
    let narrow = band.to_radians().cos().max(0.01);
    let patches = |radians: f64| radians * ow_geo::MEAN_RADIUS_M / PATCH_M;
    is_in_a_patch(patches(latitude_rad), patches(longitude_rad * narrow))
}

/// The plants around `eye` where the sea stands at `level_m`.
fn growing(eye: Geodetic, level_m: f64, ground_m: GroundM<'_>) -> Vec<Plant> {
    let radius_m = ow_geo::MEAN_RADIUS_M;
    // The same squares for everyone near: the grid narrows by whole tenths of a degree.
    let band = (eye.latitude_rad.to_degrees() * 10.0).round() / 10.0;
    let narrow = band.to_radians().cos().max(0.01);
    let squares = |radians: f64| radians * radius_m / SQUARE_M;
    let row = squares(eye.latitude_rad).floor() as i64;
    let column = squares(eye.longitude_rad * narrow).floor() as i64;
    let reach = (MATS_WITHIN_M / SQUARE_M).ceil() as i64;
    let mut plants = Vec::new();
    for row in row - reach..=row + reach {
        for column in column - reach..=column + reach {
            let per_patch = SQUARE_M / PATCH_M;
            if !is_in_a_patch(row as f64 * per_patch, column as f64 * per_patch) {
                continue;
            }
            let mut rng = square_rng(row, column, SALT);
            if rng.next_f64() > PLANTED {
                continue;
            }
            let latitude = (row as f64 + rng.next_f64()) * SQUARE_M / radius_m;
            let longitude = (column as f64 + rng.next_f64()) * SQUARE_M / (radius_m * narrow);
            let Some(floor_m) = ground_m(latitude, longitude) else {
                continue;
            };
            if (DEPTH_M.0..DEPTH_M.1).contains(&(level_m - floor_m)) {
                plants.push(Plant {
                    foot: Geodetic::new(latitude, longitude, floor_m),
                    seed: rng.next_u64(),
                });
            }
        }
    }
    plants
}

/// How far and which way the sea has kelp trail, 1 for all it does, and the direction the mats
/// lie in, in radians from east to south. As the tide turns they swing round.
fn trails((east_m_s, south_m_s): Stream) -> (Stream, f64) {
    let runs_m_s = hypot(east_m_s, south_m_s);
    if runs_m_s < 1e-9 {
        return ((0.0, 0.0), 0.0);
    }
    let much = (runs_m_s / TRAILS_M_S).min(1.0);
    let (east, south) = (east_m_s / runs_m_s * much, south_m_s / runs_m_s * much);
    // One of the two ways the sea runs here counts as forward and the other as back, and at
    // slack water the mats lie across both.
    let (forward_rad, much) = if south_m_s <= 0.0 {
        (south_m_s.atan2(east_m_s), much)
    } else {
        ((-south_m_s).atan2(-east_m_s), -much)
    };
    ((east, south), forward_rad + FRAC_PI_2 * (1.0 - much))
}

/// Adds a flat four-sided piece, seen from both sides, that faces `normal`.
pub(super) fn push_piece(
    mesh: &mut MeshData,
    corners: [Vec3; 4],
    normal: Vec3,
    colors: [[f32; 4]; 4],
) {
    let base = mesh.positions.len() as u32;
    for (corner, color) in corners.into_iter().zip(colors) {
        mesh.positions.push(corner.to_array());
        mesh.normals.push(normal.to_array());
        mesh.colors.push(color);
    }
    mesh.indices
        .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
}

/// Adds a plant's stems and blades, `tall_m` high from `foot`, with Y up. A colour's
/// alpha says how much the water moves it: more the further up. The `stream` bends all of it.
fn push_stems(mesh: &mut MeshData, foot: Vec3, tall_m: f64, seed: u64, stream: Stream) {
    for stem in 0..STEMS {
        let mut rng = SeededRng::new(seed).fork(stem as u64);
        let (sin, cos) = rng.range(0.0, TAU).sin_cos();
        let leans_m = LEANS_M * rng.range(0.5, 1.0);
        let bows = rng.range(0.0, TAU);
        let at = |up: f64| {
            let out = leans_m * up * up + 0.2 * (up * 5.0 + bows).sin() * up;
            let bent = STREAM_BENDS_M * up * up;
            let (east, south) = (cos * out + stream.0 * bent, sin * out + stream.1 * bent);
            foot + DVec3::new(east, up * tall_m, south).as_vec3()
        };
        let joints = (tall_m / BLADES_APART_M).ceil().max(2.0) as usize;
        for joint in 0..joints {
            let (low, high) = (
                joint as f64 / joints as f64,
                (joint + 1) as f64 / joints as f64,
            );
            let (from, to) = (at(low), at(high));
            let sways = |[red, green, blue]: [f32; 3], up: f64| [red, green, blue, up as f32];
            // Two strips across each other, so that it is seen from everywhere.
            for across in [Vec3::X, Vec3::Z] {
                let half = across * (STEM_M * 0.5);
                push_piece(
                    mesh,
                    [from - half, from + half, to + half, to - half],
                    across.cross(Vec3::Y),
                    [
                        sways(STEM, low),
                        sways(STEM, low),
                        sways(STEM, high),
                        sways(STEM, high),
                    ],
                );
            }
            // A blade at each joint, round the stem by turns, hanging a little.
            let turned = joint as f64 * 2.4 + bows;
            let out = DVec3::new(turned.cos(), 0.35, turned.sin()).as_vec3();
            let aside = Vec3::new(-turned.sin() as f32, 0.0, turned.cos() as f32);
            let long = BLADE_M.0 * rng.range(0.7, 1.2) as f32;
            let (middle, tip) = (
                to + out * (long * 0.5),
                to + out * long - Vec3::Y * (long * 0.25),
            );
            let half = aside * (BLADE_M.1 * 0.5);
            push_piece(
                mesh,
                [to, middle + half, tip, middle - half],
                aside.cross(out).normalize_or(Vec3::Y),
                [sways(BLADE, high); 4],
            );
        }
    }
}

/// Adds the strands a plant spreads on the water, `lift_m` giving how high the water is
/// so many metres east and south of the plant. Those near have their blades.
fn push_mat(
    mesh: &mut MeshData,
    top: Vec3,
    seed: u64,
    (is_near, toward_rad): (bool, f64),
    lift_m: &dyn Fn(f64, f64) -> f64,
) {
    let on_water = |(east, south): (f64, f64)| {
        top + DVec3::new(east, lift_m(east, south) + LIES_M, south).as_vec3()
    };
    let (pieces, wide_m) = if is_near {
        (PIECES.0, STRAND_M.1)
    } else {
        (PIECES.1, STRAND_M.1 * FAR_WIDER)
    };
    let plant = SeededRng::new(seed).fork(77);
    // All go with the current, more or less.
    let drawn = toward_rad + plant.fork(0).range(-0.5, 0.5);
    for strand in 0..STRANDS {
        let mut rng = plant.fork(strand as u64 + 1);
        let (sin, cos) = (drawn + rng.range(-0.7, 0.7)).sin_cos();
        let long_m = STRAND_M.0 * rng.range(0.4, 1.0);
        let start = (rng.range(-1.6, 1.6), rng.range(-1.6, 1.6));
        let bows = rng.range(-1.4, 1.4);
        let winds = rng.range(0.0, TAU);
        let tint = rng.range(0.7, 1.4) as f32;
        let color = [MAT[0] * tint, MAT[1] * tint, MAT[2] * tint, 1.0];
        let point = |share: f64, aside_m: f64| {
            let aside = aside_m
                + bows * (share * share - share)
                + 0.12 * ((share * 9.0 + winds).sin() - winds.sin());
            let along = share * long_m;
            (
                start.0 + cos * along - sin * aside,
                start.1 + sin * along + cos * aside,
            )
        };
        let half_m = |share: f64| wide_m * 0.5 * (1.0 - share * share * 0.7);
        for piece in 0..pieces {
            let (from, to) = (
                piece as f64 / pieces as f64,
                (piece + 1) as f64 / pieces as f64,
            );
            let edge = |share: f64, side: f64| on_water(point(share, side * half_m(share)));
            push_piece(
                mesh,
                [
                    edge(from, -1.0),
                    edge(from, 1.0),
                    edge(to, 1.0),
                    edge(to, -1.0),
                ],
                Vec3::Y,
                [color; 4],
            );
            if !is_near {
                continue;
            }
            // A blade to either side, trailing the way the strand is drawn.
            for side in [-1.0, 1.0] {
                let at = from + (to - from) * rng.range(0.0, 1.0);
                let (blade_sin, blade_cos) = (side * rng.range(0.35, 1.1)).sin_cos();
                let way = (
                    cos * blade_cos - sin * blade_sin,
                    sin * blade_cos + cos * blade_sin,
                );
                let blade_m = FLOATING_BLADE_M.0 * rng.range(0.6, 1.2);
                let root = point(at, 0.0);
                let out = |along: f64, aside: f64| {
                    let (along, aside) = (along * blade_m, aside * FLOATING_BLADE_M.1 * 0.5);
                    on_water((
                        root.0 + way.0 * along - way.1 * aside,
                        root.1 + way.1 * along + way.0 * aside,
                    ))
                };
                let shade = rng.range(0.8, 1.5) as f32;
                push_piece(
                    mesh,
                    [out(0.0, 0.0), out(0.4, 1.0), out(1.0, 0.0), out(0.4, -1.0)],
                    Vec3::Y,
                    [[color[0] * shade, color[1] * shade, color[2] * shade, 1.0]; 4],
                );
            }
        }
    }
}

pub(super) fn erase(render: &mut dyn RenderPort, drawn: &mut Option<Drawn>) {
    if let Some((mesh, instance)) = drawn.take() {
        let _ = render.despawn_instance(instance);
        let _ = render.destroy_mesh(mesh);
    }
}

/// Draws a mesh made in `frame`, if there is anything in it.
pub(super) fn show(
    render: &mut dyn RenderPort,
    mesh: MeshData,
    material: MaterialHandle,
    frame: &LocalFrame,
) -> Option<Drawn> {
    if mesh.indices.is_empty() {
        return None;
    }
    let mesh = render.create_mesh(mesh).ok()?;
    let at = Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
    let mut instance = InstanceDesc::new(mesh, material, at);
    instance.casts_shadows = false;
    match render.spawn_instance(instance) {
        Ok(instance) => Some((mesh, instance)),
        Err(_) => {
            let _ = render.destroy_mesh(mesh);
            None
        }
    }
}

impl KelpLayer {
    /// How many plants are near.
    pub(crate) fn count(&self) -> usize {
        self.plants.len()
    }

    /// Draws the kelp around `eye` in a sea that stands at `level_m`. Its stems are
    /// seen from under the water and from close above it.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        (sea, level_m): (&SeaDesc, f64),
        stream: Stream,
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        let (stream, toward_rad) = trails(stream);
        let has_turned = hypot(stream.0 - self.bent.0, stream.1 - self.bent.1) > BENT_ANEW;
        let place = Geodetic::from_ecef(eye);
        let looks = self.looked.is_none_or(|(from, at_s)| {
            from.distance(eye) > LOOKED_AFTER_M
                || (self.plants.is_empty()
                    && !(0.0..LOOKED_EVERY_S).contains(&(sea.seconds - at_s)))
        });
        let through = place.height_m - level_m < THROUGH_FROM_M;
        if looks {
            self.looked = Some((eye, sea.seconds));
            self.plants = if place.height_m - level_m > SEEN_FROM_M {
                Vec::new()
            } else {
                growing(place, level_m, ground_m)
            };
        }
        erase(render, &mut self.mats);
        if looks || !through || has_turned {
            erase(render, &mut self.stems);
        }
        if self.plants.is_empty() {
            return;
        }
        let Some((stem, mat)) = self.materials_in(render) else {
            return;
        };
        let level = Geodetic {
            height_m: level_m,
            ..place
        };
        let frame = LocalFrame::at(level);
        if through && self.stems.is_none() {
            self.bent = stream;
            let mut mesh = MeshData::default();
            for plant in &self.plants {
                let foot = frame.to_local(plant.foot.to_ecef());
                if foot.x.hypot(foot.z) < STEMS_WITHIN_M {
                    let tall_m = level_m - plant.foot.height_m;
                    push_stems(&mut mesh, foot.as_vec3(), tall_m, plant.seed, stream);
                }
            }
            self.stems = show(render, mesh, stem, &frame);
        }
        if self.trains.is_empty() {
            self.trains = swell_trains();
        }
        let mut ocean = Ocean::calm(0.0);
        ocean.waves = waves(&self.trains, f64::from(sea.swell_m));
        let mut mesh = MeshData::default();
        for plant in &self.plants {
            let top = Geodetic {
                height_m: level_m,
                ..plant.foot
            };
            let (east_m, north_m) = sea_map(top);
            let round = ocean.round(east_m, north_m, sea.seconds);
            let lift_m = |east: f64, south: f64| round.height_m(east, -south);
            let at = frame.to_local(top.to_ecef()).as_vec3();
            let is_near = f64::from(at.x.hypot(at.z)) < FLOATING_WITHIN_M;
            push_mat(&mut mesh, at, plant.seed, (is_near, toward_rad), &lift_m);
        }
        self.mats = show(render, mesh, mat, &frame);
    }

    /// What stems and mats are made of, made when first needed.
    fn materials_in(
        &mut self,
        render: &mut dyn RenderPort,
    ) -> Option<(MaterialHandle, MaterialHandle)> {
        if self.materials.is_none() {
            let stem = render
                .create_material(MaterialDesc {
                    roughness: 0.7,
                    double_sided: true,
                    sway_m: SWAYS_M,
                    ..MaterialDesc::default()
                })
                .ok()?;
            let mat = render
                .create_material(MaterialDesc {
                    roughness: 0.35,
                    double_sided: true,
                    depth_bias_fraction: DEPTH_BIAS_FRACTION,
                    ..MaterialDesc::default()
                })
                .ok()?;
            self.materials = Some((stem, mat));
        }
        self.materials
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eye(longitude_deg: f64, height_m: f64) -> Geodetic {
        Geodetic::from_degrees(34.0, longitude_deg, height_m)
    }

    #[test]
    fn kelp_grows_in_patches_at_some_depths_only() {
        let growing_at = |deep_m: f64| -> usize {
            (0..40)
                .map(|step| {
                    let at = eye(-118.6 - f64::from(step) * 0.004, 2.0);
                    growing(at, 0.0, &|_, _| Some(-deep_m)).len()
                })
                .sum()
        };
        assert_eq!(growing_at(3.0), 0);
        assert_eq!(growing_at(30.0), 0);
        let squares = ((MATS_WITHIN_M / SQUARE_M).ceil() * 2.0 + 1.0).powi(2) * 40.0;
        let share = growing_at(12.0) as f64 / squares;
        assert!((0.06..0.22).contains(&share), "{share}");
    }

    #[test]
    fn the_same_plants_stand_there_for_whoever_looks() {
        let floor = |_: f64, _: f64| Some(-10.0);
        let from = |longitude| {
            let plants = growing(eye(longitude, 2.0), 0.0, &floor);
            plants
                .into_iter()
                .map(|plant| plant.seed)
                .collect::<Vec<_>>()
        };
        let known = (0..60)
            .map(|step| -118.6 - f64::from(step) * 0.003)
            .find(|longitude| from(*longitude).len() > 120)
            .unwrap();
        let (here, beside) = (from(known), from(known + 0.0003));
        let shared = here.iter().filter(|seed| beside.contains(seed)).count();
        assert!(shared * 10 > here.len() * 7, "{shared} of {}", here.len());
    }

    #[test]
    fn stems_are_drawn_from_near_and_mats_from_further_up() {
        let mut ports = ClientPorts::null();
        let mut layer = KelpLayer::default();
        let sea = SeaDesc::default();
        let floor = |_: f64, _: f64| Some(-10.0);
        let at = (0..60)
            .map(|step| eye(-118.6 - f64::from(step) * 0.003, 0.0))
            .find(|at| growing(*at, 0.0, &floor).len() > 240)
            .unwrap();
        let mut look = |height_m: f64| {
            let at = Geodetic { height_m, ..at };
            layer.looked = None;
            layer.update(&mut ports, at.to_ecef(), (&sea, 0.0), (0.05, -0.05), &floor);
            (layer.stems.is_some(), layer.mats.is_some())
        };
        assert_eq!(look(-3.0), (true, true));
        assert_eq!(look(50.0), (false, true));
        assert_eq!(look(400.0), (false, false));
    }

    #[test]
    fn mats_swing_round_as_the_tide_turns() {
        // Up the coast and down it, by way of slack water.
        let lies = |runs_m_s: f64| trails((-0.7 * runs_m_s, -0.7 * runs_m_s)).1;
        let mut last = lies(0.2);
        let turned = last - lies(-0.2);
        assert!((turned.abs() - std::f64::consts::PI).abs() < 1e-9);
        for step in 1..=400 {
            let now = lies(0.2 - f64::from(step) * 0.001);
            if (0.2 - f64::from(step) * 0.001).abs() > 1e-6 {
                assert!((now - last).abs() < 0.1, "a jump at {step}");
                last = now;
            }
        }
        assert_eq!(trails((0.0, 0.0)).0, (0.0, 0.0));
    }
}
