//! Animals that drive others off their ground, and hens.

use crate::tape::{AH, EE, EH, OH, OO, Tape, scattered};
use ow_math::SeededRng;
use std::f32::consts::TAU;

pub(super) fn yowl() -> Tape {
    // A cat at another: it rises from a moan, hangs there wavering, and ends in a spit.
    let seconds = 1.7;
    let wail = Tape::voice(
        1.45,
        |t| {
            let rise = (t / 0.7).min(1.0);
            (390.0 + 330.0 * rise * rise - 90.0 * (t - 0.9).max(0.0))
                * (1.0 + 0.025 * (TAU * 9.0 * t).sin())
        },
        (OO, AH),
        0.25,
        7_401,
    )
    .shaped(|t| (0.25 + 0.75 * (t / 0.7).min(1.0)) * ((1.45 - t) / 0.12).clamp(0.0, 1.0));
    let spit = Tape::noise(0.3, 7_402)
        .band(4_200.0, 0.6)
        .struck(0.012, 0.06);
    Tape::blank(seconds)
        .with(&wail, 1.0)
        .with_at(&spit, 1.38, 0.8)
        .shaped(|t| (t / 0.06).min(1.0))
}

pub(super) fn chitter() -> Tape {
    // A raccoon: a run of short trilled cries, each a little lower, with a snarl in them.
    let seconds = 1.2;
    let mut rng = SeededRng::new(7_411);
    let mut out = Tape::blank(seconds);
    for cry in 0..11 {
        let hz = (880.0 - 24.0 * cry as f32) * rng.range(0.92, 1.08) as f32;
        let one = Tape::voice(
            0.075,
            move |t| hz * (1.0 + 2.2 * t),
            (EH, EE),
            0.5,
            7_412 + cry,
        )
        .shaped(|t| (t / 0.01).min(1.0) * ((0.075 - t) / 0.025).clamp(0.0, 1.0));
        let loud = 0.6 + 0.4 * rng.next_f64() as f32;
        out = out.with_at(&one, 0.03 + cry as f32 * 0.098, loud);
    }
    out
}

pub(super) fn growl() -> Tape {
    // A throat that flutters some thirty times a second, low in the chest, and a snap of air
    // through the teeth at the end.
    let seconds = 1.8;
    let flutters = |t: f32| 31.0 + 5.0 * (TAU * 1.1 * t).sin();
    let chest = Tape::voice(
        seconds,
        move |t| 96.0 + 14.0 * (TAU * 0.5 * t).sin(),
        (OH, EH),
        0.9,
        7_431,
    )
    .shaped(move |t| (0.5 + 0.5 * (TAU * flutters(0.3) * t).sin()).powi(2) + 0.08);
    let teeth = Tape::noise(seconds, 7_432)
        .band(1_500.0, 0.6)
        .shaped(move |t| 0.25 * (0.5 + 0.5 * (TAU * 31.0 * t).sin()));
    chest
        .high(140.0)
        .with(&teeth, 0.5)
        .shaped(move |t| (t / 0.25).min(1.0) * ((seconds - t) / 0.35).clamp(0.0, 1.0))
}

pub(super) fn clucks() -> Tape {
    // Hens that go about in their run: low clucks in twos and threes, and one that drawls.
    let seconds = 7.0;
    let mut out = Tape::noise(seconds + 0.3, 7_441)
        .band(1_800.0, 0.5)
        .seamless(0.3)
        .shaped(|_| 0.01);
    for (at, size) in scattered(seconds, 1.5, 7_442) {
        let hz = 420.0 + 210.0 * size;
        let cluck = Tape::voice(0.1, move |t| hz * (1.25 - 3.5 * t), (AH, OH), 0.3, 7_443)
            .shaped(|t| (t / 0.008).min(1.0) * (-t / 0.03).exp());
        let many = 1 + (size * 3.0) as usize;
        for one in 0..many {
            let at = at + one as f32 * (0.24 + 0.1 * size);
            out = out.round(&cluck, at, 0.5 + 0.5 * size);
        }
    }
    let drawl = Tape::voice(
        0.6,
        |t| 470.0 + 120.0 * (std::f32::consts::PI * t / 0.6).sin(),
        (AH, EH),
        0.35,
        7_444,
    )
    .shaped(|t| (t / 0.08).min(1.0) * ((0.6 - t) / 0.15).clamp(0.0, 1.0));
    out.round(&drawl, 1.9, 0.5).round(&drawl, 5.2, 0.4)
}
