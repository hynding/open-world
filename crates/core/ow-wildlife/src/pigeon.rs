//! Pigeons on the pavements: how a flock walks about, and how it flies up when
//! somebody comes and settles again.
//!
//! None of them matters to anyone else in the world, so nothing here needs a server:
//! where each bird is follows from its number, the clock and when its flock was last
//! frightened.

use crate::insects::Outdoors;
use ow_math::{SeededRng, smoothstep};
use std::f64::consts::TAU;

/// The fewest and the most birds of a flock.
const FLOCK: (f64, f64) = (5.0, 13.0);
/// How far from its middle a flock spreads over the ground, in metres.
pub const FLOCK_SPREADS_M: f64 = 1.7;
/// How long a bird stays about one crumb before it goes to the next, from and to, in
/// seconds, and the share of that time it walks.
const STAYS_S: (f64, f64) = (6.0, 13.0);
const WALKS_SHARE: f64 = 0.45;
/// How many times a second one that has found something pecks, and how many steps it
/// takes for each metre.
const PECKS_HZ: f64 = 1.4;
const STEPS_A_M: f64 = 9.0;
/// The most rain they are out in, in millimetres an hour, and how high the sun is at
/// least, in radians.
const RAIN_MOST_MM_H: f64 = 1.0;
const SUN_LEAST_RAD: f64 = 0.03;
/// How long a flock that was frightened stays in the air, from and to, how long
/// each bird takes to rise and to come down, and how long the last waits, in seconds.
const FLIES_S: (f64, f64) = (9.0, 14.0);
const RISES_S: f64 = 2.4;
const SETTLES_S: f64 = 3.2;
const LAST_AFTER_S: f64 = 0.45;
/// How far off the middle of its circle in the air is, how far from that it flies and how
/// high, from and to, in metres, and how
/// fast, in metres per second.
const OFF_M: f64 = 9.0;
const CIRCLES_M: (f64, f64) = (4.5, 7.0);
const HIGH_M: (f64, f64) = (6.0, 8.5);
const FLIES_M_S: f64 = 8.5;
/// How many times a second it beats its wings, and how far, in radians.
const BEATS_HZ: f64 = 7.0;
const BEAT_RAD: f64 = 0.95;

/// What a pigeon does with its wings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PigeonWings {
    /// Folded: it is on the ground.
    Folded,
    /// Spread, and so far up from level, in radians: it flies.
    Spread(f64),
    /// Held out while it stands, so far up from level, in radians.
    Held(f64),
}

/// How a pigeon is at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pigeon {
    /// Metres east, up and north of the middle of its flock on the ground.
    pub at_m: (f64, f64, f64),
    /// The compass direction it faces, in radians.
    pub heading_rad: f64,
    /// How far down its head is for a crumb, 0 to 1.
    pub pecks: f64,
    /// How far ahead its head is with each step, -1 to 1.
    pub nods: f64,
    /// What it does with its wings.
    pub wings: PigeonWings,
}

/// How many birds the flock with a seed has.
pub fn flock_size(seed: u64) -> u32 {
    SeededRng::new(seed)
        .range(FLOCK.0, FLOCK.1 + 1.0)
        .min(FLOCK.1) as u32
}

/// Whether pigeons are on the ground on such a day.
pub fn pigeons_are_out(day: &Outdoors) -> bool {
    day.sun_rad > SUN_LEAST_RAD && day.rain_mm_h < RAIN_MOST_MM_H
}

/// How near something that goes at `speed_m_s` comes before a flock flies up, in
/// metres: those who stroll by get much nearer than those who run at it.
pub fn pigeon_shy_m(speed_m_s: f64) -> f64 {
    0.6 + (speed_m_s * 0.75).clamp(0.0, 6.0)
}

/// How long the flock with a seed stays in the air once it is frightened, in seconds.
pub fn flock_flies_s(seed: u64) -> f64 {
    SeededRng::new(seed).fork(1).range(FLIES_S.0, FLIES_S.1)
}

/// Where one bird of a flock is on the ground, metres east and north of its middle,
/// which way it faces, how far down its head is and how it nods.
fn on_the_ground(rng: &SeededRng, seconds: f64) -> ((f64, f64), f64, f64, f64) {
    let mut own = rng.fork(2);
    let (stays_s, from) = (own.range(STAYS_S.0, STAYS_S.1), own.next_f64());
    let turn = seconds / stays_s + from;
    let (number, into) = (turn.floor(), turn.rem_euclid(1.0));
    let crumb = |number: f64| {
        let mut lot = rng.fork(3).fork(number as i64 as u64);
        let (way, out) = (lot.range(0.0, TAU), lot.next_f64().sqrt());
        (
            way.sin() * out * FLOCK_SPREADS_M,
            way.cos() * out * FLOCK_SPREADS_M,
        )
    };
    let (last, next) = (crumb(number - 1.0), crumb(number));
    let (east, north) = (next.0 - last.0, next.1 - last.1);
    let gone = (into / WALKS_SHARE).min(1.0);
    let at = (last.0 + east * gone, last.1 + north * gone);
    let heading_rad = east.atan2(north);
    if gone < 1.0 {
        let steps = east.hypot(north) * gone * STEPS_A_M;
        return (at, heading_rad, 0.0, (steps * TAU * 0.5).sin());
    }
    let here_s = (into - WALKS_SHARE) * stays_s;
    let pecks = (here_s * PECKS_HZ * TAU - TAU * 0.25).sin() * 0.5 + 0.5;
    // It looks up in between.
    let looks_up = (here_s * PECKS_HZ / 3.0).fract() > 0.7;
    (at, heading_rad, if looks_up { 0.0 } else { pecks }, 0.0)
}

