//! What swims in the bay near a diver: schools of small fish, the fish of the kelp, leopard
//! sharks over the sand and moon jellies.
//!
//! As with the insects nothing here needs a server: where each is follows from its number
//! and the clock, and from who swims near.

use ow_math::{SeededRng, smoothstep};
use std::f64::consts::{PI, TAU};

/// A kind of animal of the open water, or close over the sea floor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BayKind {
    /// Topsmelt and sardines: hundreds of small silver fish that turn as one.
    Silverside,
    /// A garibaldi, bright orange, that keeps to its own bit of reef.
    Garibaldi,
    /// A kelp bass, mottled brown, that hangs still among the kelp.
    KelpBass,
    /// A leopard shark, which goes to and fro over the sand in the shallows and harms nobody.
    LeopardShark,
    /// A bat ray, which flies low over the sand on two wide wings and harms nobody.
    BatRay,
    /// A moon jelly, which drifts and pulses.
    MoonJelly,
}

/// Where one of them is and how it holds itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Afloat {
    /// Metres east, up and north of the middle of its place.
    pub at_m: (f64, f64, f64),
    /// The compass direction it faces, in radians.
    pub heading_rad: f64,
    /// Where its tail, or the bell of a jelly, is in its beat: a wave from -1 to 1.
    pub beat: f64,
}

/// How long it takes a school to swim round, in seconds, and how far it goes to each side of
/// the middle of its place, in metres.
const SCHOOL_ROUND_S: (f64, f64) = (95.0, 170.0);
const SCHOOL_ROAMS_M: (f64, f64) = (7.0, 13.0);
/// How many fish a school has.
const SCHOOL_FISH: (usize, usize) = (120, 240);
/// How far the fish of a school are from its middle, ahead, up and aside, in metres.
const SCHOOL_M: (f64, f64, f64) = (3.4, 1.0, 1.7);
/// How near a diver a fish of a school may be, in metres: the school opens round them.
const OPENS_M: f64 = 2.6;
/// How far a garibaldi goes from the middle of its reef, in metres, and how long it stays at
/// one place, in seconds.
const REEF_M: f64 = 1.5;
const REEF_STAYS_S: (f64, f64) = (3.0, 7.0);
/// The same for a kelp bass.
const BASS_M: f64 = 2.4;
const BASS_STAYS_S: (f64, f64) = (9.0, 22.0);
/// The share of its stay that a fish takes to swim to its next place.
const SWIMS_SHARE: f64 = 0.35;
/// How fast a leopard shark goes, in metres per second, and how far round, in metres.
const SHARK: Rounds = Rounds {
    m_s: 0.7,
    round_m: (6.0, 13.0),
    beats_hz: 0.85,
};
/// The same for a bat ray, whose wings beat slowly.
const RAY: Rounds = Rounds {
    m_s: 1.0,
    round_m: (8.0, 16.0),
    beats_hz: 0.42,
};
/// How far a jelly drifts, across and up, in metres, how long that takes, in seconds, and
/// how many times a second its bell beats.
const DRIFTS_M: (f64, f64) = (2.4, 0.7);
const DRIFTS_S: f64 = 140.0;
const PULSES_HZ: f64 = 0.38;

impl BayKind {
    /// Every kind.
    pub const ALL: [BayKind; 6] = [
        BayKind::Silverside,
        BayKind::Garibaldi,
        BayKind::KelpBass,
        BayKind::LeopardShark,
        BayKind::BatRay,
        BayKind::MoonJelly,
    ];

    /// How long one is, or how wide the bell of a jelly, in metres: from and to.
    pub fn long_m(self) -> (f64, f64) {
        match self {
            BayKind::Silverside => (0.16, 0.24),
            BayKind::Garibaldi => (0.24, 0.34),
            BayKind::KelpBass => (0.32, 0.5),
            BayKind::LeopardShark => (1.1, 1.6),
            BayKind::BatRay => (1.0, 1.5),
            BayKind::MoonJelly => (0.16, 0.34),
        }
    }

    /// How deep the sea is where one lives, in metres: from and to.
    pub fn depth_m(self) -> (f64, f64) {
        match self {
            BayKind::Silverside => (3.5, 30.0),
            BayKind::Garibaldi | BayKind::KelpBass => (5.0, 20.0),
            BayKind::LeopardShark => (1.8, 9.0),
            BayKind::BatRay => (2.5, 18.0),
            BayKind::MoonJelly => (4.0, 60.0),
        }
    }

