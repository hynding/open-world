//! Lightning as it is seen: the stroke itself, and how much of the sky it lights up.
//!
//! The strokes are those of `ow_weather::strikes`, which the sound of thunder goes by too, so
//! each flash has its own thunder after it, the later the farther off it is.

use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_weather::{Strike, Weather, strikes_where};

/// How far off strokes are seen, in metres.
const SEEN_WITHIN_M: f64 = 32_000.0;
/// How long one lasts, in seconds.
const LASTS_S: f64 = 0.7;
/// How high the clouds are that they come out of, in metres above the sea.
const FROM_M: f64 = 1_450.0;
/// Into how many parts one is broken from there to the ground, and how far each corner is
/// off the straight way, as a share of the whole.
const PARTS: usize = 26;
const JAGGED: f64 = 0.022;
/// How many branches it has, how many parts they have, and how much thinner they are.
const BRANCHES: usize = 5;
const BRANCH_PARTS: usize = 9;
const BRANCH_THIN: f64 = 0.45;
/// How wide the stroke and the glow round it are, in radians as they are seen, and how much
/// each hides of what is behind.
const CORE: (f64, f32) = (0.0030, 1.0);
const GLOW: (f64, f32) = (0.022, 0.30);
/// The least wide the stroke is, in metres.
const CORE_M: f64 = 0.25;
/// The colour of each, linear.
const CORE_COLOR: [f32; 3] = [1.0, 1.0, 1.0];
const GLOW_COLOR: [f32; 3] = [0.62, 0.70, 1.0];
/// How far off one is still drawn before the rain hides it, as a share of how far one sees:
/// lightning is seen through more rain than a hill is.
const THROUGH_RAIN: f64 = 7.0;
/// How far off a stroke lights up all of the sky, in metres, and half of it.
const LIGHTS_ALL_M: f64 = 1_500.0;
const LIGHTS_HALF_M: f64 = 6_000.0;
/// How much brighter than its share of the sky the stroke itself is.
const STROKE_SHOWS: f32 = 2.2;
/// How long it takes with calm lights to come and to go, in seconds, and how bright the
/// stroke is then. The sky does not flash.
const CALM_S: f64 = 1.6;
const CALM_SHOWS: f32 = 0.6;
/// How much is seen of it in steps, so that it is not made anew every frame.
const STEPS: f32 = 12.0;

/// One that is drawn.
#[derive(Debug)]
struct Drawn {
    strike: Strike,
    mesh: MeshHandle,
    material: MaterialHandle,
    instance: InstanceHandle,
    step: i32,
}

/// The lightning round the eye.
#[derive(Debug, Default)]
pub(super) struct Bolts {
    drawn: Vec<Drawn>,
    /// How much of the sky is lit up, 0 to 1.
    flash: f32,
    count: u64,
    last_s: Option<f64>,
    struck_m: Option<f64>,
}

/// How bright a stroke is so long after it began, 0 to 1: it strikes a few times
/// over within a moment, and dies away.
fn flicker(strike: &Strike, after_s: f64) -> f32 {
    if !(0.0..LASTS_S).contains(&after_s) {
        return 0.0;
    }
    let mut rng = SeededRng::new(strike.seed).fork(1);
    let mut bright = (-after_s / 0.09).exp();
    let mut at_s = 0.0;
    for _ in 0..3 {
        at_s += rng.range(0.07, 0.19);
        let again = rng.range(0.35, 0.9);
        if after_s >= at_s {
            bright += again * (-(after_s - at_s) / 0.07).exp();
        }
    }
    bright.min(1.0) as f32
}

/// The same with calm lights: once, and slowly.
fn calm(after_s: f64) -> f32 {
    if !(0.0..CALM_S).contains(&after_s) {
        return 0.0;
    }
    let share = after_s / CALM_S;
    (share * std::f64::consts::PI).sin() as f32 * CALM_SHOWS
}

/// How much of the sky a stroke so far off lights up.
fn lights(away_m: f64) -> f64 {
    let over = ((away_m - LIGHTS_ALL_M) / (LIGHTS_HALF_M - LIGHTS_ALL_M)).max(0.0);
    1.0 / (1.0 + over * over)
}

/// The corners of a jagged way from `from` to `to`.
fn way(rng: &mut SeededRng, from: DVec3, to: DVec3, parts: usize, jagged_m: f64) -> Vec<DVec3> {
    let mut aside = DVec3::ZERO;
    (0..=parts)
        .map(|part| {
            let t = part as f64 / parts as f64;
            // It wanders, and is tied to both ends.
            let mut swing = || rng.range(-1.0, 1.0) * jagged_m;
            aside = aside * 0.72 + DVec3::new(swing(), swing() * 0.3, swing());
            from + (to - from) * t + aside * (t * (1.0 - t) * 4.0).sqrt()
        })
        .collect()
}

