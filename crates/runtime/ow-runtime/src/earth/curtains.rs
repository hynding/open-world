//! Weather seen from afar: the rain of a front that comes over the sea or goes off over the
//! hills, hanging dark from its clouds down to the ground, and a bank of fog that lies off
//! the shore.
//!
//! What stands between the eye and the horizon is added up along rays all the way round, and
//! drawn as one wall of a few parts at the distance where most of it begins, so that hills
//! before it hide it and hills behind it do not.

use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, smoothstep};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort,
};
use ow_port_telemetry::Severity;
use ow_sky::SkyLight;
use ow_weather::{Coast, Weather};
use std::f64::consts::TAU;

/// Into how many parts the wall is cut, each drawn by itself for what is seen through to be
/// drawn in order, and how many columns each has.
const PARTS: usize = 8;
const COLUMNS: usize = 20;
/// The heights its rows lie at, in metres above the sea.
const ROWS_M: [f64; 14] = [
    -40.0, 25.0, 60.0, 100.0, 140.0, 180.0, 260.0, 450.0, 750.0, 1_100.0, 1_500.0, 2_200.0,
    3_100.0, 4_200.0,
];
/// Between which heights the wall itself fades out, in metres.
const TOP_FADES_M: (f64, f64) = (4_200.0, 1_100.0);
/// The nearest and the farthest place along a ray that is looked at, in metres, and in how
/// many steps, each longer than the one before.
const LOOKS_M: (f64, f64) = (1_200.0, 36_000.0);
const STEPS: usize = 18;
/// How high the dark bank of clouds that rain has faded out, and their underside, in metres.
const CLOUDS_M: (f64, f64) = (4_200.0, 950.0);
/// How much a kilometre of rain of one millimetre per hour hides, as an exponent, and by what
/// power of the rain that grows.
const RAIN_HIDES: f64 = 0.26;
const RAIN_POWER: f64 = 0.6;
/// The same for a kilometre of fog, and how high its ragged top reaches over and under its
/// mean, in metres.
const FOG_HIDES: f64 = 1.1;
const FOG_RAGGED_M: f64 = 45.0;
/// Under this height low cloud lies on the ground, in metres.
const FOG_UNDER_M: f64 = 25.0;
/// Behind how much of all there is to see along a ray the wall stands, as a share.
const STANDS_AT: f64 = 0.3;
/// Rain falls in shafts so far across, in metres, and they have so much more or less of it
/// than the mean, as a share.
const SHAFT_M: f64 = 2_600.0;
const SHAFTS: f64 = 0.85;
/// How far the wind has carried rain aside by the ground, as a share of how far it fell.
const SLANTS: f64 = 0.5;
/// How fast shafts and banks go over the land, in metres per second.
const GOES_M_S: f64 = 11.0;
/// How much of it is seen through the haze between: at the distance one sees, this is the
/// exponent. A thing as large as a front is made out when a hill no longer is.
const HAZE: f64 = 0.2;
/// The colours of rain and fog against the brightest of the two, linear.
const RAIN_COLOR: [f32; 3] = [0.17, 0.195, 0.23];
const FOG_COLOR: [f32; 3] = [1.0, 1.0, 1.0];
/// How much brighter that is than the haze at the horizon.
const BRIGHTER: f32 = 1.22;
/// Less of it than this is not drawn, 0 to 1.
const LEAST: f64 = 0.012;
/// The wall is made anew when the eye has gone so far, in metres, when so much time has
/// passed in the world, in seconds, or when one sees so much further or less far, as a share.
const MOVES_M: f64 = 300.0;
const STANDS_S: f64 = 12.0;
const SEES_SHARE: f64 = 0.06;
/// How many steps of colour it is drawn in.
const TINT_STEPS: f32 = 64.0;
/// The height of the eye above which it is not drawn, in metres.
const SEEN_BELOW_M: f64 = 3_000.0;
/// The radius of the Earth, in metres.
const EARTH_M: f64 = 6_371_000.0;
/// Mixed into the places of shafts to deal them out.
const SALT: u64 = 0x7368_6166;