    /// Whether it lives only where kelp grows.
    pub fn is_of_the_kelp(self) -> bool {
        matches!(self, BayKind::Garibaldi | BayKind::KelpBass)
    }

    /// The share of the places for it that have some on a day of the year, counted from the
    /// first of January. Leopard sharks gather in the shallows with the warm water, and
    /// jellies bloom from spring to autumn.
    pub fn about(self, day_of_year: f64) -> f64 {
        // 1 in the middle of August, 0 in the middle of February.
        let warm = 0.5 + 0.5 * ((day_of_year - 227.0) / 365.25 * TAU).cos();
        match self {
            BayKind::LeopardShark => 0.25 + 0.75 * warm,
            BayKind::BatRay => 0.4 + 0.6 * warm,
            BayKind::MoonJelly => 0.1 + 0.9 * warm,
            _ => 1.0,
        }
    }

    /// How many of them are at one place, for the seed of it.
    pub fn count(self, seed: u64) -> usize {
        let mut rng = SeededRng::new(seed).fork(0x636f);
        let mut from_to = |(from, to): (usize, usize)| from + rng.index(to - from + 1);
        match self {
            BayKind::Silverside => from_to(SCHOOL_FISH),
            BayKind::Garibaldi | BayKind::KelpBass => from_to((1, 2)),
            BayKind::LeopardShark => from_to((1, 3)),
            BayKind::BatRay => from_to((1, 2)),
            BayKind::MoonJelly => from_to((2, 6)),
        }
    }

    /// How high over the sea floor the middle of its place is, in metres, where the sea is
    /// `deep_m` deep.
    pub fn over_floor_m(self, seed: u64, deep_m: f64) -> f64 {
        let share = SeededRng::new(seed).fork(0x7570).next_f64();
        match self {
            BayKind::Silverside => 1.6 + share * (deep_m - 3.2).max(0.0),
            BayKind::Garibaldi => 0.7 + share * 1.2,
            BayKind::KelpBass => 1.0 + share * (deep_m * 0.6 - 1.0).max(0.0),
            BayKind::LeopardShark => 0.3 + share * 0.3,
            BayKind::BatRay => 0.6 + share * 0.8,
            BayKind::MoonJelly => 1.2 + share * (deep_m - 2.4).max(0.0),
        }
    }

    /// Where number `which` of those at the place with a seed is at `seconds` of the world's
    /// clock.
    pub fn afloat(self, seed: u64, which: usize, seconds: f64) -> Afloat {
        match self {
            BayKind::Silverside => in_school(seed, which, seconds),
            BayKind::Garibaldi => at_reef(seed, which, seconds, (REEF_M, 0.5), REEF_STAYS_S),
            BayKind::KelpBass => at_reef(seed, which, seconds, (BASS_M, 0.8), BASS_STAYS_S),
            BayKind::LeopardShark => over_sand(seed, which, seconds, SHARK),
            BayKind::BatRay => over_sand(seed, which, seconds, RAY),
            BayKind::MoonJelly => adrift(seed, which, seconds),
        }
    }
}

/// Where the middle of a school is, in metres east, up and north, `seconds` in.
fn school_at(seed: u64, seconds: f64) -> (f64, f64, f64) {
    let mut rng = SeededRng::new(seed).fork(1);
    let round_s = rng.range(SCHOOL_ROUND_S.0, SCHOOL_ROUND_S.1);
    let (wide, deep) = (
        rng.range(SCHOOL_ROAMS_M.0, SCHOOL_ROAMS_M.1),
        rng.range(SCHOOL_ROAMS_M.0, SCHOOL_ROAMS_M.1),
    );
    let (from, bends) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
    let way = if rng.next_f64() < 0.5 { -1.0 } else { 1.0 };
    let turn = from + way * seconds / round_s * TAU;
    // A round that is never quite the same, for it bends in and out.
    (
        turn.sin() * wide + (turn * 2.0 + bends).sin() * 2.5,
        (turn * 3.0 + bends).sin() * 0.35,
        turn.cos() * deep + (turn * 2.0 + bends).cos() * 2.5,
    )
}