/// Adds a band along a way that faces the eye.
fn band(
    mesh: &mut MeshData,
    way: &[DVec3],
    eye: DVec3,
    wide_m: f64,
    ([red, green, blue], hides): ([f32; 3], f32),
    thins: bool,
) {
    let first = mesh.positions.len() as u32;
    let last = way.len().saturating_sub(1);
    for (index, at) in way.iter().enumerate() {
        let before = way.get(index.saturating_sub(1)).copied().unwrap_or(*at);
        let after = way.get(index + 1).copied().unwrap_or(*at);
        let across = (after - before).cross(*at - eye).normalize_or(DVec3::X);
        let left = if thins {
            1.0 - 0.8 * index as f64 / last.max(1) as f64
        } else {
            1.0
        };
        // Solid along the middle and nothing at the edges, for the glow.
        for (side, shows) in [(-1.0, 0.0), (0.0, 1.0), (1.0, 0.0)] {
            let place = *at + across * (side * wide_m * left);
            mesh.positions.push(place.as_vec3().to_array());
            mesh.normals.push([0.0, 1.0, 0.0]);
            mesh.colors.push([red, green, blue, hides * shows]);
        }
        if index < last {
            let row = first + index as u32 * 3;
            for side in 0..2 {
                let (a, b) = (row + side, row + side + 1);
                mesh.indices.extend([a, b, b + 3, a, b + 3, a + 3]);
            }
        }
    }
}

/// The stroke in a frame at its foot, for an eye in the same frame.
fn stroke(strike: &Strike, eye: DVec3, tall_m: f64) -> MeshData {
    let mut rng = SeededRng::new(strike.seed);
    let lean = DVec3::new(rng.range(-0.25, 0.25), 1.0, rng.range(-0.25, 0.25)) * tall_m;
    let main = way(&mut rng, lean, DVec3::ZERO, PARTS, tall_m * JAGGED);
    let mut ways = vec![(main.clone(), 1.0)];
    for _ in 0..BRANCHES {
        let from = main
            .get(rng.range(2.0, PARTS as f64 * 0.7) as usize)
            .copied()
            .unwrap_or(lean);
        let long_m = tall_m * rng.range(0.12, 0.34);
        let out = DVec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-0.9, -0.3),
            rng.range(-1.0, 1.0),
        )
        .normalize_or(DVec3::Y * -1.0);
        let to = from + out * long_m;
        let branch = way(&mut rng, from, to, BRANCH_PARTS, long_m * JAGGED * 2.0);
        ways.push((branch, BRANCH_THIN));
    }
    let away_m = eye.length();
    let mut mesh = MeshData::default();
    for (way, share) in &ways {
        let is_branch = *share < 1.0;
        for ((wide_rad, hides), color) in [(GLOW, GLOW_COLOR), (CORE, CORE_COLOR)] {
            let wide_m = (wide_rad * away_m).max(CORE_M) * share;
            band(&mut mesh, way, eye, wide_m, (color, hides), is_branch);
        }
    }
    mesh
}

impl Bolts {
    /// How much of the sky is lit up by those there are, 0 to 1.
    pub(super) fn flash(&self) -> f32 {
        self.flash
    }

    /// How far off one struck since the last frame, in metres, if any did.
    pub(super) fn struck_m(&self) -> Option<f64> {
        self.struck_m
    }

    /// How many have been seen.
    pub(super) fn count(&self) -> u64 {
        self.count
    }