/// What the wall was made for.
#[derive(Debug, Clone, Copy)]
struct MadeFor {
    eye: DVec3,
    world_s: f64,
    weather: Weather,
}

/// The rain and the fog in sight.
#[derive(Debug)]
pub(super) struct Curtains {
    /// Where the land below ends.
    coast: Coast,
    made: Option<MadeFor>,
    material: Option<([i32; 3], MaterialHandle)>,
    parts: Vec<(MeshHandle, InstanceHandle)>,
    failed: bool,
}

/// One column of the wall.
#[derive(Debug, Clone)]
struct Column {
    /// How far off it stands, in metres.
    away_m: f64,
    /// How much of what is behind it each row hides, and how much of that is rain, 0 to 1.
    rows: [(f64, f64); ROWS_M.len()],
}

/// Smooth noise over a plane, 0 to 1.
fn noise(x: f64, y: f64) -> f64 {
    let (left, top) = (x.floor(), y.floor());
    let eased = |t: f64| t * t * (3.0 - 2.0 * t);
    let (s, t) = (eased(x - left), eased(y - top));
    let at = |right: f64, down: f64| {
        SeededRng::new(SALT)
            .fork((left + right) as i64 as u64)
            .fork((top + down) as i64 as u64)
            .next_f64()
    };
    let near = at(0.0, 0.0) + (at(1.0, 0.0) - at(0.0, 0.0)) * s;
    let far = at(0.0, 1.0) + (at(1.0, 1.0) - at(0.0, 1.0)) * s;
    near + (far - near) * t
}

/// Whether there can be anything to see: rain within the horizon, or fog off the shore.
fn is_something(weather: &Weather, height_m: f64) -> bool {
    let low = weather.low_cloud;
    let is_fog = low.is_there() && low.base_m < FOG_UNDER_M && height_m < low.top_m;
    height_m < SEEN_BELOW_M && (is_fog || !weather.horizon.is_dry())
}

