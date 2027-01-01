//! What is heard in a garden: sowing, watering and picking, and a limb that a gale tears off.

use crate::tape::{Tape, scattered};
use std::f32::consts::{PI, TAU};

pub(super) fn sows() -> Tape {
    // A hoe draws a furrow, seeds run out of a hand into it, and the earth is patted down.
    let seconds = 1.35;
    let furrow = Tape::noise(0.42, 9_301)
        .sweeping(|t| 950.0 - 700.0 * t, 0.7)
        .shaped(|t| (PI * (t / 0.42).min(1.0)).sin() * (0.7 + 0.3 * (TAU * 19.0 * t).sin()));
    let seed = Tape::noise(0.02, 9_302)
        .band(3_900.0, 1.0)
        .struck(0.0006, 0.003);
    let pat = Tape::noise(0.2, 9_303)
        .band(210.0, 0.6)
        .struck(0.005, 0.035);
    let mut out = Tape::blank(seconds)
        .with(&furrow, 0.9)
        .with_at(&pat, 0.95, 1.2)
        .with_at(&pat, 1.13, 1.0);
    for (at, size) in scattered(0.42, 75.0, 9_304) {
        out = out.with_at(&seed, 0.46 + at, 0.15 + 0.35 * size);
    }
    out
}

pub(super) fn watering() -> Tape {
    // Water through the small holes of a can on leaves and loose earth, and the can that
    // gurgles as air gets in.
    let seconds = 1.9;
    let poured = move |t: f32| (t / 0.18).min(1.0) * ((seconds - t) / 0.4).clamp(0.0, 1.0);
    let drops = Tape::noise(seconds, 9_311)
        .band(2_500.0, 0.5)
        .shaped(move |t| 0.55 * poured(t));
    let mut out = drops;
    let drop = Tape::noise(0.03, 9_312)
        .band(1_500.0, 0.8)
        .struck(0.001, 0.007);
    for (at, size) in scattered(1.5, 60.0, 9_313) {
        out = out.with_at(&drop, 0.1 + at, (0.2 + 0.5 * size) * poured(at + 0.1));
    }
    for (number, at) in [0.28, 0.6, 0.9, 1.22].into_iter().enumerate() {
        let hz = 250.0 + 40.0 * number as f32;
        let gurgle = Tape::tone(0.14, move |t| hz * (1.0 + 2.2 * t), &[1.0, 0.3])
            .shaped(|t| (PI * (t / 0.14).min(1.0)).sin());
        out = out.with_at(&gurgle, at, 0.3);
    }
    out
}

pub(super) fn picks() -> Tape {
    // A stalk bends, snaps, and the twig it hung on springs back among its leaves.
    let snap = Tape::noise(0.06, 9_321)
        .band(1_900.0, 0.6)
        .struck(0.0005, 0.007)
        .with(&Tape::ring(0.06, &[(620.0, 0.012, 1.0)]), 0.6);
    let leaves = |seed: u64| {
        Tape::noise(0.34, seed).band(3_300.0, 0.5).shaped(|t| {
            (t / 0.02).min(1.0) * (-t / 0.1).exp() * (0.6 + 0.4 * (TAU * 21.0 * t).sin())
        })
    };
    Tape::blank(0.6)
        .with_at(&leaves(9_322), 0.0, 0.35)
        .with_at(&snap, 0.13, 1.0)
        .with_at(&leaves(9_323), 0.15, 0.75)
}

pub(super) fn limb_falls() -> Tape {
    // A limb as thick as an arm splits off along the grain, drops through the crown and hits
    // the ground with its leaves.
    let seconds = 2.4;
    let split = Tape::noise(0.09, 9_331)
        .band(1_400.0, 0.5)
        .struck(0.0005, 0.011)
        .with(
            &Tape::ring(0.09, &[(390.0, 0.016, 1.0), (930.0, 0.01, 0.7)]),
            1.0,
        );
    let rush = Tape::noise(seconds, 9_332).band(2_700.0, 0.5).shaped(|t| {
        if t < 1.05 {
            0.4 * (t / 1.05).powi(2)
        } else {
            0.7 * (-(t - 1.05) / 0.3).exp()
        }
    });
    let lands = Tape::noise(0.5, 9_333).low(240.0).struck(0.004, 0.06).with(
        &Tape::ring(0.5, &[(104.0, 0.07, 1.0), (268.0, 0.04, 0.7)]),
        0.5,
    );
    let mut out = rush
        .with_at(&split, 0.0, 1.1)
        .with_at(&lands, 1.05, 1.6)
        .with_at(&lands, 1.24, 0.6);
    for (at, size) in scattered(0.42, 38.0, 9_334) {
        out = out.with_at(&split, at, 0.25 + 0.65 * size);
    }
    for (at, size) in scattered(0.6, 26.0, 9_335) {
        out = out.with_at(&split, 1.05 + at, (0.15 + 0.35 * size) * (-at / 0.25).exp());
    }
    out.shaped(move |t| ((seconds - t) / 0.3).clamp(0.0, 1.0))
}
