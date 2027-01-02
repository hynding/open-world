//! The flames and the smoke of burning trees, and gas that comes out of the road.
//! Nothing of them is sent but where they are: they follow from the damage record, the
//! wind and the clock.

use super::fireball::Fireball;
use super::materials::once;
use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MAX_PLUMES, MaterialDesc, MaterialHandle, MeshData, MeshHandle,
    Plume, RenderPort,
};
use ow_weather::Weather;
use std::f32::consts::{PI, TAU};

/// How far from the eye fires are drawn with flames and smoke, in metres, and the
/// most of them, nearest first.
pub(crate) const SEEN_WITHIN_M: f64 = 1_500.0;
const MOST_FIRES: usize = 12;
/// How many tongues of flame a tree has, and how many puffs of smoke.
const TONGUES: usize = 130;
const PUFFS: usize = 34;
/// How many sides a puff has.
const SIDES: usize = 9;
/// How long a tongue leaps for, in seconds, least and most.
const LEAPS_S: (f32, f32) = (0.45, 1.0);
/// How long and how wide a tongue is, as shares of the radius of the crown.
const LONG_SHARE: (f32, f32) = (0.4, 1.1);
const WIDE_SHARE: (f32, f32) = (0.13, 0.26);
/// How far the wind bends a tongue, in metres for each metre per second and each metre
/// of its height, and how far it sways to a side, as a share of its height.
const BENDS_S: f32 = 0.06;
const SWAYS_SHARE: f32 = 0.16;
/// A tongue from its foot to its tip: how far up, how wide, the colour of the middle
/// as linear red, green and blue, and how much of what is behind it that hides. Its
/// edges hide nothing.
const TONGUE: [(f32, f32, [f32; 3], f32); 5] = [
    (0.0, 0.35, [1.0, 0.42, 0.05], 0.0),
    (0.2, 1.0, [1.6, 0.95, 0.28], 0.85),
    (0.45, 0.8, [1.5, 0.6, 0.09], 0.8),
    (0.75, 0.4, [1.2, 0.24, 0.02], 0.55),
    (1.0, 0.05, [0.7, 0.06, 0.01], 0.0),
];
/// How long smoke is seen, in seconds, how fast it rises, in metres per second, and
/// the share of the wind's speed it goes with.
const SMOKE_S: f32 = 13.0;
const RISES_M_S: f32 = 2.3;
const DRIFTS_SHARE: f32 = 0.55;
/// How large a puff is where it leaves and in the end, as shares of the radius of the
/// crown.
const PUFF_SHARE: (f32, f32) = (0.6, 1.9);
/// How dark smoke is, and how much of what is behind the middle of a fresh puff it
/// hides.
const SMOKE: f32 = 0.1;
const SMOKE_HIDES: f32 = 0.7;
/// How light smoke is at night, as a share of by day, and how high the sun is when
/// it is night and when it is day, in radians.
const NIGHT_SHARE: f32 = 0.12;
const NIGHT_TO_DAY_RAD: (f64, f64) = (-0.12, 0.12);

/// How light the smoke of a burning car is, as a share of that of a tree, and how large its
/// fire is when there are flames, in metres.
const CAR_SMOKE: f32 = 0.35;
const SMOULDERS_BELOW_M: f32 = 0.32;
const LEAST_SMOKE_M: f32 = 0.5;
/// How much wider than its flames the smoke of a car is, and how much of what is behind it that
/// hides: what burns there is rubber and oil.
const CAR_SMOKES: f32 = 1.5;
const CAR_SMOKE_HIDES: f32 = 0.95;

/// How wide a flame of gas is, as a share of the radius it is drawn with.
const GAS_WIDE_SHARE: f32 = 0.34;
/// How light the air over gas that leaks looks by day, how much of what is behind it that
/// hides, how many wisps of it there are, how long one is seen, in seconds, and how large
/// it gets, in metres.
const WISP: f32 = 0.75;
const WISP_HIDES: f32 = 0.16;
const WISPS: usize = 16;
const WISP_S: f32 = 2.6;
const WISP_M: f32 = 0.55;
/// The same of the smoke of food that cooks.
const COOKING_HIDES: f32 = 2.4;
/// How much more of what is behind it steam hides than gas does.
const STEAM_HIDES: f32 = 2.8;