    /// Shows the lightning of a weather at a moment of the time everyone shares, in seconds,
    /// to an eye at `eye`, in Earth-centred metres. `is_calm` has the sky not flash.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        weather: Option<&Weather>,
        now_s: f64,
        is_calm: bool,
    ) {
        let render = ports.render.as_mut();
        let lasts_s = if is_calm { CALM_S } else { LASTS_S };
        let since_s = self.last_s.replace(now_s).unwrap_or(now_s);
        let strikes = weather
            .filter(|weather| weather.most_lightning_per_min() > 0.0)
            .map_or_else(Vec::new, |weather| {
                let place = Geodetic::from_ecef(eye);
                strikes_where(
                    (place.latitude_rad, place.longitude_rad),
                    SEEN_WITHIN_M,
                    weather.most_lightning_per_min(),
                    |east_m, north_m| weather.lightning_at(east_m, north_m),
                    (now_s - lasts_s, now_s),
                )
            });
        let bright = |strike: &Strike| {
            let after_s = now_s - strike.at_s;
            let bright = if is_calm {
                calm(after_s)
            } else {
                flicker(strike, after_s)
            };
            bright * strike.strength as f32
        };
        self.drawn.retain(|drawn| {
            let stays = strikes
                .iter()
                .any(|strike| strike.seed == drawn.strike.seed);
            if !stays {
                let _ = render.despawn_instance(drawn.instance);
                let _ = render.destroy_material(drawn.material);
                let _ = render.destroy_mesh(drawn.mesh);
            }
            stays
        });
        self.flash = 0.0;
        self.struck_m = None;
        let sees_m = weather.map_or(0.0, |weather| weather.visibility_m) * THROUGH_RAIN;
        for strike in &strikes {
            let foot = Geodetic::new(strike.latitude_rad, strike.longitude_rad, 0.0);
            let away_m = foot.to_ecef().distance(eye);
            let bright = bright(strike);
            if !is_calm {
                self.flash = self.flash.max(bright * lights(away_m) as f32);
            }
            if strike.at_s >= since_s {
                self.count += 1;
                self.struck_m = Some(away_m);
            }
            let shows = bright
                * STROKE_SHOWS
                * (1.0 - (away_m / sees_m.max(1.0)).powi(2)).clamp(0.0, 1.0) as f32;
            Self::show(&mut self.drawn, render, strike, foot, eye, shows);
        }
    }

    fn show(
        drawn: &mut Vec<Drawn>,
        render: &mut dyn RenderPort,
        strike: &Strike,
        foot: Geodetic,
        eye: DVec3,
        shows: f32,
    ) {
        let step = (shows.clamp(0.0, 1.0) * STEPS).round() as i32;
        let color = [1.0, 1.0, 1.0, step as f32 / STEPS];
        let look = MaterialDesc {
            base_color: color,
            unlit: true,
            double_sided: true,
            alpha_blend: true,
            beyond_fog: true,
            ..MaterialDesc::default()
        };
        if let Some(there) = drawn
            .iter_mut()
            .find(|there| there.strike.seed == strike.seed)
        {
            if there.step != step
                && render
                    .set_material_look(there.material, color, look.roughness)
                    .is_ok()
            {
                there.step = step;
            }
            return;
        }
        if step == 0 {
            return;
        }
        let frame = LocalFrame::at(foot);
        let mesh = stroke(strike, frame.to_local(eye), FROM_M);
        let at = Transform::from_translation(frame.to_world(DVec3::ZERO))
            .with_rotation(frame.orientation().as_quat());
        let made = render.create_mesh(mesh).and_then(|mesh| {
            let material = render.create_material(look)?;
            let mut desc = InstanceDesc::new(mesh, material, at);
            desc.casts_shadows = false;
            Ok((mesh, material, render.spawn_instance(desc)?))
        });
        if let Ok((mesh, material, instance)) = made {
            drawn.push(Drawn {
                strike: *strike,
                mesh,
                material,
                instance,
                step,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn storm() -> Weather {
        Weather {
            lightning_per_min: 6.0,
            visibility_m: 1_500.0,
            ..Weather::fair()
        }
    }

    fn watch(is_calm: bool) -> (u64, f32, usize) {
        let mut ports = ClientPorts::null();
        let mut bolts = Bolts::default();
        let eye = Geodetic::from_degrees(34.02, -118.5, 5.0).to_ecef();
        let (mut brightest, mut most) = (0.0_f32, 0);
        for frame in 0..6_000 {
            let now_s = 500.0 + f64::from(frame) / 60.0;
            bolts.update(&mut ports, eye, Some(&storm()), now_s, is_calm);
            brightest = brightest.max(bolts.flash());
            most = most.max(ports.render.stats().instances);
        }
        bolts.update(&mut ports, eye, None, 601.0, is_calm);
        assert_eq!(ports.render.stats().instances, 0);
        (bolts.count(), brightest, most)
    }

    #[test]
    fn a_storm_flashes_and_leaves_nothing_behind() {
        let (count, brightest, most) = watch(false);
        assert!(count > 10, "{count}");
        assert!(brightest > 0.4, "{brightest}");
        assert!(most > 0);
    }

    #[test]
    fn with_calm_lights_the_sky_never_flashes() {
        let (count, brightest, most) = watch(true);
        assert!(count > 10 && most > 0);
        assert_eq!(brightest, 0.0);
        // Nor does the stroke come at once.
        assert!((0..60).all(|frame| {
            let at = f64::from(frame) / 60.0;
            (calm(at + 1.0 / 60.0) - calm(at)).abs() < 0.05
        }));
    }

    #[test]
    fn a_stroke_is_a_sound_mesh_from_the_clouds_to_the_ground() {
        let strike = Strike {
            at_s: 0.0,
            latitude_rad: 0.59,
            longitude_rad: -2.07,
            strength: 1.0,
            seed: 7,
        };
        let mesh = stroke(&strike, DVec3::new(900.0, 2.0, 100.0), FROM_M);
        assert!(mesh.validate().is_ok());
        let bounds = mesh.bounds().expect("it has corners");
        assert!(bounds.max.y > 1_300.0 && bounds.min.y.abs() < 40.0);
    }
}
