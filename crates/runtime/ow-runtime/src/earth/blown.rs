//! What a strong wind drives over dry ground: sand that streams low over a beach, and dust
//! that it lifts off bare earth and out of the gutters.

use super::flames::{Piece, as_one, puff};
use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3, smoothstep};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_terrain::Ground;
use ow_weather::Weather;
use std::f32::consts::TAU;

/// The wind that sand begins to run before, and that has all of it run, in metres per second.
const SAND_RUNS_M_S: (f64, f64) = (5.0, 12.0);
/// How wet the ground is when nothing leaves it any more, 0 to 1.
const WET_FROM: f64 = 0.2;
/// How far round the eye it is seen, in metres, how near it begins, and how far up the wind
/// from there the middle of it is, for it to blow past.
const SEEN_M: (f64, f64) = (5.0, 36.0);
const UP_THE_WIND_M: f64 = 10.0;
/// How many streams or puffs begin in a second at the most.
const EVERY_SECOND: f64 = 55.0;
/// The most there are at once.
const MOST: usize = 140;
/// How high over the ground the eye may be for it to be seen, in metres.
const SEEN_FROM_M: f64 = 30.0;
/// How long one is seen, in seconds, and the share of the wind's speed it goes with.
const LASTS_S: (f64, f64) = (1.6, 3.0);
const GOES_SHARE: f32 = 0.7;
/// How long and wide a stream of sand is, in metres, in how many parts it is drawn, how far
/// it winds to its sides, in metres, and how high over the ground it is.
const STREAM_M: (f32, f32) = (6.5, 0.45);
const STREAM_PARTS: usize = 6;
const WINDS_M: f32 = 0.35;
const STREAM_UP_M: f32 = 0.07;
/// How much of the ground the middle of one hides.
const STREAM_HIDES: f32 = 0.6;
/// How large a puff is at first and in the end, in metres, how fast it rises, in metres per
/// second, and how much of what is behind its middle it hides.
const PUFF_M: (f32, f32) = (0.7, 2.8);
const RISES_M_S: f32 = 0.35;
const PUFF_HIDES: f32 = 0.3;
/// The share of them that rises over a street, against bare earth.
const STREET_SHARE: f64 = 0.4;
/// The colour of blown sand and of dust, linear.
const SAND: [f32; 3] = [1.0, 0.93, 0.78];
const DUST: [f32; 3] = [0.72, 0.60, 0.44];

/// One of them.
#[derive(Debug, Clone, Copy)]
struct Blown {
    /// Where it began, in Earth-centred metres.
    at: DVec3,
    is_sand: bool,
    age_s: f32,
    lasts_s: f32,
    /// How it goes, in metres per second east, up with the ground, and south.
    goes_m_s: Vec3,
    /// What its shape is made from.
    seed: u64,
}

/// What the wind drives round the eye.
#[derive(Debug, Default)]
pub(super) struct BlownLayer {
    there: Vec<Blown>,
    /// How much of the next one is due.
    due: f64,
    begun: u64,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    material: Option<MaterialHandle>,
}

/// How much sand runs over a beach and how much dust rises, 0 to 1, in a weather.
fn blows(weather: &Weather) -> (f64, f64) {
    let now_m_s = weather.wind_speed_m_s() * weather.land.at_height(2.0).0;
    let dry = (1.0 - weather.wetness / WET_FROM).clamp(0.0, 1.0);
    let runs = smoothstep(SAND_RUNS_M_S.0, SAND_RUNS_M_S.1, now_m_s);
    (runs * dry, runs * weather.dust())
}

/// A stream of sand in a frame, with its foot at `at`, along the way `along` it goes.
fn stream(at: Vec3, along: Vec3, eye: Vec3, color: [f32; 4], seed: u64) -> Piece {
    let mut rng = SeededRng::new(seed);
    let mut share = || rng.next_f64() as f32;
    let long_m = STREAM_M.0 * (0.6 + 0.8 * share());
    let wide_m = STREAM_M.1 * (0.6 + 0.8 * share());
    let (turn, winds) = (share() * TAU, WINDS_M * (0.5 + share()));
    let flat = Vec3::new(along.x, 0.0, along.z);
    let ahead = flat * (1.0 / flat.length().max(1e-3));
    let climbs = along.y / flat.length().max(1e-3);
    let side = Vec3::new(-ahead.z, 0.0, ahead.x);
    let [red, green, blue, hides] = color;
    let mut mesh = MeshData::default();
    for part in 0..=STREAM_PARTS {
        let t = part as f32 / STREAM_PARTS as f32;
        let along_m = (t - 0.5) * long_m;
        let wound = (turn + t * 5.0).sin() * winds;
        let middle =
            at + ahead * along_m + side * wound + Vec3::Y * (along_m * climbs + STREAM_UP_M);
        // Nothing at either end, and the most a little before the middle.
        let shows = (t * std::f32::consts::PI).sin() * hides;
        for (aside, shows) in [(-1.0, 0.0), (0.0, shows), (1.0, 0.0)] {
            let corner = middle + side * (aside * wide_m);
            mesh.positions.push(corner.to_array());
            mesh.colors.push([red, green, blue, shows]);
        }
        if part < STREAM_PARTS {
            let row = part as u32 * 3;
            for side in 0..2 {
                let (a, b) = (row + side, row + side + 1);
                mesh.indices.extend([a, b, b + 3, a, b + 3, a + 3]);
            }
        }
    }
    (at.distance(eye), mesh)
}

