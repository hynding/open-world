//! What is heard of working machines beside their engines: tracks, the ring a crane turns on,
//! its horn, and a generator; and of what hangs things up or keeps cars apart: balloons and
//! the whistle of whoever directs the traffic.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::TAU;

pub(super) fn tracks() -> Tape {
    // Steel shoes laid down one after another, pins that squeak, and small stones under them:
    // at a metre a second.
    let seconds = 3.0;
    let shoes = 15;
    let shoe = Tape::ring(
        0.22,
        &[
            (236.0, 0.03, 1.0),
            (571.0, 0.028, 0.8),
            (1_290.0, 0.018, 0.5),
            (2_480.0, 0.009, 0.3),
        ],
    )
    .with(
        &Tape::noise(0.22, 9_401)
            .band(480.0, 0.5)
            .struck(0.002, 0.028),
        1.3,
    );
    let squeak = |from: f32, to: f32| {
        Tape::tone(
            0.17,
            move |t| from + (to - from) * t / 0.17 + 18.0 * (TAU * 43.0 * t).sin(),
            &[1.0, 0.5, 0.35, 0.2],
        )
        .shaped(|t| (t / 0.03).min(1.0) * ((0.17 - t) / 0.05).clamp(0.0, 1.0))
    };
    let stones = Tape::noise(seconds + 0.3, 9_402)
        .band(1_700.0, 0.4)
        .seamless(0.3)
        .shaped(move |t| 0.16 * (0.6 + 0.4 * wander(t, seconds, 8.0, 9_403)));
    let mut out = stones;
    for one in 0..shoes {
        let at = seconds * one as f32 / shoes as f32;
        let loud = 0.6 + 0.4 * ((one * 7) % 5) as f32 / 4.0;
        out = out.round(&shoe, at, loud);
        // The track on the other side is never in step.
        out = out.round(&shoe, at + 0.083, loud * 0.55);
        if one % 3 == 1 {
            let high = 1_050.0 + 120.0 * ((one * 3) % 4) as f32;
            out = out.round(&squeak(high, high * 1.16), at + 0.05, 0.36);
        }
    }
    out
}

pub(super) fn crane_turns() -> Tape {
    // A motor high up drives a small wheel round a ring of teeth as wide as a room, and the
    // whole arm hums with it.
    let seconds = 4.0;
    let motor = Tape::tone(
        seconds,
        |_| 196.0,
        &[0.5, 1.0, 0.4, 0.7, 0.25, 0.4, 0.15, 0.2],
    );
    let teeth = Tape::noise(seconds + 0.4, 9_411)
        .band(940.0, 1.0)
        .seamless(0.4)
        .shaped(|t| 0.4 + 0.6 * (0.5 + 0.5 * (TAU * 14.0 * t).sin()).powi(2));
    let arm = Tape::tone(seconds, |_| 73.5, &[1.0, 0.6, 0.5, 0.3]);
    let groan = Tape::tone(
        1.1,
        |t| 420.0 + 46.0 * (TAU * 0.8 * t).sin(),
        &[0.8, 0.6, 0.4, 0.25],
    )
    .shaped(|t| (t / 0.3).min(1.0) * ((1.1 - t) / 0.35).clamp(0.0, 1.0));
    motor
        .with(&teeth, 1.3)
        .with(&arm, 0.4)
        .round(&groan, 1.6, 0.3)
        .shaped(move |t| 1.0 + 0.08 * (TAU * 3.0 * t / seconds).sin())
}

pub(super) fn crane_horn() -> Tape {
    // Two short blasts from the cab: something is about to hang over people's heads.
    let blast = |long_s: f32| {
        Tape::tone(
            long_s,
            |_| 392.0,
            &[0.7, 1.0, 0.8, 0.65, 0.5, 0.35, 0.25, 0.15],
        )
        .with(
            &Tape::tone(long_s, |_| 494.0, &[0.6, 0.9, 0.7, 0.5, 0.35, 0.25]),
            0.7,
        )
        .driven(1.1)
        .shaped(move |t| (t / 0.015).min(1.0) * ((long_s - t) / 0.05).clamp(0.0, 1.0))
    };
    Tape::blank(1.05)
        .with_at(&blast(0.32), 0.0, 1.0)
        .with_at(&blast(0.45), 0.5, 1.0)
}

