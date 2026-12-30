//! Rain that comes or has gone by, drawn as grey curtains under the cloud far off.
//!
//! The weather says how hard it rains so many metres toward where it comes from and where it
//! goes to. Where that is harder than nearer by, a curtain hangs from the height of the clouds
//! down to the ground, right across the way the weather comes: thin where it drizzles, dark
//! where it pours, and in streaks.

use super::clouds::{HEIGHT_M, tint};
use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort,
};
use ow_port_telemetry::Severity;
use ow_sky::SkyLight;
use ow_weather::{FAR_RAIN_M, FarRain, Weather};

/// How far a curtain reaches to either side, in metres, and of how many strips it is made.
const REACHES_M: f64 = 48_000.0;
const STRIPS: usize = 160;
/// How high over the ground its rows are as a share of the height of the clouds, and how much
/// of it shows there: it goes on into the cloud.
const ROWS: [(f64, f32); 5] = [
    (-0.1, 0.7),
    (0.3, 0.85),
    (0.8, 1.0),
    (1.0, 1.0),
    (1.15, 0.0),
];
/// The most a curtain hides of what is behind it, and how much more rain than nearer by makes
/// it hide about two thirds of that, in millimetres per hour.
const HIDES: f64 = 0.92;
const RAIN_MM_H: f64 = 0.5;
/// The least that the thinnest streak shows of what the thickest does.
const THINNEST: f64 = 0.2;
/// How far the wind has carried the rain aside by the ground, as a share of how far it fell.
const SLANTS: f64 = 0.5;
/// How dark a curtain is next to a cloud in the same light, and next to the haze it hangs in.
const DARK: f32 = 0.38;
/// How far off haze has taken half of its darkness away, in metres: farther than it takes that
/// of anything smaller, or nobody would see one.
const HAZED_M: f64 = 45_000.0;
/// How far the eye goes before the curtains are hung anew, in metres. Above the clouds there
/// are none.
const MOVES_M: f64 = 600.0;
/// How many steps of rain, in a millimetre an hour, and of light they are drawn in.
const RAIN_STEPS: f64 = 4.0;
const TINT_STEPS: f32 = 40.0;
/// What sees to it that they are drawn after the clouds, which are farther off where a curtain
/// hides them. As a fraction of how far off they are.
const BEFORE_CLOUDS: f32 = 0.005;
/// The radius of the Earth, near enough to bend them by, in metres.
const EARTH_M: f64 = 6_371_000.0;
/// What the streaks are made from.
const STREAKS: u64 = 0x7261_696e_6661_7200;

/// What the curtains that are drawn were made for.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Made {
    rain: [i64; FAR_RAIN_M.len()],
    here: i64,
    tint: [i32; 3],
    eye: DVec3,
}

/// The rain far off, when there is any.
#[derive(Debug, Default)]
pub(super) struct Curtains {
    made: Option<Made>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    material: Option<MaterialHandle>,
    failed: bool,
}

/// How much a curtain hides at each of the distances, 0 to 1, where it rains so hard here.
fn hides(far: &FarRain, here_mm_h: f64) -> [f64; FAR_RAIN_M.len()] {
    let middle = FAR_RAIN_M.len() / 2;
    let mut hides = [0.0; FAR_RAIN_M.len()];
    let rain = |at: usize| far.mm_h.get(at).copied().unwrap_or(0.0);
    let mut side = |outward: &mut dyn Iterator<Item = usize>| {
        let mut nearer = here_mm_h;
        for at in outward {
            let more = (rain(at) - nearer).max(0.0);
            nearer = nearer.max(rain(at));
            if let Some(hides) = hides.get_mut(at) {
                *hides = HIDES * (1.0 - (-more / RAIN_MM_H).exp());
            }
        }
    };
    side(&mut (0..middle).rev());
    side(&mut (middle..FAR_RAIN_M.len()));
    hides
}