impl BlownLayer {
    /// How many streams and puffs there are.
    pub(super) fn count(&self) -> usize {
        self.there.len()
    }

    /// Has new ones begin round the eye.
    fn begin(
        &mut self,
        eye: DVec3,
        seconds: f64,
        weather: &Weather,
        ground: &dyn Fn(Geodetic) -> Option<(f64, Ground)>,
    ) {
        let (sand, dust) = blows(weather);
        let most = sand.max(dust);
        if most <= 0.0 {
            self.due = 0.0;
            return;
        }
        self.due += EVERY_SECOND * most * seconds;
        let (east, north) = (weather.wind_east_m_s, weather.wind_north_m_s);
        let speed = weather.wind_speed_m_s().max(0.1);
        let frame = LocalFrame::at_ecef(eye);
        while self.due >= 1.0 {
            self.due -= 1.0;
            self.begun += 1;
            if self.there.len() >= MOST {
                continue;
            }
            let seed = self.begun ^ eye.x.to_bits();
            let mut rng = SeededRng::new(seed);
            let away_m = SEEN_M.1 * rng.next_f64().sqrt();
            let (sin, cos) = rng.range(0.0, std::f64::consts::TAU).sin_cos();
            let lasts_s = rng.range(LASTS_S.0, LASTS_S.1);
            let chance = rng.next_f64() * most;
            let from = DVec3::new(
                sin * away_m - east / speed * UP_THE_WIND_M,
                0.0,
                cos * away_m + north / speed * UP_THE_WIND_M,
            );
            if from.length() < SEEN_M.0 {
                continue;
            }
            let look = |at: DVec3| {
                let place = Geodetic::from_ecef(frame.to_world(at));
                ground(place).map(|(height_m, ground)| {
                    let at = Geodetic::new(place.latitude_rad, place.longitude_rad, height_m);
                    (at.to_ecef(), ground)
                })
            };
            let Some((at, ground)) = look(from) else {
                continue;
            };
            let is_sand = ground == Ground::Sand;
            let share = match ground {
                Ground::Sand => sand,
                Ground::Earth => dust,
                Ground::Paved => dust * STREET_SHARE,
            };
            if chance >= share {
                continue;
            }
            let goes = DVec3::new(east, 0.0, -north) * f64::from(GOES_SHARE);
            // It follows the ground to where it ends.
            let climbs = look(from + goes * lasts_s)
                .map_or(0.0, |(to, _)| frame.direction_to_local(to - at).y / lasts_s);
            self.there.push(Blown {
                at,
                is_sand,
                age_s: 0.0,
                lasts_s: lasts_s as f32,
                goes_m_s: Vec3::new(goes.x as f32, climbs as f32, goes.z as f32),
                seed,
            });
        }
    }

    fn erase(&mut self, render: &mut dyn RenderPort) {
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }

