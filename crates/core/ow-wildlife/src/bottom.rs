//! What goes on its feet, or on its arms, at the edge of the sea and on the floor of it: crabs
//! and octopus.
//!
//! As with the pigeons nothing here needs a server: where each is follows from its number, the
//! clock and when it was last frightened.

use ow_math::{SeededRng, smoothstep};
use std::f64::consts::{FRAC_PI_2, TAU};

/// Metres east and north.
type Level = (f64, f64);

/// What frightened one of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scare {
    /// When it was frightened, in seconds.
    pub since_s: f64,
    /// When something that moves last was near, in seconds.
    pub last_s: f64,
    /// Where it was then, in metres east and north of its place.
    pub from_m: (f64, f64),
    /// The compass direction away from what came, in radians.
    pub away_rad: f64,
}

/// A crab at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crab {
    /// Metres east and north of the middle of its place.
    pub at_m: (f64, f64),
    /// The compass direction it faces, in radians: across the way it goes.
    pub heading_rad: f64,
    /// How many steps its legs have gone.
    pub steps: f64,
    /// Whether they go now.
    pub is_running: bool,
    /// How far each claw is up at its mouth, the left and the right, 0 to 1.
    pub claws: (f64, f64),
    /// How far it has dug itself into the sand, 0 to 1.
    pub sunk: f64,
}

/// An octopus at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Octopus {
    /// Metres east and north of the middle of its place.
    pub at_m: (f64, f64),
    /// How high over the sea floor it is, in metres.
    pub over_m: f64,
    /// The compass direction its arms reach, in radians.
    pub heading_rad: f64,
    /// How far its arms trail together behind it as it shoots off, 0 to 1.
    pub jets: f64,
    /// How much it has the dark red of one that is frightened and not the colour of the sand,
    /// 0 to 1.
    pub flush: f64,
    /// How long ago it left a cloud of ink, in seconds, while there is one.
    pub inked_s: Option<f64>,
}

/// How far a crab goes from the middle of its place, in metres, how long it stays at one spot,
/// from and to, in seconds, and how fast it walks and runs, in metres per second.
const CRAB_ROAMS_M: f64 = 1.1;
const CRAB_STAYS_S: (f64, f64) = (5.0, 12.0);
const CRAB_WALKS_M_S: f64 = 0.32;
const CRAB_RUNS_M_S: f64 = 1.05;
/// How long it runs from whoever comes, how long it takes to dig itself in or out, and how
/// long it stays under once they are gone, in seconds.
const CRAB_RUNS_S: f64 = 1.3;
const CRAB_DIGS_S: f64 = 0.8;
const CRAB_HIDES_S: f64 = 9.0;
/// How many steps it takes for each metre.
const CRAB_STEPS_A_M: f64 = 13.0;
/// How many times a second it picks at the sand, and the share of its time that it does.
const CRAB_PICKS_HZ: f64 = 1.3;
const CRAB_PICKS_SHARE: f64 = 0.6;

/// The same for an octopus, which creeps.
const OCTOPUS_ROAMS_M: f64 = 2.2;
const OCTOPUS_STAYS_S: (f64, f64) = (18.0, 40.0);
const OCTOPUS_CREEPS_M_S: f64 = 0.16;
/// How long it shoots off, in seconds, how far that takes it, in metres, and how high over the
/// sea floor.
const JETS_S: f64 = 2.4;
const JETS_M: f64 = 4.6;
const JETS_OVER_M: f64 = 0.75;
/// How long it stays frightened where it has come to, and how long it then takes to creep
/// home, in seconds.
const STAYS_DARK_S: f64 = 7.0;
const CREEPS_HOME_S: f64 = 34.0;
/// How long its ink hangs in the water, in seconds.
const INK_S: f64 = 9.0;

/// How near something may come to a crab before it runs, in metres.
pub const CRAB_SHY_M: f64 = 2.4;
/// The same for an octopus.
pub const OCTOPUS_SHY_M: f64 = 2.8;

/// Whether a crab that was frightened has forgotten it by now.
pub fn crab_is_calm(scare: &Scare, seconds: f64) -> bool {
    seconds < scare.since_s || seconds > crab_comes_out_s(scare) + CRAB_DIGS_S
}

/// Whether an octopus that was frightened has forgotten it by now.
pub fn octopus_is_calm(scare: &Scare, seconds: f64) -> bool {
    !(0.0..JETS_S + STAYS_DARK_S + CREEPS_HOME_S).contains(&(seconds - scare.since_s))
}

/// Whether an octopus that was frightened may be so again from where it is now.
pub fn octopus_may_flee(scare: &Scare, seconds: f64) -> bool {
    seconds - scare.since_s > JETS_S + 1.0
}

/// When a crab that has hidden begins to come out, in seconds.
fn crab_comes_out_s(scare: &Scare) -> f64 {
    scare.last_s.max(scare.since_s + CRAB_RUNS_S + CRAB_DIGS_S) + CRAB_HIDES_S
}

/// How one goes about its place with nobody near.
struct Wander {
    at: Level,
    /// The compass direction of its last way, in radians.
    way_rad: f64,
    /// How far it has gone on that way, in metres.
    gone_m: f64,
    is_going: bool,
}

