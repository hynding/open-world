//! Frogs on the banks of creeks and ponds: they sit, hop on now and then, call after dark and
//! leap for the reeds when somebody comes.
//!
//! Nothing here needs a server: where each is follows from its number, the clock and when it was
//! last frightened.

use ow_math::{SeededRng, smoothstep};
use std::f64::consts::TAU;

/// How near somebody comes before a frog leaps, in metres.
pub const FROG_SHY_M: f64 = 2.2;
/// How far from the middle of its place a frog sits, in metres.
const ROAMS_M: f64 = 0.55;
/// How long it sits at one spot, from and to, in seconds.
const SITS_S: (f64, f64) = (14.0, 40.0);
/// How long a hop takes, in seconds, and how high it goes, as a share of its length.
const HOP_S: f64 = 0.32;
const HOP_HIGH_SHARE: f64 = 0.28;
/// How many leaps it flees with, how far each goes, in metres, and how long it sits between two,
/// in seconds.
const LEAPS: u32 = 3;
const LEAP_M: f64 = 0.65;
const BETWEEN_S: f64 = 0.16;
/// How long it stays under the reeds, in seconds.
const HIDES_S: f64 = 35.0;
/// How often its throat goes as it breathes and as it calls, in turns a second, how long it calls
/// at a time and how long from one time to the next, in seconds.
const BREATHES_HZ: f64 = 1.6;
const CALLS_HZ: f64 = 2.1;
const CALLS_FOR_S: f64 = 7.0;
const CALLS_EVERY_S: f64 = 19.0;

/// What made a frog leap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Startle {
    /// When, in seconds.
    pub since_s: f64,
    /// Where it sat, in metres east and north of its place.
    pub from_m: (f64, f64),
    /// The compass direction away from what came, in radians.
    pub away_rad: f64,
}

/// A frog at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frog {
    /// Metres east and north of the middle of its place.
    pub at_m: (f64, f64),
    /// How high off the ground it is in a leap, in metres.
    pub over_m: f64,
    /// The compass direction it faces, in radians.
    pub heading_rad: f64,
    /// How far its hind legs are stretched out behind it, 0 to 1.
    pub stretched: f64,
    /// How far its throat is blown up, 0 to 1.
    pub throat: f64,
}

/// How long it takes to be gone, in seconds.
fn gone_after_s() -> f64 {
    f64::from(LEAPS) * (HOP_S + BETWEEN_S) - BETWEEN_S
}

/// Whether a frog that leapt away has come back by now.
pub fn frog_is_back(startle: &Startle, seconds: f64) -> bool {
    !(0.0..gone_after_s() + HIDES_S).contains(&(seconds - startle.since_s))
}

/// A leap that is so far on, 0 to 1: how far it has gone, as a share, how high it is, as a share
/// of how far it goes, and how far the legs are stretched.
fn leap(share: f64) -> (f64, f64, f64) {
    let share = share.clamp(0.0, 1.0);
    let arc = 4.0 * share * (1.0 - share);
    (share, arc * HOP_HIGH_SHARE, arc.powf(0.6))
}