fn in_school(seed: u64, which: usize, seconds: f64) -> Afloat {
    let mut own = SeededRng::new(seed).fork(2).fork(which as u64);
    // Even over a ball, so that a school is as thick in its middle as at its edge.
    let (out, round) = (own.next_f64().cbrt(), own.range(0.0, TAU));
    let level = own.range(-1.0, 1.0);
    let flat = (1.0 - level * level).sqrt();
    let (ahead_m, up_m, aside_m) = (
        out * flat * round.cos() * SCHOOL_M.0,
        out * level * SCHOOL_M.1,
        out * flat * round.sin() * SCHOOL_M.2,
    );
    // Each goes where those before it went, a little later the further back it is.
    let when = seconds + ahead_m * 0.9;
    let (at, next) = (school_at(seed, when), school_at(seed, when + 0.25));
    let heading_rad = (next.0 - at.0).atan2(next.2 - at.2);
    let (sin, cos) = heading_rad.sin_cos();
    let beats_hz = own.range(2.6, 3.8);
    let from = own.next_f64();
    let drifts = ((seconds * 0.21 + from) * TAU).sin() * 0.12;
    Afloat {
        at_m: (
            at.0 + cos * (aside_m + drifts),
            at.1 + up_m + drifts * 0.4,
            at.2 - sin * (aside_m + drifts),
        ),
        heading_rad: heading_rad + drifts * 0.6,
        beat: ((seconds * beats_hz + from) * TAU).sin(),
    }
}

/// One that swims from place to place about its reef, and hangs still at each.
fn at_reef(
    seed: u64,
    which: usize,
    seconds: f64,
    (roams_m, up_m): (f64, f64),
    stays: (f64, f64),
) -> Afloat {
    let own = SeededRng::new(seed).fork(3).fork(which as u64);
    let mut draw = own.fork(1);
    let (stays_s, from) = (draw.range(stays.0, stays.1), draw.next_f64());
    // More than one keep to different sides.
    let middle = which as f64 * roams_m * 1.6;
    let turn = seconds / stays_s + from;
    let (number, into) = (turn.floor(), turn.rem_euclid(1.0));
    let place = |number: f64| {
        let mut lot = own.fork(2).fork(number as i64 as u64);
        let (round, out) = (lot.range(0.0, TAU), lot.next_f64().sqrt() * roams_m);
        (
            middle + round.sin() * out,
            lot.range(-up_m, up_m),
            round.cos() * out,
        )
    };
    let (past, last, next) = (place(number - 2.0), place(number - 1.0), place(number));
    let faces = |a: (f64, f64, f64), b: (f64, f64, f64)| (b.0 - a.0).atan2(b.2 - a.2);
    // It turns first, and goes as it comes round.
    let gone = smoothstep(SWIMS_SHARE * 0.15, SWIMS_SHARE, into);
    let turned = smoothstep(0.0, SWIMS_SHARE * 0.4, into);
    let (was_rad, is_rad) = (faces(past, last), faces(last, next));
    let mix = |a: f64, b: f64| a + (b - a) * gone;
    let bobs_m = ((seconds * 0.3 + from) * TAU).sin() * 0.03;
    // It swims hard on its way and only stirs its fins when it is there.
    let is_going = into < SWIMS_SHARE;
    let (beats_hz, hard) = if is_going { (2.2, 1.0) } else { (0.7, 0.25) };
    Afloat {
        at_m: (
            mix(last.0, next.0),
            mix(last.1, next.1) + bobs_m,
            mix(last.2, next.2),
        ),
        heading_rad: was_rad + ow_math::wrap_angle(is_rad - was_rad) * turned,
        beat: ((seconds * beats_hz + from) * TAU).sin() * hard,
    }
}

/// How something goes its rounds over the sand: how fast, in metres per second, how far round, in
/// metres, and how many beats a second.
struct Rounds {
    m_s: f64,
    round_m: (f64, f64),
    beats_hz: f64,
}

fn over_sand(seed: u64, which: usize, seconds: f64, how: Rounds) -> Afloat {
    let mut own = SeededRng::new(seed).fork(4).fork(which as u64);
    let round_m = own.range(how.round_m.0, how.round_m.1);
    let from = own.range(0.0, TAU);
    let way = if own.next_f64() < 0.5 { -1.0 } else { 1.0 };
    let turn = from + way * seconds * how.m_s / round_m;
    let beat = seconds * how.beats_hz + own.next_f64();
    Afloat {
        at_m: (
            turn.sin() * round_m,
            (turn * 3.0).sin() * 0.12,
            turn.cos() * round_m,
        ),
        heading_rad: turn + way * PI / 2.0,
        beat: (beat * TAU).sin(),
    }
}

