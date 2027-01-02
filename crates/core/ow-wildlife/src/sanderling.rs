//! Sanderlings at the edge of the sea: small pale waders that run down the wet
//! sand after each wave, pick at it, and run up again before the next.
//!
//! As with the pigeons nothing here needs a server: where each bird is follows
//! from its number, the clock and when its flock was last frightened.

use crate::insects::Outdoors;
use crate::pigeon::{Pigeon, PigeonWings};
use ow_math::{SeededRng, smoothstep};
use std::f64::consts::TAU;

/// The fewest and the most birds of a flock.
const FLOCK: (f64, f64) = (7.0, 16.0);
/// How far along the shore a flock spreads to either side of its middle, and how
/// far its middle wanders, in metres.
const SPREADS_M: f64 = 3.5;
const WANDERS_M: f64 = 8.0;
/// How long the middle takes to go up the shore and back, in seconds.
const WANDERS_S: f64 = 95.0;
/// How long it is from one wave to the next, from and to, in seconds, and the
/// shares of that time the birds run up from it and run down after it.
const WAVE_S: (f64, f64) = (7.0, 9.5);
const RUNS_UP_SHARE: f64 = 0.16;
const RUNS_DOWN_SHARE: f64 = 0.24;
/// How far up from the edge of the still water they stand when a wave is in and
/// when it is out, in metres.
const WAVE_IN_M: f64 = 3.4;
const WAVE_OUT_M: f64 = 0.5;
/// How far from the edge of the water they stand where it is known, how fast they run from
/// one that comes, in metres and metres per second, and how long before it they set off, in
/// seconds, looked at in so many steps.
const KEEPS_OFF_M: f64 = 0.35;
const RUNS_M_S: f64 = 2.8;
const SEES_COMING_S: f64 = 3.5;
const SEEN_IN_STEPS: u32 = 14;
/// One that goes slower than this up or down the sand does not run, in metres per second.
const STANDS_M_S: f64 = 0.35;
/// How uneven their line is, in metres, and how much later the last runs, in
/// seconds.
const UNEVEN_M: f64 = 0.8;
const LAST_AFTER_S: f64 = 0.5;
/// How many times a second one picks at the sand, and how long it picks before
/// it looks up, in seconds.
const PICKS_HZ: f64 = 3.2;
const PICKS_FOR_S: f64 = 1.7;
/// How many steps they take for each metre.
const STEPS_A_M: f64 = 16.0;
/// How high the sun is at least when they are out, in radians.
const SUN_LEAST_RAD: f64 = -0.03;
/// The days of the year between which they are in the far north to nest.
const AWAY_DAYS: (f64, f64) = (152.0, 196.0);
/// How long a flock that was frightened stays in the air, how far out over the
/// water it goes and how far along the shore, and how high, from and to, in
/// seconds and metres.
const FLIES_S: f64 = 9.5;
const FLIES_OUT_M: f64 = 26.0;
const FLIES_ALONG_M: f64 = 15.0;
const HIGH_M: (f64, f64) = (0.9, 1.9);
/// How many times a second it beats its wings, and how far, in radians.
const BEATS_HZ: f64 = 9.0;
const BEAT_RAD: f64 = 0.85;

/// How far from the middle of its stretch of shore a flock may be, in metres.
pub const SANDERLINGS_ROAM_M: f64 = SPREADS_M + WANDERS_M;

/// How many birds the flock with a seed has.
pub fn sanderlings_in_flock(seed: u64) -> u32 {
    SeededRng::new(seed)
        .range(FLOCK.0, FLOCK.1 + 1.0)
        .min(FLOCK.1) as u32
}

/// Whether there are sanderlings on the beaches of California on such a day.
pub fn sanderlings_are_out(day: &Outdoors) -> bool {
    let away = (AWAY_DAYS.0..AWAY_DAYS.1).contains(&day.day_of_year);
    day.sun_rad > SUN_LEAST_RAD && !away
}