/// What burns, or does not yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Burns {
    /// A tree.
    Tree,
    /// A car, with black smoke; only that while it is small.
    Car,
    /// Gas, with a clear flame.
    Gas,
    /// Gas that does not burn: only the air trembles over it.
    Unlit,
    /// Nothing: steam comes out of a broken engine.
    Engine,
    /// Nothing either: food cooks, and a little smoke and hot air rise from it.
    Grill,
}

/// Something on fire, as it is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Fire {
    /// What it is.
    pub(crate) burns: Burns,
    /// The middle of its crown, or where gas comes out, in Earth-centred metres.
    pub(crate) crown: DVec3,
    /// How wide its crown is from the middle, or a third of how high gas burns, in metres.
    pub(crate) radius_m: f32,
}

/// How near a fire has to be for the hot air over it to be seen, in metres.
const TREMBLES_WITHIN_M: f64 = 450.0;
/// How wide the hot air over a burning tree is and how high it rises over the middle of the
/// crown, as shares of the radius of that, with so many metres more.
const TREE_AIR_SHARE: (f32, f64) = (1.0, 5.0);
const TREE_AIR_MORE_M: f64 = 5.0;
/// The same over a flame of gas, as shares of the radius it is drawn with, and over gas that
/// does not burn, in metres.
const GAS_AIR_SHARE: (f32, f64) = (0.5, 6.0);
const LEAK_AIR_M: (f32, f64) = (0.5, 1.6);
/// How high hot air rises over food that cooks, in metres.
const GRILL_AIR_M: f64 = 2.2;
/// How far the wind bends hot air over, in metres for each metre per second and each metre up.
const AIR_BENDS_S: f64 = 0.08;

/// The order of two things by how far off they are, in metres, with what burns before what only
/// cooks.
fn fire_first(one: (f64, &Fire), other: (f64, &Fire)) -> std::cmp::Ordering {
    let cooks = |fire: &Fire| fire.burns == Burns::Grill;
    (cooks(one.1).cmp(&cooks(other.1))).then(one.0.total_cmp(&other.0))
}

/// The hot air over the fires nearest an eye, those first.
pub(crate) fn plumes_over(
    fires: &[Fire],
    eye: DVec3,
    weather: Option<&Weather>,
) -> [Plume; MAX_PLUMES] {
    // What burns goes before what only cooks.
    let mut near: Vec<(f64, &Fire)> = fires
        .iter()
        .filter(|fire| fire.burns != Burns::Engine)
        .map(|fire| (fire.crown.distance(eye), fire))
        .filter(|(away_m, _)| *away_m < TREMBLES_WITHIN_M)
        .collect();
    near.sort_by(|a, b| fire_first((a.0, a.1), (b.0, b.1)));
    let mut plumes = [Plume::NONE; MAX_PLUMES];
    for (plume, (_, fire)) in plumes.iter_mut().zip(near) {
        let radius_m = f64::from(fire.radius_m);
        let (wide_m, high_m) = match fire.burns {
            Burns::Tree => (
                fire.radius_m * TREE_AIR_SHARE.0,
                radius_m * TREE_AIR_SHARE.1 + TREE_AIR_MORE_M,
            ),
            Burns::Gas => (fire.radius_m * GAS_AIR_SHARE.0, radius_m * GAS_AIR_SHARE.1),
            Burns::Car => (fire.radius_m, radius_m * GAS_AIR_SHARE.1),
            Burns::Unlit | Burns::Engine => LEAK_AIR_M,
            Burns::Grill => (fire.radius_m, GRILL_AIR_M),
        };
        let (east, north) = weather.map_or((0.0, 0.0), |it| (it.wind_east_m_s, it.wind_north_m_s));
        let bends = AIR_BENDS_S * high_m;
        let frame = LocalFrame::at_ecef(fire.crown);
        *plume = Plume {
            foot: fire.crown,
            top: frame.to_world(DVec3::new(east * bends, high_m, -north * bends)),
            wide_m,
        };
    }
    plumes
}

/// The flames and the smoke there are.
#[derive(Debug, Default)]
pub(crate) struct FlameLayer {
    drawn: Vec<(MeshHandle, InstanceHandle)>,
    /// What went off of late.
    fireballs: Vec<Fireball>,
    material: Option<MaterialHandle>,
}

