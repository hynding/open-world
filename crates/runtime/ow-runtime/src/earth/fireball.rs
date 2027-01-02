//! What is seen of gas that goes off: a flash and a ball of fire that is gone in a
//! second, clods that fly out of the road and fall back, and a cloud of dark smoke and
//! dust that rises and goes with the wind.

use super::flames::{Piece, across, puff};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// The energy that these sizes are for, in joules. Others go with its cube root.
const USUAL_J: f32 = 1.2e7;
/// How long the fire and the cloud last, in seconds.
const FIRE_S: f32 = 1.1;
const CLOUD_S: f32 = 11.0;
/// How large the ball of fire gets, in metres, and how fast it rises, in metres per
/// second.
const FIRE_M: f32 = 4.2;
const FIRE_RISES_M_S: f32 = 2.2;
/// Of how many puffs the fire and the cloud are.
const FIRE_PUFFS: usize = 26;
const CLOUD_PUFFS: usize = 34;
/// The colour of the fire at first and in the end, as linear red, green and blue.
/// Brighter than 1 glows.
const FIRE: ([f32; 3], [f32; 3]) = ([3.2, 1.5, 0.28], [0.95, 0.2, 0.02]);
/// How bright the fire is for whoever sees no flashing lights, as a share of that.
const CALM_SHARE: f32 = 0.12;
/// How large the cloud gets, in metres, how fast it rises at first, in metres per
/// second, how soon that slows, in seconds, and the share of the wind's speed it goes
/// with.
const CLOUD_M: f32 = 6.5;
const CLOUD_RISES_M_S: f32 = 3.4;
const CLOUD_SLOWS_S: f32 = 3.0;
const DRIFTS_SHARE: f32 = 0.6;
/// How light smoke and dust are by day, and how much of what is behind it the middle
/// of a fresh puff hides.
const SMOKE: f32 = 0.05;
const DUST: f32 = 0.26;
const HIDES: f32 = 0.92;
/// How many clods fly, how large they are, in metres, how fast they fly, in metres per
/// second, and how light they are by day.
const CLODS: usize = 40;
const CLOD_M: (f32, f32) = (0.05, 0.2);
const CLODS_FLY_M_S: (f32, f32) = (5.0, 15.0);
const CLOD: f32 = 0.05;
/// How fast what falls falls, in metres per second each second.
const FALLS_M_S2: f32 = 9.81;

/// Something that went off.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Fireball {
    /// Where, in Earth-centred metres.
    pub(crate) middle: DVec3,
    /// How large it is against the usual, in length.
    size: f32,
    /// When it was, in seconds after the start.
    at_s: f64,
}

impl Fireball {
    /// One of so many joules at a moment.
    pub(crate) fn new(middle: DVec3, energy_j: f32, seconds: f64) -> Self {
        Self {
            middle,
            size: (energy_j.max(0.0) / USUAL_J).cbrt().clamp(0.2, 4.0),
            at_s: seconds,
        }
    }

    /// Whether nothing is to be seen of it any more.
    pub(crate) fn is_over(&self, seconds: f64) -> bool {
        seconds - self.at_s > f64::from(CLOUD_S)
    }

    /// It as it looks at a moment from `eye`, in metres east, up and south of its
    /// middle, `lit` as a share of by day. Calm, it does not flash.
    pub(crate) fn pieces(
        &self,
        eye: Vec3,
        wind: Vec3,
        seconds: f64,
        (lit, calm): (f32, bool),
    ) -> Vec<Piece> {
        let gone_s = (seconds - self.at_s).max(0.0) as f32;
        let mut pieces = self.cloud(eye, wind, gone_s, lit);
        pieces.extend(self.clods(eye, gone_s, lit));
        pieces.extend(self.fire(eye, gone_s, calm));
        pieces
    }

    /// The numbers for one of its parts: always the same, whoever looks.
    fn rng(&self, part: u64) -> SeededRng {
        SeededRng::new(self.at_s.to_bits() ^ self.middle.x.to_bits()).fork(part)
    }

    fn fire(&self, eye: Vec3, gone_s: f32, calm: bool) -> Vec<Piece> {
        let age = gone_s / FIRE_S;
        if age >= 1.0 {
            return Vec::new();
        }
        let mut rng = self.rng(0);
        // It is nearly as large as it gets at once.
        let grown = 1.0 - (-6.0 * (age + 0.08)).exp();
        let reach_m = FIRE_M * self.size * grown;
        let one = |_| {
            let mut share = || rng.next_f64() as f32;
            let (turn, up, out) = (share() * TAU, share(), share().cbrt());
            let level = (1.0 - up * up).max(0.0).sqrt() * out;
            let at = Vec3::new(turn.cos() * level, up * out * 0.9, turn.sin() * level) * reach_m
                + Vec3::Y * (FIRE_RISES_M_S * gone_s);
            // The outside of it has cooled first.
            let cooled = (age * (0.7 + 0.8 * out)).clamp(0.0, 1.0);
            let bright = if calm { CALM_SHARE } else { 1.0 };
            let [red, green, blue] = [0, 1, 2]
                .map(|part| (FIRE.0[part] + (FIRE.1[part] - FIRE.0[part]) * cooled) * bright);
            let hides = 0.95 * (1.0 - age * age);
            let size = reach_m * (0.35 + 0.25 * share());
            puff(at, eye, size, [red, green, blue, hides], &mut share)
        };
        (0..FIRE_PUFFS).map(one).collect()
    }

