//! Sanderlings on the beach round the eye: they run after the waves and fly out over the water
//! when somebody comes at them.
//!
//! Nothing of them is sent. Which stretches of the shore have a flock follows from where they
//! are, and where each bird is from the clock, so that players side by side see the same birds
//! until one of them frightens some.

use super::materials::once;
use crate::ClientPorts;
use crate::earth::kelp::{GroundM, square_rng};
use crate::earth::pigeons::{Axes, Coat, push_bird};
use crate::sea::sea_map;
use ow_geo::{Geodetic, LocalFrame, MEAN_RADIUS_M};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_ocean::{Strand, Swash};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::NetId;
use ow_wildlife::{
    EdgeM, Outdoors, PigeonWings, SANDERLINGS_ROAM_M, sanderling, sanderling_shy_m,
    sanderlings_along_m, sanderlings_are_out, sanderlings_fly_s, sanderlings_in_flock,
};
use std::collections::BTreeMap;

/// How far from the eye they are drawn, in metres, and the most flocks at one time.
pub(crate) const SEEN_WITHIN_M: f64 = 90.0;
const FLOCKS_MOST: usize = 4;
/// The side of the squares that have at most one flock each, in metres, and the share of those
/// at the water that have one.
const SQUARE_M: f64 = 45.0;
const SHARE: f64 = 0.4;
/// In how many steps a side a square is looked over for the edge of the water.
const STEPS: u32 = 7;
/// The edge of the water is where the sand is so high over the still sea, in metres, and it is
/// looked for from sand no farther from that than the second.
const EDGE_OVER_SEA_M: f64 = 0.05;
const NEAR_EDGE_M: f64 = 0.45;
/// How steep the sand is there, as metres up for each metre along: less is a flat the sea
/// covers all at once, and more is rock.
const SLOPES: (f64, f64) = (0.012, 0.16);
/// Over how far the slope is taken, in metres.
const SLOPE_OVER_M: f64 = 4.0;
/// How uneven the shore may be where they roam, in metres.
const EVEN_WITHIN_M: f64 = 0.8;
/// How often it is looked where there are some, in seconds, and how far the eye goes before
/// it is again, in metres.
const LOOKED_EVERY_S: f64 = 3.0;
const LOOKED_AFTER_M: f64 = 10.0;
/// Whoever goes slower than this stands still for them, in metres per second.
const STANDS_M_S: f64 = 0.3;
/// How large one is, as a share of a pigeon.
const SIZE: f32 = 0.6;
/// How much lighter or darker than most each may be.
const VARIES: f32 = 0.18;
/// Mixed into the number of a square, so that it draws lots of its own.
const SALT: u64 = 0x7361_6e64_6572;

const SANDERLING: Coat = Coat {
    back: [0.42, 0.42, 0.42],
    wing: [0.36, 0.36, 0.37],
    breast: [0.88, 0.88, 0.87],
    neck: [[0.72, 0.72, 0.71], [0.72, 0.72, 0.71]],
    head: [0.5, 0.5, 0.5],
    bars: [0.07, 0.07, 0.08],
    tail: [0.07, 0.07, 0.08],
    beak: [0.015, 0.015, 0.018],
    feet: [0.02, 0.02, 0.022],
    beak_m: 0.03,
    legs_m: 0.0,
    neck_m: 0.0,
    upright_rad: 0.0,
    wings: 1.0,
};

/// A flock on its stretch of shore.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Flock {
    pub(super) seed: u64,
    /// The edge of the water in the middle of the stretch, in Earth-centred metres.
    pub(super) at: DVec3,
    /// The compass direction to the sea, in radians.
    pub(super) to_sea_rad: f64,
    /// How steep the sand is there, in metres up for each metre along.
    slope: f64,
}

/// The sanderlings round the eye.
#[derive(Debug, Default)]
pub(crate) struct Waders {
    flocks: Vec<Flock>,
    looked: Option<(DVec3, f64)>,
    /// When each flock that is in the air was frightened, in seconds.
    flew: BTreeMap<u64, f64>,
    /// Where everyone near was at the last look, and when that was, in seconds.
    seen: (BTreeMap<NetId, DVec3>, f64),
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    count: usize,
}

/// How the birds of one kind are spread along the shore.
#[derive(Debug)]
pub(super) struct Spread {
    /// Mixed into the number of a square, so that each kind draws lots of its own.
    pub(super) salt: u64,
    /// The side of the squares that have at most one flock each, in metres, and the share of
    /// those at the water that have one.
    pub(super) square_m: f64,
    pub(super) share: f64,
    /// In how many steps a side a square is looked over for the edge of the water.
    pub(super) steps: u32,
    /// How far to each side they roam, and how uneven the shore may be there, in metres.
    pub(super) roams_m: f64,
    pub(super) even_within_m: f64,
    /// How far from the eye they are drawn, in metres, and the most flocks at one time.
    pub(super) within_m: f64,
    pub(super) most: usize,
}

