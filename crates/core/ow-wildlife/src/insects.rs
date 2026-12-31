//! Insects on the wing, lizards in the sun, hummingbirds and bats: when they are about, and
//! how they go.
//!
//! None of them matters to anyone else in the world, so nothing here needs a server:
//! where each is follows from its number and the clock.

use ow_math::{SeededRng, smoothstep};
use std::f64::consts::{PI, TAU};

/// Small animals that are drawn and nothing more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Small {
    /// A painted lady or another common butterfly.
    Butterfly,
    /// A monarch, which comes to the groves by the coast for the winter.
    Monarch,
    /// A dragonfly, along creeks.
    Dragonfly,
    /// A moth round a lamp.
    Moth,
    /// A honey bee, on plants in flower.
    Bee,
    /// A fence lizard, which lies in the sun.
    Lizard,
    /// An Anna's hummingbird, which stays all year and hangs before one flower after another.
    Hummingbird,
    /// A Mexican free-tailed bat, which hunts the moths over the street lamps from dusk on.
    Bat,
    /// A red-legged frog, on the banks of creeks and ponds.
    Frog,
}

/// What the day is like, as far as they care.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outdoors {
    /// The temperature of the air, in degrees Celsius.
    pub air_c: f64,
    /// The speed of the wind, in metres per second.
    pub wind_m_s: f64,
    /// The rain, in millimetres an hour.
    pub rain_mm_h: f64,
    /// How high the sun is, in radians.
    pub sun_rad: f64,
    /// The day of the year, from 0 on 1 January.
    pub day_of_year: f64,
}

/// The days of the year the monarchs come to the coast and leave it.
const MONARCHS_COME: f64 = 280.0;
const MONARCHS_LEAVE: f64 = 65.0;
/// The most rain any of them is out in, in millimetres an hour.
const RAIN_MOST_MM_H: f64 = 0.1;
/// How many wing beats a second each kind is drawn with. Those of a dragonfly are
/// too fast to see.
const BUTTERFLY_BEATS_HZ: f64 = 8.0;
const MONARCH_BEATS_HZ: f64 = 5.0;
const MOTH_BEATS_HZ: f64 = 17.0;
const DRAGONFLY_BEATS_HZ: f64 = 31.0;
const BEE_BEATS_HZ: f64 = 43.0;
/// How far from its middle place each flies, and how high over it, in metres.
const BUTTERFLY_ROAMS_M: (f64, f64) = (2.6, 0.9);
const DRAGONFLY_ROAMS_M: (f64, f64) = (4.0, 0.7);
const MOTH_ROAMS_M: (f64, f64) = (0.55, 0.3);
const BEE_ROAMS_M: (f64, f64) = (0.6, 0.25);
/// How long a butterfly's round of flying and sitting takes, in seconds, and the
/// share of it that it sits.
const ROUND_S: f64 = 23.0;
const SITS_SHARE: f64 = 0.3;
/// The same for a bee, which goes from flower to flower.
const BEE_ROUND_S: f64 = 7.0;
const BEE_SITS_SHARE: f64 = 0.55;
/// How far a hummingbird goes from its flowers, across and up, in metres, how long it hangs
/// before one, in seconds, and the share of that it takes to dart to the next.
const HUMMINGBIRD_ROAMS_M: (f64, f64) = (0.8, 0.5);
const HANGS_S: f64 = 2.6;
const DARTS_SHARE: f64 = 0.17;
const HUMMINGBIRD_BEATS_HZ: f64 = 47.0;
/// How far a bat goes from over its lamp, in metres, and how fast its wings beat.
const BAT_ROAMS_M: (f64, f64) = (9.0, 4.0);
const BAT_BEATS_HZ: f64 = 9.0;
/// How long it takes to come down to where it sits, as a share of the round.
const SETTLES_SHARE: f64 = 0.06;

/// 0 below a span of values, 1 above it and a straight line between.
fn ramp(value: f64, from: f64, to: f64) -> f64 {
    ((value - from) / (to - from)).clamp(0.0, 1.0)
}

