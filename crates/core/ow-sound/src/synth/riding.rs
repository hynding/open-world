//! What is heard of a bus by who rides it, of what cars carry, and of the end of a timed try.

use super::lawns::word;
use crate::tape::{AH, EE, EH, OH, OO, Tape, scattered, wander};
use std::f32::consts::{PI, TAU};

pub(super) fn bus_doors() -> Tape {
    // Air into two cylinders, leaves of glass and rubber that fold, and a knock as they stop.
    let air = Tape::noise(1.2, 12_501)
        .band(2_900.0, 0.5)
        .shaped(|t| (t / 0.02).min(1.0) * (0.35 + 0.65 * (-t / 0.16).exp()) * (1.1 - t).max(0.0));
    let folds = Tape::noise(1.0, 12_502)
        .band(520.0, 0.8)
        .shaped(|t| (PI * t).sin().max(0.0));
    let stops = Tape::ring(0.3, &[(128.0, 0.05, 1.0), (345.0, 0.03, 0.8)]).with(
        &Tape::noise(0.3, 12_503)
            .band(900.0, 0.6)
            .struck(0.002, 0.02),
        1.4,
    );
    Tape::blank(1.5)
        .with(&air, 1.6)
        .with_at(&folds, 0.15, 0.4)
        .with_at(&stops, 1.02, 0.9)
        .with_at(&stops, 1.09, 0.5)
}

pub(super) fn stop_bell() -> Tape {
    // Somebody has pulled the cord: one clear "ding" over the driver.
    Tape::ring(
        1.1,
        &[
            (1_396.9, 0.28, 1.0),
            (2_794.0, 0.16, 0.35),
            (4_230.0, 0.07, 0.2),
        ],
    )
}

pub(super) fn fare_taken() -> Tape {
    // The reader by the driver takes a card: two short notes, the second higher.
    let note = |hz: f32| {
        Tape::tone(0.1, move |_| hz, &[1.0, 0.1, 0.3])
            .shaped(|t| (t / 0.004).min(1.0) * ((0.1 - t) / 0.02).clamp(0.0, 1.0))
    };
    Tape::blank(0.3)
        .with(&note(1_318.5), 0.9)
        .with_at(&note(1_760.0), 0.13, 1.0)
}

pub(super) fn next_stop() -> Tape {
    // Two notes, and a recorded voice out of the ceiling that says where the bus stops next.
    let note = |hz: f32| Tape::ring(0.8, &[(hz, 0.22, 1.0), (hz * 2.0, 0.1, 0.25)]);
    let said = [
        (0.24_f32, 0.02_f32, (EH, EH), 214.0_f32),
        (0.32, 0.18, (OH, OH), 206.0),
        (0.2, 0.02, (OH, EE), 222.0),
        (0.16, 0.02, (AH, EH), 212.0),
        (0.4, 0.0, (EE, OO), 190.0),
    ];
    let mut words = Tape::blank(1.9);
    let mut at_s = 0.0;
    for (number, (long_s, waits_s, mouths, hz)) in said.into_iter().enumerate() {
        let one = word(hz, 0.06, long_s, mouths, 0.25, 12_521 + number as u64);
        words = words.with_at(&one, at_s, 1.0);
        at_s += long_s + waits_s;
    }
    let ceiling = words.high(300.0).low(4_200.0).driven(1.3);
    Tape::blank(2.95)
        .with(&note(880.0), 0.6)
        .with_at(&note(698.5), 0.38, 0.6)
        .with_at(&ceiling, 1.05, 0.9)
}

pub(super) fn load_rattles() -> Tape {
    // Ladders, tools and poles that are tied down, but not tight: they knock at each joint in
    // the street.
    let seconds = 4.0;
    let knock = |hz: f32, seed: u64| {
        Tape::ring(
            0.15,
            &[
                (hz, 0.02, 1.0),
                (hz * 2.3, 0.014, 0.7),
                (hz * 4.4, 0.007, 0.4),
            ],
        )
        .with(
            &Tape::noise(0.15, seed)
                .band(hz * 2.0, 0.7)
                .struck(0.0006, 0.008),
            1.1,
        )
    };
    let (hollow, bright) = (knock(430.0, 12_531), knock(880.0, 12_532));
    let mut out = Tape::noise(seconds + 0.3, 12_533)
        .band(700.0, 0.6)
        .seamless(0.3)
        .shaped(|_| 0.02);
    for (at, size) in scattered(seconds, 3.4, 12_534) {
        // One bump, and what it shakes knocks a few times more.
        for bounce in 0..3 {
            let later = bounce as f32 * (0.05 + 0.03 * size);
            let loud = (0.35 + 0.65 * size) * 0.6_f32.powi(bounce);
            let of = if (bounce + (size * 10.0) as i32) % 2 == 0 {
                &hollow
            } else {
                &bright
            };
            out = out.round(of, at + later, loud);
        }
    }
    out
}

pub(super) fn straps_hum() -> Tape {
    // Flat straps over a roof in the wind: each flutters at a pitch of its own.
    let seconds = 4.0;
    let mut out = Tape::noise(seconds + 0.4, 12_541)
        .band(640.0, 0.5)
        .seamless(0.4)
        .shaped(|_| 0.25);
    for (strap, (waves, quick)) in [(1_240.0_f32, 5.0_f32), (1_660.0, 4.0), (2_480.0, 7.0)]
        .into_iter()
        .enumerate()
    {
        let seed = 12_542 + strap as u64;
        // A whole number of waves goes round.
        let sings = Tape::of(seconds, move |t| {
            let turn = TAU * waves / seconds * t;
            turn.sin() + 0.6 * (2.0 * turn).sin() + 0.4 * (3.0 * turn).sin()
        });
        out = out.with(
            &sings.shaped(move |t| wander(t, seconds, quick, seed).powi(2)),
            0.3 - 0.06 * strap as f32,
        );
    }
    out
}

pub(super) fn medal_won() -> Tape {
    // Four notes up, as on two horns, and the last one held.
    let horn = |hz: f32, long_s: f32| {
        Tape::tone(
            long_s,
            move |t| hz * (1.0 - 0.02 * (-t / 0.02).exp()),
            &[1.0, 0.8, 0.6, 0.4, 0.25, 0.15, 0.08],
        )
        .shaped(move |t| {
            (t / 0.015).min(1.0)
                * (0.7 + 0.3 * (-t / 0.08).exp())
                * ((long_s - t) / 0.06).clamp(0.0, 1.0)
        })
    };
    let mut out = Tape::blank(1.55);
    for (hz, at_s, long_s) in [
        (392.0_f32, 0.0_f32, 0.15_f32),
        (523.3, 0.16, 0.15),
        (659.3, 0.32, 0.15),
        (784.0, 0.48, 1.0),
    ] {
        out =
            out.with_at(&horn(hz, long_s), at_s, 0.6)
                .with_at(&horn(hz * 0.75, long_s), at_s, 0.3);
    }
    out.low(5_200.0)
}

pub(super) fn try_is_over() -> Tape {
    // Two low notes down: nothing is lost but the time.
    let note = |hz: f32, long_s: f32| {
        Tape::tone(long_s, move |_| hz, &[1.0, 0.5, 0.35, 0.15, 0.08])
            .shaped(move |t| (t / 0.01).min(1.0) * (-t / (long_s * 0.45)).exp())
    };
    Tape::blank(0.85)
        .with(&note(329.6, 0.35), 0.9)
        .with_at(&note(246.9, 0.6), 0.22, 1.0)
        .shaped(|t| ((0.85 - t) / 0.1).clamp(0.0, 1.0))
}