const SANDERLINGS: Spread = Spread {
    salt: SALT,
    square_m: SQUARE_M,
    share: SHARE,
    steps: STEPS,
    roams_m: SANDERLINGS_ROAM_M,
    even_within_m: EVEN_WITHIN_M,
    within_m: SEEN_WITHIN_M,
    most: FLOCKS_MOST,
};

/// The flock of a square, if it has one, with the still sea `level_m` high.
fn flock_in(
    spread: &Spread,
    (row, column): (i64, i64),
    narrow: f64,
    level_m: f64,
    ground_m: GroundM<'_>,
) -> Option<Flock> {
    let mut rng = square_rng(row, column, spread.salt);
    if rng.next_f64() >= spread.share {
        return None;
    }
    let (square_m, steps) = (spread.square_m, spread.steps);
    let seed = rng.next_u64();
    let rad = |metres: f64| metres / MEAN_RADIUS_M;
    let edge_m = level_m + EDGE_OVER_SEA_M;
    let over_m = |latitude: f64, longitude: f64| Some(ground_m(latitude, longitude)? - edge_m);
    let share = |step: u32| (f64::from(step) + 0.5) / f64::from(steps);
    let mut place = None::<(f64, f64, f64)>;
    for step in 0..steps * steps {
        let (north, east) = (share(step / steps), share(step % steps));
        let latitude = rad((row as f64 + north) * square_m);
        let longitude = rad((column as f64 + east) * square_m) / narrow;
        let off_m = over_m(latitude, longitude)?.abs();
        if off_m < NEAR_EDGE_M && place.is_none_or(|(least_m, ..)| off_m < least_m) {
            place = Some((off_m, latitude, longitude));
        }
    }
    let (_, mut latitude, mut longitude) = place?;
    let (mut to_sea_rad, mut slope) = (0.0, 0.0);
    // Down or up the sand to the edge itself.
    for _ in 0..3 {
        let half_m = SLOPE_OVER_M * 0.5;
        let (north, east) = (rad(half_m), rad(half_m) / narrow);
        let rises_north = (over_m(latitude + north, longitude)?
            - over_m(latitude - north, longitude)?)
            / SLOPE_OVER_M;
        let rises_east = (over_m(latitude, longitude + east)?
            - over_m(latitude, longitude - east)?)
            / SLOPE_OVER_M;
        slope = rises_north.hypot(rises_east);
        if !(SLOPES.0..SLOPES.1).contains(&slope) {
            return None;
        }
        to_sea_rad = (-rises_east).atan2(-rises_north);
        let down_m = over_m(latitude, longitude)? / slope;
        latitude += rad(to_sea_rad.cos() * down_m);
        longitude += rad(to_sea_rad.sin() * down_m) / narrow;
    }
    // The shore goes on much the same to both sides.
    let (sin, cos) = to_sea_rad.sin_cos();
    for along_m in [-spread.roams_m, spread.roams_m] {
        let beside_m = over_m(
            latitude + rad(sin * along_m),
            longitude - rad(cos * along_m) / narrow,
        )?;
        if beside_m.abs() > spread.even_within_m {
            return None;
        }
    }
    Some(Flock {
        seed,
        at: Geodetic::new(latitude, longitude, edge_m).to_ecef(),
        to_sea_rad,
        slope,
    })
}

/// The flocks of a kind round `eye`, the nearest first, with the still sea `level_m` high.
pub(super) fn flocks_near(
    spread: &Spread,
    eye: DVec3,
    level_m: f64,
    ground_m: GroundM<'_>,
) -> Vec<Flock> {
    let over = Geodetic::from_ecef(eye);
    if over.height_m - level_m > spread.within_m {
        return Vec::new();
    }
    // The same squares for everyone near: the grid narrows by whole tenths of a degree.
    let per_square = |rad: f64| (rad * MEAN_RADIUS_M / spread.square_m).floor() as i64;
    let band = (over.latitude_rad.to_degrees() * 10.0).round() / 10.0;
    let narrow = band.to_radians().cos().max(0.01);
    let reach = (spread.within_m / spread.square_m).ceil() as i64;
    let (row, column) = (
        per_square(over.latitude_rad),
        per_square(over.longitude_rad * narrow),
    );
    let squares = (-reach..=reach)
        .flat_map(|rows| (-reach..=reach).map(move |columns| (row + rows, column + columns)));
    let mut flocks: Vec<(f64, Flock)> = squares
        .filter_map(|square| flock_in(spread, square, narrow, level_m, ground_m))
        .map(|flock| (flock.at.distance(eye), flock))
        .filter(|(away_m, _)| *away_m < spread.within_m)
        .collect();
    flocks.sort_by(|a, b| a.0.total_cmp(&b.0));
    flocks.truncate(spread.most);
    flocks.into_iter().map(|(_, flock)| flock).collect()
}

