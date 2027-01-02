//! What lives on the floor of the sea near the shore: rays that glide over the sand or lie on
//! it, and sea stars.
//!
//! None of them is sent. Where each is follows from the square of sea floor it keeps to and
//! from the clock, so that divers side by side see the same. They keep away from nobody and
//! sting nobody.

use crate::ClientPorts;
use crate::earth::kelp::{Drawn, GroundM, erase, push_piece, show, square_rng};
use ow_geo::{Geodetic, LocalFrame, MEAN_RADIUS_M};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData, RenderPort};
use std::f64::consts::TAU;
use std::ops::Range;

/// How far from the eye they are drawn, in metres, and how high over the sea the eye may be.
const SEEN_WITHIN_M: f64 = 26.0;
const SEEN_FROM_M: f64 = 6.0;
/// It is looked again who lives about once the eye has gone this far, in metres, and at least
/// this often, in seconds, for the sea floor may not have arrived.
const LOOKED_AFTER_M: f64 = 4.0;
const LOOKED_EVERY_S: f64 = 2.0;
/// How deep the sea is where each lives, in metres.
const RAY_DEPTH_M: (f64, f64) = (1.6, 16.0);
const STAR_DEPTH_M: (f64, f64) = (2.5, 24.0);
/// The sides of the squares that have at most one of each, in metres, and the share that has.
const RAY_SQUARE_M: f64 = 17.0;
const RAYS: f64 = 0.25;
const STAR_SQUARE_M: f64 = 4.5;
const STARS: f64 = 0.22;
/// The share of the rays that lie on the sand.
const RESTING: f64 = 0.4;
/// How wide a ray is from tip to tip, in metres, how fast it glides, in metres per second,
/// how far round it goes, how high over the sand, and how much higher and lower at times.
const RAY_WIDE_M: (f64, f64) = (0.45, 1.15);
const RAY_M_S: f64 = 0.75;
const RAY_ROUND_M: (f64, f64) = (3.0, 7.0);
const RAY_OVER_M: f64 = 0.55;
const RAY_RISES_M: f64 = 0.25;
/// How far over the sand what lies on it is drawn, in metres.
const LIES_OVER_M: f64 = 0.05;
/// How often its wings beat, in beats a second, and how far their tips go up and down, as a
/// share of its width.
const BEATS_HZ: f64 = 0.55;
const BEAT_SHARE: f64 = 0.16;
/// How far a star is across from its middle to the tip of an arm, in metres.
const STAR_M: (f64, f64) = (0.09, 0.2);
/// The outline of one side of a ray from its nose to the root of its tail: how far out and how
/// far ahead, as shares of its width.
const EDGE: [(f64, f64); 6] = [
    (0.0, 0.33),
    (0.16, 0.27),
    (0.36, 0.1),
    (0.5, -0.06),
    (0.28, -0.2),
    (0.04, -0.3),
];
/// The colours, linear: two rays' and three stars'.
const RAY: [[f32; 3]; 2] = [[0.022, 0.018, 0.016], [0.05, 0.035, 0.022]];
const STAR: [[f32; 3]; 3] = [[0.52, 0.16, 0.03], [0.24, 0.05, 0.16], [0.42, 0.27, 0.12]];
const RAY_SALT: u64 = 0x7261_7973;
const STAR_SALT: u64 = 0x7374_6172;

/// Something that lives in the sea: the place on the sea floor it keeps to, and its number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Home {
    pub(super) at: Geodetic,
    pub(super) seed: u64,
}

/// The squares of sea floor that have at most one home of some kind each.
#[derive(Debug, Clone, Copy)]
pub(super) struct Squares {
    /// The length of their sides, in metres.
    pub(super) side_m: f64,
    /// The share of them that has one.
    pub(super) share: f64,
    /// Sets the generator apart from others that go by the same squares.
    pub(super) salt: u64,
    /// How far from the eye they are looked for, in metres.
    pub(super) within_m: f64,
}

/// What lives on the sea floor round the eye.
#[derive(Debug, Default)]
pub(crate) struct SeabedLife {
    rays: Vec<Home>,
    stars: Vec<Home>,
    looked: Option<(DVec3, f64)>,
    material: Option<MaterialHandle>,
    drawn: Option<Drawn>,
    count: usize,
}

/// How much narrower a degree of longitude is than one of latitude for the squares round a
/// latitude: by whole tenths of a degree, so that the squares are the same for everyone near.
pub(super) fn narrow_at(latitude_rad: f64) -> f64 {
    let band = (latitude_rad.to_degrees() * 10.0).round() / 10.0;
    band.to_radians().cos().max(0.01)
}