impl Small {
    /// The share of them that are about, 0 to 1.
    pub fn about(self, day: &Outdoors) -> f64 {
        if self == Small::Frog {
            // Rain is nothing to it. Most come out in the dark, and few on a hot day.
            let night = 1.0 - ramp(day.sun_rad, -0.1, 0.05);
            let shade = 0.4 * (1.0 - ramp(day.air_c, 26.0, 33.0));
            return ramp(day.air_c, 5.0, 9.0) * night.max(shade);
        }
        if day.rain_mm_h > RAIN_MOST_MM_H {
            return 0.0;
        }
        let calm = 1.0 - ramp(day.wind_m_s, 6.0, 11.0);
        let sunny = ramp(day.sun_rad, 0.08, 0.3);
        match self {
            Small::Butterfly => calm * sunny * ramp(day.air_c, 14.0, 20.0),
            Small::Monarch => {
                let is_winter =
                    day.day_of_year >= MONARCHS_COME || day.day_of_year < MONARCHS_LEAVE;
                f64::from(u8::from(is_winter)) * calm * sunny * ramp(day.air_c, 12.0, 16.0)
            }
            Small::Dragonfly => calm * sunny * ramp(day.air_c, 17.0, 23.0),
            // Bees stay in when it is cool or blows, and give up in great heat.
            Small::Bee => {
                calm * sunny * ramp(day.air_c, 12.0, 17.0) * (1.0 - ramp(day.air_c, 37.0, 41.0))
            }
            Small::Moth => {
                calm * (1.0 - ramp(day.sun_rad, -0.12, -0.04)) * ramp(day.air_c, 7.0, 14.0)
            }
            // It has to feed all day, and sits out a gale and the night.
            Small::Hummingbird => {
                (1.0 - ramp(day.wind_m_s, 9.0, 14.0)) * ramp(day.sun_rad, -0.03, 0.06)
            }
            // Most hunt at dusk, and some all night.
            Small::Bat => {
                let dusk = 1.0 - 0.6 * ramp(-day.sun_rad, 0.2, 0.45);
                calm * dusk * (1.0 - ramp(day.sun_rad, -0.1, 0.0)) * ramp(day.air_c, 8.0, 13.0)
            }
            // Too cold and it cannot move; too hot and it hides in the shade.
            Small::Lizard => {
                sunny * ramp(day.air_c, 15.0, 21.0) * (1.0 - ramp(day.air_c, 35.0, 39.0))
            }
            Small::Frog => 0.0,
        }
    }

    /// How far it is from wing tip to wing tip, or how long a lizard or a frog is, in
    /// metres.
    pub fn span_m(self) -> f64 {
        match self {
            Small::Butterfly => 0.062,
            Small::Monarch => 0.1,
            Small::Dragonfly => 0.085,
            Small::Moth => 0.036,
            Small::Bee => 0.024,
            Small::Lizard => 0.17,
            Small::Hummingbird => 0.12,
            Small::Bat => 0.3,
            Small::Frog => 0.1,
        }
    }
}

/// Where something small is on its way about.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    /// Metres east, up and north of its middle place.
    pub at_m: (f64, f64, f64),
    /// The compass direction it faces, in radians.
    pub heading_rad: f64,
    /// How far its wings are up from level, in radians.
    pub wings_rad: f64,
}

/// A sum of slow waves of its own, -1 to 1, `seconds` in, with `rate` turns a second.
fn wander(rng: &mut SeededRng, seconds: f64, rate: f64) -> f64 {
    let mut wave = |times: f64| {
        let (own, from) = (rng.range(0.8, 1.2), rng.next_f64());
        ((seconds * rate * times * own + from) * TAU).sin()
    };
    wave(1.0) * 0.55 + wave(2.3) * 0.3 + wave(5.1) * 0.15
}

/// Where one of a kind, told from others by `seed`, is at `seconds` of the world's
/// clock.
pub fn flight(kind: Small, seed: u64, seconds: f64) -> Flight {
    let (roams_m, beats_hz, rate) = match kind {
        Small::Butterfly => (BUTTERFLY_ROAMS_M, BUTTERFLY_BEATS_HZ, 0.07),
        Small::Monarch => (BUTTERFLY_ROAMS_M, MONARCH_BEATS_HZ, 0.055),
        Small::Dragonfly => (DRAGONFLY_ROAMS_M, DRAGONFLY_BEATS_HZ, 0.12),
        Small::Moth => (MOTH_ROAMS_M, MOTH_BEATS_HZ, 0.45),
        Small::Bee => (BEE_ROAMS_M, BEE_BEATS_HZ, 0.3),
        Small::Bat => (BAT_ROAMS_M, BAT_BEATS_HZ, 0.075),
        Small::Hummingbird => return Flight::before_flowers(seed, seconds),
        Small::Lizard | Small::Frog => return Flight::at_rest(seed),
    };
    let place = |seconds: f64| {
        let mut rng = SeededRng::new(seed);
        let east = wander(&mut rng, seconds, rate) * roams_m.0;
        let north = wander(&mut rng, seconds, rate) * roams_m.0;
        let up = (wander(&mut rng, seconds, rate * 1.4) + 1.0) * 0.5 * roams_m.1;
        (east, up, north)
    };
    let mut rng = SeededRng::new(seed).fork(1);
    let from = rng.next_f64();
    let beat = ((seconds * beats_hz * rng.range(0.9, 1.1) + from) * TAU).sin();
    let mut wings_rad = 0.25 + beat * 0.95;
    // A butterfly comes down now and then and sits with its wings going slowly.
    let rests = match kind {
        Small::Butterfly | Small::Monarch => Some((ROUND_S, SITS_SHARE)),
        Small::Bee => Some((BEE_ROUND_S, BEE_SITS_SHARE)),
        _ => None,
    };
    let sits = rests.map_or(0.0, |(round_s, share)| {
        let round = (seconds / round_s + from).rem_euclid(1.0);
        ramp(round, 0.0, SETTLES_SHARE) * (1.0 - ramp(round, share - SETTLES_SHARE, share))
    });
    if sits >= 1.0 {
        wings_rad = if kind == Small::Bee {
            // Folded over its back.
            0.35
        } else {
            0.75 + (seconds * 0.4 * TAU + from * TAU).sin() * 0.6
        };
    }
    let (east, up, north) = place(seconds);
    let (ahead_east, _, ahead_north) = place(seconds + 0.15);
    // Each wing beat of something so light throws it up and down.
    let bobs_m = -beat * 0.12 * kind.span_m();
    let flies = 1.0 - sits;
    Flight {
        at_m: (east * flies, up * flies + bobs_m * flies, north * flies),
        heading_rad: (ahead_east - east).atan2(ahead_north - north),
        wings_rad,
    }
}