    /// Shows what a weather blows round an eye at `eye`, in Earth-centred metres, `elapsed_s`
    /// after the last time; no weather blows nothing. `over_m` is how high the eye is over
    /// the ground, `lit` how light it is as a share of by day, and `ground` how high the
    /// ground is at a place and what it is.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        (eye, over_m): (DVec3, f64),
        elapsed_s: f64,
        weather: Option<&Weather>,
        lit: f32,
        ground: &dyn Fn(Geodetic) -> Option<(f64, Ground)>,
    ) {
        let seconds = elapsed_s.clamp(0.0, 0.5);
        self.there.retain_mut(|blown| {
            blown.age_s += seconds as f32;
            blown.age_s < blown.lasts_s
        });
        if let Some(weather) = weather.filter(|_| over_m < SEEN_FROM_M) {
            self.begin(eye, seconds, weather, ground);
        }
        let render = ports.render.as_mut();
        self.erase(render);
        let Some(first) = self.there.first() else {
            return;
        };
        let frame = LocalFrame::at(Geodetic::from_ecef(first.at));
        let from = frame.to_local(eye).as_vec3();
        let pieces = self
            .there
            .iter()
            .map(|blown| {
                let share = blown.age_s / blown.lasts_s;
                let at = frame.to_local(blown.at).as_vec3() + blown.goes_m_s * blown.age_s;
                let shows = (share * std::f32::consts::PI).sin();
                let colored = |[red, green, blue]: [f32; 3], hides: f32| {
                    [red * lit, green * lit, blue * lit, hides * shows]
                };
                if blown.is_sand {
                    let color = colored(SAND, STREAM_HIDES);
                    return stream(at, blown.goes_m_s, from, color, blown.seed);
                }
                let size_m = PUFF_M.0 + (PUFF_M.1 - PUFF_M.0) * share;
                let mut rng = SeededRng::new(blown.seed);
                let mut rough = || rng.next_f64() as f32;
                let up = Vec3::Y * (size_m * 0.35 + RISES_M_S * blown.age_s);
                let color = colored(DUST, PUFF_HIDES);
                let mut piece = puff(at + up, from, size_m, color, &mut rough);
                for [_, up, _] in &mut piece.1.positions {
                    *up = up.max(at.y + STREAM_UP_M);
                }
                piece
            })
            .collect();
        let material = match self.material {
            Some(material) => material,
            None => {
                let Ok(material) = render.create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    ..MaterialDesc::default()
                }) else {
                    return;
                };
                *self.material.insert(material)
            }
        };
        let Ok(mesh) = render.create_mesh(as_one(pieces)) else {
            return;
        };
        let at =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        let mut instance = InstanceDesc::new(mesh, material, at);
        instance.casts_shadows = false;
        match render.spawn_instance(instance) {
            Ok(instance) => self.drawn = Some((mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hot dry wind off the land.
    fn gale() -> Weather {
        Weather {
            wind_east_m_s: -9.0,
            wind_north_m_s: -12.0,
            gust_m_s: 21.0,
            humidity: 0.2,
            ..Weather::fair()
        }
    }

    /// How many there are after four seconds over some ground.
    fn after(weather: &Weather, over_m: f64, on: Ground) -> usize {
        let mut ports = ClientPorts::null();
        let mut layer = BlownLayer::default();
        let eye = Geodetic::from_degrees(34.01, -118.5, 6.0).to_ecef();
        let ground = |_: Geodetic| Some((4.0, on));
        for _ in 0..240 {
            let eye = (eye, over_m);
            layer.update(&mut ports, eye, 1.0 / 60.0, Some(weather), 1.0, &ground);
        }
        assert_eq!(layer.drawn.is_some(), layer.count() > 0);
        assert_eq!(
            ports.render.stats().meshes,
            usize::from(layer.drawn.is_some())
        );
        // They are gone with the wind.
        for _ in 0..240 {
            layer.update(&mut ports, (eye, 2.0), 1.0 / 60.0, None, 1.0, &ground);
        }
        assert_eq!(ports.render.stats().instances, 0);
        layer.count()
            + ports.render.stats().meshes
            + usize::from(layer.begun > 0) * layer.begun as usize
    }

    #[test]
    fn a_gale_drives_sand_and_dust_and_a_breeze_or_wet_ground_does_not() {
        assert!(after(&gale(), 2.0, Ground::Sand) > 40);
        assert!(after(&gale(), 2.0, Ground::Earth) > 40);
        assert_eq!(after(&gale(), 200.0, Ground::Sand), 0);
        let breeze = Weather {
            wind_east_m_s: 5.0,
            gust_m_s: 6.0,
            ..Weather::fair()
        };
        assert_eq!(after(&breeze, 2.0, Ground::Sand), 0);
        let wet = Weather {
            wetness: 0.6,
            ..gale()
        };
        assert_eq!(after(&wet, 2.0, Ground::Sand), 0);
    }

    #[test]
    fn humid_air_off_the_sea_moves_sand_and_raises_no_dust() {
        let sea_wind = Weather {
            humidity: 0.85,
            ..gale()
        };
        let (sand, dust) = blows(&sea_wind);
        assert!(sand > 0.5 && dust == 0.0);
    }

    #[test]
    fn a_stream_is_sound_and_lies_low() {
        let along = Vec3::new(8.0, 0.5, 3.0);
        let (_, mesh) = stream(Vec3::ZERO, along, Vec3::Y, [1.0; 4], 7);
        let mesh = as_one(vec![(1.0, mesh)]);
        assert!(mesh.validate().is_ok());
        assert!(mesh.positions.iter().all(|at| at[1].abs() < 0.6));
    }
}