/// Where such creatures or plants are at home round the eye, on the floor of a sea that stands at
/// `level_m`, where it is as deep as they like.
pub(super) fn homes(
    eye: Geodetic,
    squares: Squares,
    sea: (f64, (f64, f64)),
    ground_m: GroundM<'_>,
) -> Vec<Home> {
    let narrow = narrow_at(eye.latitude_rad);
    let square = |radians: f64| (radians * MEAN_RADIUS_M / squares.side_m).floor() as i64;
    let (middle_row, middle_column) =
        (square(eye.latitude_rad), square(eye.longitude_rad * narrow));
    let reach = (squares.within_m / squares.side_m).ceil() as i64;
    let about = |middle: i64| middle - reach..middle + reach + 1;
    let among = (about(middle_row), about(middle_column));
    homes_among(among, narrow, squares, sea, ground_m)
}

/// The same in some rows and columns of the squares.
pub(super) fn homes_among(
    (rows, columns): (Range<i64>, Range<i64>),
    narrow: f64,
    squares: Squares,
    (level_m, depth_m): (f64, (f64, f64)),
    ground_m: GroundM<'_>,
) -> Vec<Home> {
    let square_m = squares.side_m;
    let mut found = Vec::new();
    for row in rows {
        for column in columns.clone() {
            let mut rng = square_rng(row, column, squares.salt);
            if rng.next_f64() >= squares.share {
                continue;
            }
            let latitude = (row as f64 + rng.next_f64()) * square_m / MEAN_RADIUS_M;
            let longitude = (column as f64 + rng.next_f64()) * square_m / (MEAN_RADIUS_M * narrow);
            let Some(floor_m) = ground_m(latitude, longitude) else {
                continue;
            };
            if (depth_m.0..depth_m.1).contains(&(level_m - floor_m)) {
                found.push(Home {
                    at: Geodetic::new(latitude, longitude, floor_m),
                    seed: rng.next_u64(),
                });
            }
        }
    }
    found
}

/// Where a ray is at some second, east and north of its home, and the direction it faces, in
/// radians. One that lies still gives only the way it faces.
fn glide(seed: u64, seconds: f64) -> Result<(f64, f64, f64), f64> {
    let mut rng = SeededRng::new(seed);
    let from_rad = rng.range(0.0, TAU);
    if rng.next_f64() < RESTING {
        return Err(from_rad);
    }
    let round_m = rng.range(RAY_ROUND_M.0, RAY_ROUND_M.1);
    let way = if rng.next_f64() < 0.5 { -1.0 } else { 1.0 };
    let turn = from_rad + way * seconds * RAY_M_S / round_m;
    // Round a circle, so it faces a right angle on from where it is.
    Ok((
        turn.sin() * round_m,
        turn.cos() * round_m,
        turn + way * TAU / 4.0,
    ))
}

/// Adds a piece whose front is the side that looks up, for the light falls on that.
fn push_upward(mesh: &mut MeshData, corners: [Vec3; 4], colors: [[f32; 4]; 4]) {
    let [a, b, c, d] = corners;
    let looks_up = (c - a).cross(d - b).y > 0.0;
    let [first, second, third, fourth] = colors;
    if looks_up {
        push_piece(mesh, corners, Vec3::Y, colors);
    } else {
        push_piece(mesh, [a, d, c, b], Vec3::Y, [first, fourth, third, second]);
    }
}

/// How a ray holds itself.
#[derive(Debug, Clone, Copy)]
enum Lies {
    /// Its wings beat, and are so many beats on.
    Beating(f64),
    /// It lies on sand that rises so much a metre to the east and to the north.
    OnSand((f64, f64)),
}

/// Adds a ray so wide whose middle is at `at`, with Y up, holding itself
/// as `lies` says.
fn push_ray(
    mesh: &mut MeshData,
    at: Vec3,
    (wide_m, heading_rad): (f64, f64),
    lies: Lies,
    color: [f32; 3],
) {
    let (sin, cos) = heading_rad.sin_cos();
    let place = |out: f64, ahead: f64| {
        let thick = 0.055 * (1.0 - out.abs() * 1.9).max(0.0) * (1.0 - ahead.abs());
        let (east, north) = (sin * ahead + cos * out, cos * ahead - sin * out);
        let swing = match lies {
            // The beat runs from the front to the back of the wing.
            Lies::Beating(beat) => {
                ((beat - ahead * 0.5) * TAU).sin() * BEAT_SHARE * (out.abs() * 2.0).powi(2)
            }
            Lies::OnSand((up_east, up_north)) => up_east * east + up_north * north,
        };
        at + (DVec3::new(east, swing + thick, -north) * wide_m).as_vec3()
    };
    let [r, g, b] = color;
    let (back, rim) = ([r, g, b, 1.0], [r * 1.7, g * 1.7, b * 1.7, 1.0]);
    for pair in EDGE.windows(2) {
        let [(out, ahead), (next_out, next_ahead)] = *pair else {
            continue;
        };
        for side in [-1.0, 1.0] {
            let corners = [
                place(0.0, ahead),
                place(side * out, ahead),
                place(side * next_out, next_ahead),
                place(0.0, next_ahead),
            ];
            push_upward(mesh, corners, [back, rim, rim, back]);
        }
    }
    let root = EDGE.last().map_or(0.0, |(_, ahead)| *ahead);
    let tail = [
        place(-0.012, root),
        place(0.012, root),
        place(0.002, root - 0.6),
        place(-0.002, root - 0.6),
    ];
    push_upward(mesh, tail, [back; 4]);
}

