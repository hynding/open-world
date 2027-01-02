//! Birds that rest on posts by the water round the eye: gulls on the street lights near the
//! sea, and gulls, cormorants, pelicans and herons on the piles of docks.
//!
//! Nothing of them is sent. Which posts have a bird follows from where they are, and where each
//! is from the clock, so that players side by side see the same birds until one of them
//! frightens some.

use super::materials::once;
use crate::ClientPorts;
use crate::earth::pigeons::{Axes, Coat, push_bird};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::NetId;
use ow_wildlife::{Outdoors, Percher, percher, percher_flies_s, perchers_are_out};
use std::collections::BTreeMap;

/// How far from the eye they are drawn, in metres, and the most at one time.
pub(crate) const SEEN_WITHIN_M: f64 = 160.0;
const BIRDS_MOST: usize = 40;
/// The shares of the street lights near the sea and of the piles of docks that have one.
const LIGHTS_SHARE: f64 = 0.3;
const PILES_SHARE: f64 = 0.22;
/// How near the sea a street light is to have one, in metres, looked for in so many
/// directions and so many steps.
pub(crate) const NEAR_SEA_M: f64 = 450.0;
const DIRECTIONS: u32 = 12;
const STEPS: u32 = 4;
/// Ground lower than this against the still sea is under it, in metres.
const UNDER_SEA_M: f64 = -0.3;
/// How often it is looked where there are some, in seconds, and how far the eye goes before
/// it is again, in metres.
const LOOKED_EVERY_S: f64 = 3.0;
const LOOKED_AFTER_M: f64 = 10.0;
/// How much lighter or darker than most each may be.
const VARIES: f32 = 0.12;
/// Mixed into the number of a post, so that it draws lots of its own.
const SALT: u64 = 0x7065_7263_6865;

/// What one of a sort looks like, and how large it is against a pigeon.
pub(super) fn looks(sort: Percher) -> (Coat, f32) {
    match sort {
        Percher::Gull => (
            Coat {
                back: [0.13, 0.14, 0.16],
                wing: [0.13, 0.14, 0.16],
                breast: [0.86, 0.86, 0.84],
                neck: [[0.86, 0.86, 0.85], [0.86, 0.86, 0.85]],
                head: [0.88, 0.88, 0.87],
                bars: [0.02, 0.02, 0.024],
                tail: [0.86, 0.86, 0.85],
                beak: [0.8, 0.45, 0.05],
                feet: [0.6, 0.32, 0.28],
                beak_m: 0.012,
                legs_m: 0.02,
                neck_m: 0.0,
                upright_rad: 0.12,
                wings: 1.0,
            },
            1.75,
        ),
        Percher::Cormorant => (
            Coat {
                back: [0.02, 0.02, 0.02],
                wing: [0.035, 0.03, 0.026],
                breast: [0.016, 0.017, 0.018],
                neck: [[0.014, 0.016, 0.017], [0.014, 0.016, 0.017]],
                head: [0.02, 0.02, 0.02],
                bars: [0.012, 0.012, 0.012],
                tail: [0.012, 0.012, 0.012],
                beak: [0.7, 0.3, 0.05],
                feet: [0.015, 0.015, 0.015],
                beak_m: 0.02,
                legs_m: -0.02,
                neck_m: 0.05,
                upright_rad: 0.75,
                wings: 1.0,
            },
            1.9,
        ),
        Percher::Pelican => (
            Coat {
                back: [0.19, 0.17, 0.15],
                wing: [0.24, 0.21, 0.18],
                breast: [0.08, 0.065, 0.055],
                neck: [[0.13, 0.06, 0.035], [0.13, 0.06, 0.035]],
                head: [0.8, 0.74, 0.5],
                bars: [0.05, 0.045, 0.04],
                tail: [0.15, 0.14, 0.13],
                beak: [0.32, 0.27, 0.22],
                feet: [0.04, 0.04, 0.04],
                beak_m: 0.075,
                legs_m: -0.02,
                neck_m: 0.05,
                upright_rad: 0.3,
                wings: 1.0,
            },
            2.7,
        ),
        Percher::Heron => (
            Coat {
                back: [0.2, 0.24, 0.3],
                wing: [0.22, 0.26, 0.33],
                breast: [0.3, 0.32, 0.36],
                neck: [[0.5, 0.48, 0.48], [0.5, 0.48, 0.48]],
                head: [0.75, 0.75, 0.75],
                bars: [0.05, 0.06, 0.08],
                tail: [0.2, 0.24, 0.3],
                beak: [0.65, 0.42, 0.08],
                feet: [0.12, 0.1, 0.07],
                beak_m: 0.03,
                legs_m: 0.11,
                neck_m: 0.11,
                upright_rad: 0.45,
                wings: 1.0,
            },
            2.4,
        ),
    }
}

