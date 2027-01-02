//! What is heard of the sewers: what runs along them, who lives in them, and a main that is
//! blocked, where it is cleared and where it runs over.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::TAU;

/// One bubble that comes up through something thick and bursts.
fn blub(hz: f32, long_s: f32) -> Tape {
    Tape::tone(
        long_s,
        move |t| hz * (0.8 + 0.9 * t / long_s),
        &[1.0, 0.4, 0.15],
    )
    .struck(long_s * 0.25, long_s * 0.3)
}

pub(super) fn sewer_flow() -> Tape {
    // Slower and deeper than a creek: it slides along its channel, laps at the edge, and drops
    // from the ends of small pipes.
    let seconds = 6.0;
    let slides = Tape::noise(seconds + 0.5, 10_201)
        .band(430.0, 0.5)
        .seamless(0.5)
        .shaped(move |t| 0.6 + 0.35 * wander(t, seconds, 8.0, 10_202));
    let mut out = slides;
    for (at, size) in scattered(seconds, 7.0, 10_203) {
        out = out.round(
            &blub(210.0 + 330.0 * size, 0.1 + 0.08 * size),
            at,
            0.28 + 0.2 * size,
        );
    }
    for (at, size) in scattered(seconds, 1.6, 10_204) {
        let hz = 820.0 + 500.0 * size;
        let drop = Tape::tone(0.12, move |t| hz * (1.0 + 2.2 * t), &[1.0, 0.2]).struck(0.002, 0.03);
        out = out.round(&drop, at, 0.5);
        out = out.round(&drop, at + 0.19, 0.16);
    }
    out
}

pub(super) fn rat_squeaks() -> Tape {
    // Three thin squeaks, each bent, and claws on wet brick.
    let squeak = |from: f32, to: f32, long_s: f32| {
        Tape::tone(
            long_s,
            move |t| from + (to - from) * (std::f32::consts::PI * t / long_s).sin(),
            &[1.0, 0.35, 0.12],
        )
        .shaped(move |t| (t / 0.008).min(1.0) * ((long_s - t) / 0.02).clamp(0.0, 1.0))
    };
    let mut out = Tape::blank(0.75)
        .with_at(&squeak(3_300.0, 4_300.0, 0.07), 0.02, 0.8)
        .with_at(&squeak(3_600.0, 4_900.0, 0.1), 0.15, 1.0)
        .with_at(&squeak(3_500.0, 3_050.0, 0.08), 0.33, 0.6);
    let claw = Tape::noise(0.02, 10_211)
        .band(4_200.0, 1.0)
        .struck(0.0005, 0.003);
    for (at, size) in scattered(0.6, 24.0, 10_212) {
        out = out.with_at(&claw, 0.1 + at, 0.25 + 0.3 * size);
    }
    out
}

pub(super) fn clog_gives() -> Tape {
    // A bar goes into something thick, levers, and a lump of it comes away and flops down.
    let goes_in = Tape::noise(0.2, 10_221).band(620.0, 0.6).struck(0.01, 0.05);
    let sucks = Tape::noise(0.34, 10_222)
        .sweeping(|t| 340.0 + 2_300.0 * t, 1.6)
        .shaped(|t| (t / 0.34).powi(2));
    let flop = Tape::noise(0.45, 10_223)
        .band(390.0, 0.5)
        .struck(0.006, 0.09);
    let mut out = Tape::blank(1.25)
        .with(&goes_in, 0.9)
        .with_at(&sucks, 0.16, 1.1)
        .with_at(&flop, 0.62, 1.3);
    for (at, size) in scattered(0.4, 14.0, 10_224) {
        out = out.with_at(&blub(260.0 + 300.0 * size, 0.09), 0.66 + at, 0.35);
    }
    out
}

pub(super) fn main_runs() -> Tape {
    // What stood behind it goes at once: a belch of air, then a rush that runs away down the
    // pipe.
    let seconds = 4.2;
    let belch = Tape::tone(
        0.7,
        |t| 74.0 + 40.0 * t + 9.0 * (TAU * 11.0 * t).sin(),
        &[0.7, 1.0, 0.8, 0.6, 0.45, 0.3],
    )
    .shaped(|t| (t / 0.05).min(1.0) * ((0.7 - t) / 0.3).clamp(0.0, 1.0));
    let rush = Tape::noise(seconds, 10_231)
        .sweeping(|t| 950.0 - 130.0 * t, 0.4)
        .shaped(|t| (t / 0.35).min(1.0) * (-(t - 0.6).max(0.0) / 1.1).exp());
    let mut out = rush.with(&belch, 0.8);
    for (at, size) in scattered(2.6, 12.0, 10_232) {
        out = out.with_at(
            &blub(190.0 + 330.0 * size, 0.12),
            0.3 + at,
            0.4 * (1.0 - at / 3.0),
        );
    }
    out
}

pub(super) fn wells_up() -> Tape {
    // Through the holes of a cover: it gulps, spills over the rim, and the iron knocks as it
    // is lifted.
    let seconds = 5.0;
    let spills = Tape::noise(seconds + 0.4, 10_241)
        .band(1_050.0, 0.45)
        .seamless(0.4)
        .shaped(move |t| 0.4 + 0.5 * wander(t, seconds, 10.0, 10_242));
    let mut out = spills;
    for (at, size) in scattered(seconds, 9.0, 10_243) {
        out = out.round(
            &blub(170.0 + 380.0 * size, 0.13 + 0.07 * size),
            at,
            0.7 + 0.4 * size,
        );
    }
    let iron = Tape::ring(
        0.3,
        &[
            (310.0, 0.05, 1.0),
            (790.0, 0.035, 0.6),
            (1_640.0, 0.02, 0.3),
        ],
    );
    for (at, size) in scattered(seconds, 1.1, 10_244) {
        out = out.round(&iron, at, 0.5 + 0.4 * size);
    }
    out
}