/// How the frog with a seed is at `seconds` of the world's clock, or nothing while it is under
/// the reeds. It calls when `is_dark`.
pub fn frog(seed: u64, seconds: f64, startle: Option<&Startle>, is_dark: bool) -> Option<Frog> {
    if let Some(startle) = startle.filter(|startle| !frog_is_back(startle, seconds)) {
        let ago_s = seconds - startle.since_s;
        if ago_s >= gone_after_s() {
            return None;
        }
        let number = (ago_s / (HOP_S + BETWEEN_S)).floor();
        let (gone, high, stretched) = leap((ago_s - number * (HOP_S + BETWEEN_S)) / HOP_S);
        let far_m = (number + gone) * LEAP_M;
        let (sin, cos) = startle.away_rad.sin_cos();
        return Some(Frog {
            at_m: (
                startle.from_m.0 + sin * far_m,
                startle.from_m.1 + cos * far_m,
            ),
            over_m: high * LEAP_M,
            heading_rad: startle.away_rad,
            stretched,
            throat: 0.0,
        });
    }
    let rng = SeededRng::new(seed).fork(0x6672_6f67);
    let mut own = rng.fork(1);
    let sits_s = own.range(SITS_S.0, SITS_S.1);
    let from = own.next_f64();
    let turn = seconds / sits_s + from;
    let number = turn.floor();
    let spot = |number: f64| {
        let mut lot = rng.fork(2).fork(number as i64 as u64);
        let (sin, cos) = lot.range(0.0, TAU).sin_cos();
        let out_m = ROAMS_M * lot.next_f64().sqrt();
        (sin * out_m, cos * out_m)
    };
    let (was, last, next) = (spot(number - 2.0), spot(number - 1.0), spot(number));
    let faces = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0).atan2(b.1 - a.1);
    // It turns to where it goes, and hops there.
    let into_s = turn.fract() * sits_s;
    let turned = smoothstep(0.0, 0.5, into_s);
    let (gone, high, stretched) = leap((into_s - 0.8) / HOP_S);
    let (east, north) = (next.0 - last.0, next.1 - last.1);
    let (was_rad, is_rad) = (faces(was, last), faces(last, next));
    let calls = (seconds + from * CALLS_EVERY_S).rem_euclid(CALLS_EVERY_S) < CALLS_FOR_S;
    let throat = if calls && is_dark && into_s > 2.0 {
        (seconds * CALLS_HZ * TAU).sin().max(0.0).sqrt()
    } else {
        0.12 * (0.5 + 0.5 * (seconds * BREATHES_HZ * TAU).sin())
    };
    Some(Frog {
        at_m: (last.0 + east * gone, last.1 + north * gone),
        over_m: high * east.hypot(north),
        heading_rad: was_rad + ow_math::wrap_angle(is_rad - was_rad) * turned,
        stretched,
        throat,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apart(one: (f64, f64), other: (f64, f64)) -> f64 {
        (one.0 - other.0).hypot(one.1 - other.1)
    }

    #[test]
    fn a_frog_sits_most_of_the_time_and_hops_without_a_jump() {
        for seed in 0..10 {
            let at = |tick: u32| frog(seed, 7_000.0 + f64::from(tick) * 0.02, None, false);
            let (mut moved, mut last) = (0, at(0).unwrap());
            for tick in 1..6_000 {
                let now = at(tick).unwrap();
                let step_m = apart(now.at_m, last.at_m);
                assert!(step_m < 0.1, "{step_m} m in a moment");
                assert!(apart(now.at_m, (0.0, 0.0)) <= ROAMS_M + 1e-9);
                assert_eq!(now.over_m > 0.0, now.stretched > 0.0);
                moved += u32::from(step_m > 0.0);
                last = now;
            }
            assert!((10..400).contains(&moved), "{moved}");
        }
    }

    #[test]
    fn it_leaps_away_and_comes_back_later() {
        let sat = frog(5, 300.0, None, false).unwrap();
        let startle = Startle {
            since_s: 300.0,
            from_m: sat.at_m,
            away_rad: 0.0,
        };
        let at = |later_s: f64| frog(5, 300.0 + later_s, Some(&startle), false);
        assert!(apart(at(0.0).unwrap().at_m, sat.at_m) < 1e-9);
        let far = at(1.2).unwrap();
        assert!(far.at_m.1 - sat.at_m.1 > 1.0 && far.heading_rad == 0.0);
        assert!(at(0.16).unwrap().over_m > 0.1);
        assert_eq!(at(5.0), None);
        assert!(at(50.0).is_some());
    }

    #[test]
    fn it_calls_only_in_the_dark() {
        let blown = |is_dark: bool| {
            (0..2_000)
                .filter_map(|tick| frog(3, f64::from(tick) * 0.05, None, is_dark))
                .map(|frog| frog.throat)
                .fold(0.0, f64::max)
        };
        assert!(blown(true) > 0.9 && blown(false) < 0.2);
    }
}