/// Hangs a curtain `away_m` metres off in the direction `from_rad`, clockwise from north, round
/// the place on the ground below the eye.
fn hang(mesh: &mut MeshData, away_m: f64, from_rad: f64, hides: f64, color: [f32; 3]) {
    let (sin, cos) = from_rad.sin_cos();
    let mut rng = SeededRng::new(STREAKS ^ away_m.to_bits());
    let first = mesh.positions.len() as u32;
    // Broad bands with fine streaks in them.
    let bands: Vec<f64> = (0..=STRIPS / 6 + 1).map(|_| rng.next_f64()).collect();
    let band = |strip: usize| {
        let (at, share) = (strip / 6, (strip % 6) as f64 / 6.0);
        let knot = |at: usize| bands.get(at).copied().unwrap_or(0.5);
        knot(at) + (knot(at + 1) - knot(at)) * share
    };
    for strip in 0..=STRIPS {
        let aside = strip as f64 / STRIPS as f64 * 2.0 - 1.0;
        let aside_m = aside * REACHES_M;
        let streak = (0.8 * band(strip) + 0.2 * rng.next_f64()).powi(2);
        let ends = 1.0 - aside.powi(4);
        let shows = hides * ends * (THINNEST + (1.0 - THINNEST) * streak);
        let drop_m = (aside_m * aside_m + away_m * away_m) / (2.0 * EARTH_M);
        for (high, share) in ROWS {
            let aside_m = aside_m - (1.0 - high) * HEIGHT_M * SLANTS;
            mesh.positions.push([
                (sin * away_m + cos * aside_m) as f32,
                (high * HEIGHT_M - drop_m) as f32,
                (sin * aside_m - cos * away_m) as f32,
            ]);
            let [red, green, blue] = color;
            mesh.colors.push([red, green, blue, shows as f32 * share]);
        }
    }
    let rows = ROWS.len() as u32;
    for strip in 0..STRIPS as u32 {
        for row in 0..rows - 1 {
            let at = first + strip * rows + row;
            mesh.indices
                .extend([at, at + 1, at + rows + 1, at, at + rows + 1, at + rows]);
        }
    }
}

/// The colour of a curtain so far off, in metres, between that of rain and that of haze.
fn color_at(away_m: f64, light: &SkyLight) -> [f32; 3] {
    let cloud = tint(light, 1.0);
    let hazed = (1.0 - 0.5_f64.powf(away_m.abs() / HAZED_M)) as f32;
    std::array::from_fn(|at| {
        let dark = cloud.get(at).copied().unwrap_or(0.0) * DARK;
        dark + (light.haze_color.get(at).copied().unwrap_or(0.0) - dark) * hazed
    })
}

