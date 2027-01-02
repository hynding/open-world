//! What is heard as somebody is talked down, sprayed or held.

use super::lawns::word;
use crate::tape::{AH, EE, EH, OH, OO, Tape};
use std::f32::consts::{PI, TAU};

pub(super) fn calm_words() -> Tape {
    // "Hey, easy. It's all right": slow, falling, with open hands.
    let said = [
        (0.36_f32, 0.2_f32, (EH, EE), 184.0_f32),
        (0.22, 0.02, (EE, EE), 172.0),
        (0.36, 0.34, (EE, EE), 158.0),
        (0.14, 0.03, (EE, EH), 160.0),
        (0.22, 0.02, (OH, OH), 166.0),
        (0.5, 0.0, (AH, EE), 146.0),
    ];
    let mut out = Tape::blank(2.55);
    let mut at_s = 0.02;
    for (number, (long_s, waits_s, mouths, hz)) in said.into_iter().enumerate() {
        let one = word(hz, 0.08, long_s, mouths, 0.45, 12_301 + number as u64);
        out = out.with_at(&one, at_s, 0.95 - 0.04 * number as f32);
        at_s += long_s + waits_s;
    }
    out
}

pub(super) fn spray_can() -> Tape {
    // A thumb on a small can: liquid and gas through a hole as fine as a needle.
    let click = Tape::ring(0.03, &[(1_900.0, 0.004, 1.0)]);
    let jet = Tape::noise(0.62, 12_321)
        .band(5_200.0, 0.7)
        .with(&Tape::noise(0.62, 12_322).band(2_600.0, 0.8), 0.9)
        .shaped(|t| {
            let flutters = 0.88 + 0.12 * (TAU * 38.0 * t).sin();
            (t / 0.015).min(1.0) * ((0.62 - t) / 0.12).clamp(0.0, 1.0) * flutters
        });
    Tape::blank(0.66).with(&click, 0.5).with_at(&jet, 0.02, 1.0)
}

pub(super) fn coughs() -> Tape {
    // Three coughs, each weaker than the last, and a breath that catches between them.
    let cough = |hz: f32, seed: u64| {
        let long_s = 0.24;
        let throat = Tape::voice(long_s, move |t| hz * (1.2 - 1.3 * t), (EH, AH), 1.3, seed)
            .shaped(move |t| (t / 0.008).min(1.0) * (-t / 0.06).exp());
        let burst = Tape::noise(long_s, seed + 1)
            .band(1_050.0, 0.5)
            .struck(0.002, 0.04);
        throat.with(&burst, 1.4)
    };
    let breath = Tape::noise(0.3, 12_341)
        .band(1_700.0, 1.2)
        .shaped(|t| (PI * t / 0.3).sin().powi(2));
    Tape::blank(1.75)
        .with(&cough(218.0, 12_331), 1.0)
        .with_at(&cough(205.0, 12_333), 0.3, 0.9)
        .with_at(&breath, 0.72, 0.5)
        .with_at(&cough(212.0, 12_335), 1.1, 0.75)
        .with_at(&cough(190.0, 12_337), 1.4, 0.4)
}

/// A tooth of a small ratchet of hard steel.
fn tooth(seed: u64) -> Tape {
    Tape::ring(
        0.06,
        &[
            (2_480.0, 0.007, 1.0),
            (4_050.0, 0.005, 0.7),
            (1_240.0, 0.006, 0.4),
        ],
    )
    .with(
        &Tape::noise(0.06, seed)
            .band(3_600.0, 0.7)
            .struck(0.0003, 0.003),
        1.0,
    )
}

pub(super) fn cuffs_close() -> Tape {
    // The arm of each swings round and runs in over its teeth, one wrist after the other.
    let mut out = Tape::blank(1.3);
    for (from_s, teeth, gap_s) in [(0.02_f32, 11, 0.021_f32), (0.72, 13, 0.019)] {
        for one in 0..teeth {
            let at_s = from_s + gap_s * one as f32 * (1.0 + 0.03 * one as f32);
            let loud = 0.55 + 0.45 * one as f32 / teeth as f32;
            out = out.with_at(&tooth(12_351 + one as u64), at_s, loud);
        }
    }
    let chain = Tape::ring(0.14, &[(3_350.0, 0.03, 1.0), (5_200.0, 0.02, 0.6)]);
    out.with_at(&chain, 0.45, 0.25).with_at(&chain, 0.53, 0.18)
}

pub(super) fn cuffs_open() -> Tape {
    // A small key turns, the arm springs back, and the chain drops into a hand.
    let scrapes = Tape::noise(0.2, 12_371)
        .band(3_900.0, 1.3)
        .shaped(|t| (PI * t / 0.2).sin() * (0.5 + 0.5 * (TAU * 30.0 * t).sin()));
    let springs = Tape::ring(
        0.25,
        &[
            (1_480.0, 0.03, 1.0),
            (2_900.0, 0.022, 0.8),
            (4_600.0, 0.012, 0.4),
        ],
    );
    let mut out = Tape::blank(1.0)
        .with(&scrapes, 0.35)
        .with_at(&tooth(12_372), 0.2, 0.9)
        .with_at(&springs, 0.27, 0.9);
    for (number, at_s) in [0.5_f32, 0.56, 0.6, 0.67, 0.78].into_iter().enumerate() {
        let link = Tape::ring(0.15, &[(2_700.0 + 370.0 * number as f32, 0.025, 1.0)]);
        out = out.with_at(&link, at_s, 0.5 - 0.07 * number as f32);
    }
    out
}

pub(super) fn sighs() -> Tape {
    // Somebody lets it be: a breath out through the nose, and two short words.
    let breath = Tape::noise(0.55, 12_381)
        .band(1_500.0, 0.8)
        .shaped(|t| (t / 0.07).min(1.0) * ((0.55 - t) / 0.4).clamp(0.0, 1.0));
    let all = word(176.0, 0.05, 0.24, (OH, OO), 0.35, 12_382);
    let right = word(162.0, 0.03, 0.4, (AH, EE), 0.35, 12_383);
    Tape::blank(1.4)
        .with(&breath, 0.7)
        .with_at(&all, 0.66, 0.9)
        .with_at(&right, 0.93, 0.9)
}