/// Adds a sea star that lies at `at`, with Y up, on sand that rises so much a metre to the
/// east and to the north.
fn push_star(mesh: &mut MeshData, at: Vec3, (up_east, up_north): (f64, f64), seed: u64) {
    let mut rng = SeededRng::new(seed);
    let long_m = rng.range(STAR_M.0, STAR_M.1) as f32;
    let from = rng.range(0.0, TAU) as f32;
    let [r, g, b] = STAR[rng.index(STAR.len())];
    let (middle, edge) = ([r, g, b, 1.0], [r * 0.6, g * 0.6, b * 0.6, 1.0]);
    let place = |turn: f32, out: f32, up: f32| {
        let angle = from + turn * std::f32::consts::TAU;
        let (east, north) = (angle.sin() * out, angle.cos() * out);
        let rises = up_east as f32 * east + up_north as f32 * north;
        at + Vec3::new(east, up + rises, -north) * long_m
    };
    for arm in 0..5 {
        let turn = arm as f32 / 5.0;
        let corners = [
            place(turn, 0.0, 0.2),
            place(turn - 0.1, 0.36, 0.03),
            place(turn, 1.0, 0.03),
            place(turn + 0.1, 0.36, 0.03),
        ];
        push_upward(mesh, corners, [middle, edge, middle, edge]);
    }
}

impl SeabedLife {
    /// How many are drawn.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Draws them round `eye` in a sea that stands at `level_m`, `seconds` into the clock.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        (seconds, level_m): (f64, f64),
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        erase(render, &mut self.drawn);
        self.count = 0;
        let place = Geodetic::from_ecef(eye);
        let is_seen = place.height_m - level_m < SEEN_FROM_M;
        let looks = self.looked.is_none_or(|(from, at_s)| {
            from.distance(eye) > LOOKED_AFTER_M
                || !(0.0..LOOKED_EVERY_S).contains(&(seconds - at_s))
        });
        if !is_seen {
            self.looked = None;
            self.rays.clear();
            self.stars.clear();
        } else if looks {
            self.looked = Some((eye, seconds));
            let squares = |side_m, share, salt| Squares {
                side_m,
                share,
                salt,
                within_m: SEEN_WITHIN_M,
            };
            let rays = squares(RAY_SQUARE_M, RAYS, RAY_SALT);
            self.rays = homes(place, rays, (level_m, RAY_DEPTH_M), ground_m);
            let stars = squares(STAR_SQUARE_M, STARS, STAR_SALT);
            self.stars = homes(place, stars, (level_m, STAR_DEPTH_M), ground_m);
        }
        if self.rays.is_empty() && self.stars.is_empty() {
            return;
        }
        let frame = LocalFrame::at(Geodetic {
            height_m: level_m,
            ..place
        });
        let mut mesh = MeshData::default();
        for star in &self.stars {
            let at = frame.to_local(star.at.to_ecef());
            if at.length() < SEEN_WITHIN_M {
                let at = at.as_vec3() + Vec3::Y * LIES_OVER_M as f32;
                push_star(&mut mesh, at, rises(star.at, ground_m), star.seed);
                self.count += 1;
            }
        }
        for ray in &self.rays {
            let is_there = push_glider(&mut mesh, &frame, ray, seconds, ground_m);
            self.count += usize::from(is_there);
        }
        if let Some(material) = self.material_in(render) {
            self.drawn = show(render, mesh, material, &frame);
        }
    }

    fn material_in(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            let skin = MaterialDesc {
                roughness: 0.6,
                double_sided: true,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(skin).ok();
        }
        self.material
    }
}

/// How much the sea floor rises a metre to the east and to the north of a place, or nothing
/// where that is not known.
pub(super) fn rises(at: Geodetic, ground_m: GroundM<'_>) -> (f64, f64) {
    let step_rad = RAY_WIDE_M.0 / MEAN_RADIUS_M;
    let narrow = at.latitude_rad.cos().max(0.01);
    let rise = |north: f64, east: f64| {
        let place = |way: f64| {
            ground_m(
                at.latitude_rad + north * way * step_rad,
                at.longitude_rad + east * way * step_rad / narrow,
            )
        };
        Some((place(1.0)? - place(-1.0)?) / (RAY_WIDE_M.0 * 2.0))
    };
    (rise(0.0, 1.0).unwrap_or(0.0), rise(1.0, 0.0).unwrap_or(0.0))
}