/// Where it is that goes from one spot of its place to the next at so many metres a second and
/// stays at each.
fn wander(seed: u64, seconds: f64, (roams_m, stays, goes_m_s): (f64, (f64, f64), f64)) -> Wander {
    let mut own = SeededRng::new(seed);
    let stays_s = own.range(stays.0, stays.1);
    let turns = seconds / stays_s + own.next_f64();
    let number = turns.floor();
    let spot = |number: f64| {
        let mut rng = SeededRng::new(seed).fork(number as i64 as u64);
        let (sin, cos) = rng.range(0.0, TAU).sin_cos();
        let out_m = roams_m * rng.next_f64().sqrt();
        (sin * out_m, cos * out_m)
    };
    let (from, to) = (spot(number - 1.0), spot(number));
    let (east, north) = (to.0 - from.0, to.1 - from.1);
    let far_m = east.hypot(north);
    // It never has so far to go that it would not be there in time.
    let goes_m_s = goes_m_s.max(far_m / (stays_s * 0.8));
    let gone_m = (turns.fract() * stays_s * goes_m_s).min(far_m);
    let share = if far_m > 0.0 { gone_m / far_m } else { 1.0 };
    Wander {
        at: (from.0 + east * share, from.1 + north * share),
        way_rad: east.atan2(north),
        gone_m,
        is_going: gone_m < far_m,
    }
}

/// How the crab with a seed is at `seconds` of the world's clock. `scare` is what frightened
/// it, while it has not forgotten it.
pub fn crab(seed: u64, seconds: f64, scare: Option<&Scare>) -> Crab {
    let calm = wander(seed, seconds, (CRAB_ROAMS_M, CRAB_STAYS_S, CRAB_WALKS_M_S));
    // One side of it goes first, and always the same.
    let side = if seed.is_multiple_of(2) {
        FRAC_PI_2
    } else {
        -FRAC_PI_2
    };
    let mut own = SeededRng::new(seed).fork(3);
    let picks = (seconds * 0.11 + own.next_f64()).fract() < CRAB_PICKS_SHARE;
    let picks = f64::from(u8::from(picks && !calm.is_going));
    let up = |turn: f64| picks * ((seconds * CRAB_PICKS_HZ + turn) * TAU).sin().max(0.0);
    let calm = Crab {
        at_m: calm.at,
        heading_rad: calm.way_rad + side,
        steps: calm.gone_m * CRAB_STEPS_A_M,
        is_running: calm.is_going,
        claws: (up(0.0), up(0.5)),
        sunk: 0.0,
    };
    let Some(scare) = scare.filter(|scare| !crab_is_calm(scare, seconds)) else {
        return calm;
    };
    let out_s = crab_comes_out_s(scare);
    if seconds >= out_s {
        // It has gone home under the sand, and comes up there.
        let sunk = 1.0 - ((seconds - out_s) / CRAB_DIGS_S).clamp(0.0, 1.0);
        return Crab { sunk, ..calm };
    }
    let ago_s = seconds - scare.since_s;
    let ran_m = ago_s.min(CRAB_RUNS_S) * CRAB_RUNS_M_S;
    let (sin, cos) = scare.away_rad.sin_cos();
    Crab {
        at_m: (scare.from_m.0 + sin * ran_m, scare.from_m.1 + cos * ran_m),
        heading_rad: scare.away_rad + side,
        steps: ran_m * CRAB_STEPS_A_M,
        is_running: ago_s < CRAB_RUNS_S,
        // It holds both up at whoever comes.
        claws: (0.7, 0.7),
        sunk: ((ago_s - CRAB_RUNS_S) / CRAB_DIGS_S).clamp(0.0, 1.0),
    }
}

/// How the octopus with a seed is at `seconds` of the world's clock. `scare` is what
/// frightened it, while it has not forgotten it.
pub fn octopus(seed: u64, seconds: f64, scare: Option<&Scare>) -> Octopus {
    let how = (OCTOPUS_ROAMS_M, OCTOPUS_STAYS_S, OCTOPUS_CREEPS_M_S);
    let calm = wander(seed, seconds, how);
    let still = Octopus {
        at_m: calm.at,
        over_m: 0.0,
        heading_rad: calm.way_rad,
        jets: 0.0,
        flush: 0.0,
        inked_s: None,
    };
    let Some(scare) = scare.filter(|scare| !octopus_is_calm(scare, seconds)) else {
        return still;
    };
    let ago_s = seconds - scare.since_s;
    let (sin, cos) = scare.away_rad.sin_cos();
    // Fast at first, and slower as the water it pushed out is spent.
    let gone_m = JETS_M * (1.0 - (1.0 - (ago_s / JETS_S).min(1.0)).powi(2));
    let fled = (scare.from_m.0 + sin * gone_m, scare.from_m.1 + cos * gone_m);
    let home = smoothstep(0.0, 1.0, (ago_s - JETS_S - STAYS_DARK_S) / CREEPS_HOME_S);
    let mix = |a: f64, b: f64| a + (b - a) * home;
    let jets = smoothstep(0.0, 0.3, ago_s) * (1.0 - smoothstep(JETS_S - 0.7, JETS_S, ago_s));
    // It shoots off with its arms behind it, so that they reach to where it came from; and then
    // it turns to creep home, which is the same way.
    Octopus {
        at_m: (mix(fled.0, calm.at.0), mix(fled.1, calm.at.1)),
        over_m: JETS_OVER_M * ((ago_s / JETS_S).clamp(0.0, 1.0) * TAU * 0.5).sin(),
        heading_rad: if home < 0.97 {
            scare.away_rad + TAU * 0.5
        } else {
            calm.way_rad
        },
        jets,
        flush: smoothstep(0.0, 0.25, ago_s)
            * (1.0 - smoothstep(JETS_S + STAYS_DARK_S * 0.5, JETS_S + STAYS_DARK_S, ago_s)),
        inked_s: (ago_s < INK_S).then_some(ago_s),
    }
}