/// How near something that goes at `speed_m_s` comes before a flock flies up, in
/// metres.
pub fn sanderling_shy_m(speed_m_s: f64) -> f64 {
    1.8 + (speed_m_s * 0.8).clamp(0.0, 6.0)
}

/// How long a flock stays in the air once it is frightened, in seconds.
pub fn sanderlings_fly_s() -> f64 {
    FLIES_S
}

/// How far along the shore the middle of a flock is, in metres from the middle of
/// its stretch.
pub fn sanderlings_along_m(seed: u64, seconds: f64) -> f64 {
    let from = SeededRng::new(seed).fork(1).next_f64();
    ((seconds / WANDERS_S + from) * TAU).sin() * WANDERS_M
}

/// How far up the sand the edge of the water is at some second, in metres from where it
/// would be without waves.
pub type EdgeM<'a> = &'a dyn Fn(f64) -> f64;

/// How far up from the edge of the still water the flock stands at `seconds`, in metres: far
/// enough for no wave to catch them, who run no faster than they can.
fn ahead_of(edge_m: EdgeM<'_>, seconds: f64) -> f64 {
    (0..=SEEN_IN_STEPS)
        .map(|step| {
            let later_s = f64::from(step) * SEES_COMING_S / f64::from(SEEN_IN_STEPS);
            edge_m(seconds + later_s) - later_s * RUNS_M_S
        })
        .fold(0.0, f64::max)
}

/// Where one bird is on the sand at `seconds`: how far along the shore and how far up from
/// the edge of the water, in metres, and whether it runs.
fn on_the_sand(
    seed: u64,
    number: u32,
    seconds: f64,
    edge_m: Option<EdgeM<'_>>,
) -> ((f64, f64), bool) {
    let mut flock = SeededRng::new(seed).fork(2);
    let wave_s = flock.range(WAVE_S.0, WAVE_S.1);
    let from = flock.next_f64();
    let mut own = SeededRng::new(seed).fork(u64::from(number) + 16);
    let aside_m = own.range(-SPREADS_M, SPREADS_M);
    let up_m = own.range(0.0, UNEVEN_M);
    let late_s = own.range(0.0, LAST_AFTER_S);
    let into = ((seconds - late_s) / wave_s + from).rem_euclid(1.0);
    // Up before the wave, a while there, and down after it.
    let stays_share = 0.18;
    let down_from = RUNS_UP_SHARE + stays_share;
    let down_to = down_from + RUNS_DOWN_SHARE;
    let is_in = smoothstep(0.0, RUNS_UP_SHARE, into) * (1.0 - smoothstep(down_from, down_to, into));
    let runs = into < RUNS_UP_SHARE || (down_from..down_to).contains(&into);
    let along_m = sanderlings_along_m(seed, seconds) + aside_m;
    if let Some(edge_m) = edge_m {
        const STEP_S: f64 = 0.1;
        let now_m = ahead_of(edge_m, seconds);
        let went_m = ahead_of(edge_m, seconds + STEP_S) - now_m;
        let runs = went_m.abs() > STANDS_M_S * STEP_S;
        return ((along_m, KEEPS_OFF_M + up_m + now_m), runs);
    }
    let up_m = WAVE_OUT_M + up_m + (WAVE_IN_M - WAVE_OUT_M) * is_in;
    ((along_m, up_m), runs)
}

