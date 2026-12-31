//! The lights of the world's cities, seen from space where it is night.

use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_viewer::{AtlasPlace, PlaceKind};

/// How high over the ground the eye is when the first are seen and when they are in full, in
/// metres. Nearer the parts of the world that are built have windows and lamps of their own.
const SEEN_FROM_M: (f64, f64) = (120_000.0, 500_000.0);
/// How far below the horizon the sun is at a city when its lights come on and when all are
/// lit, as the sine of the angle.
const LIT_AT: (f64, f64) = (0.0, 0.13);
/// How wide the light of a city of a million people is from its middle, in metres. It grows
/// as the square root of how many live there, as cities do.
const MILLION_M: f64 = 15_000.0;
/// The most a city counts for, in millions of people.
const MOST_MILLIONS: f64 = 24.0;
/// The least people a town needs to be seen.
const LEAST_PEOPLE: u32 = 4_000;
/// The least wide a light is from its middle for each metre the eye is over the ground, so
/// that it stays about a dot wide.
const LEAST_WIDE: f64 = 0.0009;
/// The widest a light may be made for that, in metres.
const DOT_AT_MOST_M: f64 = 16_000.0;
/// One suburb is drawn for so many people, up to so many round a city.
const PEOPLE_A_SUBURB: u32 = 60_000;
const MOST_SUBURBS: u32 = 70;
/// How far suburbs reach from the middle and how wide they are, as shares of the city's width.
/// Most are near the middle.
const SUBURBS_REACH: f64 = 2.3;
const SUBURB_WIDE: (f64, f64) = (0.08, 0.34);
/// How much of the ground a light hides at its middle: a town's, and a great city's.
const SHOWS: (f32, f32) = (0.30, 0.95);
/// How much of that a suburb does.
const SUBURB_SHOWS: f32 = 0.6;
/// How far from the middle a light has fallen to a third, as a share of its width.
const CORE: f64 = 0.33;
/// The sides of a light.
const SIDES: u32 = 8;
/// The light in the middle and at the edge, linear.
const MIDDLE_COLOR: [f32; 3] = [1.0, 0.80, 0.50];
const EDGE_COLOR: [f32; 3] = [1.0, 0.56, 0.22];
/// How far lights are lifted off the ground, for each metre the eye is over it.
const LIFT: f64 = 0.0010;
/// How much nearer than they are they are taken to be where they meet the ground, as a share
/// of their distance.
const DEPTH_BIAS_FRACTION: f32 = 0.010;
/// They are made anew when the sun has moved so far, in radians, or the eye is so many times
/// as high as they were made for, or as much lower.
const SUN_MOVED_RAD: f64 = 0.012;
const MADE_ANEW_AT: f64 = 1.3;

/// The height of the ground in metres at a latitude and a longitude in radians, where it is
/// known.
type GroundM<'a> = &'a dyn Fn(f64, f64) -> Option<f64>;

/// One town and its people.
#[derive(Debug, Clone, Copy)]
struct Town {
    /// In degrees north and east.
    at_deg: (f64, f64),
    /// Straight up there.
    up: DVec3,
    people: u32,
}

/// What the lights were last made for.
#[derive(Debug, Clone, Copy)]
struct MadeFor {
    sun: DVec3,
    above_m: f64,
}

/// The lights of the towns of the world.
#[derive(Debug, Default)]
pub(super) struct CityLights {
    towns: Vec<Town>,
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    made_for: Option<MadeFor>,
}

/// How far a number is on its way from the first of two to the second, 0 to 1.
fn way((from, to): (f64, f64), at: f64) -> f64 {
    ((at - from) / (to - from)).clamp(0.0, 1.0)
}

