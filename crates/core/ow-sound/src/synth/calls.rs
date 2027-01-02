//! What is heard of a phone: it rings, somebody speaks on it, and a line that is open or shut;
//! and of a fire aboard something that flies or floats.

use super::life;
use crate::tape::{Tape, scattered, wander};
use std::f32::consts::{PI, TAU};

/// What a small loudspeaker held to an ear leaves of a voice, with the line it came over.
fn over_the_line(words: Tape, seed: u64) -> Tape {
    let seconds = words.seconds();
    let line = Tape::noise(seconds, seed)
        .band(1_700.0, 0.6)
        .shaped(move |t| (t / 0.02).min(1.0) * ((seconds - t) / 0.05).clamp(0.0, 1.0));
    // Twice, for a line cuts off more steeply than one filter does.
    let narrow = words.high(430.0).high(430.0).low(3_000.0).low(3_000.0);
    narrow.driven(1.7).with(&line, 0.02)
}

pub(super) fn phone_rings() -> Tape {
    // Two rounds of a short tune on something like a marimba, while the case shakes.
    let bar = |hz: f32| {
        Tape::ring(
            0.5,
            &[
                (hz, 0.1, 1.0),
                (hz * 3.93, 0.025, 0.3),
                (hz * 9.2, 0.006, 0.1),
            ],
        )
    };
    let mut out = Tape::blank(1.95);
    for round in 0..2 {
        let from_s = 0.9 * round as f32;
        for (hz, at_s) in [
            (784.0, 0.0),
            (1_174.7, 0.12),
            (987.8, 0.24),
            (1_318.5, 0.42),
            (1_174.7, 0.54),
        ] {
            out = out.with_at(&bar(hz), from_s + at_s, 0.9);
        }
    }
    let shakes = Tape::tone(1.95, |_| 172.0, &[1.0, 0.8, 0.5, 0.35, 0.2]).shaped(|t| {
        let t = t % 0.9;
        (t / 0.03).min(1.0) * ((0.62 - t) / 0.05).clamp(0.0, 1.0)
    });
    out.with(&shakes, 0.1)
        .shaped(|t| ((1.95 - t) / 0.1).clamp(0.0, 1.0))
}

pub(super) fn phone_talk() -> Tape {
    over_the_line(life::talk(), 11_601)
}

pub(super) fn phone_asks() -> Tape {
    over_the_line(life::ask(), 11_602)
}

pub(super) fn phone_dials() -> Tape {
    // It rings at the other end: two tones together, heard once, and then it is taken up.
    let seconds = 2.1;
    let rings = Tape::tone(seconds, |_| 440.0, &[1.0, 0.12])
        .with(&Tape::tone(seconds, |_| 480.0, &[1.0, 0.12]), 1.0)
        .shaped(|t| (t / 0.01).min(1.0) * ((1.7 - t) / 0.02).clamp(0.0, 1.0));
    let taken_up = Tape::noise(0.05, 11_611)
        .band(1_600.0, 0.8)
        .struck(0.0008, 0.008);
    rings.with_at(&taken_up, 1.95, 1.4)
}

pub(super) fn call_ends() -> Tape {
    // The line clicks shut, and three short tones say that nobody is there.
    let pip = Tape::tone(0.13, |_| 425.0, &[1.0, 0.2, 0.1])
        .shaped(|t| (t / 0.008).min(1.0) * ((0.13 - t) / 0.01).clamp(0.0, 1.0));
    let shuts = Tape::noise(0.04, 11_621)
        .band(1_400.0, 0.8)
        .struck(0.0006, 0.006);
    let mut out = Tape::blank(1.0).with(&shuts, 1.0);
    for number in 0..3 {
        out = out.with_at(&pip, 0.14 + 0.26 * number as f32, 0.45);
    }
    out
}

pub(super) fn hull_sinks() -> Tape {
    // Water that comes in over the side, air that is pushed out through what is left open, and
    // hot metal that hisses. It is said anew each second, so it swells and dies away.
    let seconds = 1.35;
    let pours = Tape::noise(seconds, 11_631)
        .band(640.0, 0.5)
        .shaped(move |t| 0.6 + 0.4 * wander(t, seconds, 7.0, 11_632));
    let steam = Tape::noise(seconds, 11_633).high(3_200.0);
    let mut out = pours.with(&steam, 0.12);
    for (at, size) in scattered(1.15, 13.0, 11_634) {
        let hz = 105.0 + 240.0 * size;
        let long_s = 0.19 - 0.1 * size;
        let bubble = Tape::tone(long_s, move |t| hz * (1.0 + 3.6 * t), &[1.0, 0.5, 0.25])
            .shaped(move |t| (PI * t / long_s).sin().powi(2));
        out = out.with_at(&bubble, at, 1.0 - 0.4 * size);
    }
    out.shaped(move |t| ((t / 0.3).min(1.0) * ((seconds - t) / 0.35).clamp(0.0, 1.0)).sqrt())
}

pub(super) fn fire_warning() -> Tape {
    // The bell in a cockpit that says there is fire in an engine: a clapper on a small gong.
    let seconds = 1.2;
    let stroke = Tape::ring(
        0.25,
        &[
            (1_640.0, 0.05, 1.0),
            (2_590.0, 0.035, 0.7),
            (4_100.0, 0.015, 0.3),
        ],
    );
    let mut out = Tape::blank(seconds);
    for number in 0..16 {
        out = out.with_at(&stroke, 0.055 * number as f32, 0.8);
    }
    let horn = Tape::tone(seconds, |_| 620.0, &[1.0, 0.4, 0.5, 0.2, 0.25])
        .shaped(|t| 0.5 + 0.5 * (TAU * 9.0 * t).sin())
        .shaped(move |t| (t / 0.02).min(1.0) * ((0.9 - t) / 0.03).clamp(0.0, 1.0));
    out = out.with(&horn, 0.2);
    out.shaped(move |t| ((seconds - t) / 0.15).clamp(0.0, 1.0))
}