/// How the bird `number` of the flock with a seed is at `seconds` of the world's
/// clock, from the edge of the water in the middle of its stretch of shore. The
/// sea is the way `to_sea_rad`, a compass direction in radians. `ago_s` is how
/// long ago the flock was frightened, if it still flies. `edge_m` says where the waves have
/// the edge of the water, where that is known: they keep just ahead of it. How high the
/// sand is where it stands is left to the caller.
pub fn sanderling(
    seed: u64,
    number: u32,
    seconds: f64,
    to_sea_rad: f64,
    ago_s: Option<f64>,
    edge_m: Option<EdgeM<'_>>,
) -> Pigeon {
    let (sin, cos) = to_sea_rad.sin_cos();
    // Along the shore is to the left of the sea, and up the beach away from it.
    let compass =
        |(along_m, up_m): (f64, f64)| (-cos * along_m - sin * up_m, sin * along_m - cos * up_m);
    let heading = |from: (f64, f64), to: (f64, f64)| (to.0 - from.0).atan2(to.1 - from.1);
    let mut own = SeededRng::new(seed).fork(u64::from(number) + 160);
    let late_s = own.range(0.0, LAST_AFTER_S);
    let lasts_s = FLIES_S - LAST_AFTER_S;
    if let Some(flown_s) = ago_s
        .map(|ago_s| ago_s - late_s)
        .filter(|flown_s| (0.0..lasts_s).contains(flown_s))
    {
        let side = if seed.is_multiple_of(2) { 1.0 } else { -1.0 };
        let high_m = own.range(HIGH_M.0, HIGH_M.1);
        let spread = (own.range(-0.6, 0.6), own.range(-1.0, 1.0));
        // Out over the water in a loop and back to where they would be by then.
        let place = |later_s: f64| {
            let flown_s = flown_s + later_s;
            let ((along_m, up_m), _) = on_the_sand(seed, number, seconds + later_s, edge_m);
            let turn = smoothstep(0.0, lasts_s, flown_s) * TAU;
            let up =
                smoothstep(0.0, 1.2, flown_s) * (1.0 - smoothstep(-1.4, 0.0, flown_s - lasts_s));
            let out_m = (1.0 - turn.cos()) * 0.5 * FLIES_OUT_M;
            let level = compass((
                along_m + side * turn.sin() * FLIES_ALONG_M + spread.0 * up,
                up_m - out_m + spread.1 * up,
            ));
            (level, high_m * up)
        };
        let now = place(0.0);
        let soon = place(0.1);
        let beat = ((seconds * BEATS_HZ + own.next_f64()) * TAU).sin();
        return Pigeon {
            at_m: (now.0.0, now.1, now.0.1),
            heading_rad: heading(now.0, soon.0),
            pecks: 0.0,
            nods: 0.0,
            wings: PigeonWings::Spread(0.05 + beat * BEAT_RAD),
        };
    }
    let (at, runs) = on_the_sand(seed, number, seconds, edge_m);
    let (next, _) = on_the_sand(seed, number, seconds + 0.1, edge_m);
    let (here, soon) = (compass(at), compass(next));
    // One that stands and picks faces the water and a little to where it wanders.
    let faces_rad = to_sea_rad + own.range(-0.9, 0.9);
    let picks = ((seconds * PICKS_HZ + own.next_f64()) * TAU).sin() * 0.5 + 0.5;
    let looks_up = (seconds / PICKS_FOR_S + own.next_f64()).fract() > 0.7;
    Pigeon {
        at_m: (here.0, 0.0, here.1),
        heading_rad: if runs { heading(here, soon) } else { faces_rad },
        pecks: if runs || looks_up {
            0.0
        } else {
            0.55 + picks * 0.45
        },
        nods: if runs {
            ((at.0 + at.1) * STEPS_A_M).sin() * 0.5
        } else {
            0.0
        },
        wings: PigeonWings::Folded,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sea is to the south-west.
    const TO_SEA_RAD: f64 = 3.9;

    /// How far up the beach something is, in metres.
    fn up_m(bird: &Pigeon) -> f64 {
        -(bird.at_m.0 * TO_SEA_RAD.sin() + bird.at_m.2 * TO_SEA_RAD.cos())
    }

    #[test]
    fn they_run_up_and_down_the_sand_together_and_pick_at_it() {
        let mut ups = Vec::new();
        let (mut picked, mut last) = (0, None::<Pigeon>);
        for tick in 0..800 {
            let seconds = 500.0 + f64::from(tick) * 0.05;
            let birds: Vec<_> = (0..6)
                .map(|number| sanderling(4, number, seconds, TO_SEA_RAD, None, None))
                .collect();
            let bird = birds[2];
            assert_eq!((bird.wings, bird.at_m.1), (PigeonWings::Folded, 0.0));
            assert!(bird.at_m.0.hypot(bird.at_m.2) < SANDERLINGS_ROAM_M + 5.0);
            assert!((0.4..5.0).contains(&up_m(&bird)), "{bird:?}");
            ups.push(up_m(&bird));
            picked += u32::from(bird.pecks > 0.9);
            if let Some(last) = last {
                let went_m = (bird.at_m.0 - last.at_m.0).hypot(bird.at_m.2 - last.at_m.2);
                assert!(went_m < 0.25, "{went_m} m in a moment");
            }
            last = Some(bird);
        }
        let most = ups.iter().copied().fold(f64::MIN, f64::max);
        let least = ups.iter().copied().fold(f64::MAX, f64::min);
        assert!(
            most - least > 2.5 && picked > 60,
            "{least} to {most}, {picked}"
        );
        assert!((0..50).all(|seed| (7..=16).contains(&sanderlings_in_flock(seed))));
    }

    #[test]
    fn they_keep_ahead_of_the_waves_that_are_drawn() {
        // Ten metres up the sand in three seconds, and back in seven.
        let edge_m = |seconds: f64| {
            let into = seconds.rem_euclid(12.0);
            let far = if into < 3.0 {
                1.0 - (1.0 - into / 3.0).powi(2)
            } else {
                1.0 - ((into - 3.0) / 7.0).min(1.0).powi(2)
            };
            10.0 * far
        };
        let mut last_m = None::<f64>;
        for tick in 0..600 {
            let seconds = 90.0 + f64::from(tick) * 0.1;
            let bird = sanderling(4, 2, seconds, TO_SEA_RAD, None, Some(&edge_m));
            let up_m = up_m(&bird);
            assert!(up_m > edge_m(seconds), "{up_m} m at {seconds} s");
            if let Some(last_m) = last_m {
                assert!((up_m - last_m).abs() < 0.35, "{last_m} to {up_m}");
            }
            last_m = Some(up_m);
        }
    }

    #[test]
    fn a_frightened_flock_goes_out_over_the_water_and_comes_back() {
        for number in 0..7 {
            let mut last = None::<Pigeon>;
            let mut out_m: f64 = 0.0;
            for tick in 0..=220 {
                let ago_s = f64::from(tick) * 0.05;
                let bird = sanderling(7, number, 60.0 + ago_s, TO_SEA_RAD, Some(ago_s), None);
                out_m = out_m.max(-up_m(&bird));
                if let Some(last) = last {
                    let went_m = (bird.at_m.0 - last.at_m.0)
                        .hypot(bird.at_m.2 - last.at_m.2)
                        .hypot(bird.at_m.1 - last.at_m.1);
                    assert!(went_m < 1.1, "{went_m} m in a moment, after {ago_s} s");
                }
                last = Some(bird);
            }
            assert!(out_m > 18.0, "{out_m} m out");
            assert_eq!(last.unwrap().wings, PigeonWings::Folded);
        }
    }

    #[test]
    fn they_are_out_by_day_except_in_june() {
        let day = |day_of_year, sun_rad| Outdoors {
            air_c: 18.0,
            wind_m_s: 3.0,
            rain_mm_h: 0.0,
            sun_rad,
            day_of_year,
        };
        assert!(sanderlings_are_out(&day(20.0, 0.4)));
        assert!(!sanderlings_are_out(&day(170.0, 0.4)));
        assert!(!sanderlings_are_out(&day(20.0, -0.3)));
        assert!(sanderling_shy_m(5.0) > sanderling_shy_m(1.0) + 2.0);
    }
}
