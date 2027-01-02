//! What is heard of an evening out and of the morning after: glasses and laughter in a bar,
//! feet on a dance floor, people who fall out, and boxes carried into shops.

use crate::tape::{AH, EE, EH, Mouth, OH, OO, Tape, scattered, wander};
use ow_math::SeededRng;
use std::f32::consts::{PI, TAU};

/// How loud something is that fades in and out over so many seconds.
fn faded(t: f32, long_s: f32, (in_s, out_s): (f32, f32)) -> f32 {
    (t / in_s).min(1.0) * ((long_s - t) / out_s).clamp(0.0, 1.0)
}

pub(super) fn bar_glasses() -> Tape {
    // Glasses put down on wood, two that touch, ice that falls into one, bottles among each
    // other in a crate: nobody hurries.
    let seconds = 9.0;
    let clink = |hz: f32| {
        Tape::ring(
            0.4,
            &[
                (hz, 0.075, 1.0),
                (hz * 1.57, 0.05, 0.6),
                (hz * 2.71, 0.028, 0.35),
            ],
        )
    };
    let put_down =
        Tape::ring(0.2, &[(330.0, 0.022, 1.0), (760.0, 0.016, 0.7)]).with(&clink(1_750.0), 0.3);
    let bottle = Tape::ring(0.3, &[(1_120.0, 0.05, 1.0), (2_380.0, 0.035, 0.6)]);
    let ice = Tape::ring(0.05, &[(3_300.0, 0.008, 1.0), (5_100.0, 0.005, 0.5)]);
    let mut out = Tape::noise(seconds + 0.4, 9_001)
        .band(700.0, 0.5)
        .seamless(0.4)
        .shaped(|_| 0.02);
    for (at, size) in scattered(seconds, 1.6, 9_002) {
        out = out.round(&put_down, at, 0.35 + 0.65 * size);
    }
    for (at, size) in scattered(seconds, 0.7, 9_003) {
        let one = clink(1_900.0 + 1_100.0 * size);
        out = out
            .round(&one, at, 0.25 + 0.4 * size)
            .round(&clink(2_240.0), at + 0.004, 0.25);
    }
    for (at, size) in scattered(seconds, 0.3, 9_004) {
        for (fall, many) in scattered(0.35, 24.0, 9_005 + (size * 1e4) as u64) {
            out = out.round(&ice, at + fall, 0.12 + 0.3 * many);
        }
    }
    for (at, size) in scattered(seconds, 0.35, 9_006) {
        out =
            out.round(&bottle, at, 0.3 + 0.4 * size)
                .round(&bottle, at + 0.09 + 0.05 * size, 0.25);
    }
    out
}

pub(super) fn dance_feet() -> Tape {
    // A dozen people on a floor of boards: most come down near the beat, each a little off it,
    // and a shuffle in between.
    let (seconds, beats) = (4.0, 8);
    let heel = Tape::noise(0.16, 9_011)
        .band(330.0, 0.5)
        .struck(0.003, 0.02)
        .with(
            &Tape::ring(0.16, &[(168.0, 0.03, 1.0), (395.0, 0.02, 0.8)]),
            0.9,
        );
    let sole = Tape::noise(0.2, 9_012)
        .band(1_700.0, 0.6)
        .shaped(|t| (PI * (t / 0.2).min(1.0)).sin());
    let mut rng = SeededRng::new(9_013);
    let mut out = Tape::blank(seconds);
    for beat in 0..beats {
        let at = seconds * beat as f32 / beats as f32;
        for _ in 0..7 {
            let off_s = rng.range(0.0, 0.09) as f32;
            out = out.round(&heel, at + off_s, 0.35 + 0.4 * rng.next_f64() as f32);
        }
        for _ in 0..3 {
            let off_s = rng.range(0.16, 0.34) as f32;
            out = out.round(&sole, at + off_s, 0.1 + 0.16 * rng.next_f64() as f32);
        }
    }
    out
}

/// Somebody who laughs: so many bursts of breath, each a little lower.
fn laugher((hz, each_s): (f32, f32), bursts: u32, mouth: Mouth, seed: u64) -> Tape {
    let long_s = each_s * 0.72;
    let mut out = Tape::blank(each_s * bursts as f32 + 0.1);
    for burst in 0..bursts {
        let along = burst as f32 / bursts as f32;
        let from_hz = hz * (1.12 - 0.3 * along);
        let one = Tape::voice(
            long_s,
            move |t| from_hz * (1.06 - 0.22 * t / long_s),
            (mouth, AH),
            0.45,
            seed + u64::from(burst),
        )
        .shaped(move |t| faded(t, long_s, (0.018, 0.06)));
        out = out.with_at(&one, burst as f32 * each_s, 1.0 - 0.5 * along);
    }
    out
}