/// What a ray toward `(sin, cos)` of a compass bearing meets, for an eye at a place and
/// `height_m` metres over the sea.
fn column(
    weather: &Weather,
    coast: &Coast,
    place: Geodetic,
    world_s: f64,
    (sin, cos): (f64, f64),
) -> Column {
    let grows = (LOOKS_M.1 / LOOKS_M.0).powf(1.0 / STEPS as f64);
    let sees_m = weather.visibility_m.max(500.0);
    let low = weather.low_cloud;
    let is_fog = low.is_there() && low.base_m < FOG_UNDER_M && place.height_m < low.top_m;
    let horizon = &weather.horizon;
    // What there is at each step: how thick rain and fog are over it, how high the fog lies,
    // and how much of it the haze before it leaves to be seen.
    let mut steps = [(0.0, 0.0, 0.0, 0.0, 0.0); STEPS];
    let mut near_m = LOOKS_M.0;
    for step in &mut steps {
        let far_m = near_m * grows;
        let away_m = (near_m + far_m) * 0.5;
        let long_km = (far_m - near_m) / 1_000.0;
        near_m = far_m;
        let (east_m, north_m) = (sin * away_m, cos * away_m);
        // What falls here as well is in the light and the haze already.
        let rain = horizon.rain_mm_h(east_m, north_m) - weather.rain_mm_h;
        let along = (horizon.toward_m(east_m, north_m) + GOES_M_S * world_s) / SHAFT_M;
        let across = (east_m * horizon.from_rad.cos() - north_m * horizon.from_rad.sin()) / SHAFT_M;
        let rains = if rain > 0.0 {
            let shaft = 0.65 * noise(along, across) + 0.35 * noise(along * 2.7, across * 2.7);
            let much = (1.0 + SHAFTS * (shaft - 0.5) * 2.0).max(0.0);
            RAIN_HIDES * rain.powf(RAIN_POWER) * much * long_km
        } else {
            0.0
        };
        let (mut fog, mut top_m) = (0.0, 0.0);
        if is_fog {
            let latitude = place.latitude_rad + north_m / EARTH_M;
            let longitude = place.longitude_rad + east_m / EARTH_M / place.latitude_rad.cos();
            let covers = low.cover(coast.inland_m(latitude, longitude));
            fog = FOG_HIDES * covers * long_km;
            let ragged = noise(east_m / 1_400.0, north_m / 1_400.0 + world_s / 900.0) - 0.5;
            top_m = low.top_m * covers.sqrt() + ragged * 2.0 * FOG_RAGGED_M;
        }
        *step = (away_m, rains, fog, top_m, (-HAZE * away_m / sees_m).exp());
    }
    // It stands where the first good part of it is.
    let whole: f64 = steps.iter().map(|step| (step.1 + step.2) * step.4).sum();
    let (mut sum, mut away_m) = (0.0, LOOKS_M.1);
    for step in &steps {
        let more = (step.1 + step.2) * step.4;
        if more > 0.0 && sum + more >= whole * STANDS_AT {
            // Between the two ends of the step, or neighbours would stand a whole one apart.
            let share = (whole * STANDS_AT - sum) / more;
            away_m = step.0 * grows.powf(share - 0.5);
            break;
        }
        sum += more;
    }
    let rows = ROWS_M.map(|row_m| {
        let (mut left, mut hides, mut by_rain) = (1.0, 0.0, 0.0);
        for (at_m, rains, fog, top_m, seen) in steps {
            // How high the ray through this row is there.
            let high_m = place.height_m + (row_m - place.height_m) * at_m / away_m;
            let rains = rains * smoothstep(CLOUDS_M.0, CLOUDS_M.1, high_m);
            let fog = fog * smoothstep(top_m + 25.0, top_m - 25.0, high_m);
            let thick = rains + fog;
            if thick <= 0.0 || high_m < -400.0 {
                continue;
            }
            let hidden = left * (1.0 - (-thick).exp());
            left -= hidden;
            hides += hidden * seen;
            by_rain += hidden * seen * rains / thick;
        }
        let rain = if hides > 0.0 { by_rain / hides } else { 0.0 };
        // Nearer rain is still before its top rows, which have to end softly in the clouds.
        hides *= smoothstep(TOP_FADES_M.0, TOP_FADES_M.1, row_m);
        (if hides < LEAST { 0.0 } else { hides }, rain)
    });
    Column { away_m, rows }
}

