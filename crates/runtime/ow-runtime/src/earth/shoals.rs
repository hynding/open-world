//! Shoals of small fish at the top of the sea: a dark patch that boils with white where they
//! break the water, fish that leap out of it, and for a diver a ball of them that turns.
//!
//! Nothing of them is sent. Where there is one `ow_wildlife` says for the server too, which
//! has the birds and the dolphins come to it; the rest follows from its number and the clock.

use crate::ClientPorts;
use crate::earth::kelp::{Drawn, GroundM, erase, push_piece, show};
use crate::earth::materials::once;
use crate::sea::{sea_map, swell_trains, waves};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Vec3, smoothstep};
use ow_ocean::{Ocean, SwellTrain};
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData, SeaDesc};
use ow_wildlife::{SHOAL_DEPTH_M, Shoal, opens_m, shoals_near};
use std::f64::consts::TAU;

/// How far from the eye one is drawn, in metres, how high the eye may be over the sea, and
/// from how near its fish are seen under water.
const SEEN_WITHIN_M: f64 = 520.0;
const SEEN_BELOW_M: f64 = 260.0;
const FISH_WITHIN_M: f64 = 34.0;
/// How often it is looked which there are, in seconds, and how far the eye goes before it is
/// again, in metres.
const LOOKS_EVERY_S: f64 = 1.0;
const LOOKS_AFTER_M: f64 = 25.0;
/// How many splashes there are at once in one that is whole, how long each takes, in seconds,
/// how high and how wide it gets, in metres, and from how far off they are drawn larger so as
/// not to be lost.
const SPLASHES: usize = 130;
const SPLASH_S: (f64, f64) = (0.45, 1.0);
const SPLASH_M: (f64, f64) = (0.1, 0.34);
const SPLASH_WIDE_M: (f64, f64) = (0.05, 0.16);
const LARGER_FROM_M: f64 = 90.0;
/// How many fish are in the air or about to be, how high they leap, in metres, and how long
/// that takes them, in seconds.
const LEAPERS: usize = 26;
const LEAPS_M: (f64, f64) = (0.15, 0.5);
const LEAP_S: f64 = 1.3;
/// How long a fish is, in metres.
const FISH_M: (f64, f64) = (0.1, 0.16);
/// How many there are in the ball, how deep its middle is and how high it reaches from there,
/// in metres, and how fast they go round, in metres per second.
const BALL: usize = 620;
const BALL_DEEP_M: f64 = 2.0;
const BALL_HIGH_M: f64 = 1.5;
const BALL_M_S: f64 = 1.5;
/// How much of itself a shoal draws together when there is a diver in it.
const BALL_SHARE: f64 = 0.55;
/// How high over the water what lies on it is drawn, in metres, and how much nearer the eye it
/// is taken to be than it is, as a share.
const OVER_M: f64 = 0.03;
const NEARER: f32 = 0.0006;
/// The colours: foam, the patch with how much it hides, and a fish from the side and the back.
const FOAM: [f32; 4] = [0.9, 0.93, 0.95, 1.0];
const PATCH: [f32; 4] = [0.02, 0.045, 0.05, 0.5];
const SILVER: [f32; 4] = [0.62, 0.68, 0.72, 1.0];
const BACK: [f32; 4] = [0.08, 0.16, 0.2, 1.0];
/// The corners of the patch round its middle, and its rings with how much each hides.
const AROUND: usize = 22;
const RINGS: [(f64, f32); 4] = [(0.0, 1.0), (0.5, 0.95), (0.85, 0.5), (1.25, 0.0)];

/// The shoals round the eye.
#[derive(Debug, Default)]
pub(crate) struct ShoalLayer {
    looked: Option<(DVec3, f64)>,
    /// Those in water that is deep enough.
    near: Vec<Shoal>,
    trains: Vec<SwellTrain>,
    /// What the patch is made of, and all else.
    patch: Option<MaterialHandle>,
    white: Option<MaterialHandle>,
    drawn: [Option<Drawn>; 2],
}

