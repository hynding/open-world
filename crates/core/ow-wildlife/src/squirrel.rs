//! Tree squirrels: how one looks for nuts about the foot of its tree, runs up the trunk when
//! somebody comes, and climbs down again.
//!
//! As with pigeons, where each is follows from its number, the clock and when it was last
//! frightened.

use crate::insects::Outdoors;
use ow_math::{SeededRng, smoothstep, wrap_angle};
use std::f64::consts::{FRAC_PI_2, TAU};

/// How far from its tree a squirrel looks for nuts, from and to, in metres.
const ROUND_TREE_M: (f64, f64) = (0.7, 2.4);
/// How long it stays about one nut before it goes to the next, from and to, in seconds, and
/// the share of that time it takes to get there.
const STAYS_S: (f64, f64) = (5.0, 11.0);
const RUNS_SHARE: f64 = 0.22;
/// The share of its nuts it sits up to eat.
const EATS_SHARE: f64 = 0.6;
/// How far one bound takes it, in metres, and how high, in metres.
const BOUND_M: (f64, f64) = (0.42, 0.07);
/// How fast it runs from somebody and up a trunk, in metres per second.
const FLEES_M_S: f64 = 4.2;
const CLIMBS_M_S: f64 = 2.4;
/// How high up it waits, from and to, in metres.
const HIGH_M: (f64, f64) = (1.5, 2.4);
/// How long it waits there, from and to, in seconds, and how fast it climbs down again, in
/// metres per second.
const WAITS_S: (f64, f64) = (9.0, 20.0);
const COMES_DOWN_M_S: f64 = 0.7;
/// The most rain they are out in, in millimetres an hour, and how high the sun is at least,
/// in radians.
const RAIN_MOST_MM_H: f64 = 0.6;
const SUN_LEAST_RAD: f64 = 0.05;
/// The most wind, in metres per second.
const WIND_MOST_M_S: f64 = 12.0;

/// How a squirrel is at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Squirrel {
    /// Metres east, up and north of the foot of its tree.
    pub at_m: (f64, f64, f64),
    /// The compass direction it faces, in radians; on a trunk, that from it to the middle of
    /// the trunk.
    pub heading_rad: f64,
    /// How far its head is over its tail, in radians: 0 on the ground, a quarter turn up a
    /// trunk, and as much below 0 down one.
    pub climbs_rad: f64,
    /// How upright it sits, 0 to 1.
    pub sits: f64,
    /// How stretched it is in a bound, -1 for bunched up to 1.
    pub stretched: f64,
    /// How its tail flicks, -1 to 1.
    pub flicks: f64,
}

/// Whether squirrels are about on such a day.
pub fn squirrels_are_out(day: &Outdoors) -> bool {
    day.sun_rad > SUN_LEAST_RAD && day.rain_mm_h < RAIN_MOST_MM_H && day.wind_m_s < WIND_MOST_M_S
}

/// How near something that goes at `speed_m_s` comes before a squirrel runs, in metres.
pub fn squirrel_shy_m(speed_m_s: f64) -> f64 {
    2.0 + (speed_m_s * 0.9).clamp(0.0, 6.0)
}

/// How high up its tree the squirrel with a seed waits, in metres.
fn waits_at_m(seed: u64) -> f64 {
    SeededRng::new(seed).fork(5).range(HIGH_M.0, HIGH_M.1)
}

/// How long the squirrel with a seed is away from its nuts once it is frightened, in seconds.
pub fn squirrel_hides_s(seed: u64) -> f64 {
    let mut rng = SeededRng::new(seed).fork(6);
    let high_m = waits_at_m(seed);
    ROUND_TREE_M.1 / FLEES_M_S * 2.0
        + high_m / CLIMBS_M_S
        + rng.range(WAITS_S.0, WAITS_S.1)
        + high_m / COMES_DOWN_M_S
}

