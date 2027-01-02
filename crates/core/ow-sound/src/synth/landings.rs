//! What is heard of craft as they set out and come down: flaps and wheels that move, tyres
//! that meet a runway, springs that take the weight of a bike.

use crate::tape::{Tape, scattered};
use std::f32::consts::TAU;

pub(super) fn flap_motor() -> Tape {
    // An electric motor behind a panel turns a long screw, which whines and grinds a little.
    let seconds = 2.0;
    let motor = Tape::tone(
        seconds,
        |_| 310.0,
        &[0.5, 1.0, 0.35, 0.6, 0.2, 0.3, 0.1, 0.16],
    );
    let whine = Tape::tone(seconds, |_| 1_240.0, &[1.0, 0.25]);
    let screw = Tape::noise(seconds + 0.3, 7_101)
        .band(1_050.0, 0.9)
        .seamless(0.3)
        .shaped(|t| 0.7 + 0.3 * (TAU * 12.5 * t).sin());
    motor
        .shaped(|t| 1.0 + 0.12 * (TAU * 6.5 * t).sin())
        .with(&whine, 0.22)
        .with(&screw, 0.9)
}

pub(super) fn wheels_lock() -> Tape {
    // A leg that weighs as much as a person swings home, a hook drops over it, and the doors
    // shut behind.
    let home = Tape::ring(
        0.5,
        &[
            (96.0, 0.07, 1.0),
            (214.0, 0.06, 0.8),
            (530.0, 0.035, 0.5),
            (1_270.0, 0.015, 0.3),
        ],
    )
    .with(
        &Tape::noise(0.5, 7_111).band(420.0, 0.5).struck(0.002, 0.03),
        1.1,
    );
    let hook = Tape::ring(0.3, &[(780.0, 0.03, 1.0), (1_930.0, 0.018, 0.7)]);
    Tape::blank(0.75)
        .with(&home, 1.0)
        .with_at(&hook, 0.09, 0.3)
        .with_at(&home, 0.24, 0.4)
}

pub(super) fn tyre_chirp() -> Tape {
    // Two wheels that stand still meet a runway: each screeches until it turns as fast as the
    // ground goes by, one a moment after the other, and the legs give.
    let screech = |seed: u64, hz: f32| {
        Tape::tone(
            0.34,
            move |t| hz * (1.0 - 0.9 * t),
            &[1.0, 0.7, 0.5, 0.3, 0.2],
        )
        .with(
            &Tape::noise(0.34, seed).sweeping(move |t| hz * (1.6 - 1.4 * t), 2.2),
            2.4,
        )
        .shaped(|t| (t / 0.008).min(1.0) * (-t / 0.085).exp())
    };
    let thump = Tape::noise(0.3, 7_123).low(230.0).struck(0.004, 0.06);
    Tape::blank(0.75)
        .with_at(&screech(7_121, 980.0), 0.0, 1.0)
        .with_at(&screech(7_122, 1_110.0), 0.11, 0.8)
        .with_at(&thump, 0.03, 1.5)
        .with_at(&thump, 0.15, 1.0)
}

pub(super) fn springs_land() -> Tape {
    // Both wheels slap the ground, the springs go all the way in, and the chain and the
    // mudguards rattle after.
    let slap = Tape::noise(0.25, 7_131)
        .band(520.0, 0.5)
        .struck(0.0015, 0.026)
        .with(
            &Tape::ring(0.25, &[(118.0, 0.05, 1.0), (262.0, 0.03, 0.6)]),
            1.0,
        );
    let oil = Tape::noise(0.3, 7_132)
        .sweeping(|t| 2_300.0 - 3_800.0 * t, 1.4)
        .shaped(|t| (t / 0.05).min(1.0) * (-t / 0.07).exp());
    let link = Tape::ring(0.06, &[(2_150.0, 0.009, 1.0), (3_480.0, 0.006, 0.6)]);
    let mut out = Tape::blank(0.7)
        .with(&slap, 1.0)
        .with_at(&slap, 0.055, 0.8)
        .with_at(&oil, 0.05, 0.9);
    for (at, size) in scattered(0.28, 32.0, 7_133) {
        out = out.with_at(&link, 0.06 + at, (0.1 + 0.16 * size) * (1.0 - at * 2.5));
    }
    out
}