/// Two numbers from 0 to 1 that belong to a turn of a thing of a shoal, and a third.
fn lots(seed: u64, which: usize, turn: f64) -> [f64; 3] {
    let mut rng = SeededRng::new(seed)
        .fork(which as u64)
        .fork(turn as i64 as u64);
    [rng.next_f64(), rng.next_f64(), rng.next_f64()]
}

fn between((least, most): (f64, f64), share: f64) -> f64 {
    least + (most - least) * share
}

/// Adds a little fish at `at` that heads along `ahead` with its back along `up`.
fn push_fish(mesh: &mut MeshData, at: Vec3, (ahead, up): (Vec3, Vec3), long_m: f32, beat: f32) {
    let right = ahead.cross(up).normalize_or(Vec3::X);
    let nose = at + ahead * (long_m * 0.5);
    let tail = at - ahead * (long_m * 0.36) + right * (beat * long_m * 0.07);
    let (top, under) = (at + up * (long_m * 0.11), at - up * (long_m * 0.12));
    for side in [1.0_f32, -1.0] {
        let out = right * side;
        let flank = at + out * (long_m * 0.055);
        let over = (up + out * 0.6).normalize_or(up);
        push_piece(
            mesh,
            [nose, flank, tail, top],
            over,
            [SILVER, SILVER, SILVER, BACK],
        );
        push_piece(mesh, [nose, flank, tail, under], out, [SILVER; 4]);
    }
    let end = at - ahead * (long_m * 0.52) + right * (beat * long_m * 0.16);
    let (high, low) = (end + up * (long_m * 0.1), end - up * (long_m * 0.1));
    push_piece(mesh, [tail, high, end, low], right, [BACK; 4]);
}

/// The top of the water as the shoal has it: metres over the middle's level at so many
/// metres east and north of it.
type Top<'a> = &'a dyn Fn(f64, f64) -> f64;

/// Adds the dark patch of a shoal, its middle at `home`.
fn push_patch(mesh: &mut MeshData, shoal: &Shoal, home: Vec3, top: Top<'_>) {
    let first = mesh.positions.len() as u32;
    let [red, green, blue, hides] = PATCH;
    for (out, thick) in RINGS {
        for corner in 0..AROUND {
            let turn = corner as f64 / AROUND as f64 * TAU;
            // It is never quite round.
            let own = 1.0
                + 0.18 * (turn * 2.0 + shoal.been_s * 0.21).sin()
                + 0.12 * (turn * 3.0 - shoal.been_s * 0.33).sin();
            let (sin, cos) = turn.sin_cos();
            let out_m = shoal.radius_m * out * own;
            let (east, north) = (sin * out_m, cos * out_m);
            let up = top(east, north) + OVER_M;
            let at = home + Vec3::new(east as f32, up as f32, -north as f32);
            mesh.positions.push(at.to_array());
            mesh.normals.push([0.0, 1.0, 0.0]);
            let hides = hides * thick * shoal.share as f32;
            mesh.colors.push([red, green, blue, hides]);
        }
    }
    let around = AROUND as u32;
    for ring in 0..RINGS.len() as u32 - 1 {
        for corner in 0..around {
            let next = (corner + 1) % around;
            let (a, b) = (first + ring * around + corner, first + ring * around + next);
            let (c, d) = (a + around, b + around);
            mesh.indices.extend([a, c, d, a, d, b]);
        }
    }
}