/// Adds one light: a disc on the ground that fades towards its edge.
fn push_light(mesh: &mut MeshData, middle: DVec3, up: DVec3, wide_m: f64, shows: f32) {
    let first = mesh.positions.len() as u32;
    let east = up.any_orthonormal();
    let north = up.cross(east);
    let mut push = |at: DVec3, [red, green, blue]: [f32; 3], shows: f32| {
        mesh.positions.push(at.as_vec3().to_array());
        mesh.normals.push(up.as_vec3().to_array());
        mesh.colors.push([red, green, blue, shows]);
    };
    push(middle, MIDDLE_COLOR, shows);
    for (share, shows) in [(CORE, shows / 3.0), (1.0, 0.0)] {
        for side in 0..SIDES {
            let (sin, cos) = (f64::from(side) / f64::from(SIDES) * std::f64::consts::TAU).sin_cos();
            let out = (east * cos + north * sin) * (wide_m * share);
            push(middle + out, EDGE_COLOR, shows);
        }
    }
    for side in 0..SIDES {
        let next = (side + 1) % SIDES;
        let (a, b) = (first + 1 + side, first + 1 + next);
        let (c, d) = (a + SIDES, b + SIDES);
        mesh.indices.extend([first, a, b, a, c, b, b, c, d]);
    }
}

impl CityLights {
    /// The lights of the towns among the places of an atlas that says how many live there.
    pub(super) fn new(places: &[AtlasPlace]) -> Self {
        let towns = places.iter().filter(|place| {
            matches!(place.kind, PlaceKind::City | PlaceKind::Capital)
                && place.people >= LEAST_PEOPLE
        });
        Self {
            towns: towns
                .map(|place| Town {
                    at_deg: (place.latitude_deg, place.longitude_deg),
                    up: LocalFrame::at(place.at()).up,
                    people: place.people,
                })
                .collect(),
            ..Self::default()
        }
    }

    /// Those of the towns where it is night, round the middle of the Earth.
    fn mesh(&self, sun: DVec3, above_m: f64, ground_m: GroundM<'_>) -> Option<MeshData> {
        let least_m = (above_m * LEAST_WIDE).min(DOT_AT_MOST_M);
        let from_afar = way(SEEN_FROM_M, above_m) as f32;
        let mut mesh = MeshData::default();
        for (index, town) in self.towns.iter().enumerate() {
            let lit = way(LIT_AT, -town.up.dot(sun)) as f32 * from_afar;
            if lit <= 0.0 {
                continue;
            }
            let millions = (f64::from(town.people) / 1.0e6).min(MOST_MILLIONS);
            let great = millions.sqrt().min(1.0) as f32;
            let shows = (SHOWS.0 + (SHOWS.1 - SHOWS.0) * great) * lit;
            let wide_m = MILLION_M * millions.sqrt();
            let (north, east) = town.at_deg;
            let on_ground = |north_deg: f64, east_deg: f64| {
                let mut at = Geodetic::from_degrees(north_deg.clamp(-90.0, 90.0), east_deg, 0.0);
                at.height_m = above_m * LIFT;
                at.to_ecef()
            };
            push_light(
                &mut mesh,
                on_ground(north, east),
                town.up,
                wide_m.max(least_m),
                shows,
            );
            // Each city has its own suburbs, always in the same places.
            let mut rng = SeededRng::new(index as u64);
            for _ in 0..(town.people / PEOPLE_A_SUBURB).min(MOST_SUBURBS) {
                let turn = rng.range(0.0, std::f64::consts::TAU);
                let far_m = wide_m * SUBURBS_REACH * rng.range(0.0, 1.0);
                let suburb_m = wide_m * rng.range(SUBURB_WIDE.0, SUBURB_WIDE.1);
                let per_degree_m = ow_geo::MEAN_RADIUS_M.to_radians();
                let narrow = north.to_radians().cos().max(0.05);
                let at = (
                    north + turn.sin() * far_m / per_degree_m,
                    east + turn.cos() * far_m / per_degree_m / narrow,
                );
                // Nobody lives in the sea beside the city.
                let ground = ground_m(at.0.to_radians(), at.1.to_radians());
                if ground.is_some_and(|ground_m| ground_m <= 0.0) {
                    continue;
                }
                push_light(
                    &mut mesh,
                    on_ground(at.0, at.1),
                    town.up,
                    suburb_m.max(least_m * 0.8),
                    shows * SUBURB_SHOWS,
                );
            }
        }
        (!mesh.indices.is_empty()).then_some(mesh)
    }

    fn erase(&mut self, render: &mut dyn RenderPort) {
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }

