//! Terns over the surf: a few that go up and down along the beach, hang in the air with their
//! beaks down, and drop into the water after small fish.
//!
//! As with the pigeons nothing here needs a server: where each bird is follows from its number
//! and the clock.

use crate::Outdoors;
use ow_math::{SeededRng, smoothstep};
use std::f64::consts::TAU;

/// The fewest and the most birds of a band in summer, and how many there are in winter as a
/// share of that.
const BAND: (f64, f64) = (2.0, 5.0);
const WINTER_SHARE: f64 = 0.5;
/// The days of the year from and to which most of them are here.
const SUMMER: (f64, f64) = (80.0, 290.0);
/// How far along the shore to each side of the middle they go, and how far out over the water
/// from and to, in metres.
pub const TERNS_ROAM_M: f64 = 60.0;
const OUT_M: (f64, f64) = (5.0, 38.0);
/// How high over the water they fly, from and to, in metres.
const HIGH_M: (f64, f64) = (4.5, 8.5);
/// How long one goes from one place to look at to the next, from and to, how long it hangs
/// there, how long it drops, how long it is in the water and how long it climbs again, in
/// seconds.
const GOES_S: (f64, f64) = (7.0, 12.0);
const HANGS_S: f64 = 1.6;
const DROPS_S: f64 = 0.75;
const UNDER_S: f64 = 0.35;
const CLIMBS_S: f64 = 2.2;
/// How deep it goes, in metres.
const UNDER_M: f64 = 0.4;
/// The share of the places it looks at where it sees a fish.
const DIVES_SHARE: f64 = 0.55;
/// How long what it throws up of the water is seen, in seconds.
const SPLASH_S: f64 = 0.9;
/// How many times a second it beats its wings as it goes along, and as it hangs in the air, and
/// how far, in radians.
const BEATS_HZ: f64 = 2.9;
const HANGS_HZ: f64 = 5.5;
const BEAT_RAD: f64 = 0.55;

/// How high the sun stands at the least for them to see fish, in radians, the heaviest rain they
/// bear, in millimetres an hour, and the strongest wind, in metres per second.
const SUN_LEAST_RAD: f64 = 0.03;
const RAIN_MOST_MM_H: f64 = 4.0;
const WIND_MOST_M_S: f64 = 15.0;

/// How a tern is at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tern {
    /// How far along the shore, to the right of who looks out to sea, how high over the water
    /// and how far out it is, in metres.
    pub at_m: (f64, f64, f64),
    /// The direction it faces, in radians from out to sea to the right along the shore.
    pub heading_rad: f64,
    /// How far its beak points up, in radians: less than nothing as it drops.
    pub pitch_rad: f64,
    /// How far up from level its wings are, in radians.
    pub wings_rad: f64,
    /// Whether it is under the water.
    pub is_under: bool,
    /// Where it went into the water, along the shore and out, in metres, and how far the splash
    /// of that has come, 0 to 1, while there is one.
    pub splash: Option<((f64, f64), f64)>,
}

/// Whether they fish on a day like this: by light, and not in heavy rain or a gale.
pub fn terns_are_out(day: &Outdoors) -> bool {
    day.sun_rad > SUN_LEAST_RAD && day.rain_mm_h < RAIN_MOST_MM_H && day.wind_m_s < WIND_MOST_M_S
}

/// How many the band with a seed has on a day of the year.
pub fn terns_in_band(seed: u64, day_of_year: f64) -> u32 {
    let most = SeededRng::new(seed)
        .range(BAND.0, BAND.1 + 1.0)
        .min(BAND.1)
        .floor();
    let is_summer = (SUMMER.0..SUMMER.1).contains(&day_of_year);
    let share = if is_summer { 1.0 } else { WINTER_SHARE };
    (most * share).round() as u32
}