pub(super) fn generator() -> Tape {
    // One cylinder and a small silencer, at sixty turns a second whatever hangs on it, in a
    // frame of tube that rattles.
    let seconds = 2.0;
    let engine = Tape::tone(
        seconds,
        |_| 30.0,
        &[
            0.25, 0.7, 0.8, 1.0, 0.9, 0.85, 0.7, 0.75, 0.55, 0.5, 0.45, 0.35, 0.3, 0.28, 0.22, 0.2,
            0.16, 0.14, 0.12, 0.1,
        ],
    )
    .driven(1.5);
    let fan = Tape::noise(seconds + 0.3, 9_431)
        .band(1_150.0, 0.5)
        .seamless(0.3)
        .shaped(|t| 0.75 + 0.25 * (TAU * 30.0 * t).sin());
    let tick = Tape::ring(0.05, &[(1_680.0, 0.007, 1.0), (2_950.0, 0.004, 0.5)]);
    let mut out = engine.with(&fan, 0.8);
    for (at, size) in scattered(seconds, 14.0, 9_432) {
        out = out.round(&tick, at, 0.1 + 0.2 * size);
    }
    out
}

pub(super) fn gas_fills() -> Tape {
    // Gas out of a bottle into a skin that unfolds: folds that slap open, a rising rush, and
    // the skin that drums as it gets tight.
    let seconds = 1.7;
    let rush = Tape::noise(seconds, 9_441)
        .sweeping(|t| 700.0 + 1_000.0 * (t / 1.3).min(1.0), 0.9)
        .low(4_500.0)
        .shaped(move |t| (t / 0.05).min(1.0) * ((seconds - t) / 0.25).clamp(0.0, 1.0));
    let fold = Tape::noise(0.12, 9_442)
        .band(420.0, 0.6)
        .struck(0.002, 0.022);
    let tight = Tape::tone(0.5, |t| 128.0 + 70.0 * t, &[1.0, 0.6, 0.35, 0.2])
        .shaped(|t| (t / 0.06).min(1.0) * (-t / 0.16).exp());
    let mut out = rush.with_at(&tight, 1.1, 0.8);
    for (at, size) in scattered(0.95, 13.0, 9_443) {
        out = out.with_at(&fold, 0.03 + at, 0.4 + 0.6 * size);
    }
    out
}

pub(super) fn skin_strains() -> Tape {
    // A tight balloon that pulls at its line: rubber that squeaks where it rubs, and the line
    // that thrums.
    let seconds = 6.0;
    let squeak = |from: f32, to: f32, long_s: f32| {
        Tape::tone(
            long_s,
            move |t| from + (to - from) * (t / long_s) + 25.0 * (TAU * 57.0 * t).sin(),
            &[1.0, 0.7, 0.45, 0.3, 0.15],
        )
        .shaped(move |t| (t / 0.04).min(1.0) * ((long_s - t) / 0.08).clamp(0.0, 1.0))
    };
    let thrum = Tape::tone(seconds, |_| 87.0, &[1.0, 0.7, 0.5, 0.35, 0.2])
        .shaped(move |t| 0.1 + 0.25 * wander(t, seconds, 5.0, 9_451));
    let rubs = Tape::noise(seconds + 0.4, 9_452)
        .band(1_100.0, 0.6)
        .seamless(0.4)
        .shaped(move |t| 0.25 * wander(t, seconds, 7.0, 9_453));
    thrum
        .with(&rubs, 1.0)
        .round(&squeak(560.0, 690.0, 0.3), 0.7, 0.45)
        .round(&squeak(720.0, 610.0, 0.22), 1.9, 0.35)
        .round(&squeak(530.0, 760.0, 0.38), 3.3, 0.5)
        .round(&squeak(640.0, 580.0, 0.26), 4.9, 0.4)
}

pub(super) fn whistle_pips() -> Tape {
    // Two short blasts on a whistle with a pea in it: go on, you there.
    let pip = |long_s: f32| {
        Tape::tone(
            long_s,
            |t| 2_850.0 + 90.0 * (TAU * 38.0 * t).sin(),
            &[1.0, 0.25, 0.12],
        )
        .with(&Tape::noise(long_s, 9_461).band(3_000.0, 1.5), 0.25)
        .shaped(move |t| {
            (t / 0.012).min(1.0)
                * ((long_s - t) / 0.03).clamp(0.0, 1.0)
                * (0.75 + 0.25 * (TAU * 38.0 * t).sin())
        })
    };
    Tape::blank(0.6)
        .with_at(&pip(0.14), 0.0, 1.0)
        .with_at(&pip(0.28), 0.24, 1.0)
}