/// A part of the wall in a frame at the eye, with its middle, or nothing where none of it is
/// seen.
fn part(columns: &[(f64, Column)]) -> Option<(DVec3, MeshData)> {
    let hides = |(_, column): &(f64, Column)| column.rows.iter().any(|row| row.0 > 0.0);
    if !columns.iter().any(hides) {
        return None;
    }
    let point = |bearing: f64, away_m: f64, high_m: f64| {
        let (sin, cos) = bearing.sin_cos();
        DVec3::new(
            sin * away_m,
            high_m - away_m * away_m / (2.0 * EARTH_M),
            -cos * away_m,
        )
    };
    let (bearing, column) = columns.get(columns.len() / 2)?;
    let middle = point(*bearing, column.away_m, 0.0);
    let mut mesh = MeshData::default();
    for (bearing, column) in columns {
        for (row_m, (hides, rain)) in ROWS_M.into_iter().zip(column.rows) {
            let aside_m = (CLOUDS_M.1 - row_m).max(0.0) * SLANTS;
            let at = point(bearing - aside_m / column.away_m, column.away_m, row_m) - middle;
            mesh.positions.push(at.as_vec3().to_array());
            mesh.normals.push([0.0, 1.0, 0.0]);
            let [red, green, blue]: [f32; 3] = std::array::from_fn(|channel| {
                FOG_COLOR[channel] + (RAIN_COLOR[channel] - FOG_COLOR[channel]) * rain as f32
            });
            mesh.colors
                .push([red, green, blue, hides.clamp(0.0, 1.0) as f32]);
        }
    }
    let tall = ROWS_M.len() as u32;
    for column in 0..columns.len() as u32 - 1 {
        for row in 0..tall - 1 {
            let (a, b) = (column * tall + row, (column + 1) * tall + row);
            mesh.indices.extend([a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    Some((middle, mesh))
}

impl Curtains {
    /// None yet, off a coast.
    pub(super) fn off(coast: Coast) -> Self {
        Self {
            coast,
            made: None,
            material: None,
            parts: Vec::new(),
            failed: false,
        }
    }

    /// How many parts of the wall are drawn.
    pub(super) fn count(&self) -> usize {
        self.parts.len()
    }

    /// Shows what a weather has in sight of an eye at `eye`, in Earth-centred metres, at a
    /// moment of the world in seconds. No weather has nothing.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        world_s: f64,
        weather: Option<&Weather>,
        light: &SkyLight,
    ) {
        if self.failed {
            return;
        }
        if let Err(error) = self.draw(ports.render.as_mut(), eye, world_s, weather, light) {
            self.failed = true;
            ports.telemetry.log(
                Severity::Error,
                "sky",
                &format!("rain in the distance not drawn: {error}"),
            );
        }
    }

    fn clear(&mut self, render: &mut dyn RenderPort) -> Result<(), RenderError> {
        self.made = None;
        for (mesh, instance) in self.parts.drain(..) {
            render.despawn_instance(instance)?;
            render.destroy_mesh(mesh)?;
        }
        Ok(())
    }

    fn draw(
        &mut self,
        render: &mut dyn RenderPort,
        eye: DVec3,
        world_s: f64,
        weather: Option<&Weather>,
        light: &SkyLight,
    ) -> Result<(), RenderError> {
        let place = Geodetic::from_ecef(eye);
        let Some(weather) = weather.filter(|weather| is_something(weather, place.height_m)) else {
            return self.clear(render);
        };
        let color = light
            .haze_color
            .map(|channel| (channel * BRIGHTER).clamp(0.0, 1.0));
        let key = color.map(|channel| (channel * TINT_STEPS).round() as i32);
        let look = [color[0], color[1], color[2], 1.0];
        let material = match &mut self.material {
            Some((drawn, material)) => {
                if *drawn != key {
                    render.set_material_look(*material, look, 1.0)?;
                    *drawn = key;
                }
                *material
            }
            None => {
                let material = render.create_material(MaterialDesc {
                    base_color: look,
                    roughness: 1.0,
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    beyond_fog: true,
                    ..MaterialDesc::default()
                })?;
                self.material = Some((key, material));
                material
            }
        };
        let stays = self.made.is_some_and(|made| {
            let (sees_m, saw_m) = (weather.visibility_m, made.weather.visibility_m);
            made.eye.distance(eye) < MOVES_M
                && (world_s - made.world_s).abs() < STANDS_S
                && (sees_m - saw_m).abs() < saw_m * SEES_SHARE
                && weather.horizon.is_dry() == made.weather.horizon.is_dry()
        });
        if stays {
            return Ok(());
        }
        self.clear(render)?;
        self.made = Some(MadeFor {
            eye,
            world_s,
            weather: *weather,
        });
        let coast = &self.coast;
        let columns: Vec<(f64, Column)> = (0..=PARTS * COLUMNS)
            .map(|index| {
                let bearing = index as f64 / (PARTS * COLUMNS) as f64 * TAU;
                let toward = bearing.sin_cos();
                (bearing, column(weather, coast, place, world_s, toward))
            })
            .collect();
        let frame = LocalFrame::at(Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0));
        let turned = frame.orientation().as_quat();
        for index in 0..PARTS {
            let from = index * COLUMNS;
            let Some((middle, mesh)) = columns.get(from..=from + COLUMNS).and_then(part) else {
                continue;
            };
            let mesh = render.create_mesh(mesh)?;
            let at = Transform::from_translation(frame.to_world(middle)).with_rotation(turned);
            let instance = render.spawn_instance(InstanceDesc {
                casts_shadows: false,
                ..InstanceDesc::new(mesh, material, at)
            })?;
            self.parts.push((mesh, instance));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_sky::{WorldTime, sky_light};
    use ow_weather::{Horizon, LowCloud};

    fn pier() -> Geodetic {
        Geodetic::from_degrees(34.008, -118.499, 4.0)
    }

    /// Rain that begins 12 km to the west, under a grey sky.
    fn coming() -> Weather {
        Weather {
            cloud_cover: 0.9,
            visibility_m: 20_000.0,
            horizon: Horizon::along(TAU * 0.75, |toward_m| {
                let rain = 8.0 * smoothstep(9_000.0, 15_000.0, toward_m);
                (rain, 1.0)
            }),
            ..Weather::fair()
        }
    }

    fn toward(weather: &Weather, bearing_deg: f64) -> Column {
        let coast = Coast::sample();
        let toward = bearing_deg.to_radians().sin_cos();
        column(weather, &coast, pier(), 1.0e9, toward)
    }

    #[test]
    fn rain_hangs_in_the_west_and_nowhere_else() {
        let (west, east) = (toward(&coming(), 270.0), toward(&coming(), 90.0));
        let hides = |column: &Column| column.rows.map(|row| row.0);
        assert!(hides(&west)[6] > 0.25, "{west:?}");
        assert!(west.rows[6].1 > 0.99);
        assert!((9_000.0..20_000.0).contains(&west.away_m));
        assert_eq!(hides(&east), [0.0; ROWS_M.len()]);
        // In the midst of such rain there is nothing more to see of it.
        let within = Weather {
            rain_mm_h: 8.0,
            ..coming()
        };
        assert_eq!(hides(&toward(&within, 270.0)), [0.0; ROWS_M.len()]);
        assert_eq!(hides(&west)[ROWS_M.len() - 1], 0.0);
    }

    #[test]
    fn a_bank_of_fog_lies_low_off_the_shore() {
        let fog = Weather {
            low_cloud: LowCloud {
                reach_m: -4_000.0,
                base_m: 0.0,
                top_m: 150.0,
            },
            ..Weather::fair()
        };
        let (sea, land) = (toward(&fog, 230.0), toward(&fog, 50.0));
        assert!(sea.rows[1].0 > 0.4, "{sea:?}");
        assert!(sea.rows[1].1 < 0.01 && sea.rows[7].0 < 0.05);
        assert_eq!(land.rows[1].0, 0.0);
    }

    #[test]
    fn it_comes_and_goes_with_the_weather_and_leaves_nothing_behind() {
        let mut ports = ClientPorts::null();
        let mut curtains = Curtains::off(Coast::sample());
        let eye = pier().to_ecef();
        let light = sky_light(WorldTime::from_utc(2024, 2, 4, 20, 0, 0.0), eye);
        for world_s in [0.0, 1.0, 40.0] {
            curtains.update(&mut ports, eye, world_s, Some(&coming()), &light);
            let parts = curtains.count();
            assert!((2..PARTS).contains(&parts), "{parts}");
            assert_eq!(ports.render.stats().instances, parts);
            assert_eq!(ports.render.stats().meshes, parts);
        }
        curtains.update(&mut ports, eye, 41.0, Some(&Weather::fair()), &light);
        assert_eq!(ports.render.stats().instances, 0);
        assert_eq!(ports.render.stats().meshes, 0);
        assert!(!curtains.failed);
    }

    #[test]
    fn a_part_is_a_sound_mesh() {
        let weather = coming();
        let columns: Vec<(f64, Column)> = (0..=COLUMNS)
            .map(|index| {
                let degrees = 250.0 + index as f64 * 2.0;
                (degrees.to_radians(), toward(&weather, degrees))
            })
            .collect();
        let (middle, mesh) = part(&columns).unwrap();
        assert!(mesh.validate().is_ok());
        assert!(middle.x < -9_000.0);
        assert!(part(&[(1.5, toward(&weather, 90.0)), (1.6, toward(&weather, 92.0))]).is_none());
    }
}