/// How far through its time something is that begins again every `every_s` seconds,
/// 0 to 1, from where it was at the start.
fn through(seconds: f64, every_s: f32, from: f32) -> f32 {
    (seconds / f64::from(every_s) + f64::from(from)).rem_euclid(1.0) as f32
}

/// Always the same numbers for a fire, whoever looks.
fn rng_of(fire: &Fire) -> SeededRng {
    let whole = |metres: f64| (metres * 4.0).floor() as i64 as u64;
    SeededRng::new(whole(fire.crown.x) ^ whole(fire.crown.y).rotate_left(21))
        .fork(whole(fire.crown.z))
}

/// One flat piece that faces the eye, with how far from the eye it is, in metres.
pub(crate) type Piece = (f32, MeshData);

/// The two ways across a piece at `at` that faces an eye at `eye`: to its right and up.
pub(crate) fn across(at: Vec3, eye: Vec3) -> (Vec3, Vec3) {
    let towards = (eye - at).normalize_or(Vec3::Z);
    let right = Vec3::Y.cross(towards).normalize_or(Vec3::X);
    (right, towards.cross(right))
}

/// The tongues of flame about a crown, in metres east, up and south of its middle, as
/// they look from `eye`.
fn flames(fire: &Fire, eye: Vec3, wind: Vec3, seconds: f64) -> Vec<Piece> {
    let mut rng = rng_of(fire);
    let radius = fire.radius_m;
    let one = |_| {
        let mut share = || rng.next_f64() as f32;
        let (turn, up, from) = (share() * TAU, share() * 1.6 - 0.8, share());
        let every_s = LEAPS_S.0 + (LEAPS_S.1 - LEAPS_S.0) * share();
        let long = LONG_SHARE.0 + (LONG_SHARE.1 - LONG_SHARE.0) * share();
        let wide = WIDE_SHARE.0 + (WIDE_SHARE.1 - WIDE_SHARE.0) * share();
        let out = share().sqrt() * (1.0 - up * up).max(0.1).sqrt();
        let age = through(seconds, every_s, from);
        // It leaps up, comes off the leaves and goes out.
        let size = (age * PI).sin();
        let height = radius * long * (0.35 + 0.65 * size);
        let foot = match fire.burns {
            Burns::Tree => {
                Vec3::new(turn.cos() * out, up * 0.7 + age * 0.45, turn.sin() * out) * radius
            }
            // Out of the windows and the engine, and up.
            Burns::Car => {
                Vec3::new(turn.cos() * out, age * 0.9 + up * 0.25, turn.sin() * out) * radius
            }
            // Out of one hole, and up.
            Burns::Gas | Burns::Unlit | Burns::Engine | Burns::Grill => {
                let spreads = GAS_WIDE_SHARE * (0.3 + age);
                Vec3::new(
                    turn.cos() * out * spreads,
                    age * 1.9,
                    turn.sin() * out * spreads,
                ) * radius
            }
        };
        let (right, _) = across(foot, eye);
        let mut mesh = MeshData::default();
        for (high, broad, color, hides) in TONGUE {
            let sways = ((high * 1.3 - age * 2.0 + from) * TAU).sin() * SWAYS_SHARE * high;
            let middle = foot
                + Vec3::Y * (high * height)
                + right * (sways * height)
                + wind * (BENDS_S * height * high * high);
            let half = right * (radius * wide * broad * (0.4 + 0.6 * size));
            for (at, hides) in [
                (middle - half, 0.0),
                (middle, hides * size),
                (middle + half, 0.0),
            ] {
                mesh.positions.push(at.to_array());
                mesh.colors.push([color[0], color[1], color[2], hides]);
            }
        }
        for row in 0..TONGUE.len() as u32 - 1 {
            for side in 0..2 {
                let (low, high) = (row * 3 + side, row * 3 + side + 3);
                mesh.indices
                    .extend([low, low + 1, high + 1, low, high + 1, high]);
            }
        }
        (foot.distance(eye), mesh)
    };
    (0..TONGUES).map(one).collect()
}

/// How light smoke is with the sun so high, in radians, as a share of by day.
pub(crate) fn lit(sun_rad: f64) -> f32 {
    let (night, day) = NIGHT_TO_DAY_RAD;
    let share = ((sun_rad - night) / (day - night)).clamp(0.0, 1.0) as f32;
    NIGHT_SHARE + (1.0 - NIGHT_SHARE) * share
}