/// Adds what breaks the water over a shoal: splashes, and fish in the air. `away_m` is how far
/// off the eye is, which is toward `eye`.
fn push_boil(
    mesh: &mut MeshData,
    shoal: &Shoal,
    (home, eye): (Vec3, Vec3),
    seconds: f64,
    top: Top<'_>,
) {
    let away_m = f64::from(home.distance(eye));
    let larger = (away_m / LARGER_FROM_M).clamp(1.0, 3.5);
    // Fewer and larger ones from afar.
    let count = (SPLASHES as f64 * shoal.share / larger.sqrt()) as usize;
    let to_eye = eye - home;
    let aside = Vec3::new(-to_eye.z, 0.0, to_eye.x).normalize_or(Vec3::X);
    let place = |[around, out, _]: [f64; 3], reach: f64| {
        let (sin, cos) = (around * TAU).sin_cos();
        let out_m = shoal.radius_m * reach * out.sqrt();
        (sin * out_m, cos * out_m)
    };
    for which in 0..count {
        let own = lots(shoal.seed, which, -1.0);
        let lasts_s = between(SPLASH_S, own[0]);
        let clock = seconds / lasts_s + own[1];
        let lot = lots(shoal.seed, which, clock.floor());
        let through = clock - clock.floor();
        let (east, north) = place(lot, 0.95);
        let up = top(east, north) + OVER_M;
        let at = home + Vec3::new(east as f32, up as f32, -north as f32);
        let rises = (through * std::f64::consts::PI).sin();
        let high_m = (between(SPLASH_M, lot[2]) * rises * larger) as f32;
        let wide_m = (between(SPLASH_WIDE_M, lot[2]) * (0.6 + through) * larger) as f32;
        let (left, right) = (at - aside * wide_m, at + aside * wide_m);
        let lean = aside * (wide_m * (lot[0] as f32 - 0.5));
        let tip = at + Vec3::Y * high_m;
        let corners = [
            left,
            right,
            tip + lean + aside * (wide_m * 0.3),
            tip + lean - aside * (wide_m * 0.4),
        ];
        push_piece(mesh, corners, Vec3::Y, [FOAM; 4]);
        // The ring it leaves on the water.
        let flat = aside.cross(Vec3::Y) * (wide_m * 0.8);
        let low = Vec3::Y * 0.01;
        push_piece(
            mesh,
            [left + low, at + flat + low, right + low, at - flat + low],
            Vec3::Y,
            [FOAM; 4],
        );
    }
    if away_m > SEEN_WITHIN_M * 0.4 {
        return;
    }
    for which in 0..(LEAPERS as f64 * shoal.share) as usize {
        let which = which + SPLASHES;
        let own = lots(shoal.seed, which, -1.0);
        let clock = seconds / LEAP_S + own[1];
        let lot = lots(shoal.seed, which, clock.floor());
        // It is out of the water for the first part of its turn.
        let through = (clock - clock.floor()) * 2.2;
        if through >= 1.0 {
            continue;
        }
        let (east, north) = place(lot, 0.9);
        let (sin, cos) = (lot[2] * TAU).sin_cos();
        let high_m = between(LEAPS_M, own[2]);
        let gone_m = (through - 0.5) * high_m * 2.2;
        let up = top(east, north) + 4.0 * high_m * through * (1.0 - through);
        let at = home
            + Vec3::new(
                (east + sin * gone_m) as f32,
                up as f32,
                -(north + cos * gone_m) as f32,
            );
        let climbs = (1.0 - 2.0 * through) as f32 * 1.6;
        let ahead = Vec3::new(sin as f32, climbs, -cos as f32).normalize_or(Vec3::X);
        let right = Vec3::new(cos as f32, 0.0, sin as f32);
        let long_m = (between(FISH_M, own[0]) * larger.sqrt()) as f32;
        push_fish(
            mesh,
            at,
            (ahead, right.cross(ahead)),
            long_m,
            (through * 30.0).sin() as f32,
        );
    }
}