impl Flight {
    /// One that hangs before a flower and darts to the next, always facing the plant.
    fn before_flowers(seed: u64, seconds: f64) -> Self {
        let rng = SeededRng::new(seed);
        let turn = seconds / HANGS_S + rng.fork(1).next_f64();
        let (number, into) = (turn.floor(), turn.rem_euclid(1.0));
        let flower = |number: f64| {
            let mut lot = rng.fork(2).fork(number as i64 as u64);
            let (round, out) = (lot.range(0.0, TAU), lot.range(0.55, 1.0));
            let (across_m, up_m) = HUMMINGBIRD_ROAMS_M;
            (
                round.sin() * out * across_m,
                lot.next_f64() * up_m,
                round.cos() * out * across_m,
            )
        };
        let (last, next) = (flower(number - 1.0), flower(number));
        let gone = smoothstep(0.0, DARTS_SHARE, into);
        let mix = |a: f64, b: f64| a + (b - a) * gone;
        // It is never quite still.
        let mut own = rng.fork(3);
        let mut sways_m = || wander(&mut own, seconds, 0.7) * 0.02;
        let (east, up, north) = (
            mix(last.0, next.0) + sways_m(),
            mix(last.1, next.1) + sways_m(),
            mix(last.2, next.2) + sways_m(),
        );
        Self {
            at_m: (east, up, north),
            heading_rad: (-east).atan2(-north),
            wings_rad: (seconds * HUMMINGBIRD_BEATS_HZ * TAU).sin() * 0.8,
        }
    }

    /// One that stays where it is, facing its own way.
    fn at_rest(seed: u64) -> Self {
        Self {
            at_m: (0.0, 0.0, 0.0),
            heading_rad: SeededRng::new(seed).range(-PI, PI),
            wings_rad: 0.0,
        }
    }
}

/// How near someone comes before a lizard runs, in metres, how fast it runs, in
/// metres per second, how far it goes before it is under something, in metres, and
/// how long it stays there, in seconds.
pub const LIZARD_SHY_M: f64 = 2.6;
const LIZARD_RUNS_M_S: f64 = 3.2;
const LIZARD_RUNS_FOR_M: f64 = 1.5;
const LIZARD_HIDES_S: f64 = 25.0;
/// How long the push-ups a lizard shows itself with take, how often it does them, in
/// seconds, and how many a second.
const PUSHES_FOR_S: f64 = 2.0;
const PUSHES_EVERY_S: f64 = 13.0;
const PUSHES_HZ: f64 = 2.5;

/// How far a lizard is from where it lay, in metres, `seconds` after it was
/// frightened, or nothing while it is out of sight.
pub fn lizard_ran_m(seconds: f64) -> Option<f64> {
    let ran_m = seconds.max(0.0) * LIZARD_RUNS_M_S;
    (ran_m < LIZARD_RUNS_FOR_M).then_some(ran_m)
}

/// Whether a lizard that was frightened so long ago, in seconds, dares come out.
pub fn lizard_is_back(seconds: f64) -> bool {
    seconds > LIZARD_HIDES_S
}

