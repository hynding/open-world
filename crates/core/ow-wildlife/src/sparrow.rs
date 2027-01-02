//! House sparrows about benches and tables: how a few of them hop about for crumbs, and how they
//! whirr off together when somebody comes and drop in again.
//!
//! As with the pigeons nothing here needs a server: where each bird is follows from its number,
//! the clock and when its flock was last frightened.

use crate::pigeon::{FLOCK_SPREADS_M, Pigeon, PigeonWings};
use ow_math::{SeededRng, smoothstep};
use std::f64::consts::TAU;

/// The fewest and the most birds of a flock.
const FLOCK: (f64, f64) = (3.0, 8.0);
/// How long a bird stays about one crumb before it goes to the next, from and to, in seconds,
/// and the share of that time it hops along.
const STAYS_S: (f64, f64) = (2.5, 6.0);
const HOPS_SHARE: f64 = 0.35;
/// How far one hop goes and how high, in metres.
const HOP_M: f64 = 0.16;
const HOP_HIGH_M: f64 = 0.035;
/// How many times a second one pecks.
const PECKS_HZ: f64 = 2.6;
/// How long a flock that was frightened stays away, from and to, how long it takes to rise and
/// to come down, and how long the last waits, in seconds.
const FLIES_S: (f64, f64) = (5.0, 8.0);
const RISES_S: f64 = 0.9;
const SETTLES_S: f64 = 1.1;
const LAST_AFTER_S: f64 = 0.35;
/// How far off they go and how high, from and to, in metres, and how far apart they keep.
const OFF_M: (f64, f64) = (8.0, 12.0);
const HIGH_M: (f64, f64) = (2.2, 3.6);
const APART_M: f64 = 1.6;
/// How many times a second it beats its wings, and how far, in radians. It folds them for a
/// moment every so many seconds, for such a share of the time, and drops a little.
const BEATS_HZ: f64 = 13.0;
const BEAT_RAD: f64 = 0.9;
const BOUNDS_S: f64 = 0.7;
const BOUNDS_SHARE: f64 = 0.35;
const BOUNDS_M: f64 = 0.18;

/// How many birds the flock with a seed has.
pub fn sparrows_in_flock(seed: u64) -> u32 {
    SeededRng::new(seed)
        .range(FLOCK.0, FLOCK.1 + 1.0)
        .min(FLOCK.1) as u32
}

/// How near something that goes at `speed_m_s` comes before they fly off, in metres. They are
/// used to people, and quicker than pigeons to be gone.
pub fn sparrow_shy_m(speed_m_s: f64) -> f64 {
    0.9 + (speed_m_s * 0.8).clamp(0.0, 5.0)
}

/// How long the flock with a seed stays away once it is frightened, in seconds.
pub fn sparrows_fly_s(seed: u64) -> f64 {
    SeededRng::new(seed).fork(1).range(FLIES_S.0, FLIES_S.1)
}

/// Where one bird of a flock is, metres east, up and north of its middle, which way it faces and
/// how far down its head is.
fn on_the_ground(rng: &SeededRng, seconds: f64) -> ((f64, f64, f64), f64, f64) {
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
    let heading_rad = east.atan2(north);
    let hops = (east.hypot(north) / HOP_M).ceil().max(1.0);
    let gone = (into / HOPS_SHARE).min(1.0) * hops;
    // It stands for a moment between two hops.
    let (done, through) = (gone.floor(), gone.fract());
    let leaps = (through / 0.6).min(1.0);
    let share = ((done + leaps) / hops).min(1.0);
    let up = 4.0 * HOP_HIGH_M * leaps * (1.0 - leaps);
    let at = (last.0 + east * share, up, last.1 + north * share);
    if into < HOPS_SHARE {
        return (at, heading_rad, 0.0);
    }
    let here_s = (into - HOPS_SHARE) * stays_s;
    let pecks = (here_s * PECKS_HZ * TAU - TAU * 0.25).sin() * 0.5 + 0.5;
    let looks_up = (here_s * PECKS_HZ / 4.0).fract() > 0.5;
    (at, heading_rad, if looks_up { 0.0 } else { pecks })
}