/// Posts a bird may rest on, each by the top of it in Earth-centred metres.
#[derive(Debug, Default)]
pub(crate) struct Posts {
    /// Street lights near the sea, each with the compass direction out over its road, in
    /// radians.
    pub(crate) lights: Vec<(DVec3, f64)>,
    /// The piles of docks.
    pub(crate) piles: Vec<DVec3>,
}

/// A bird on its post.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bird {
    seed: u64,
    sort: Percher,
    at: DVec3,
    /// The compass direction in which there is room to fly, in radians.
    open_rad: f64,
}

/// The birds on posts round the eye.
#[derive(Debug, Default)]
pub(crate) struct Perchers {
    birds: Vec<Bird>,
    looked: Option<(DVec3, f64)>,
    /// When each that is in the air was frightened, in seconds.
    flew: BTreeMap<u64, f64>,
    /// Where everyone near was at the last look, and when that was, in seconds.
    seen: (BTreeMap<NetId, DVec3>, f64),
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    count: usize,
}

/// The compass direction to the sea nearest a place, in radians, if there is any within
/// [`NEAR_SEA_M`]. `ground_m` gives the height of the ground and `level_m` is that of the still
/// sea.
pub(crate) fn way_to_sea(
    place: Geodetic,
    level_m: f64,
    ground_m: &dyn Fn(f64, f64) -> Option<f64>,
) -> Option<f64> {
    let frame = LocalFrame::at(place);
    (1..=STEPS).find_map(|step| {
        let out_m = NEAR_SEA_M * f64::from(step) / f64::from(STEPS);
        (0..DIRECTIONS).find_map(|way| {
            let way_rad = f64::from(way) / f64::from(DIRECTIONS) * std::f64::consts::TAU;
            let (sin, cos) = way_rad.sin_cos();
            let there =
                Geodetic::from_ecef(frame.to_world(DVec3::new(sin * out_m, 0.0, -cos * out_m)));
            let ground_m = ground_m(there.latitude_rad, there.longitude_rad)?;
            (ground_m - level_m < UNDER_SEA_M).then_some(way_rad)
        })
    })
}

/// The bird on a post, if it has one. A post is known by where it stands, whatever its height.
fn bird_on(at: DVec3, share: f64) -> Option<u64> {
    let place = Geodetic::from_ecef(at);
    let whole = |degrees: f64| (degrees * 1e5).round() as i64 as u64;
    let number = whole(place.latitude_deg()) ^ whole(place.longitude_deg()).rotate_left(32);
    let mut rng = SeededRng::new(number ^ SALT);
    (rng.next_f64() < share).then(|| rng.next_u64())
}

impl Perchers {
    /// How many are drawn.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Whether it is time to look where there are some round `eye`.
    pub(crate) fn wants_a_look(&self, eye: DVec3, seconds: f64) -> bool {
        self.looked.is_none_or(|(at, when)| {
            at.distance(eye) > LOOKED_AFTER_M || !(0.0..LOOKED_EVERY_S).contains(&(seconds - when))
        })
    }

    /// Takes in the posts round `eye`.
    pub(crate) fn look(&mut self, eye: DVec3, seconds: f64, posts: &Posts) {
        self.looked = Some((eye, seconds));
        let on_lights = posts.lights.iter().filter_map(|(at, open_rad)| {
            Some(Bird {
                seed: bird_on(*at, LIGHTS_SHARE)?,
                sort: Percher::Gull,
                at: *at,
                open_rad: *open_rad,
            })
        });
        let on_piles = posts.piles.iter().filter_map(|at| {
            let seed = bird_on(*at, PILES_SHARE)?;
            Some(Bird {
                seed,
                sort: Percher::on_pile(seed),
                at: *at,
                open_rad: SeededRng::new(seed)
                    .fork(9)
                    .range(0.0, std::f64::consts::TAU),
            })
        });
        let mut birds: Vec<Bird> = on_lights.chain(on_piles).collect();
        birds.sort_by(|a, b| a.at.distance(eye).total_cmp(&b.at.distance(eye)));
        birds.truncate(BIRDS_MOST);
        self.birds = birds;
    }