/// The smoke over a crown, in the same axes, `lit` as a share of by day.
fn smoke(fire: &Fire, eye: Vec3, wind: Vec3, seconds: f64, lit: f32) -> Vec<Piece> {
    let mut rng = rng_of(fire).fork(1);
    let radius = fire.radius_m;
    let one = |number| {
        let mut share = || rng.next_f64() as f32;
        let age = through(seconds, SMOKE_S, number as f32 / PUFFS as f32);
        let gone_s = age * SMOKE_S;
        let aside = Vec3::new(share() - 0.5, 0.0, share() - 0.5) * (radius * (1.0 + age * 1.6));
        let at = aside
            + Vec3::Y * (radius * 0.7 + RISES_M_S * gone_s * (0.8 + 0.4 * share()))
            + wind * (DRIFTS_SHARE * gone_s);
        let size = radius * (PUFF_SHARE.0 + (PUFF_SHARE.1 - PUFF_SHARE.0) * age.sqrt());
        let thick = if fire.burns == Burns::Car {
            CAR_SMOKE_HIDES
        } else {
            SMOKE_HIDES
        };
        let hides = thick * (1.0 - age).powf(1.5) * (age * 12.0).min(1.0);
        let grey = lit * SMOKE * (0.7 + 0.6 * share()) * (1.0 + age);
        puff(at, eye, size, [grey, grey, grey * 1.04, hides], &mut share)
    };
    (0..PUFFS).map(one).collect()
}

/// The wisps over gas that does not burn or an engine that steams, `lit` as a share of by day.
fn wisps(fire: &Fire, eye: Vec3, wind: Vec3, seconds: f64, lit: f32) -> Vec<Piece> {
    let mut rng = rng_of(fire).fork(2);
    let one = |number| {
        let mut share = || rng.next_f64() as f32;
        let age = through(seconds, WISP_S, number as f32 / WISPS as f32);
        let gone_s = age * WISP_S;
        let at = Vec3::new(share() - 0.5, 0.0, share() - 0.5) * (0.4 + age)
            + Vec3::Y * (0.1 + gone_s * (0.9 + 0.5 * share()))
            + wind * (DRIFTS_SHARE * gone_s);
        let thick = match fire.burns {
            Burns::Engine => STEAM_HIDES,
            Burns::Grill => COOKING_HIDES,
            _ => 1.0,
        };
        let hides = thick * WISP_HIDES * (1.0 - age) * (age * 8.0).min(1.0);
        let grey = lit * WISP;
        let size = WISP_M * (0.3 + 0.7 * age.sqrt());
        puff(at, eye, size, [grey, grey, grey, hides], &mut share)
    };
    (0..WISPS).map(one).collect()
}

/// A round piece at `at` that faces the eye, thinning out to its ragged edge.
pub(crate) fn puff(
    at: Vec3,
    eye: Vec3,
    size_m: f32,
    color: [f32; 4],
    share: &mut impl FnMut() -> f32,
) -> Piece {
    let (right, up) = across(at, eye);
    let [red, green, blue, _] = color;
    let mut mesh = MeshData::default();
    mesh.positions.push(at.to_array());
    mesh.colors.push(color);
    for side in 0..SIDES {
        let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
        let far = size_m * (0.75 + 0.5 * share());
        mesh.positions
            .push((at + (right * cos + up * sin) * far).to_array());
        mesh.colors.push([red, green, blue, 0.0]);
        let side = side as u32;
        mesh.indices
            .extend([0, side + 1, (side + 1) % SIDES as u32 + 1]);
    }
    (at.distance(eye), mesh)
}

/// The pieces as one mesh, the furthest from the eye first, as what is seen through
/// has to be drawn.
pub(crate) fn as_one(mut pieces: Vec<Piece>) -> MeshData {
    pieces.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut whole = MeshData::default();
    for (_, piece) in pieces {
        let first = whole.positions.len() as u32;
        whole
            .indices
            .extend(piece.indices.iter().map(|index| first + index));
        whole.positions.extend(piece.positions);
        whole.colors.extend(piece.colors);
    }
    whole.normals = vec![[0.0, 1.0, 0.0]; whole.positions.len()];
    whole
}