/// How the sparrow `number` of the flock with a seed is at `seconds` of the world's clock.
/// `flew` is how long ago the flock was frightened, in seconds, if it is still away, and the
/// compass direction in which there is room to fly, in radians.
pub fn sparrow(seed: u64, number: u32, seconds: f64, flew: Option<(f64, f64)>) -> Pigeon {
    let rng = SeededRng::new(seed).fork(u64::from(number) + 16);
    let (at, heading_rad, pecks) = on_the_ground(&rng, seconds);
    let mut own = rng.fork(4);
    let waits_s = own.range(0.0, LAST_AFTER_S);
    let back_s = sparrows_fly_s(seed) - own.range(0.0, 0.8);
    let flying = flew.filter(|(ago_s, _)| (waits_s..back_s).contains(ago_s));
    let Some((ago_s, open_rad)) = flying else {
        return Pigeon {
            at_m: at,
            heading_rad,
            pecks: if flew.is_some() { 0.0 } else { pecks },
            nods: 0.0,
            wings: PigeonWings::Folded,
        };
    };
    // Out over the road in a loop, all close together, and back to the crumbs.
    let mut flock = SeededRng::new(seed).fork(6);
    let (off_m, high_m) = (
        flock.range(OFF_M.0, OFF_M.1),
        flock.range(HIGH_M.0, HIGH_M.1),
    );
    let side = if seed.is_multiple_of(2) { 1.0 } else { -1.0 };
    let beside = [0; 3].map(|_| own.range(-APART_M, APART_M) * 0.5);
    let (sin, cos) = open_rad.sin_cos();
    let place = |ago_s: f64| {
        let through = ((ago_s - waits_s) / (back_s - waits_s)).clamp(0.0, 1.0);
        let turn = through * TAU;
        let (out_m, aside_m) = (
            (1.0 - turn.cos()) * 0.5 * off_m,
            side * turn.sin() * off_m * 0.5,
        );
        let up = smoothstep(0.0, RISES_S, ago_s - waits_s)
            * (1.0 - smoothstep(back_s - SETTLES_S, back_s, ago_s));
        let ground = on_the_ground(&rng, seconds + ago_s - flew.map_or(0.0, |(ago_s, _)| ago_s)).0;
        (
            ground.0 + sin * out_m + cos * aside_m + beside[0] * up,
            ground.1 + (high_m + beside[1]) * up,
            ground.2 + cos * out_m - sin * aside_m + beside[2] * up,
        )
    };
    let (mut here, soon) = (place(ago_s), place(ago_s + 0.05));
    let phase = own.next_f64();
    let bound = (seconds / BOUNDS_S + phase).fract();
    let is_rising = ago_s - waits_s < RISES_S || back_s - ago_s < SETTLES_S;
    let is_folded = !is_rising && bound < BOUNDS_SHARE;
    if !is_rising {
        // Up with each burst of beats, and down in between.
        here.1 += BOUNDS_M * (bound * TAU).cos();
    }
    Pigeon {
        at_m: here,
        heading_rad: (soon.0 - here.0).atan2(soon.2 - here.2),
        pecks: 0.0,
        nods: 0.0,
        wings: PigeonWings::Spread(if is_folded {
            -1.2
        } else {
            0.1 + BEAT_RAD * ((seconds * BEATS_HZ + phase) * TAU).sin()
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_hop_about_and_never_slide() {
        let (mut in_the_air, mut pecked) = (0, 0);
        let mut last = None::<(f64, f64, f64)>;
        for tick in 0..1200 {
            let bird = sparrow(5, 1, f64::from(tick) * 0.02, None);
            let (east, up, north) = bird.at_m;
            assert!(east.hypot(north) <= FLOCK_SPREADS_M && (0.0..=HOP_HIGH_M).contains(&up));
            if let Some(last) = last {
                let went_m = (east - last.0).hypot(north - last.2);
                assert!(went_m < 0.2, "{went_m} m in a moment");
                assert!(went_m < 1e-9 || up > 0.0 || last.1 > 0.0, "it slid");
            }
            in_the_air += u32::from(up > 0.01);
            pecked += u32::from(bird.pecks > 0.8);
            last = Some(bird.at_m);
        }
        assert!(in_the_air > 40 && pecked > 40, "{in_the_air}, {pecked}");
        assert!((0..50).all(|seed| (3..=8).contains(&sparrows_in_flock(seed))));
    }

    #[test]
    fn they_are_gone_at_once_and_back_soon() {
        let away_s = sparrows_fly_s(8);
        let mut last = [None::<(f64, f64, f64)>; 3];
        for tick in 0..=(away_s * 50.0) as u32 + 5 {
            let ago_s = f64::from(tick) * 0.02;
            for (number, last) in last.iter_mut().enumerate() {
                let bird = sparrow(8, number as u32, 50.0 + ago_s, Some((ago_s, 0.5)));
                if (1.5..away_s - 2.2).contains(&ago_s) {
                    assert!(bird.at_m.1 > 1.0, "{bird:?} after {ago_s} s");
                }
                if let Some(last) = last {
                    let went_m = (bird.at_m.0 - last.0)
                        .hypot(bird.at_m.2 - last.2)
                        .hypot(bird.at_m.1 - last.1);
                    assert!(went_m < 0.45, "{went_m} m in a moment, after {ago_s} s");
                }
                *last = Some(bird.at_m);
            }
        }
        let back = sparrow(8, 0, 50.0 + away_s, Some((away_s, 0.5)));
        assert_eq!(back.wings, PigeonWings::Folded);
        assert!(sparrow_shy_m(0.0) < 1.0 && sparrow_shy_m(5.0) > 4.0);
    }
}