impl Curtains {
    /// Shows the rain round `eye` in a weather; there is none without one.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        light: &SkyLight,
        weather: Option<&Weather>,
    ) {
        if self.failed {
            return;
        }
        if let Err(error) = self.draw(ports.render.as_mut(), eye, light, weather) {
            self.failed = true;
            let line = format!("rain far off not drawn: {error}");
            ports.telemetry.log(Severity::Error, "sky", &line);
        }
    }

    fn draw(
        &mut self,
        render: &mut dyn RenderPort,
        eye: DVec3,
        light: &SkyLight,
        weather: Option<&Weather>,
    ) -> Result<(), RenderError> {
        let place = Geodetic::from_ecef(eye);
        let seen = weather
            .filter(|weather| weather.far_rain != FarRain::NONE && place.height_m < HEIGHT_M);
        let Some(weather) = seen else {
            return self.clear(render);
        };
        let step = |mm_h: f64| (mm_h * RAIN_STEPS).round() as i64;
        let made = Made {
            rain: weather.far_rain.mm_h.map(step),
            here: step(weather.rain_mm_h),
            tint: tint(light, 1.0).map(|channel| (channel * TINT_STEPS).round() as i32),
            eye,
        };
        let stays = self
            .made
            .is_some_and(|old| old.eye.distance(eye) < MOVES_M && Made { eye, ..old } == made);
        if stays {
            return Ok(());
        }
        self.clear(render)?;
        self.made = Some(made);
        let material = match self.material {
            Some(material) => material,
            None => *self.material.insert(render.create_material(MaterialDesc {
                base_color: [1.0; 4],
                unlit: true,
                beyond_fog: true,
                double_sided: true,
                alpha_blend: true,
                depth_bias_fraction: BEFORE_CLOUDS,
                ..MaterialDesc::default()
            })?),
        };
        let frame = LocalFrame::at(Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0));
        let from_rad = weather.far_rain.from_rad;
        let hides = hides(&weather.far_rain, weather.rain_mm_h);
        let mut hung: Vec<(f64, f64)> = FAR_RAIN_M.into_iter().zip(hides).collect();
        hung.retain(|(_, hides)| *hides >= 0.01);
        // The farthest first, for each is drawn over what is behind it.
        hung.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
        if hung.is_empty() {
            return Ok(());
        }
        let mut mesh = MeshData::default();
        for (away_m, hides) in hung {
            hang(&mut mesh, away_m, from_rad, hides, color_at(away_m, light));
        }
        mesh.normals = vec![[0.0, 1.0, 0.0]; mesh.positions.len()];
        let mesh = render.create_mesh(mesh)?;
        let at = Transform::from_translation(frame.to_world(DVec3::ZERO))
            .with_rotation(frame.orientation().as_quat());
        let instance = render.spawn_instance(InstanceDesc {
            casts_shadows: false,
            ..InstanceDesc::new(mesh, material, at)
        })?;
        self.drawn = Some((mesh, instance));
        Ok(())
    }

    fn clear(&mut self, render: &mut dyn RenderPort) -> Result<(), RenderError> {
        self.made = None;
        if let Some((mesh, instance)) = self.drawn.take() {
            render.despawn_instance(instance)?;
            render.destroy_mesh(mesh)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_sky::{WorldTime, sky_light};

    fn coming(mm_h: [f64; 6]) -> Weather {
        Weather {
            cloud_cover: 0.8,
            far_rain: FarRain {
                from_rad: 5.0,
                mm_h,
            },
            ..Weather::fair()
        }
    }

    #[test]
    fn a_curtain_hangs_where_it_rains_harder_than_nearer_by() {
        let far = coming([0.0, 0.0, 0.0, 0.0, 1.0, 4.0]).far_rain;
        let [_, _, _, near, middle, most] = hides(&far, 0.0);
        assert_eq!(near, 0.0);
        assert!(
            middle > 0.2 && most > middle && most <= HIDES,
            "{middle} {most}"
        );
        assert_eq!(hides(&far, 5.0), [0.0; 6], "it rains harder here");
    }

    #[test]
    fn it_stands_across_the_way_the_weather_comes_and_reaches_the_ground() {
        let mut mesh = MeshData::default();
        let east_rad = std::f64::consts::FRAC_PI_2;
        hang(&mut mesh, 16_000.0, east_rad, 0.8, [0.5; 3]);
        mesh.normals = vec![[0.0, 1.0, 0.0]; mesh.positions.len()];
        // From the east: the curtain runs from north to south.
        assert!(
            mesh.positions
                .iter()
                .all(|at| (at[0] - 16_000.0).abs() < 1.0)
        );
        assert!(mesh.positions.iter().any(|at| at[1] < 0.0));
        assert!(
            mesh.colors
                .iter()
                .all(|color| (0.0..=0.801).contains(&color[3]))
        );
        assert!(mesh.validate().is_ok());
    }

    #[test]
    fn they_come_and_go_without_a_trace() {
        let mut ports = ClientPorts::null();
        let mut curtains = Curtains::default();
        let eye = Geodetic::from_degrees(34.01, -118.5, 10.0).to_ecef();
        let light = sky_light(WorldTime::from_utc(2024, 2, 1, 20, 0, 0.0), eye);
        let weather = coming([0.0, 0.0, 0.0, 0.5, 2.0, 5.0]);
        curtains.update(&mut ports, eye, &light, Some(&weather));
        curtains.update(&mut ports, eye, &light, Some(&weather));
        assert_eq!(ports.render.stats().instances, 1);
        curtains.update(&mut ports, eye, &light, Some(&Weather::fair()));
        let stats = ports.render.stats();
        assert_eq!((stats.instances, stats.meshes), (0, 0));
    }
}
