//! What is heard of the things nobody planned: people who march, an engine that quits, bees.

use crate::tape::{AH, EE, EH, OH, OO, Tape, scattered};
use ow_math::SeededRng;
use std::f32::consts::{PI, TAU};

/// How many people of a march are heard one by one.
const MARCHERS: u64 = 9;

pub(super) fn chant() -> Tape {
    // Four beats, called by many who are nearly together: short, short, long and falling.
    let beats = [
        (0.05, 0.3, (OO, AH), 1.12),
        (0.45, 0.3, (EH, EE), 1.12),
        (0.85, 0.3, (AH, EH), 1.0),
        (1.25, 0.62, (OH, AH), 0.9),
    ];
    let mut out = Tape::blank(2.3);
    let mut rng = SeededRng::new(1_901);
    for one in 0..MARCHERS {
        let hz = rng.range(120.0, 290.0) as f32;
        let late_s = rng.range(0.0, 0.07) as f32;
        let loud = rng.range(0.45, 1.0) as f32;
        for (beat, (at, long, mouth, pitch)) in beats.into_iter().enumerate() {
            let shout = Tape::voice(
                long,
                move |t| hz * pitch * (1.06 - 0.16 * t / long),
                mouth,
                0.45,
                1_910 + one * 8 + beat as u64,
            )
            .high(260.0)
            .shaped(move |t| (t / 0.035).min(1.0) * ((long - t) / 0.12).clamp(0.0, 1.0));
            out = out.with_at(&shout, at + late_s, loud);
        }
    }
    out
}

pub(super) fn sputter() -> Tape {
    // Cylinders that fire now and then, some of them back into the pipe, over the wheeze of
    // a propeller that the wind turns.
    let bang = Tape::ring(
        0.12,
        &[(150.0, 0.03, 1.0), (410.0, 0.02, 1.0), (980.0, 0.01, 0.9)],
    )
    .with(
        &Tape::noise(0.12, 1_951)
            .band(900.0, 0.6)
            .struck(0.001, 0.02),
        1.0,
    );
    let mut out = Tape::noise(1.5, 1_952)
        .band(520.0, 0.6)
        .shaped(|t| 0.12 * (PI * t / 1.5).sin() * (0.5 + 0.5 * (TAU * 11.0 * t).sin()));
    for (at, size) in scattered(0.55, 24.0, 1_953) {
        out = out.with_at(&bang, 0.03 + at, 0.35 + 0.5 * size);
    }
    for (at, loud) in [(0.78, 0.9), (0.99, 0.5), (1.24, 1.0)] {
        out = out.with_at(&bang, at, loud);
    }
    out
}

pub(super) fn bees() -> Tape {
    // Every wing beats about 230 times a second, no two quite alike. Each turns a whole
    // number of times in the loop, so that it goes round without a seam.
    let seconds = 4.0_f32;
    let mut rng = SeededRng::new(1_961);
    let wings: Vec<(f32, f32, f32, f32)> = (0..22)
        .map(|_| {
            let turns = (rng.range(196.0, 268.0) as f32 * seconds).round();
            let sways = (rng.range(0.6, 3.0) as f32 * seconds).round() / seconds;
            let starts = rng.range(0.0, f64::from(TAU)) as f32;
            (turns / seconds, sways, starts, rng.range(0.3, 1.0) as f32)
        })
        .collect();
    let hum = Tape::of(seconds, move |t| {
        wings
            .iter()
            .map(|(hz, sways, starts, loud)| {
                let sway = (TAU * sways * t + starts).sin();
                let turn = TAU * hz * t + starts * 5.0 + sway * 3.0;
                let wing = turn.sin()
                    + 0.7 * (2.0 * turn).sin()
                    + 0.45 * (3.0 * turn).sin()
                    + 0.25 * (5.0 * turn).sin();
                wing * loud * (0.65 + 0.35 * sway)
            })
            .sum::<f32>()
    });
    let air = Tape::noise(seconds + 0.3, 1_962)
        .band(1_500.0, 0.8)
        .seamless(0.3);
    hum.with(&air, 0.5)
}