/// Where it is among its nuts: metres east and north of its tree, which way it faces, how
/// upright it sits and how stretched it is, with how high it is in a bound, in metres.
fn on_the_ground(seed: u64, seconds: f64) -> ((f64, f64), f64, f64, f64, f64) {
    let rng = SeededRng::new(seed);
    let mut own = rng.fork(2);
    let (stays_s, from) = (own.range(STAYS_S.0, STAYS_S.1), own.next_f64());
    // It keeps to one side of its tree, and so need not go through it.
    let side_rad = own.range(0.0, TAU);
    let turn = seconds / stays_s + from;
    let (number, into) = (turn.floor(), turn.rem_euclid(1.0));
    let nut = |number: f64| {
        let mut lot = rng.fork(3).fork(number as i64 as u64);
        let way = side_rad + lot.range(-0.9, 0.9);
        let out_m = lot.range(ROUND_TREE_M.0, ROUND_TREE_M.1);
        ((way.sin() * out_m, way.cos() * out_m), lot.next_f64())
    };
    let ((last, _), (next, eats)) = (nut(number - 1.0), nut(number));
    let (east, north) = (next.0 - last.0, next.1 - last.1);
    let gone = (into / RUNS_SHARE).min(1.0);
    let at = (last.0 + east * gone, last.1 + north * gone);
    let heading_rad = east.atan2(north);
    if gone < 1.0 {
        // Whole bounds, so that it comes to rest on its feet.
        let bounds = (east.hypot(north) / BOUND_M.0).ceil().max(1.0) * gone;
        let phase = bounds.fract() * TAU;
        return (at, heading_rad, 0.0, -phase.cos(), (phase * 0.5).sin());
    }
    let here = (into - RUNS_SHARE) / (1.0 - RUNS_SHARE);
    let sits = if eats < EATS_SHARE {
        smoothstep(0.08, 0.16, here) * (1.0 - smoothstep(0.86, 0.95, here))
    } else {
        0.0
    };
    (at, heading_rad, sits, -0.4, 0.0)
}

