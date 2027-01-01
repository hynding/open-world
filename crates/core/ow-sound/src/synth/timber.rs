//! Trees that come down over a road, and the saw that takes them away.

use crate::tape::{Tape, scattered};
use std::f32::consts::{PI, TAU};

/// How long one turn of the saw is, in seconds. It is said anew each second, and one lies over
/// the end of the other.
const SAWS_FOR_S: f32 = 1.25;

pub(super) fn tree_creaks() -> Tape {
    // The roots tear one after another and the trunk groans: slowly at first, then faster and
    // faster as it goes over.
    let seconds = 2.6;
    let snap = Tape::noise(0.12, 7_201)
        .band(1_250.0, 0.5)
        .struck(0.0006, 0.011)
        .with(
            &Tape::ring(0.12, &[(340.0, 0.018, 1.0), (870.0, 0.01, 0.7)]),
            1.0,
        );
    // Wood that slips and holds: the same small knock many times a second.
    // The trunk bends, so the knocks wander up and down.
    let knocks = [0.84, 0.93, 1.0, 1.1, 1.24].map(|high| {
        Tape::ring(
            0.03,
            &[(420.0 * high, 0.005, 1.0), (1_060.0 * high, 0.003, 0.8)],
        )
    });
    let mut out = Tape::blank(seconds);
    let mut at = 0.0;
    while at < seconds - 0.1 {
        let along = at / seconds;
        let loud = (0.25 + 0.5 * along) * (0.55 + 0.45 * (TAU * 1.3 * at).sin());
        let bends = 0.5 + 0.3 * (TAU * 0.9 * at).sin() + 0.2 * (TAU * 2.3 * at).sin();
        let knock = &knocks[((bends * 5.0) as usize).min(4)];
        out = out.with_at(knock, at, loud);
        at += 0.021 - 0.011 * along;
    }
    for (at, size) in scattered(1.0, 26.0, 7_202) {
        // More of them towards the end.
        let at = seconds * 0.95 * at.sqrt();
        out = out.with_at(&snap, at, 0.25 + 0.85 * size * (at / seconds));
    }
    out.shaped(move |t| (t / 0.05).min(1.0) * ((seconds - t) / 0.15).clamp(0.0, 1.0))
}

pub(super) fn crown_lands() -> Tape {
    // A rush of leaves through the air, the trunk on the road, and branches that break under
    // the crown and settle.
    let seconds = 2.8;
    let rush = Tape::noise(seconds, 7_211).band(2_400.0, 0.5).shaped(|t| {
        if t < 0.4 {
            0.5 * (t / 0.4).powi(2)
        } else {
            0.9 * (-(t - 0.4) / 0.55).exp()
        }
    });
    let trunk = Tape::noise(0.9, 7_212).low(170.0).struck(0.004, 0.13).with(
        &Tape::ring(
            0.9,
            &[(64.0, 0.16, 1.0), (151.0, 0.09, 0.9), (330.0, 0.05, 0.6)],
        ),
        0.5,
    );
    let branch = Tape::noise(0.1, 7_213)
        .band(1_500.0, 0.6)
        .struck(0.0006, 0.012)
        .with(&Tape::ring(0.1, &[(610.0, 0.014, 1.0)]), 0.7);
    let mut out = rush.with_at(&trunk, 0.4, 2.6).with_at(&trunk, 0.62, 1.1);
    for (at, size) in scattered(1.0, 44.0, 7_214) {
        let after_s = 1.9 * at * at;
        out = out.with_at(
            &branch,
            0.38 + after_s,
            (0.3 + size) * (-after_s / 0.6).exp(),
        );
    }
    out.shaped(move |t| ((seconds - t) / 0.3).clamp(0.0, 1.0))
}

pub(super) fn chain_saw() -> Tape {
    // One small cylinder that fires at each turn, a hundred and fifty times a second under
    // load, and teeth that tear at the wood. It bites and comes free once in each turn.
    let seconds = SAWS_FOR_S;
    let bites = |t: f32| 0.5 - 0.5 * (TAU * t).cos();
    let engine = Tape::tone(
        seconds,
        move |t| 152.0 - 16.0 * bites(t),
        &[
            1.0, 0.85, 0.75, 0.6, 0.55, 0.4, 0.35, 0.28, 0.2, 0.18, 0.12, 0.1,
        ],
    )
    .driven(1.6)
    // The silencer is a small tin: little that is low gets out.
    .high(420.0);
    let teeth = Tape::noise(seconds, 7_221)
        .band(2_900.0, 0.8)
        .shaped(move |t| (0.35 + 0.65 * bites(t)) * (0.6 + 0.4 * (TAU * 96.0 * t).sin()));
    engine.with(&teeth, 1.6).shaped(move |t| {
        let into = (t / 0.25).min(1.0);
        let out = ((seconds - t) / 0.25).clamp(0.0, 1.0);
        // Of two that are not in step, what adds up is power.
        (PI * 0.5 * into).sin() * (PI * 0.5 * out).sin()
    })
}