    fn cloud(&self, eye: Vec3, wind: Vec3, gone_s: f32, lit: f32) -> Vec<Piece> {
        let age = gone_s / CLOUD_S;
        if age >= 1.0 {
            return Vec::new();
        }
        let mut rng = self.rng(1);
        let rises_m = CLOUD_RISES_M_S * CLOUD_SLOWS_S * (1.0 - (-gone_s / CLOUD_SLOWS_S).exp());
        let grown = 1.0 - (-1.6 * gone_s - 0.2).exp();
        let reach_m = CLOUD_M * self.size * (0.55 * grown + 0.45 * age);
        let one = |number: usize| {
            let mut share = || rng.next_f64() as f32;
            let (turn, up, out) = (share() * TAU, share(), share().sqrt());
            // Dust stays low and spreads out, and smoke goes up out of the middle.
            let is_dust = number.is_multiple_of(2);
            let (level, high_m, light) = if is_dust {
                (out, up * 1.2 + rises_m * 0.18, DUST)
            } else {
                (out * 0.5, rises_m * (0.35 + up), SMOKE)
            };
            let high_m = high_m * self.size + 0.3;
            let at = Vec3::new(turn.cos() * level, 0.0, turn.sin() * level) * reach_m
                + Vec3::Y * high_m
                + wind * (DRIFTS_SHARE * gone_s * (0.4 + 0.6 * up));
            let grey = lit * light * (0.75 + 0.5 * share());
            let hides = HIDES * (1.0 - age).powf(1.4) * (gone_s * 7.0).min(1.0);
            let size = reach_m * (0.3 + 0.22 * share()) + 0.3;
            puff(
                at,
                eye,
                size,
                [grey, grey * 0.95, grey * 0.88, hides],
                &mut share,
            )
        };
        (0..CLOUD_PUFFS).map(one).collect()
    }

    fn clods(&self, eye: Vec3, gone_s: f32, lit: f32) -> Vec<Piece> {
        let mut rng = self.rng(2);
        let one = |_| {
            let mut share = || rng.next_f64() as f32;
            let (turn, steep) = (share() * TAU, 0.7 + share() * 0.7);
            let fast = CLODS_FLY_M_S.0 + (CLODS_FLY_M_S.1 - CLODS_FLY_M_S.0) * share();
            let fast = fast * self.size.sqrt();
            let (up, out) = (steep.sin() * fast, steep.cos() * fast);
            let at = Vec3::new(turn.cos() * out, up, turn.sin() * out) * gone_s
                - Vec3::Y * (0.5 * FALLS_M_S2 * gone_s * gone_s);
            let size = CLOD_M.0 + (CLOD_M.1 - CLOD_M.0) * share() * share();
            let grey = lit * CLOD * (0.6 + 0.8 * share());
            let spin = share() * TAU + gone_s * 9.0;
            // What has fallen back is not seen in the rubble any more.
            (at.y > -0.4).then(|| clod(at, eye, size, spin, grey))
        };
        (0..CLODS).filter_map(one).collect()
    }
}

/// One clod: a flat piece with three corners that faces the eye.
fn clod(at: Vec3, eye: Vec3, size_m: f32, spin: f32, grey: f32) -> Piece {
    let (right, up) = across(at, eye);
    let mut mesh = MeshData::default();
    for corner in 0..3 {
        let (sin, cos) = (spin + corner as f32 / 3.0 * TAU).sin_cos();
        let from = (right * cos + up * sin) * size_m;
        mesh.positions.push((at + from).to_array());
        mesh.colors.push([grey * 1.1, grey, grey * 0.85, 1.0]);
    }
    mesh.indices.extend([0, 1, 2]);
    (at.distance(eye), mesh)
}

#[cfg(test)]
mod tests {
    use super::super::flames::as_one;
    use super::*;

    const EYE: Vec3 = Vec3::new(0.0, 1.7, 30.0);

    #[test]
    fn the_fire_is_gone_in_a_moment_and_the_cloud_rises_and_thins() {
        let ball = Fireball::new(DVec3::X, USUAL_J, 10.0);
        let bright = |at_s: f64| {
            let mesh = as_one(ball.pieces(EYE, Vec3::ZERO, at_s, (1.0, false)));
            mesh.colors.iter().filter(|color| color[0] > 0.8).count()
        };
        assert!(bright(10.05) > 50 && bright(11.5) == 0);
        let calm = as_one(ball.pieces(EYE, Vec3::ZERO, 10.05, (1.0, true)));
        assert!(calm.colors.iter().all(|color| color[0] < 0.8));
        let cloud = |at_s: f64| {
            let mesh = as_one(ball.pieces(EYE, Vec3::ZERO, at_s, (1.0, false)));
            let high = mesh.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
            let hides = mesh.colors.iter().map(|color| color[3]).fold(0.0, f32::max);
            (high, hides)
        };
        let (early, late) = (cloud(13.5), cloud(19.0));
        assert!(late.0 > early.0 && late.1 < early.1, "{early:?} {late:?}");
        assert!(!ball.is_over(20.0) && ball.is_over(21.5));
    }

    #[test]
    fn a_small_one_is_smaller_and_clods_come_down_again() {
        let wide = |energy_j: f32| {
            let ball = Fireball::new(DVec3::X, energy_j, 0.0);
            as_one(ball.fire(EYE, 0.3, false))
                .positions
                .iter()
                .map(|at| at[0])
                .fold(0.0, f32::max)
        };
        assert!(wide(USUAL_J) > wide(USUAL_J / 8.0) * 1.7);
        let ball = Fireball::new(DVec3::X, USUAL_J, 0.0);
        assert_eq!(ball.clods(EYE, 0.2, 1.0).len(), CLODS);
        assert!(ball.clods(EYE, 6.0, 1.0).is_empty());
    }
}
