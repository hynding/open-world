//! What is heard where people play and of plants under their hands: swings, slides, seesaws,
//! boughs and cut stalks.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::{PI, TAU};

pub(super) fn swing_creak() -> Tape {
    // The hooks turn in their eyes as the seat changes its way, and the chains pull straight.
    let seconds = 0.7;
    let hooks = Tape::noise(0.42, 5_001)
        .sweeping(|t| 820.0 + 540.0 * (PI * t / 0.42).sin(), 16.0)
        .shaped(|t| (PI * t / 0.42).sin().max(0.0).powf(0.8));
    let link = Tape::ring(
        0.09,
        &[
            (1_650.0, 0.012, 1.0),
            (2_780.0, 0.009, 0.7),
            (4_100.0, 0.005, 0.4),
        ],
    );
    let mut out = Tape::blank(seconds).with_at(&hooks, 0.05, 2.6);
    for (at, loud) in [(0.02, 0.3), (0.34, 0.5), (0.4, 0.35), (0.49, 0.22)] {
        out = out.with_at(&link, at, loud);
    }
    out
}

pub(super) fn chute() -> Tape {
    // Cloth over sheet steel, which hums along.
    let seconds = 2.0;
    let cloth = Tape::noise(seconds + 0.3, 5_011)
        .band(1_050.0, 0.6)
        .seamless(0.3);
    let sheet = Tape::noise(seconds + 0.3, 5_012)
        .band(310.0, 5.0)
        .with(&Tape::noise(seconds + 0.3, 5_013).band(540.0, 7.0), 0.8)
        .seamless(0.3);
    cloth
        .with(&sheet, 2.2)
        .shaped(|t| 0.75 + 0.35 * wander(t, 2.0, 5.0, 5_014))
}

pub(super) fn seesaw() -> Tape {
    // The pivot groans, and the end of the plank comes down on its tyre.
    let pivot = Tape::noise(0.3, 5_021)
        .sweeping(|t| 430.0 - 260.0 * t, 11.0)
        .shaped(|t| (PI * t / 0.3).sin().max(0.0));
    let bump = Tape::ring(
        0.3,
        &[(120.0, 0.05, 1.0), (245.0, 0.04, 0.9), (520.0, 0.02, 0.5)],
    )
    .with(
        &Tape::noise(0.3, 5_022).band(380.0, 0.6).struck(0.002, 0.03),
        0.8,
    );
    Tape::blank(0.65)
        .with(&pivot, 1.6)
        .with_at(&bump, 0.26, 0.9)
}

pub(super) fn boughs() -> Tape {
    // Leaves and twigs pushed aside, one of them snapping, and the limb that takes the weight.
    let seconds = 1.1;
    let leaves = Tape::noise(seconds, 5_031)
        .band(3_200.0, 0.5)
        .shaped(move |t| {
            let twice =
                (-((t - 0.22) / 0.13).powi(2)).exp() + 0.7 * (-((t - 0.66) / 0.17).powi(2)).exp();
            twice * (0.7 + 0.3 * (TAU * 17.0 * t).sin())
        });
    let twig = Tape::ring(0.05, &[(1_900.0, 0.005, 1.0), (3_300.0, 0.003, 0.6)]);
    let limb = Tape::noise(0.4, 5_032)
        .sweeping(|t| 300.0 + 120.0 * t, 12.0)
        .shaped(|t| (PI * t / 0.4).sin().max(0.0));
    Tape::blank(seconds)
        .with(&leaves, 1.0)
        .with_at(&twig, 0.31, 0.8)
        .with_at(&limb, 0.38, 1.0)
}

pub(super) fn snip() -> Tape {
    // Two blades that slide past each other and shut on a stalk.
    let slide = Tape::noise(0.11, 5_041)
        .sweeping(|t| 3_200.0 + 16_000.0 * t, 2.5)
        .shaped(|t| (t / 0.11).clamp(0.0, 1.0).powi(2));
    let shut = Tape::ring(
        0.1,
        &[
            (2_350.0, 0.014, 1.0),
            (3_900.0, 0.01, 0.8),
            (6_100.0, 0.005, 0.4),
        ],
    );
    let stalk = Tape::noise(0.06, 5_042)
        .band(1_100.0, 0.8)
        .struck(0.001, 0.01);
    Tape::blank(0.24)
        .with(&slide, 0.5)
        .with_at(&shut, 0.105, 0.6)
        .with_at(&stalk, 0.1, 0.9)
}

pub(super) fn paper() -> Tape {
    // Paper lanterns and ribbons on their lines: they tap against each other and flutter.
    let seconds = 5.0;
    let flutter = Tape::noise(seconds + 0.4, 5_051)
        .band(1_900.0, 0.5)
        .seamless(0.4)
        .shaped(move |t| {
            let gust = wander(t, seconds, 2.0, 5_052);
            gust * gust * (0.55 + 0.45 * (TAU * 13.0 * t).sin())
        });
    let tap = Tape::noise(0.05, 5_053)
        .band(950.0, 1.2)
        .struck(0.001, 0.009);
    let mut out = flutter;
    for (at, size) in scattered(seconds, 5.0, 5_054) {
        out = out.round(&tap, at, 0.3 + 0.7 * size);
    }
    out
}
