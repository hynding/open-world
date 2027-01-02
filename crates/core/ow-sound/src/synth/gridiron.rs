//! What is heard of football and of two who throw a ball to each other.

use super::lawns::word;
use crate::tape::{AH, EE, EH, OH, Tape};
use std::f32::consts::{PI, TAU};

pub(super) fn snap_count() -> Tape {
    // "Down! Set! Hut, hut!", barked from deep down.
    let said = [
        (0.0_f32, 0.3_f32, 168.0_f32, (AH, OH)),
        (0.55, 0.22, 182.0, (EH, EH)),
        (1.05, 0.14, 214.0, (AH, AH)),
        (1.32, 0.2, 236.0, (AH, AH)),
    ];
    let mut out = Tape::blank(1.65);
    for (number, (at_s, long_s, hz, mouths)) in said.into_iter().enumerate() {
        let seed = 12_101 + number as u64;
        let one = Tape::voice(
            long_s,
            move |t| hz * (1.15 - 0.3 * t / long_s),
            mouths,
            0.35,
            seed,
        )
        .shaped(move |t| (t / 0.012).min(1.0) * ((long_s - t) / 0.06).clamp(0.0, 1.0));
        let puff = Tape::noise(0.04, seed + 10)
            .band(1_900.0, 0.6)
            .struck(0.003, 0.012);
        out = out
            .with_at(&puff, at_s, 0.4)
            .with_at(&one, at_s + 0.015, 1.0);
    }
    out.driven(1.7)
}

pub(super) fn pass_thrown() -> Tape {
    // Fingers leave leather with a flick, and the laces of a ball that spins flutter as it goes.
    let flick = Tape::noise(0.06, 12_121)
        .band(1_700.0, 0.7)
        .struck(0.001, 0.009);
    let goes = Tape::noise(0.5, 12_122)
        .sweeping(|t| 1_250.0 - 900.0 * t, 1.6)
        .shaped(|t| {
            let spins = 0.6 + 0.4 * (TAU * 21.0 * t).sin();
            (t / 0.05).min(1.0) * (-t / 0.14).exp() * spins
        });
    Tape::blank(0.55)
        .with(&flick, 1.0)
        .with_at(&goes, 0.03, 1.2)
}

pub(super) fn hands_catch() -> Tape {
    // Two palms on pebbled leather, and the ball pulled in against a shirt.
    let palm = Tape::ring(0.16, &[(265.0, 0.014, 1.0), (590.0, 0.01, 0.6)]).with(
        &Tape::noise(0.16, 12_131)
            .band(1_250.0, 0.55)
            .struck(0.0008, 0.011),
        6.0,
    );
    let tucks = Tape::noise(0.25, 12_132)
        .low(900.0)
        .shaped(|t| (PI * t / 0.25).sin());
    Tape::blank(0.42)
        .with(&palm, 1.0)
        .with_at(&palm, 0.018, 0.7)
        .with_at(&tucks, 0.13, 1.0)
}

pub(super) fn two_hands_touch() -> Tape {
    // Both hands slap a back that runs away, and the shoes of both tear at the grass.
    let slap = Tape::noise(0.15, 12_141)
        .band(820.0, 0.5)
        .struck(0.001, 0.016)
        .with(&Tape::ring(0.15, &[(148.0, 0.02, 1.0)]), 0.25);
    let grass = Tape::noise(0.5, 12_142)
        .band(2_300.0, 0.5)
        .shaped(|t| (t / 0.06).min(1.0) * (-t / 0.13).exp());
    Tape::blank(0.6)
        .with(&slap, 1.0)
        .with_at(&slap, 0.035, 0.8)
        .with_at(&grass, 0.08, 0.28)
}

pub(super) fn nice_one() -> Tape {
    // "Oh, nice one!", called across a lawn.
    let said = [
        (0.0_f32, 0.24_f32, 232.0_f32, 0.3_f32, (OH, OH)),
        (0.32, 0.34, 268.0, 0.22, (AH, EE)),
        (0.69, 0.36, 236.0, 0.1, (OH, AH)),
    ];
    let mut out = Tape::blank(1.15);
    for (number, (at_s, long_s, hz, up, mouths)) in said.into_iter().enumerate() {
        let one = word(hz, up, long_s, mouths, 0.3, 12_151 + number as u64);
        out = out.with_at(&one, 0.02 + at_s, 1.0);
    }
    out.driven(1.2)
}