/// Where the eye is from the middle of something, in metres east, up and south of it.
fn seen_from(middle: DVec3, eye: DVec3) -> Vec3 {
    LocalFrame::at(Geodetic::from_ecef(middle))
        .to_local(eye)
        .as_vec3()
}

impl FlameLayer {
    /// What both flames and smoke are made of, made when first needed.
    fn material(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        once(
            &mut self.material,
            render,
            MaterialDesc {
                base_color: [1.0; 4],
                unlit: true,
                double_sided: true,
                alpha_blend: true,
                ..MaterialDesc::default()
            },
        )
    }

    /// Something went off at a place in Earth-centred metres with so many joules,
    /// `seconds` after the start.
    pub(crate) fn goes_off(&mut self, middle: DVec3, energy_j: f32, seconds: f64) {
        self.fireballs
            .push(Fireball::new(middle, energy_j, seconds));
    }

    /// How many blasts are still to be seen.
    pub(crate) fn fireballs(&self) -> usize {
        self.fireballs.len()
    }

    /// Shows `fires` near `eye` as they are `seconds` after the start in a weather,
    /// with the sun `sun_rad` up, in radians.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        fires: &[Fire],
        eye: DVec3,
        (seconds, calm): (f64, bool),
        weather: Option<&Weather>,
        sun_rad: f64,
    ) {
        let render = ports.render.as_mut();
        for (mesh, instance) in self.drawn.drain(..) {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        let mut near: Vec<(f64, Fire)> = fires
            .iter()
            .map(|fire| (fire.crown.distance(eye), *fire))
            .filter(|(away_m, _)| *away_m < SEEN_WITHIN_M)
            .collect();
        self.fireballs.retain(|ball| !ball.is_over(seconds));
        if near.is_empty() && self.fireballs.is_empty() {
            return;
        }
        near.sort_by(|a, b| fire_first((a.0, &a.1), (b.0, &b.1)));
        near.truncate(MOST_FIRES);
        let Some(material) = self.material(render) else {
            return;
        };
        let wind = weather.map_or(Vec3::ZERO, |weather| {
            Vec3::new(
                weather.wind_east_m_s as f32,
                0.0,
                -weather.wind_north_m_s as f32,
            )
        });
        let light = lit(sun_rad);
        let mut shown: Vec<(DVec3, Vec<Piece>)> = Vec::new();
        for (_, fire) in near {
            let from = seen_from(fire.crown, eye);
            let pieces = match fire.burns {
                Burns::Tree => {
                    let mut pieces = smoke(&fire, from, wind, seconds, light);
                    pieces.extend(flames(&fire, from, wind, seconds));
                    pieces
                }
                Burns::Car => {
                    let mut pieces = smoke(
                        &Fire {
                            radius_m: (fire.radius_m * CAR_SMOKES).max(LEAST_SMOKE_M),
                            ..fire
                        },
                        from,
                        wind,
                        seconds,
                        light * CAR_SMOKE,
                    );
                    if fire.radius_m > SMOULDERS_BELOW_M {
                        pieces.extend(flames(&fire, from, wind, seconds));
                    }
                    pieces
                }
                Burns::Gas => flames(&fire, from, wind, seconds),
                Burns::Unlit | Burns::Engine | Burns::Grill => {
                    wisps(&fire, from, wind, seconds, light)
                }
            };
            shown.push((fire.crown, pieces));
        }
        for ball in &self.fireballs {
            let from = seen_from(ball.middle, eye);
            shown.push((ball.middle, ball.pieces(from, wind, seconds, (light, calm))));
        }
        for (middle, pieces) in shown {
            let frame = LocalFrame::at(Geodetic::from_ecef(middle));
            let at = Transform::from_translation(frame.origin)
                .with_rotation(frame.orientation().as_quat());
            let Ok(mesh) = render.create_mesh(as_one(pieces)) else {
                continue;
            };
            let mut instance = InstanceDesc::new(mesh, material, at);
            instance.casts_shadows = false;
            match render.spawn_instance(instance) {
                Ok(instance) => self.drawn.push((mesh, instance)),
                Err(_) => {
                    let _ = render.destroy_mesh(mesh);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fire(east: f64) -> Fire {
        Fire {
            burns: Burns::Tree,
            crown: Geodetic::from_degrees(34.0 + east * 1e-5, -118.5, 12.0).to_ecef(),
            radius_m: 3.0,
        }
    }

    #[test]
    fn the_air_trembles_over_the_nearest_fires_and_leans_with_the_wind() {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 30.0));
        let fire = |south_m: f64, burns| Fire {
            burns,
            crown: frame.to_world(DVec3::new(0.0, 6.0, south_m)),
            radius_m: 3.0,
        };
        let mut fires: Vec<Fire> = (1..=6)
            .rev()
            .map(|number| fire(f64::from(number) * 20.0, Burns::Tree))
            .collect();
        fires.push(fire(5.0, Burns::Engine));
        let wind = Weather {
            wind_east_m_s: 5.0,
            ..Weather::fair()
        };
        let plumes = plumes_over(&fires, frame.origin, Some(&wind));
        for (number, plume) in (1..).zip(&plumes) {
            assert!(plume.is_there());
            let (foot, top) = (frame.to_local(plume.foot), frame.to_local(plume.top));
            assert!((foot.z - f64::from(number) * 20.0).abs() < 1e-3);
            assert!(top.y > foot.y + 10.0 && top.x > foot.x + 2.0);
        }
        // A grill close by does not take the place of a fire farther off.
        let mut both = vec![fire(3.0, Burns::Grill)];
        both.extend(&fires[..3]);
        let plumes = plumes_over(&both, frame.origin, None);
        let last = frame.to_local(plumes[3].foot);
        assert!((last.z - 3.0).abs() < 1e-3, "{last:?}");
        let far = [fire(900.0, Burns::Gas)];
        assert!(!plumes_over(&far, frame.origin, None)[0].is_there());
    }

    #[test]
    fn flames_are_about_the_crown_and_smoke_goes_up_and_downwind() {
        let wind = Vec3::new(5.0, 0.0, 0.0);
        for seconds in [0.0, 3.3, 100.7] {
            let eye = Vec3::new(0.0, -10.0, 30.0);
            let flames = as_one(flames(&fire(0.0), eye, wind, seconds));
            for at in &flames.positions {
                let away = Vec3::from_array(*at).length();
                assert!(away < 8.0, "a flame {away} m from the crown");
            }
            let smoke = as_one(smoke(&fire(0.0), eye, wind, seconds, 1.0));
            let most = |axis: usize| {
                smoke
                    .positions
                    .iter()
                    .map(|at| at[axis])
                    .fold(0.0, f32::max)
            };
            assert!((20.0..60.0).contains(&most(1)), "{} m up", most(1));
            assert!(most(0) > 20.0, "{} m downwind", most(0));
        }
    }

    #[test]
    fn gas_burns_upward_out_of_one_place_and_trembles_before() {
        let gas = |burns| Fire {
            burns,
            radius_m: 1.1,
            ..fire(0.0)
        };
        let eye = Vec3::new(0.0, 1.0, 15.0);
        let flame = as_one(flames(&gas(Burns::Gas), eye, Vec3::ZERO, 7.3));
        let high = flame.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        assert!((2.0..4.5).contains(&high), "{high} m high");
        for at in flame.positions.iter().filter(|at| at[1] < 0.5) {
            assert!(at[0].hypot(at[2]) < 0.8, "{at:?} is not over the hole");
        }
        let air = as_one(wisps(&gas(Burns::Unlit), eye, Vec3::ZERO, 7.3, 1.0));
        assert!(air.colors.iter().all(|color| color[3] <= WISP_HIDES));
        assert!(air.positions.iter().all(|at| at[1] < 5.0));
    }

    #[test]
    fn the_nearest_fires_are_drawn_and_none_once_they_are_out() {
        let mut ports = ClientPorts::null();
        let mut layer = FlameLayer::default();
        let fires: Vec<Fire> = (0..20).map(|number| fire(f64::from(number))).collect();
        let eye = fires[0].crown;
        layer.update(&mut ports, &fires, eye, (1.0, false), None, 0.5);
        assert_eq!(layer.drawn.len(), MOST_FIRES);
        layer.update(&mut ports, &[], eye, (1.1, false), None, 0.5);
        assert!(layer.drawn.is_empty());
    }
}