/// How the squirrel with a seed is at `seconds` of the world's clock, by a tree whose trunk
/// has a radius of `trunk_m` metres. `fled` is how long ago it was frightened, in seconds, if
/// it is still in hiding, and the compass direction from the tree to who frightened it, in
/// radians.
pub fn squirrel(seed: u64, trunk_m: f64, seconds: f64, fled: Option<(f64, f64)>) -> Squirrel {
    let nervous = SeededRng::new(seed).fork(4).next_f64();
    let beat = ((seconds * 0.7 + nervous) * TAU).sin();
    let flicks = if beat > 0.4 {
        (seconds * 5.0 * TAU).sin()
    } else {
        0.0
    };
    let hides_s = squirrel_hides_s(seed);
    let Some((ago_s, from_rad)) = fled.filter(|(ago_s, _)| (0.0..hides_s).contains(ago_s)) else {
        let (at, heading_rad, sits, stretched, up) = on_the_ground(seed, seconds);
        return Squirrel {
            at_m: (at.0, up * BOUND_M.1, at.1),
            heading_rad,
            climbs_rad: 0.0,
            sits,
            stretched,
            flicks,
        };
    };
    // It runs to its tree, up it, and round to the side where it is not seen.
    let (at, ..) = on_the_ground(seed, seconds - ago_s);
    let out_m = at.0.hypot(at.1).max(trunk_m);
    let foot_rad = at.0.atan2(at.1);
    let runs_s = (out_m - trunk_m) / FLEES_M_S;
    let high_m = waits_at_m(seed);
    let up_s = high_m / CLIMBS_M_S;
    if ago_s < runs_s {
        let from_m = out_m - ago_s * FLEES_M_S;
        let phase = ((out_m - from_m) / BOUND_M.0).fract() * TAU;
        return Squirrel {
            at_m: (
                foot_rad.sin() * from_m,
                (phase * 0.5).sin() * BOUND_M.1,
                foot_rad.cos() * from_m,
            ),
            heading_rad: foot_rad + std::f64::consts::PI,
            climbs_rad: 0.0,
            sits: 0.0,
            stretched: -phase.cos(),
            flicks: 0.0,
        };
    }
    let on_trunk_s = ago_s - runs_s;
    let down_s = high_m / COMES_DOWN_M_S;
    // Where it comes down is where its next nuts are.
    let (back, ..) = on_the_ground(seed, seconds + hides_s - ago_s);
    let back_rad = back.0.atan2(back.1);
    let back_m = back.0.hypot(back.1).max(trunk_m);
    let left_s = hides_s - ago_s - (back_m - trunk_m) / FLEES_M_S;
    if left_s < 0.0 {
        let out_m = trunk_m - left_s * FLEES_M_S;
        let phase = (out_m / BOUND_M.0).fract() * TAU;
        return Squirrel {
            at_m: (
                back_rad.sin() * out_m,
                (phase * 0.5).sin() * BOUND_M.1,
                back_rad.cos() * out_m,
            ),
            heading_rad: back_rad,
            climbs_rad: 0.0,
            sits: 0.0,
            stretched: -phase.cos(),
            flicks: 0.0,
        };
    }
    let away_rad = from_rad + std::f64::consts::PI;
    let (up_m, round_rad, climbs_rad, moves) = if on_trunk_s < up_s {
        let share = on_trunk_s / up_s;
        let round = wrap_angle(away_rad - foot_rad) * smoothstep(0.0, 1.0, share);
        (share * high_m, foot_rad + round, FRAC_PI_2, true)
    } else if left_s < down_s {
        let share = 1.0 - left_s / down_s;
        // Head first, and stopping now and then to look.
        let halting = share + (share * 3.0 * TAU).sin() / (3.0 * TAU) * 0.9;
        let round = wrap_angle(back_rad - away_rad) * smoothstep(0.0, 1.0, share);
        ((1.0 - halting) * high_m, away_rad + round, -FRAC_PI_2, true)
    } else {
        // It turns about before it climbs down.
        let turns = 1.0 - smoothstep(0.0, 0.6, left_s - down_s);
        (high_m, away_rad, FRAC_PI_2 * (1.0 - 2.0 * turns), false)
    };
    Squirrel {
        at_m: (
            round_rad.sin() * trunk_m,
            up_m.max(0.0),
            round_rad.cos() * trunk_m,
        ),
        heading_rad: round_rad + std::f64::consts::PI,
        climbs_rad,
        sits: 0.0,
        stretched: if moves {
            (on_trunk_s * 5.0 * TAU).sin()
        } else {
            0.0
        },
        flicks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRUNK_M: f64 = 0.2;

    fn apart_m(a: &Squirrel, b: &Squirrel) -> f64 {
        (a.at_m.0 - b.at_m.0)
            .hypot(a.at_m.2 - b.at_m.2)
            .hypot(a.at_m.1 - b.at_m.1)
    }

    #[test]
    fn it_goes_from_nut_to_nut_and_sits_up_to_eat() {
        let (mut went_m, mut sat, mut last) = (0.0, 0, None::<Squirrel>);
        for tick in 0..2400 {
            let now = squirrel(3, TRUNK_M, f64::from(tick) * 0.05, None);
            let out_m = now.at_m.0.hypot(now.at_m.2);
            assert!((0.3..=ROUND_TREE_M.1).contains(&out_m), "{now:?}");
            assert!((0.0..=BOUND_M.1).contains(&now.at_m.1), "{now:?}");
            sat += u32::from(now.sits > 0.9);
            if let Some(last) = &last {
                let step_m = apart_m(last, &now);
                assert!(step_m < 0.2, "a step of {step_m} m");
                went_m += step_m;
            }
            last = Some(now);
        }
        assert!(went_m > 8.0 && sat > 200, "{went_m} m, {sat}");
    }

    #[test]
    fn it_runs_up_to_the_far_side_of_its_tree_and_comes_back() {
        for seed in 0..20 {
            let hides_s = squirrel_hides_s(seed);
            let mut last = squirrel(seed, TRUNK_M, 50.0, None);
            for tick in 0..=(hides_s * 20.0) as u32 + 2 {
                let ago_s = f64::from(tick) * 0.05;
                let now = squirrel(seed, TRUNK_M, 50.0 + ago_s, Some((ago_s, 1.0)));
                let step_m = apart_m(&last, &now);
                assert!(step_m < 0.35, "{step_m} m, {ago_s} s, {now:?}");
                if (3.0..WAITS_S.0).contains(&ago_s) {
                    assert!(now.at_m.1 >= HIGH_M.0, "{now:?}");
                    let faces = wrap_angle(now.heading_rad - 1.0);
                    assert!(faces.abs() < 1e-6, "the trunk is between them: {faces}");
                }
                last = now;
            }
            assert_eq!(last.climbs_rad, 0.0);
        }
    }

    #[test]
    fn it_minds_runners_more_and_stays_in_when_it_rains() {
        assert!(squirrel_shy_m(5.0) > squirrel_shy_m(1.0) + 2.0);
        let day = Outdoors {
            air_c: 18.0,
            wind_m_s: 2.0,
            rain_mm_h: 0.0,
            sun_rad: 0.6,
            day_of_year: 100.0,
        };
        assert!(squirrels_are_out(&day));
        assert!(!squirrels_are_out(&Outdoors {
            rain_mm_h: 3.0,
            ..day
        }));
        assert!(!squirrels_are_out(&Outdoors {
            sun_rad: -0.2,
            ..day
        }));
    }
}