    /// Lights the towns where it is night, for an eye `above_m` metres over the ground. `sun`
    /// is the direction to the sun, or nothing where no lights are to be seen.
    pub(super) fn update(
        &mut self,
        render: &mut dyn RenderPort,
        sun: Option<DVec3>,
        above_m: f64,
        ground_m: GroundM<'_>,
    ) {
        let Some(sun) = sun.filter(|_| above_m > SEEN_FROM_M.0) else {
            self.erase(render);
            self.made_for = None;
            return;
        };
        let is_right = self.made_for.is_some_and(|made| {
            made.sun.distance(sun) < SUN_MOVED_RAD
                && (1.0 / MADE_ANEW_AT..MADE_ANEW_AT).contains(&(above_m / made.above_m))
        });
        if is_right {
            return;
        }
        self.made_for = Some(MadeFor { sun, above_m });
        self.erase(render);
        let Some(mesh) = self.mesh(sun, above_m, ground_m) else {
            return;
        };
        let material = match self.material {
            Some(material) => material,
            None => {
                let Ok(material) = render.create_material(MaterialDesc {
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    depth_bias_fraction: DEPTH_BIAS_FRACTION,
                    ..MaterialDesc::default()
                }) else {
                    return;
                };
                self.material = Some(material);
                material
            }
        };
        let Ok(mesh) = render.create_mesh(mesh) else {
            return;
        };
        match render.spawn_instance(InstanceDesc {
            mesh,
            material,
            transform: Transform::default(),
            casts_shadows: false,
            visible: true,
        }) {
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

    const LAND: GroundM<'_> = &|_, _| Some(20.0);

    fn town(north: f64, east: f64, people: u32) -> AtlasPlace {
        AtlasPlace {
            name: "Town".to_owned(),
            within: String::new(),
            kind: PlaceKind::City,
            latitude_deg: north,
            longitude_deg: east,
            zoom: 5.0,
            people,
        }
    }

    #[test]
    fn only_towns_where_it_is_night_are_lit() {
        let lights = CityLights::new(&[town(0.0, 0.0, 100_000), town(0.0, 180.0, 100_000)]);
        let noon_at_first = DVec3::X;
        let mesh = lights.mesh(noon_at_first, 9.0e6, LAND).unwrap();
        assert!(mesh.validate().is_ok());
        assert!(mesh.positions.iter().all(|[x, _, _]| *x < 0.0));
        // Nobody sees them by day all over, nor from near by.
        assert!(
            CityLights::new(&[town(0.0, 0.0, 9_000_000)])
                .mesh(DVec3::X, 9.0e6, LAND)
                .is_none()
        );
        assert!(lights.mesh(noon_at_first, 100_000.0, LAND).is_none());
    }

    #[test]
    fn a_great_city_shines_wider_than_a_town_and_a_hamlet_not_at_all() {
        let wide = |people: u32| {
            CityLights::new(&[town(10.0, 20.0, people)])
                .mesh(DVec3::X * -1.0, 1.0e6, LAND)
                .map_or(0, |mesh| mesh.indices.len())
        };
        assert_eq!(wide(500), 0);
        assert!(wide(50_000) > 0);
        assert!(wide(8_000_000) > wide(50_000) * 8, "it has suburbs");
        let at_sea = CityLights::new(&[town(10.0, 20.0, 8_000_000)])
            .mesh(DVec3::X * -1.0, 1.0e6, &|_, _| Some(-50.0))
            .unwrap();
        assert_eq!(at_sea.indices.len(), wide(50_000), "but none in the sea");
    }

    #[test]
    fn they_are_made_anew_only_when_the_sun_has_moved_or_the_eye() {
        let mut render = ow_null::NullRender::new();
        let mut lights = CityLights::new(&[town(0.0, 180.0, 100_000)]);
        lights.update(&mut render, Some(DVec3::X), 9.0e6, LAND);
        let first = lights.drawn;
        assert!(first.is_some());
        lights.update(&mut render, Some(DVec3::X), 9.1e6, LAND);
        assert_eq!(lights.drawn, first);
        lights.update(&mut render, Some(DVec3::X), 2.0e6, LAND);
        assert!(lights.drawn.is_some() && lights.drawn != first);
        lights.update(&mut render, None, 2.0e6, LAND);
        assert!(lights.drawn.is_none());
    }
}