/// Adds a ray where it is by now. Returns whether the sea floor is known there.
fn push_glider(
    mesh: &mut MeshData,
    frame: &LocalFrame,
    ray: &Home,
    seconds: f64,
    ground_m: GroundM<'_>,
) -> bool {
    let mut rng = SeededRng::new(ray.seed).fork(1);
    let wide_m = rng.range(RAY_WIDE_M.0, RAY_WIDE_M.1);
    let color = RAY[rng.index(RAY.len())];
    let phase = rng.next_f64();
    let (at, heading_rad, lies) = match glide(ray.seed, seconds) {
        Err(heading_rad) => (
            Geodetic {
                height_m: ray.at.height_m + LIES_OVER_M,
                ..ray.at
            },
            heading_rad,
            Lies::OnSand(rises(ray.at, ground_m)),
        ),
        Ok((east_m, north_m, heading_rad)) => {
            let latitude = ray.at.latitude_rad + north_m / MEAN_RADIUS_M;
            let longitude =
                ray.at.longitude_rad + east_m / (MEAN_RADIUS_M * ray.at.latitude_rad.cos());
            let Some(floor_m) = ground_m(latitude, longitude) else {
                return false;
            };
            let rises_m = ((seconds * 0.07 + phase) * TAU).sin() * RAY_RISES_M;
            let height_m = floor_m + RAY_OVER_M + rises_m;
            let beat = seconds * BEATS_HZ + phase;
            (
                Geodetic::new(latitude, longitude, height_m),
                heading_rad,
                Lies::Beating(beat),
            )
        }
    };
    let at = frame.to_local(at.to_ecef());
    push_ray(mesh, at.as_vec3(), (wide_m, heading_rad), lies, color);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eye(height_m: f64) -> Geodetic {
        Geodetic::from_degrees(34.005, -118.51, height_m)
    }

    #[test]
    fn they_live_where_the_sea_is_neither_too_shallow_nor_too_deep() {
        let mut ports = ClientPorts::null();
        let mut count = |eye_m: f64, floor_m: f64| {
            let mut life = SeabedLife::default();
            life.update(&mut ports, eye(eye_m).to_ecef(), (10.0, 0.0), &|_, _| {
                Some(floor_m)
            });
            life.count()
        };
        let there = count(-4.0, -6.0);
        assert!((8..60).contains(&there), "{there} on the sea floor");
        assert_eq!(count(-4.0, -6.0), there);
        assert_eq!(count(1.0, -0.5), 0);
        assert_eq!(count(-30.0, -40.0), 0);
        assert_eq!(count(40.0, -6.0), 0, "from the air none is seen");
    }

    #[test]
    fn a_ray_glides_as_fast_as_it_can_or_lies_still_and_faces_where_it_goes() {
        let mut resting = 0;
        for seed in 0..60 {
            let (Ok(was), Ok(is)) = (glide(seed, 100.0), glide(seed, 100.1)) else {
                assert_eq!(glide(seed, 0.0), glide(seed, 50.0));
                resting += 1;
                continue;
            };
            let (east, north) = (is.0 - was.0, is.1 - was.1);
            assert!((east.hypot(north) / 0.1 - RAY_M_S).abs() < 0.01);
            let ahead = was.2.sin() * east + was.2.cos() * north;
            assert!(ahead > 0.99 * east.hypot(north), "it goes ahead");
        }
        assert!((12..36).contains(&resting), "{resting} of 60 lie still");
    }

    #[test]
    fn each_is_drawn_whole_and_no_larger_than_it_is() {
        let far = |mesh: &MeshData| {
            assert_eq!(mesh.validate(), Ok(()));
            for corners in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = corners.map(|at| Vec3::from_array(mesh.positions[at as usize]));
                assert!((b - a).cross(c - a).y > -1e-6, "its front looks up");
            }
            let away = |at: &[f32; 3]| Vec3::from_array(*at).length();
            mesh.positions.iter().map(away).fold(0.0, f32::max)
        };
        let mut ray = MeshData::default();
        push_ray(&mut ray, Vec3::ZERO, (1.0, 0.6), Lies::Beating(0.3), RAY[0]);
        // Its tail is as long again as its body.
        assert!((0.85..0.95).contains(&far(&ray)), "{}", far(&ray));
        let mut star = MeshData::default();
        push_star(&mut star, Vec3::ZERO, (0.0, 0.0), 5);
        assert!((0.09..0.21).contains(&far(&star)), "{}", far(&star));
    }
}