impl Waders {
    /// How many are drawn.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Looks where there are some round `eye` with the still sea `level_m` high, if it is time
    /// to.
    fn look(&mut self, eye: DVec3, seconds: f64, level_m: f64, ground_m: GroundM<'_>) {
        let is_known = self.looked.is_some_and(|(at, when)| {
            at.distance(eye) < LOOKED_AFTER_M && (0.0..LOOKED_EVERY_S).contains(&(seconds - when))
        });
        if is_known {
            return;
        }
        self.looked = Some((eye, seconds));
        self.flocks = flocks_near(&SANDERLINGS, eye, level_m, ground_m);
    }

    /// Has the flocks fly up that someone comes at: `who` is where everyone near is.
    fn frighten(&mut self, seconds: f64, who: &[(NetId, DVec3)]) {
        let passed_s = seconds - self.seen.1;
        for (id, at) in who {
            let went_m = self.seen.0.get(id).map_or(0.0, |last| last.distance(*at));
            let speed_m_s = if passed_s > 0.0 {
                went_m / passed_s
            } else {
                0.0
            };
            // They come by whoever stands still, and by what is parked.
            if speed_m_s < STANDS_M_S {
                continue;
            }
            for flock in &self.flocks {
                if self.flew.contains_key(&flock.seed) {
                    continue;
                }
                let along_m = sanderlings_along_m(flock.seed, seconds);
                let (sin, cos) = flock.to_sea_rad.sin_cos();
                let frame = LocalFrame::at(Geodetic::from_ecef(flock.at));
                let middle = frame.to_world(DVec3::new(-cos * along_m, 0.0, -sin * along_m));
                if middle.distance(*at) < sanderling_shy_m(speed_m_s) + SANDERLINGS_ROAM_M * 0.25 {
                    self.flew.insert(flock.seed, seconds);
                }
            }
        }
        self.seen = (who.iter().copied().collect(), seconds);
    }