    /// Has those fly off that someone comes at: `who` is where everyone near is.
    fn frighten(&mut self, seconds: f64, who: &[(NetId, DVec3)]) {
        let passed_s = seconds - self.seen.1;
        for (id, at) in who {
            let went_m = self.seen.0.get(id).map_or(0.0, |last| last.distance(*at));
            let speed_m_s = if passed_s > 0.0 {
                went_m / passed_s
            } else {
                0.0
            };
            for bird in &self.birds {
                if bird.at.distance(*at) < bird.sort.shy_m(speed_m_s) {
                    self.flew.entry(bird.seed).or_insert(seconds);
                }
            }
        }
        self.seen = (who.iter().copied().collect(), seconds);
    }

    /// Draws them as they are at `seconds` of the world's clock on a day like `day`, with the
    /// figures of `who` near.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        day: &Outdoors,
        seconds: f64,
        who: &[(NetId, DVec3)],
    ) {
        let render = ports.render.as_mut();
        self.clear(render);
        let Some(first) = self.birds.first().filter(|_| perchers_are_out(day)) else {
            return;
        };
        let middle = LocalFrame::at(Geodetic::from_ecef(first.at));
        self.flew
            .retain(|_, when| (0.0..percher_flies_s()).contains(&(seconds - *when)));
        self.frighten(seconds, who);
        let mut mesh = MeshData::default();
        for bird in &self.birds {
            let ago_s = self.flew.get(&bird.seed).map(|when| seconds - when);
            let is = percher(bird.sort, bird.seed, seconds, bird.open_rad, ago_s);
            let (coat, size) = looks(bird.sort);
            let (east, up, north) = is.at_m;
            let (sin, cos) = (is.heading_rad as f32).sin_cos();
            let home = middle.to_local(bird.at).as_vec3();
            let axes = Axes {
                at: home + Vec3::new(east as f32, up as f32, -north as f32),
                ahead: Vec3::new(sin, 0.0, -cos) * size,
                up: Vec3::Y * size,
                right: Vec3::new(cos, 0.0, sin) * size,
            };
            let own = SeededRng::new(bird.seed).fork(7).next_f64() as f32;
            let times = 1.0 + (own * 2.0 - 1.0) * VARIES;
            let paint = |color: [f32; 3]| color.map(|channel| (channel * times).min(1.0));
            push_bird(&mut mesh, &axes, &is, &coat, paint);
        }
        let Some(material) = self.material(render) else {
            return;
        };
        let Ok(mesh) = render.create_mesh(mesh) else {
            return;
        };
        let at = Transform::from_translation(middle.origin)
            .with_rotation(middle.orientation().as_quat());
        match render.spawn_instance(InstanceDesc::new(mesh, material, at)) {
            Ok(instance) => {
                self.drawn = Some((mesh, instance));
                self.count = self.birds.len();
            }
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }

    fn material(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        once(
            &mut self.material,
            render,
            MaterialDesc {
                roughness: 0.75,
                double_sided: true,
                ..MaterialDesc::default()
            },
        )
    }

    fn clear(&mut self, render: &mut dyn RenderPort) {
        self.count = 0;
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_wildlife::{Pigeon, PigeonWings};

    const NOON: Outdoors = Outdoors {
        air_c: 20.0,
        wind_m_s: 3.0,
        rain_mm_h: 0.0,
        sun_rad: 0.9,
        day_of_year: 150.0,
    };

    fn marina() -> (LocalFrame, Posts) {
        let frame = LocalFrame::at(Geodetic::from_degrees(33.98, -118.45, 2.0));
        // The street is 30 m behind the docks.
        let along = |number: u32, up_m: f64| {
            let behind_m = if up_m > 0.0 { 30.0 } else { 0.0 };
            frame.to_world(DVec3::new(f64::from(number) * 12.0, up_m, behind_m))
        };
        let posts = Posts {
            lights: (0..30).map(|number| (along(number, 8.0), 0.0)).collect(),
            piles: (0..60).map(|number| along(number, 0.0)).collect(),
        };
        (frame, posts)
    }

    #[test]
    fn some_posts_have_a_bird_whatever_the_tide_and_it_goes_from_who_comes() {
        let (frame, posts) = marina();
        let mut ports = ClientPorts::null();
        let mut perchers = Perchers::default();
        assert!(perchers.wants_a_look(frame.origin, 0.0));
        perchers.look(frame.origin, 0.0, &posts);
        assert!(!perchers.wants_a_look(frame.origin, 1.0));
        perchers.update(&mut ports, &NOON, 0.0, &[]);
        let many = perchers.count();
        assert!((15..=BIRDS_MOST).contains(&many), "{many} birds");
        // The same with the docks a metre higher.
        let lifted = Posts {
            lights: posts.lights.clone(),
            piles: posts
                .piles
                .iter()
                .map(|at| frame.to_world(frame.to_local(*at) + DVec3::Y))
                .collect(),
        };
        let before: Vec<u64> = perchers.birds.iter().map(|bird| bird.seed).collect();
        perchers.look(frame.origin, 4.0, &lifted);
        let after: Vec<u64> = perchers.birds.iter().map(|bird| bird.seed).collect();
        assert_eq!(before.len(), after.len());
        assert!(before.iter().all(|seed| after.contains(seed)));

        let on_pile = |bird: &&Bird| (frame.to_local(bird.at).y - 1.0).abs() < 0.1;
        let bird = *perchers.birds.iter().find(on_pile).unwrap();
        // Under a street light nobody troubles the gull on it.
        let light = perchers
            .birds
            .iter()
            .find(|bird| bird.sort == Percher::Gull && !on_pile(bird));
        let under = light.unwrap().at - frame.direction_to_world(DVec3::Y) * 7.0;
        perchers.update(&mut ports, &NOON, 5.0, &[(NetId(1), under)]);
        assert!(perchers.flew.is_empty());
        perchers.update(&mut ports, &NOON, 6.0, &[(NetId(1), bird.at)]);
        assert!(perchers.flew.contains_key(&bird.seed));
        let night = Outdoors {
            sun_rad: -0.4,
            ..NOON
        };
        perchers.update(&mut ports, &night, 31.0, &[]);
        assert_eq!(perchers.count(), 0);
    }

    #[test]
    fn the_sea_is_found_from_the_street_near_it_and_not_from_the_hills() {
        let west_rad = (-118.5_f64).to_radians();
        let ground = |_: f64, longitude: f64| Some((longitude - west_rad) * 1.0e5);
        let near = Geodetic::from_degrees(34.0, -118.4975, 4.0);
        let way_rad = way_to_sea(near, 0.0, &ground).unwrap();
        assert!(way_rad.sin() < -0.4, "{way_rad}");
        let hills = Geodetic::from_degrees(34.0, -118.45, 90.0);
        assert_eq!(way_to_sea(hills, 0.0, &ground), None);
    }

    #[test]
    fn each_sort_stands_on_its_feet_and_has_its_own_height() {
        let drawn = |sort: Percher, wings: PigeonWings| {
            let (coat, size) = looks(sort);
            let axes = Axes {
                at: Vec3::ZERO,
                ahead: Vec3::Z * -size,
                up: Vec3::Y * size,
                right: Vec3::X * size,
            };
            let bird = Pigeon {
                at_m: (0.0, 0.0, 0.0),
                heading_rad: 0.0,
                pecks: 0.0,
                nods: 0.0,
                wings,
            };
            let mut mesh = MeshData::default();
            push_bird(&mut mesh, &axes, &bird, &coat, |color| color);
            assert!(mesh.validate().is_ok());
            let of = |axis: usize| {
                let along = mesh.positions.iter().map(|at| at[axis]);
                along.fold((f32::MAX, f32::MIN), |(low, high), v| {
                    (low.min(v), high.max(v))
                })
            };
            (of(1), of(0))
        };
        for (sort, high_m) in [
            (Percher::Gull, 0.35..0.6),
            (Percher::Cormorant, 0.45..0.8),
            (Percher::Pelican, 0.6..1.05),
            (Percher::Heron, 0.85..1.4),
        ] {
            let (up, _) = drawn(sort, PigeonWings::Folded);
            assert!(high_m.contains(&up.1), "{sort:?} is {} m high", up.1);
            assert!(up.0 > -0.15, "{sort:?} hangs {} m down", up.0);
        }
        let (_, wide) = drawn(Percher::Cormorant, PigeonWings::Held(0.1));
        assert!(wide.1 - wide.0 > 1.0, "{wide:?}");
    }
}