fn adrift(seed: u64, which: usize, seconds: f64) -> Afloat {
    let mut own = SeededRng::new(seed).fork(5).fork(which as u64);
    let place = (
        own.range(-3.0, 3.0),
        own.range(-0.8, 0.8),
        own.range(-3.0, 3.0),
    );
    let (east, up, north) = (own.next_f64(), own.next_f64(), own.next_f64());
    let wave = |from: f64, times: f64| ((seconds / DRIFTS_S * times + from) * TAU).sin();
    let pulse = seconds * PULSES_HZ * own.range(0.85, 1.15) + own.next_f64();
    Afloat {
        at_m: (
            place.0 + wave(east, 1.0) * DRIFTS_M.0,
            place.1 + wave(up, 1.7) * DRIFTS_M.1 + (pulse * TAU - 1.0).sin() * 0.02,
            place.2 + wave(north, 1.0) * DRIFTS_M.0,
        ),
        heading_rad: own.range(0.0, TAU) + seconds * 0.02,
        beat: (pulse * TAU).sin(),
    }
}

/// How far a fish of a school that is so many metres east, up and north of a diver goes out
/// of the diver's way, along that same line, in metres.
pub fn opens_m((east, up, north): (f64, f64, f64)) -> f64 {
    let away_m = (east * east + up * up + north * north).sqrt();
    // Those near go out to the edge of the room round the diver, and those there close up.
    let share = (away_m / (OPENS_M * 2.0)).min(1.0);
    (OPENS_M + share * OPENS_M - away_m).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apart((a, b, c): (f64, f64, f64), (d, e, f): (f64, f64, f64)) -> f64 {
        ((a - d).powi(2) + (b - e).powi(2) + (c - f).powi(2)).sqrt()
    }

    #[test]
    fn none_jumps_and_each_faces_the_way_it_goes() {
        for kind in BayKind::ALL {
            for seed in 0..12 {
                let (mut ahead, mut all) = (0, 0);
                for step in 0..900 {
                    let seconds = 500.0 + f64::from(step) * 0.05;
                    let (is, next) = (
                        kind.afloat(seed, 1, seconds),
                        kind.afloat(seed, 1, seconds + 0.05),
                    );
                    let went_m = apart(is.at_m, next.at_m);
                    assert!(went_m < 0.2, "{kind:?} went {went_m} m in a moment");
                    let (east, north) = (next.at_m.0 - is.at_m.0, next.at_m.2 - is.at_m.2);
                    let level_m = east.hypot(north);
                    if level_m > 0.012 {
                        let along = is.heading_rad.sin() * east + is.heading_rad.cos() * north;
                        ahead += u32::from(along > level_m * 0.8);
                        all += 1;
                    }
                }
                assert!(
                    kind == BayKind::MoonJelly || ahead * 10 >= all * 8,
                    "{kind:?} {seed}: {ahead} of {all} ahead"
                );
            }
        }
    }

    #[test]
    fn a_school_keeps_together_and_opens_round_a_diver() {
        let count = BayKind::Silverside.count(3);
        assert!((SCHOOL_FISH.0..=SCHOOL_FISH.1).contains(&count));
        let fish: Vec<_> = (0..count)
            .map(|which| BayKind::Silverside.afloat(3, which, 40.0).at_m)
            .collect();
        let middle = school_at(3, 40.0);
        for at in &fish {
            assert!(apart(*at, middle) < 6.0);
            let from = (at.0 - middle.0, at.1 - middle.1, at.2 - middle.2);
            let away_m = apart(*at, middle);
            assert!(away_m + opens_m(from) >= OPENS_M - 1e-9);
        }
        assert_eq!(opens_m((9.0, 0.0, 0.0)), 0.0);
        // Those further out stay further out.
        let out = |m: f64| m + opens_m((m, 0.0, 0.0));
        assert!(out(1.0) < out(2.0) && out(2.0) < out(5.0));
    }

    #[test]
    fn each_has_water_over_it() {
        for kind in BayKind::ALL {
            let (from, to) = kind.depth_m();
            for seed in 0..40 {
                for deep_m in [from, to] {
                    let over_m = kind.over_floor_m(seed, deep_m);
                    assert!(over_m > 0.2 && over_m < deep_m - 0.9, "{kind:?} {over_m}");
                }
            }
        }
    }

    #[test]
    fn sharks_and_jellies_come_with_the_warm_water() {
        for kind in [BayKind::LeopardShark, BayKind::MoonJelly] {
            assert!(kind.about(227.0) > 0.99 && kind.about(45.0) < 0.3);
        }
        assert_eq!(BayKind::Garibaldi.about(45.0), 1.0);
    }
}