pub(super) fn laughs() -> Tape {
    // Somebody has come to the end of a story: one laughs at once, and two join in.
    Tape::blank(1.9)
        .with(&laugher((232.0, 0.17), 9, AH, 9_021), 0.9)
        .with_at(&laugher((345.0, 0.155), 8, EH, 9_041), 0.16, 0.8)
        .with_at(&laugher((158.0, 0.19), 7, OH, 9_061), 0.34, 0.7)
        .shaped(|t| faded(t, 1.9, (0.01, 0.35)))
}

pub(super) fn argues() -> Tape {
    // Words that come fast and hard, higher with each, and the last of them thrown at the other.
    let said = [
        (0.15_f32, EH, AH),
        (0.13, AH, EE),
        (0.19, OH, AH),
        (0.12, EE, EH),
        (0.14, AH, OH),
        (0.34, AH, AH),
    ];
    let seconds = 1.45;
    let mut out = Tape::blank(seconds);
    let mut at = 0.02;
    for (number, (long_s, from, to)) in said.into_iter().enumerate() {
        let hz = 176.0 + 15.0 * number as f32;
        let word = Tape::voice(
            long_s,
            move |t| hz * (1.2 - 0.34 * t / long_s),
            (from, to),
            0.3,
            9_081 + number as u64,
        )
        .shaped(move |t| faded(t, long_s, (0.014, 0.045)));
        // What begins with a hard sound begins with a puff.
        let puff = Tape::noise(0.03, 9_091 + number as u64)
            .band(2_600.0, 0.6)
            .struck(0.002, 0.008);
        out = out
            .with_at(&puff, at - 0.014, 0.35)
            .with_at(&word, at, 0.75 + 0.07 * number as f32);
        at += long_s + 0.035 + if number == 2 { 0.09 } else { 0.0 };
    }
    out.driven(1.3)
}

pub(super) fn gasp() -> Tape {
    // Several people draw in their breath, and one of them says "oh".
    let breath = |hz: f32, seed: u64| {
        Tape::noise(0.42, seed)
            .sweeping(move |t| hz * (0.75 + 0.9 * t), 1.1)
            .shaped(|t| (t / 0.2).min(1.0).powi(2) * ((0.42 - t) / 0.07).clamp(0.0, 1.0))
    };
    let oh = Tape::voice(0.42, |t| 300.0 - 130.0 * t, (OH, OO), 0.4, 9_104)
        .shaped(|t| faded(t, 0.42, (0.03, 0.2)));
    Tape::blank(0.95)
        .with(&breath(1_350.0, 9_101), 0.8)
        .with_at(&breath(1_750.0, 9_102), 0.05, 0.7)
        .with_at(&breath(1_100.0, 9_103), 0.09, 0.7)
        .with_at(&oh, 0.44, 0.45)
}

pub(super) fn box_up() -> Tape {
    // A carton slides off the one below it and is heaved up; what is in it shifts.
    let slide = Tape::noise(0.34, 9_111)
        .sweeping(|t| 820.0 + 900.0 * t, 0.9)
        .shaped(|t| faded(t, 0.34, (0.06, 0.05)) * (0.7 + 0.3 * (TAU * 27.0 * t).sin()));
    let hands = Tape::noise(0.12, 9_112)
        .band(340.0, 0.6)
        .struck(0.002, 0.022)
        .with(&Tape::ring(0.12, &[(172.0, 0.03, 1.0)]), 0.8);
    let tin = Tape::ring(0.1, &[(940.0, 0.014, 1.0), (1_870.0, 0.01, 0.5)]);
    Tape::blank(0.85)
        .with(&hands, 0.7)
        .with_at(&slide, 0.06, 0.9)
        .with_at(&hands, 0.4, 0.8)
        .with_at(&tin, 0.45, 0.3)
        .with_at(&tin, 0.53, 0.2)
        .with_at(&tin, 0.58, 0.12)
}

pub(super) fn truck_cooler() -> Tape {
    // The machine on the front of a truck's box that keeps milk cold: a small diesel that runs
    // at one speed, its fan, and a plate that buzzes along.
    let seconds = 4.0;
    let engine = Tape::tone(
        seconds,
        |_| 62.5,
        &[
            0.5, 1.0, 0.5, 0.8, 0.45, 0.6, 0.3, 0.42, 0.22, 0.28, 0.16, 0.2,
        ],
    )
    .driven(1.2);
    let fan = Tape::noise(seconds + 0.4, 9_121)
        .band(540.0, 0.5)
        .seamless(0.4);
    let plate = Tape::tone(seconds, |_| 750.0, &[1.0, 0.6, 0.3])
        .shaped(move |t| wander(t, seconds, 3.0, 9_122) * (0.5 + 0.5 * (TAU * 62.5 * t).sin()));
    engine.with(&fan, 0.9).with(&plate, 0.1)
}
