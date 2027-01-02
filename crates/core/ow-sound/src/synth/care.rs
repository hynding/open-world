//! What is heard where people and cars are made to look well: scissors, a dryer, clothes that
//! are tried on, and brushes and jets on paint.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::{PI, TAU};

pub(super) fn scissors() -> Tape {
    // Five quick cuts: the blades slide and meet, and hair gives with a small crunch.
    let slides = Tape::noise(0.08, 10_601)
        .sweeping(|t| 3_200.0 + 11_000.0 * t, 1.2)
        .shaped(|t| (PI * t / 0.08).sin());
    let meets = Tape::ring(
        0.1,
        &[
            (3_350.0, 0.016, 1.0),
            (5_240.0, 0.012, 0.8),
            (7_100.0, 0.007, 0.4),
        ],
    );
    let hair = Tape::noise(0.05, 10_602)
        .band(2_300.0, 0.8)
        .struck(0.004, 0.012);
    let mut out = Tape::blank(1.3);
    for (at_s, loud) in [
        (0.0, 0.9),
        (0.19, 0.8),
        (0.37, 1.0),
        (0.72, 0.7),
        (0.92, 0.9),
    ] {
        out = out
            .with_at(&slides, at_s, 0.5 * loud)
            .with_at(&hair, at_s + 0.06, 0.8 * loud)
            .with_at(&meets, at_s + 0.08, 0.55 * loud);
    }
    out
}

pub(super) fn hair_dryer() -> Tape {
    // It is switched on, runs up, is moved to and fro over a head, and runs down.
    let seconds = 5.0;
    let runs = |t: f32| (t / 0.5).min(1.0) * ((seconds - t) / 0.7).clamp(0.0, 1.0);
    let moves = |t: f32| 0.72 + 0.28 * (TAU * 0.7 * t).sin();
    let air = Tape::noise(seconds, 10_611)
        .sweeping(move |t| 900.0 + 1_300.0 * runs(t) * moves(t), 0.4)
        .shaped(move |t| runs(t) * moves(t));
    let motor = Tape::tone(
        seconds,
        move |t| 120.0 + 262.0 * runs(t).sqrt(),
        &[0.7, 1.0, 0.5, 0.3, 0.3, 0.15],
    )
    .shaped(runs);
    let click = Tape::noise(0.03, 10_612)
        .band(2_600.0, 0.8)
        .struck(0.0006, 0.004);
    air.with(&motor, 0.3)
        .with_at(&click, 0.0, 0.7)
        .with_at(&click, 4.3, 0.6)
}

pub(super) fn tries_on() -> Tape {
    // A hanger leaves its rail, cloth goes over a head, and is pulled straight.
    let hanger = Tape::ring(
        0.25,
        &[
            (2_050.0, 0.03, 1.0),
            (3_480.0, 0.022, 0.7),
            (5_200.0, 0.012, 0.4),
        ],
    );
    let cloth = |long_s: f32, hz: f32, seed: u64| {
        Tape::noise(long_s, seed)
            .band(hz, 0.5)
            .shaped(move |t| (PI * t / long_s).sin() * (0.6 + 0.4 * (TAU * 17.0 * t).sin().abs()))
    };
    Tape::blank(1.55)
        .with(&hanger, 0.4)
        .with_at(&hanger, 0.13, 0.22)
        .with_at(&cloth(0.55, 1_900.0, 10_621), 0.3, 1.0)
        .with_at(&cloth(0.22, 2_700.0, 10_622), 0.95, 0.8)
        .with_at(&cloth(0.2, 2_300.0, 10_623), 1.25, 0.9)
}

pub(super) fn washes() -> Tape {
    // Jets drum along a roof and brushes slap the doors. It is said anew each time, so that one
    // has to run into the next: it comes up and goes down under the one that follows.
    let seconds = 1.3;
    let jets = Tape::noise(seconds, 10_631)
        .band(2_400.0, 0.35)
        .shaped(move |t| 0.7 + 0.3 * wander(t, seconds, 5.0, 10_632));
    let drums = Tape::noise(seconds, 10_633)
        .band(420.0, 0.6)
        .shaped(move |t| 0.5 + 0.5 * wander(t, seconds, 17.0, 10_634));
    let slap = Tape::noise(0.09, 10_635)
        .band(900.0, 0.5)
        .struck(0.008, 0.022);
    let mut out = jets.with(&drums, 0.9);
    for one in 0..9 {
        out = out.with_at(&slap, 0.14 * one as f32, 0.8);
    }
    for (at, size) in scattered(1.1, 22.0, 10_636) {
        let hz = 700.0 + 1_300.0 * size;
        let drop = Tape::tone(0.04, move |t| hz * (1.0 + 8.0 * t), &[1.0]).struck(0.001, 0.008);
        out = out.with_at(&drop, at, 0.3);
    }
    out.shaped(move |t| (t / 0.3).min(1.0).sqrt() * ((seconds - t) / 0.3).clamp(0.0, 1.0).sqrt())
}