/// How far up a lizard has pushed itself, 0 to 1, at `seconds` of the world's clock.
pub fn lizard_push(seed: u64, seconds: f64) -> f64 {
    let from = SeededRng::new(seed).fork(2).next_f64();
    let into_s = (seconds + from * PUSHES_EVERY_S).rem_euclid(PUSHES_EVERY_S);
    if into_s > PUSHES_FOR_S {
        return 0.0;
    }
    (into_s * PUSHES_HZ * PI).sin().abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    const WARM: Outdoors = Outdoors {
        air_c: 24.0,
        wind_m_s: 2.0,
        rain_mm_h: 0.0,
        sun_rad: 0.8,
        day_of_year: 150.0,
    };

    #[test]
    fn each_is_about_in_its_own_weather() {
        assert_eq!(Small::Butterfly.about(&WARM), 1.0);
        assert_eq!(Small::Lizard.about(&WARM), 1.0);
        assert_eq!(Small::Bee.about(&WARM), 1.0);
        assert_eq!(Small::Moth.about(&WARM), 0.0);
        assert_eq!(Small::Monarch.about(&WARM), 0.0);
        let winter = Outdoors {
            day_of_year: 340.0,
            air_c: 17.0,
            ..WARM
        };
        assert_eq!(Small::Monarch.about(&winter), 1.0);
        assert!(Small::Lizard.about(&winter) < 0.5);
        let night = Outdoors {
            sun_rad: -0.5,
            ..WARM
        };
        assert_eq!(Small::Moth.about(&night), 1.0);
        assert_eq!(Small::Butterfly.about(&night), 0.0);
        assert_eq!(Small::Bee.about(&night), 0.0);
        assert_eq!(Small::Hummingbird.about(&night), 0.0);
        assert!(Small::Hummingbird.about(&winter) > 0.9);
        let dusk = Outdoors {
            sun_rad: -0.12,
            ..WARM
        };
        assert_eq!(Small::Bat.about(&WARM), 0.0);
        assert!(Small::Bat.about(&dusk) > Small::Bat.about(&night));
        assert!(Small::Bat.about(&night) > 0.2);
        let storm = Outdoors {
            rain_mm_h: 4.0,
            ..night
        };
        assert_eq!(Small::Moth.about(&storm), 0.0);
    }

    #[test]
    fn they_fly_about_their_place_and_no_faster_than_they_can() {
        for (kind, most_m, most_m_s) in [
            (Small::Butterfly, 3.2, 6.0),
            (Small::Monarch, 3.2, 6.0),
            (Small::Dragonfly, 6.0, 9.0),
            (Small::Moth, 0.9, 5.0),
            (Small::Bee, 0.9, 7.0),
            (Small::Hummingbird, 0.95, 9.0),
            (Small::Bat, 12.0, 16.0),
        ] {
            let most_up_m = if kind == Small::Bat { 4.1 } else { 1.0 };
            for seed in 0..12 {
                let mut before: Option<(f64, f64, f64)> = None;
                for step in 0..600 {
                    let at = flight(kind, seed, 1_000.0 + f64::from(step) / 60.0).at_m;
                    assert!(at.0.hypot(at.2) < most_m, "{kind:?} at {at:?}");
                    assert!((-0.02..most_up_m).contains(&at.1), "{kind:?} at {at:?}");
                    if let Some(was) = before {
                        let went_m = (at.0 - was.0).hypot(at.2 - was.2).hypot(at.1 - was.1);
                        assert!(went_m * 60.0 < most_m_s, "{kind:?} {}", went_m * 60.0);
                    }
                    before = Some(at);
                }
            }
        }
    }

    #[test]
    fn a_hummingbird_hangs_before_a_flower_and_faces_it() {
        for seed in 0..12 {
            let mut hangs = 0;
            for step in 0..600 {
                let seconds = 200.0 + f64::from(step) / 30.0;
                let (is, next) = (
                    flight(Small::Hummingbird, seed, seconds),
                    flight(Small::Hummingbird, seed, seconds + 0.02),
                );
                let went_m = (next.at_m.0 - is.at_m.0).hypot(next.at_m.2 - is.at_m.2);
                hangs += u32::from(went_m / 0.02 < 0.5);
                let (east, _, north) = is.at_m;
                let ahead = is.heading_rad.sin() * -east + is.heading_rad.cos() * -north;
                assert!(ahead > 0.99 * east.hypot(north));
            }
            assert!(hangs > 400, "it hangs {hangs} of 600 times");
        }
    }

    #[test]
    fn a_frightened_lizard_runs_and_hides_for_a_while() {
        assert_eq!(lizard_ran_m(0.0), Some(0.0));
        assert!(lizard_ran_m(0.3).is_some_and(|ran_m| ran_m > 0.8));
        assert_eq!(lizard_ran_m(2.0), None);
        assert!(!lizard_is_back(10.0) && lizard_is_back(40.0));
        let most = (0..300)
            .map(|step| lizard_push(4, f64::from(step) / 20.0))
            .fold(0.0, f64::max);
        assert!(most > 0.9);
    }
}