/// How the bird `number` of the flock with a seed is at `seconds` of the world's
/// clock. `flew_s` is how long ago the flock was frightened, if it still flies, and
/// `open_rad` the compass direction in which there is open sky for it to circle in, over a
/// road say, in radians.
pub fn pigeon(seed: u64, number: u32, seconds: f64, flew: Option<(f64, f64)>) -> Pigeon {
    let rng = SeededRng::new(seed).fork(u64::from(number) + 16);
    let ground = |seconds: f64| on_the_ground(&rng, seconds);
    let (at, heading_rad, pecks, nods) = ground(seconds);
    let mut own = rng.fork(4);
    let waits_s = own.range(0.0, LAST_AFTER_S);
    let up_for_s = flock_flies_s(seed) - own.range(0.0, 1.5);
    let flying = flew.filter(|(ago_s, _)| (waits_s..up_for_s).contains(ago_s));
    let Some((ago_s, open_rad)) = flying else {
        return Pigeon {
            at_m: (at.0, 0.0, at.1),
            heading_rad,
            pecks: if flew.is_some() { 0.0 } else { pecks },
            nods,
            wings: PigeonWings::Folded,
        };
    };
    let (out_m, high_m) = (
        own.range(CIRCLES_M.0, CIRCLES_M.1),
        own.range(HIGH_M.0, HIGH_M.1),
    );
    let from_rad = open_rad + std::f64::consts::PI + own.range(-0.5, 0.5);
    let middle = (open_rad.sin() * OFF_M, open_rad.cos() * OFF_M);
    let turns = if seed.is_multiple_of(2) { 1.0 } else { -1.0 };
    let place = |ago_s: f64| {
        let way = from_rad + turns * ago_s * FLIES_M_S / out_m;
        let up = smoothstep(0.0, RISES_S, ago_s - waits_s)
            * (1.0 - smoothstep(up_for_s - SETTLES_S, up_for_s, ago_s));
        let (here, ..) = ground(seconds + (ago_s - flew.map_or(0.0, |(ago_s, _)| ago_s)));
        (
            here.0 + (middle.0 + way.sin() * out_m - here.0) * up,
            high_m * up,
            here.1 + (middle.1 + way.cos() * out_m - here.1) * up,
        )
    };
    let (here, soon) = (place(ago_s), place(ago_s + 0.1));
    let beat = ((seconds * BEATS_HZ + own.next_f64()) * TAU).sin();
    let comes_down = ago_s > up_for_s - SETTLES_S * 0.7;
    Pigeon {
        at_m: here,
        heading_rad: (soon.0 - here.0).atan2(soon.2 - here.2),
        pecks: 0.0,
        nods: 0.0,
        // It comes down with its wings held up.
        wings: PigeonWings::Spread(if comes_down {
            0.55 + beat * 0.12
        } else {
            0.1 + beat * BEAT_RAD
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flock_walks_about_its_middle_and_pecks() {
        let (mut walked_m, mut pecked, mut last) = (0.0, 0, None::<(f64, f64, f64)>);
        for tick in 0..600 {
            let bird = pigeon(5, 2, f64::from(tick) * 0.1, None);
            assert_eq!(bird.wings, PigeonWings::Folded);
            assert!(bird.at_m.0.hypot(bird.at_m.2) <= FLOCK_SPREADS_M && bird.at_m.1 == 0.0);
            pecked += u32::from(bird.pecks > 0.8);
            if let Some(last) = last {
                let step_m = (bird.at_m.0 - last.0).hypot(bird.at_m.2 - last.2);
                assert!(step_m < 0.15, "a step of {step_m} m");
                walked_m += step_m;
            }
            last = Some(bird.at_m);
        }
        assert!(walked_m > 3.0 && pecked > 30, "{walked_m} m, {pecked}");
        assert!((0..50).all(|seed| (5..=13).contains(&flock_size(seed))));
    }

    #[test]
    fn a_frightened_flock_flies_up_all_together_and_comes_down_again() {
        let flies_s = flock_flies_s(9);
        let mut last = [None::<(f64, f64, f64)>; 5];
        for tick in 0..=(flies_s * 20.0) as u32 + 4 {
            let ago_s = f64::from(tick) * 0.05;
            for (number, last) in last.iter_mut().enumerate() {
                let bird = pigeon(9, number as u32, 100.0 + ago_s, Some((ago_s, 1.0)));
                if (3.0..flies_s - 5.0).contains(&ago_s) {
                    assert!(bird.at_m.1 > 5.5, "{bird:?} after {ago_s} s");
                    assert_ne!(bird.wings, PigeonWings::Folded);
                }
                if let Some(last) = last {
                    let went_m = (bird.at_m.0 - last.0)
                        .hypot(bird.at_m.2 - last.2)
                        .hypot(bird.at_m.1 - last.1);
                    assert!(went_m < 0.9, "{went_m} m in a moment, after {ago_s} s");
                }
                *last = Some(bird.at_m);
            }
        }
        for number in 0..5 {
            let bird = pigeon(9, number, 100.0 + flies_s, Some((flies_s, 1.0)));
            assert_eq!((bird.at_m.1, bird.wings), (0.0, PigeonWings::Folded));
        }
    }

    #[test]
    fn they_let_a_stroller_nearer_than_a_runner_and_stay_in_at_night() {
        assert!(pigeon_shy_m(0.0) < 0.8 && pigeon_shy_m(5.0) > 3.0);
        let noon = Outdoors {
            air_c: 20.0,
            wind_m_s: 2.0,
            rain_mm_h: 0.0,
            sun_rad: 0.9,
            day_of_year: 150.0,
        };
        assert!(pigeons_are_out(&noon));
        let night = Outdoors {
            sun_rad: -0.3,
            ..noon
        };
        assert!(!pigeons_are_out(&night));
    }
}