/// Adds the fish of a shoal under the water, as a diver at `eye` sees them.
fn push_ball(mesh: &mut MeshData, shoal: &Shoal, home: Vec3, eye: Vec3, seconds: f64) {
    let reach_m = shoal.radius_m * BALL_SHARE;
    for which in 0..(BALL as f64 * shoal.share) as usize {
        let [round, out, high] = lots(shoal.seed ^ 1, which, 0.0);
        let out_m = reach_m * (0.25 + 0.75 * out.sqrt());
        let swells = 1.0 + 0.12 * (seconds * 0.5 + round * 9.0).sin();
        let turn = round * TAU + seconds * BALL_M_S / out_m.max(1.0);
        let (sin, cos) = turn.sin_cos();
        let narrows = (1.0 - (out_m / (reach_m * 1.15)).powi(2)).max(0.05).sqrt();
        let up = -BALL_DEEP_M
            + (high * 2.0 - 1.0) * BALL_HIGH_M * narrows
            + 0.15 * (turn * 3.0 + seconds).sin();
        let at = Vec3::new(
            (sin * out_m * swells) as f32,
            (up.min(-0.25)) as f32,
            (-cos * out_m * swells) as f32,
        );
        let mut at = home + at;
        // They make room for whoever swims among them.
        let from = at - eye;
        let opens = opens_m((f64::from(from.x), f64::from(from.y), f64::from(from.z))) as f32;
        at = at + from.normalize_or(Vec3::Y) * opens;
        if at.y > home.y - 0.15 {
            continue;
        }
        let ahead = Vec3::new(cos as f32, 0.0, sin as f32);
        let beat = (seconds * 16.0 + round * 40.0).sin() as f32;
        let long_m = between(FISH_M, high) as f32;
        push_fish(mesh, at, (ahead, Vec3::Y), long_m, beat);
    }
}

impl ShoalLayer {
    /// How many there are round the eye.
    pub(crate) fn count(&self) -> usize {
        self.near.len()
    }