/// How large the cloud of ink is that an octopus left so many seconds ago, in metres, and how
/// much of what is behind it that hides, 0 to 1.
pub fn ink(ago_s: f64) -> (f64, f64) {
    let share = (ago_s / INK_S).clamp(0.0, 1.0);
    (0.1 + 0.55 * share.sqrt(), 0.8 * (1.0 - share).powi(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apart(one: Level, other: Level) -> f64 {
        (one.0 - other.0).hypot(one.1 - other.1)
    }

    fn scared(at_m: Level, since_s: f64) -> Scare {
        Scare {
            since_s,
            last_s: since_s,
            from_m: at_m,
            away_rad: 1.0,
        }
    }

    #[test]
    fn a_crab_goes_sideways_and_stays_about_its_place() {
        for seed in 0..12 {
            let mut last = crab(seed, 1.0e6, None);
            let mut went = 0;
            for tick in 1..2_000 {
                let now = crab(seed, 1.0e6 + f64::from(tick) * 0.05, None);
                let step_m = apart(now.at_m, last.at_m);
                assert!(step_m < 0.05 * 1.0, "{step_m} m in a moment");
                assert!(apart(now.at_m, (0.0, 0.0)) <= CRAB_ROAMS_M + 1e-9);
                if step_m > 0.01 && now.heading_rad == last.heading_rad {
                    let way = (now.at_m.0 - last.at_m.0).atan2(now.at_m.1 - last.at_m.1);
                    assert!((way - now.heading_rad).cos().abs() < 0.01);
                    went += 1;
                }
                last = now;
            }
            assert!(went > 100, "{went}");
        }
    }

    #[test]
    fn a_crab_that_is_frightened_runs_and_digs_itself_in_and_comes_out_later() {
        let before = crab(3, 500.0, None);
        let scare = scared(before.at_m, 500.0);
        let at = |later_s: f64| crab(3, 500.0 + later_s, Some(&scare));
        assert!(apart(at(0.01).at_m, before.at_m) < 0.05);
        assert!(at(1.0).is_running && at(1.0).sunk == 0.0);
        assert!(apart(at(2.0).at_m, before.at_m) > 1.0);
        assert_eq!(at(3.0).sunk, 1.0);
        let calm = (0..400)
            .map(f64::from)
            .find(|later_s| crab_is_calm(&scare, 500.0 + later_s * 0.1));
        assert!((90.0..150.0).contains(&calm.unwrap()), "{calm:?}");
        // It is under the sand when it goes home.
        let mut last = at(0.0);
        for tick in 1..400 {
            let now = at(f64::from(tick) * 0.05);
            let jumps = apart(now.at_m, last.at_m) > 0.08;
            assert!(!jumps || now.sunk > 0.9, "{tick}");
            last = now;
        }
    }

    #[test]
    fn an_octopus_shoots_off_in_ink_and_creeps_home_without_a_jump() {
        for seed in [2, 5, 9] {
            let before = octopus(seed, 900.0, None);
            assert_eq!(
                (before.flush, before.jets, before.inked_s),
                (0.0, 0.0, None)
            );
            let scare = scared(before.at_m, 900.0);
            let at = |later_s: f64| octopus(seed, 900.0 + later_s, Some(&scare));
            assert!(at(1.0).jets > 0.9 && at(1.0).over_m > 0.4 && at(1.0).flush > 0.9);
            assert!(apart(at(JETS_S).at_m, before.at_m) > 4.0);
            assert!(at(3.0).over_m < 1e-9 && at(3.0).inked_s.is_some());
            let mut last = before;
            for tick in 0..1_200 {
                let now = at(f64::from(tick) * 0.05);
                assert!(apart(now.at_m, last.at_m) < 0.25, "{tick}");
                last = now;
            }
            assert!(octopus_is_calm(&scare, 960.0) && !octopus_is_calm(&scare, 920.0));
        }
    }

    #[test]
    fn ink_spreads_and_thins() {
        let ((small_m, thick), (large_m, thin)) = (ink(0.2), ink(7.0));
        assert!(small_m < large_m && thick > thin && ink(INK_S).1 == 0.0);
    }
}