    /// Draws them as they are round `eye` at `seconds` of the world's clock on a day like
    /// `day`, with the still sea `level_m` high, `waves` running up the sand where they are
    /// known, and the figures of `who` near.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        (day, seconds, level_m, waves): (&Outdoors, f64, f64, Option<Swash>),
        who: &[(NetId, DVec3)],
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        self.clear(render);
        if !sanderlings_are_out(day) {
            return;
        }
        self.look(eye, seconds, level_m, ground_m);
        self.frighten(seconds, who);
        self.flew
            .retain(|_, when| (0.0..sanderlings_fly_s()).contains(&(seconds - *when)));
        let Some(first) = self.flocks.first() else {
            return;
        };
        let middle = LocalFrame::at(Geodetic::from_ecef(first.at));
        let mut mesh = MeshData::default();
        let mut count = 0;
        for flock in &self.flocks {
            let home = LocalFrame::at(Geodetic::from_ecef(flock.at));
            let (east_m, north_m) = sea_map(Geodetic::from_ecef(flock.at));
            let edge = waves.map(|waves| {
                let strand = Strand::new(&waves.surf, east_m, north_m);
                move |seconds: f64| waves.at(&strand, seconds).edge_m / flock.slope
            });
            let edge_m = edge.as_ref().map(|edge| edge as EdgeM<'_>);
            let ago_s = self.flew.get(&flock.seed).map(|when| seconds - when);
            for number in 0..sanderlings_in_flock(flock.seed) {
                let bird = sanderling(flock.seed, number, seconds, flock.to_sea_rad, ago_s, edge_m);
                let (east, up, north) = bird.at_m;
                let mut at = Geodetic::from_ecef(home.to_world(DVec3::new(east, 0.0, -north)));
                // On the sand, or over the water where that is higher.
                let sand_m = ground_m(at.latitude_rad, at.longitude_rad);
                at.height_m = match sand_m {
                    Some(sand_m) if bird.wings == PigeonWings::Folded => sand_m,
                    _ => sand_m.map_or(level_m, |sand_m| sand_m.max(level_m)),
                } + up;
                let (sin, cos) = (bird.heading_rad as f32).sin_cos();
                let axes = Axes {
                    at: middle.to_local(at.to_ecef()).as_vec3(),
                    ahead: Vec3::new(sin, 0.0, -cos) * SIZE,
                    up: Vec3::Y * SIZE,
                    right: Vec3::new(cos, 0.0, sin) * SIZE,
                };
                let own = SeededRng::new(flock.seed).fork(u64::from(number));
                let times = 1.0 + (own.clone().next_f64() as f32 * 2.0 - 1.0) * VARIES;
                let paint = |color: [f32; 3]| color.map(|channel| (channel * times).min(1.0));
                push_bird(&mut mesh, &axes, &bird, &SANDERLING, paint);
                count += 1;
            }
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
                self.count = count;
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
                roughness: 0.8,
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

    const WEST_RAD: f64 = -118.5 * std::f64::consts::PI / 180.0;
    const LEVEL_M: f64 = 0.4;

    /// Ground that rises from the sea in the west, a metre in twenty-five.
    fn shore(_: f64, longitude_rad: f64) -> Option<f64> {
        Some((longitude_rad - WEST_RAD) * MEAN_RADIUS_M * 0.829 * 0.04)
    }

    /// A place on that ground so far north of 34 degrees and so far inland, in metres.
    fn place(north_m: f64, inland_m: f64) -> DVec3 {
        Geodetic::new(
            34.0_f64.to_radians() + north_m / MEAN_RADIUS_M,
            WEST_RAD + inland_m / (MEAN_RADIUS_M * 0.829),
            inland_m * 0.04,
        )
        .to_ecef()
    }

    const DAY: Outdoors = Outdoors {
        air_c: 18.0,
        wind_m_s: 3.0,
        rain_mm_h: 0.0,
        sun_rad: 0.6,
        day_of_year: 20.0,
    };

    /// The first stretch of the shore with a flock, seen from up the beach.
    fn found() -> (Waders, DVec3) {
        for step in 0..40 {
            let eye = place(f64::from(step) * 60.0, 30.0);
            let mut waders = Waders::default();
            let now = (&DAY, 50.0, LEVEL_M, None);
            waders.update(&mut ClientPorts::null(), eye, now, &[], &shore);
            if waders.count() > 0 {
                return (waders, eye);
            }
        }
        panic!("no flock on more than two kilometres of beach");
    }

    #[test]
    fn a_flock_stands_at_the_edge_of_the_water_and_faces_the_sea() {
        let (waders, _) = found();
        assert!(waders.count() >= 7 && waders.flocks.len() <= FLOCKS_MOST);
        for flock in &waders.flocks {
            let at = Geodetic::from_ecef(flock.at);
            assert!((at.height_m - LEVEL_M - EDGE_OVER_SEA_M).abs() < 1e-3);
            let sand_m = shore(at.latitude_rad, at.longitude_rad).unwrap();
            assert!((sand_m - at.height_m).abs() < 0.02, "{sand_m} m, {at:?}");
            assert!((flock.to_sea_rad.sin() + 1.0).abs() < 1e-3);
        }
    }

    #[test]
    fn they_fly_up_from_who_comes_and_stay_away_at_night() {
        let (mut waders, eye) = found();
        let mut ports = ClientPorts::null();
        let flock = waders.flocks[0];
        let far = [(NetId(1), eye)];
        waders.update(&mut ports, eye, (&DAY, 51.0, LEVEL_M, None), &far, &shore);
        let up_before = waders.flew.len();
        // Somebody walks up and down there.
        for second in 0..200 {
            let seconds = 52.0 + f64::from(second);
            let step = DVec3::new(0.0, 0.0, f64::from(second % 2) * 1.4);
            let near = [(NetId(1), flock.at + step)];
            waders.update(
                &mut ports,
                eye,
                (&DAY, seconds, LEVEL_M, None),
                &near,
                &shore,
            );
            if waders.flew.contains_key(&flock.seed) {
                break;
            }
        }
        assert_eq!(up_before, 0);
        assert!(waders.flew.contains_key(&flock.seed));
        let night = Outdoors {
            sun_rad: -0.4,
            ..DAY
        };
        waders.update(&mut ports, eye, (&night, 60.0, LEVEL_M, None), &[], &shore);
        assert_eq!(waders.count(), 0);
    }

    #[test]
    fn there_are_none_on_steep_rock_or_far_from_the_sea() {
        let steep = |_: f64, longitude: f64| shore(0.0, longitude).map(|metres| metres * 12.0);
        let now = (&DAY, 50.0, LEVEL_M, None);
        for step in 0..12 {
            let eye = place(f64::from(step) * 60.0, 5.0);
            let mut waders = Waders::default();
            waders.update(&mut ClientPorts::null(), eye, now, &[], &steep);
            assert_eq!(waders.count(), 0);
            let inland = place(f64::from(step) * 60.0, 400.0);
            waders.update(&mut ClientPorts::null(), inland, now, &[], &shore);
            assert_eq!(waders.count(), 0);
        }
    }
}