    /// Draws those round `eye`, `seconds` into the clock that everyone goes by, on a sea that
    /// stands at `level_m`, in metres above the ellipsoid.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        seconds: f64,
        (sea, level_m): (&SeaDesc, f64),
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        for drawn in &mut self.drawn {
            erase(render, drawn);
        }
        let place = Geodetic::from_ecef(eye);
        if place.height_m - level_m > SEEN_BELOW_M {
            self.near.clear();
            self.looked = None;
            return;
        }
        let here = (place.latitude_rad, place.longitude_rad);
        let looks = self.looked.is_none_or(|(from, at_s)| {
            from.distance(eye) > LOOKS_AFTER_M || !(0.0..LOOKS_EVERY_S).contains(&(seconds - at_s))
        });
        if looks {
            self.looked = Some((eye, seconds));
        }
        // They drift and come and go all the time; only the ground under them is asked for now
        // and then.
        let known: Vec<u64> = self.near.iter().map(|shoal| shoal.seed).collect();
        self.near = shoals_near(here, SEEN_WITHIN_M, seconds);
        self.near.retain(|shoal| {
            if looks {
                let ground_m = ground_m(shoal.at.0, shoal.at.1);
                ground_m.is_some_and(|ground_m| ground_m < level_m - SHOAL_DEPTH_M)
            } else {
                known.contains(&shoal.seed)
            }
        });
        if self.near.is_empty() {
            return;
        }
        if self.trains.is_empty() {
            self.trains = swell_trains();
        }
        let mut ocean = Ocean::calm(0.0);
        ocean.waves = waves(&self.trains, f64::from(sea.swell_m));
        let frame = LocalFrame::at(Geodetic {
            height_m: level_m,
            ..place
        });
        let eye_at = frame.to_local(eye).as_vec3();
        let is_under = place.height_m < level_m;
        let (mut patch, mut white) = (MeshData::default(), MeshData::default());
        for shoal in &self.near {
            let (latitude, longitude) = shoal.at;
            let middle = Geodetic::new(latitude, longitude, level_m);
            let home = frame.to_local(middle.to_ecef()).as_vec3();
            let away_m = f64::from(home.distance(eye_at));
            let (east_m, north_m) = sea_map(middle);
            let round = ocean.round(east_m, north_m, sea.seconds);
            let top = |east: f64, north: f64| round.height_m(east, north);
            if away_m < FISH_WITHIN_M + shoal.radius_m {
                push_ball(&mut white, shoal, home, eye_at, seconds);
            }
            if !is_under {
                // From near by one looks into it instead.
                let near = smoothstep(4.0, 14.0, away_m);
                let seen = Shoal {
                    share: shoal.share * near,
                    ..*shoal
                };
                push_patch(&mut patch, &seen, home, &top);
                push_boil(&mut white, shoal, (home, eye_at), seconds, &top);
            }
        }
        let on_water = MaterialDesc {
            roughness: 1.0,
            double_sided: true,
            alpha_blend: true,
            depth_bias_fraction: NEARER,
            ..MaterialDesc::default()
        };
        if let Some(material) = once(&mut self.patch, render, on_water) {
            self.drawn[0] = show(render, patch, material, &frame);
        }
        let solid = MaterialDesc {
            roughness: 0.45,
            double_sided: true,
            depth_bias_fraction: NEARER * 2.0,
            ..MaterialDesc::default()
        };
        if let Some(material) = once(&mut self.white, render, solid) {
            self.drawn[1] = show(render, white, material, &frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL_M: f64 = -35.0;

    /// An eye over a shoal that is whole, with the second it is.
    fn over_one(height_m: f64) -> (DVec3, f64) {
        let bay = (0.5934, -2.0682);
        let found = (0..600).find_map(|step| {
            let seconds = f64::from(step) * 5.0;
            let all = shoals_near(bay, 900.0, seconds);
            let whole = all.into_iter().find(|shoal| shoal.share > 0.99)?;
            Some((whole, seconds))
        });
        let (shoal, seconds) = found.unwrap();
        let eye = Geodetic::new(shoal.at.0, shoal.at.1 - 2.0e-6, LEVEL_M + height_m);
        (eye.to_ecef(), seconds)
    }

    fn shown(height_m: f64, floor_m: f64) -> (ClientPorts, ShoalLayer) {
        let (eye, seconds) = over_one(height_m);
        let mut ports = ClientPorts::null();
        let mut layer = ShoalLayer::default();
        let sea = SeaDesc::default();
        layer.update(&mut ports, eye, seconds, (&sea, LEVEL_M), &|_, _| {
            Some(LEVEL_M - floor_m)
        });
        (ports, layer)
    }

    #[test]
    fn one_boils_over_deep_water_and_there_is_none_over_the_beach() {
        let (ports, layer) = shown(6.0, 9.0);
        assert!(layer.count() >= 1);
        assert_eq!(ports.render.stats().instances, 2);
        let (ports, layer) = shown(6.0, 1.0);
        assert_eq!(layer.count(), 0);
        assert_eq!(ports.render.stats().instances, 0);
    }

    #[test]
    fn a_diver_sees_the_fish_and_not_what_is_on_the_water() {
        let (ports, layer) = shown(-2.5, 9.0);
        assert!(layer.count() >= 1);
        assert_eq!(ports.render.stats().instances, 1);
    }

    #[test]
    fn its_pieces_are_sound() {
        let shoal = Shoal {
            at: (0.0, 0.0),
            radius_m: 7.0,
            share: 1.0,
            been_s: 50.0,
            left_s: 90.0,
            seed: 5,
        };
        let (mut patch, mut white) = (MeshData::default(), MeshData::default());
        let eye = Vec3::new(0.0, 5.0, 40.0);
        push_patch(&mut patch, &shoal, Vec3::ZERO, &|_, _| 0.0);
        push_boil(&mut white, &shoal, (Vec3::ZERO, eye), 9.0, &|_, _| 0.0);
        push_ball(&mut white, &shoal, Vec3::ZERO, eye, 9.0);
        assert!(patch.validate().is_ok());
        assert!(white.validate().is_ok());
        assert!(white.positions.iter().all(|at| at[1] > -5.0 && at[1] < 1.2));
    }
}