/// How the tern `number` of the band with a seed is at `seconds` of the world's clock.
pub fn tern(seed: u64, number: u32, seconds: f64) -> Tern {
    let rng = SeededRng::new(seed).fork(u64::from(number) + 16);
    let mut own = rng.fork(2);
    let goes_s = own.range(GOES_S.0, GOES_S.1);
    let stays_s = HANGS_S + DROPS_S + UNDER_S + CLIMBS_S;
    let turn = seconds / (goes_s + stays_s) + own.next_f64();
    let (round, into_s) = (turn.floor(), turn.fract() * (goes_s + stays_s));
    // Where it looks for fish in a round: along the shore, up and out, and whether it dives.
    let place = |round: f64| {
        let mut lot = rng.fork(3).fork(round as i64 as u64);
        let at = (
            lot.range(-TERNS_ROAM_M, TERNS_ROAM_M),
            lot.range(HIGH_M.0, HIGH_M.1),
            lot.range(OUT_M.0, OUT_M.1),
        );
        (at, lot.next_f64() < DIVES_SHARE)
    };
    let ((last, _), (next, dives)) = (place(round - 1.0), place(round));
    let heading_rad = (next.0 - last.0).atan2(next.2 - last.2);
    let beat = |hz: f64| ((seconds * hz + f64::from(number) * 0.37) * TAU).sin();
    let bobs_m = 0.25 * (seconds * 0.9 + f64::from(number)).sin();
    let mut it = Tern {
        at_m: (next.0, next.1 + bobs_m, next.2),
        heading_rad,
        pitch_rad: 0.0,
        wings_rad: 0.1 + BEAT_RAD * beat(BEATS_HZ),
        is_under: false,
        splash: None,
    };
    if into_s < goes_s {
        let share = smoothstep(0.0, goes_s, into_s);
        let between = |from: f64, to: f64| from + (to - from) * share;
        it.at_m = (
            between(last.0, next.0),
            between(last.1, next.1) + bobs_m,
            between(last.2, next.2),
        );
        return it;
    }
    let here_s = into_s - goes_s;
    let hangs = smoothstep(0.0, 0.5, here_s);
    if !dives {
        // It looks, and goes on.
        let hangs = hangs * (1.0 - smoothstep(stays_s - 0.6, stays_s, here_s));
        it.pitch_rad = -0.15 * hangs;
        it.wings_rad = 0.2 + BEAT_RAD * beat(if hangs > 0.0 { HANGS_HZ } else { BEATS_HZ });
        return it;
    }
    if here_s < HANGS_S {
        it.pitch_rad = -0.35 * hangs;
        it.wings_rad = 0.3 + BEAT_RAD * beat(HANGS_HZ);
        return it;
    }
    let (high_m, drops_s) = (it.at_m.1, here_s - HANGS_S);
    let (in_s, out_s) = (DROPS_S, DROPS_S + UNDER_S);
    let splash = (drops_s - in_s) / SPLASH_S;
    it.splash = (0.0..1.0)
        .contains(&splash)
        .then_some(((next.0, next.2), splash));
    if drops_s < in_s {
        // It falls with its wings swept back.
        let share = drops_s / in_s;
        it.at_m.1 = high_m * (1.0 - share * share);
        it.pitch_rad = -0.35 - 1.05 * smoothstep(0.0, 0.3, share);
        it.wings_rad = 1.05;
    } else if drops_s < out_s {
        let share = (drops_s - in_s) / UNDER_S;
        it.at_m.1 = -UNDER_M * (share * std::f64::consts::PI).sin();
        it.is_under = true;
    } else {
        let share = ((drops_s - out_s) / CLIMBS_S).clamp(0.0, 1.0);
        it.at_m.1 = high_m * smoothstep(0.0, 1.0, share);
        it.pitch_rad = 0.6 * (share * std::f64::consts::PI).sin();
        it.wings_rad = 0.2 + BEAT_RAD * 1.3 * beat(HANGS_HZ * 0.8);
    }
    it
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_goes_along_the_surf_and_drops_into_it() {
        let (mut dives, mut was_under) = (0, false);
        let mut last = None::<Tern>;
        for tick in 0..30_000 {
            let it = tern(7, 1, f64::from(tick) * 0.02);
            let (along, up, out) = it.at_m;
            assert!(along.abs() <= TERNS_ROAM_M && (OUT_M.0..=OUT_M.1).contains(&out));
            assert!(up <= HIGH_M.1 + 0.3 && (up >= 0.0 || it.is_under), "{it:?}");
            if let Some(last) = last {
                let went_m = (along - last.at_m.0)
                    .hypot(up - last.at_m.1)
                    .hypot(out - last.at_m.2);
                assert!(went_m < 0.65, "{went_m} m in a moment: {last:?}, {it:?}");
            }
            if it.is_under && !was_under {
                dives += 1;
                assert!(it.splash.is_some());
            }
            was_under = it.is_under;
            last = Some(it);
        }
        // Ten minutes.
        assert!((12..40).contains(&dives), "{dives} dives");
    }

    #[test]
    fn there_are_more_in_summer() {
        let count = |day| (0..40).map(|seed| terns_in_band(seed, day)).sum::<u32>();
        assert!(count(200.0) > count(10.0) && count(10.0) > 0);
        assert!((0..40).all(|seed| (2..=5).contains(&terns_in_band(seed, 200.0))));
    }
}
