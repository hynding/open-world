//! What is heard of a fire engine's ladder and of those on it: it turns, runs out and locks,
//! boots climb it, and one talks the other down.

use super::lawns::word;
use crate::tape::{AH, EE, EH, OH, OO, Tape};
use std::f32::consts::{PI, TAU};

/// How long what is said anew each second goes on, in seconds, and for how long of that it fades
/// into the next and out of the one before.
const ANEW_S: f32 = 1.2;
const INTO_S: f32 = 0.2;

/// Fades one second into the next.
fn anew(t: f32) -> f32 {
    (t / INTO_S).min(1.0) * ((ANEW_S - t) / INTO_S).clamp(0.0, 1.0)
}

pub(super) fn ladder_turns() -> Tape {
    // Oil under pressure turns a table of two tonnes: a pump that whines, a gear that growls,
    // and the engine that works harder for it.
    let pump = Tape::tone(
        ANEW_S,
        |t| 318.0 + 4.0 * (TAU * 5.0 * t).sin(),
        &[1.0, 0.5, 0.4, 0.2, 0.15],
    );
    let gear = Tape::noise(ANEW_S, 12_001)
        .band(460.0, 1.1)
        .shaped(|t| 0.6 + 0.4 * (TAU * 20.0 * t).sin());
    let engine = Tape::tone(ANEW_S, |_| 80.0, &[0.6, 1.0, 0.7, 0.8, 0.4, 0.3]);
    pump.with(&gear, 1.6).with(&engine, 0.4).shaped(anew)
}

pub(super) fn ladder_slides() -> Tape {
    // Sections of alloy run out of each other on rollers, and each rung that passes a pawl
    // clacks.
    let clack = Tape::ring(
        0.2,
        &[
            (610.0, 0.03, 1.0),
            (1_420.0, 0.025, 0.8),
            (2_730.0, 0.015, 0.5),
        ],
    )
    .with(
        &Tape::noise(0.2, 12_011)
            .band(1_900.0, 0.7)
            .struck(0.0006, 0.007),
        1.2,
    );
    let rollers = Tape::noise(ANEW_S, 12_012)
        .band(830.0, 0.9)
        .shaped(|t| 0.7 + 0.3 * (TAU * 15.0 * t).sin());
    let pump = Tape::tone(ANEW_S, |_| 352.0, &[1.0, 0.5, 0.35, 0.2]);
    let mut out = rollers.with(&pump, 0.25).shaped(anew);
    for pawl in 0..5 {
        out = out.with_at(&clack, 0.12 + 0.2 * pawl as f32, 0.9);
    }
    out.shaped(|t| ((ANEW_S - t) / 0.05).clamp(0.0, 1.0))
}

pub(super) fn ladder_locks() -> Tape {
    // The pawls drop onto a rung, one a moment after the other, and the whole length of it
    // shivers.
    let drops = Tape::ring(
        0.9,
        &[
            (236.0, 0.14, 1.0),
            (655.0, 0.11, 0.8),
            (1_510.0, 0.07, 0.6),
            (2_890.0, 0.03, 0.3),
        ],
    )
    .with(
        &Tape::noise(0.9, 12_021)
            .band(1_200.0, 0.5)
            .struck(0.0008, 0.014),
        2.0,
    );
    let shivers = Tape::ring(0.9, &[(92.0, 0.3, 1.0), (151.0, 0.22, 0.6)])
        .shaped(|t| 1.0 + 0.5 * (TAU * 6.0 * t).sin());
    Tape::blank(1.1)
        .with(&drops, 1.0)
        .with_at(&drops, 0.09, 0.7)
        .with_at(&shivers, 0.05, 0.35)
}

pub(super) fn ladder_rung() -> Tape {
    // A boot on a hollow rung of alloy: brighter than iron in a wall, and the rails answer.
    Tape::ring(
        0.4,
        &[
            (294.0, 0.05, 0.8),
            (742.0, 0.06, 1.0),
            (1_655.0, 0.035, 0.5),
            (3_120.0, 0.015, 0.2),
        ],
    )
    .with(
        &Tape::noise(0.4, 12_031)
            .band(640.0, 0.6)
            .struck(0.003, 0.02),
        1.6,
    )
}

pub(super) fn easy_now() -> Tape {
    // "I've got you. One foot, then the other": low, even and close by.
    let said = [
        (0.16_f32, 0.03_f32, (AH, EE), 158.0_f32),
        (0.2, 0.03, (OH, OH), 166.0),
        (0.3, 0.38, (OO, OO), 150.0),
        (0.2, 0.02, (OO, AH), 162.0),
        (0.28, 0.24, (OO, OO), 154.0),
        (0.16, 0.03, (EH, EH), 156.0),
        (0.36, 0.0, (AH, EH), 142.0),
    ];
    let mut out = Tape::blank(2.55);
    let mut at_s = 0.02;
    for (number, (long_s, waits_s, mouths, hz)) in said.into_iter().enumerate() {
        let one = word(hz, 0.14, long_s, mouths, 0.35, 12_041 + number as u64);
        out = out.with_at(&one, at_s, 0.95);
        at_s += long_s + waits_s;
    }
    out
}

pub(super) fn relieved() -> Tape {
    // All the air somebody has held goes out of them, and a shaky "thank you" after it.
    let breath = Tape::noise(0.9, 12_051)
        .band(1_300.0, 0.7)
        .with(&Tape::noise(0.9, 12_052).band(2_700.0, 0.9), 0.5)
        .shaped(|t| (t / 0.08).min(1.0) * (-t / 0.32).exp() * ((0.9 - t) / 0.2).clamp(0.0, 1.0));
    let thank = word(262.0, 0.2, 0.26, (EH, EH), 0.5, 12_053);
    let you = Tape::voice(
        0.42,
        |t| 238.0 - 60.0 * t + 7.0 * (TAU * 6.5 * t).sin(),
        (OO, OO),
        0.5,
        12_054,
    )
    .shaped(|t| (PI * (t / 0.42).powf(0.6)).sin().max(0.0));
    Tape::blank(1.8)
        .with(&breath, 1.1)
        .with_at(&thank, 0.95, 0.8)
        .with_at(&you, 1.27, 0.8)
}
