//! What is heard of soccer and baseball: feet and bats on balls, gloves, nets, and people who
//! call across a field.

use crate::tape::{AH, EE, EH, OH, Tape, scattered};
use std::f32::consts::{PI, TAU};

pub(super) fn foot_kick() -> Tape {
    // A boot into a ball full of air: the skin gives, and the air in it rings once.
    Tape::ring(
        0.24,
        &[(128.0, 0.03, 1.0), (262.0, 0.026, 0.9), (610.0, 0.01, 0.4)],
    )
    .with(
        &Tape::noise(0.24, 11_501)
            .band(1_050.0, 0.6)
            .struck(0.0012, 0.011),
        14.0,
    )
}

pub(super) fn gloves_hold() -> Tape {
    // Padded palms close round a ball, and somebody lands on grass with it.
    let clap = Tape::noise(0.2, 11_511)
        .band(900.0, 0.5)
        .struck(0.002, 0.018)
        .with(&Tape::ring(0.2, &[(185.0, 0.02, 1.0)]), 0.2);
    let lands = Tape::noise(0.35, 11_512).low(360.0).struck(0.01, 0.05);
    let slides = Tape::noise(0.35, 11_513)
        .band(2_300.0, 0.5)
        .shaped(|t| (PI * t / 0.35).sin() * (-t / 0.15).exp());
    Tape::blank(0.7)
        .with(&clap, 1.0)
        .with_at(&lands, 0.16, 1.2)
        .with_at(&slides, 0.18, 0.35)
}

pub(super) fn net_catches() -> Tape {
    // Cord that runs out against a ball and drops back against its posts.
    let rush = Tape::noise(0.85, 11_521)
        .low(3_600.0)
        .sweeping(|t| 3_400.0 - 2_600.0 * (t / 0.5).min(1.0), 0.8)
        .shaped(|t| (t / 0.03).min(1.0) * (-t / 0.14).exp());
    let knot = Tape::noise(0.015, 11_522)
        .band(2_200.0, 0.9)
        .struck(0.0005, 0.003);
    let post = Tape::ring(
        0.3,
        &[
            (540.0, 0.05, 1.0),
            (1_310.0, 0.035, 0.6),
            (2_450.0, 0.02, 0.3),
        ],
    );
    let mut out = rush.with_at(&post, 0.1, 0.12);
    for (at, size) in scattered(0.5, 60.0, 11_523) {
        out = out.with_at(&knot, 0.05 + at, 0.3 * size);
    }
    out
}

pub(super) fn ball_on_grass() -> Tape {
    // Turf takes most of it: a short low thump and a brush of blades.
    Tape::ring(0.2, &[(112.0, 0.022, 1.0), (236.0, 0.014, 0.6)]).with(
        &Tape::noise(0.2, 11_531)
            .band(1_500.0, 0.5)
            .struck(0.003, 0.018),
        4.0,
    )
}

pub(super) fn wants_ball() -> Tape {
    // "Here! Here!", thrown across a field by somebody who runs.
    let word = |long_s: f32, hz: f32, seed: u64| {
        Tape::voice(
            long_s,
            move |t| hz * (1.0 + 0.28 * (PI * t / long_s).sin()),
            (EE, EH),
            0.35,
            seed,
        )
        .shaped(move |t| (t / 0.02).min(1.0) * ((long_s - t) / 0.08).clamp(0.0, 1.0))
    };
    Tape::blank(0.85)
        .with(&word(0.26, 262.0, 11_541), 0.85)
        .with_at(&word(0.38, 290.0, 11_542), 0.38, 1.0)
        .driven(1.4)
}

pub(super) fn bat_cracks() -> Tape {
    // Ash against a hard ball for a thousandth of a second: a crack, and the two bends of the
    // bat that hum after it.
    let crack = Tape::noise(0.5, 11_551)
        .band(2_500.0, 0.45)
        .struck(0.0003, 0.0055);
    let wood = Tape::ring(
        0.5,
        &[
            (172.0, 0.04, 0.2),
            (585.0, 0.022, 0.4),
            (1_180.0, 0.018, 1.0),
            (2_150.0, 0.009, 0.8),
        ],
    );
    // It comes back from the far side of the field.
    let echo = Tape::noise(0.2, 11_552)
        .band(1_500.0, 0.7)
        .struck(0.006, 0.03);
    crack
        .shaped(|t| 9.0 * (1.0 - t).max(0.0))
        .with(&wood, 1.0)
        .with_at(&echo, 0.24, 0.1)
}

pub(super) fn mitt_pops() -> Tape {
    // A ball into the pocket of an oiled leather glove.
    Tape::ring(0.22, &[(232.0, 0.014, 1.0), (505.0, 0.01, 0.8)]).with(
        &Tape::noise(0.22, 11_561)
            .band(1_450.0, 0.6)
            .struck(0.0008, 0.012),
        7.0,
    )
}

pub(super) fn bat_swings() -> Tape {
    // Nothing but air: it rises as the bat comes round and is gone.
    Tape::noise(0.36, 11_571)
        .sweeping(|t| 420.0 + 1_250.0 * (PI * t / 0.36).sin().powi(2), 1.8)
        .shaped(|t| (PI * t / 0.36).sin().powi(3))
}

pub(super) fn umpire_calls() -> Tape {
    // One word from deep in the chest, held, and a short one after it.
    let (long_s, short_s) = (0.55, 0.26);
    let first = Tape::voice(
        long_s,
        move |t| 138.0 + 42.0 * (PI * t / long_s).sin() + 3.0 * (TAU * 23.0 * t).sin(),
        (AH, EE),
        0.4,
        11_581,
    )
    .shaped(move |t| (t / 0.03).min(1.0) * ((long_s - t) / 0.1).clamp(0.0, 1.0));
    let hiss = Tape::noise(0.09, 11_582)
        .band(4_000.0, 0.8)
        .shaped(|t| (PI * t / 0.09).sin());
    let second = Tape::voice(short_s, |t| 172.0 - 130.0 * t, (OH, AH), 0.35, 11_583)
        .shaped(move |t| (t / 0.015).min(1.0) * ((short_s - t) / 0.08).clamp(0.0, 1.0));
    Tape::blank(1.05)
        .with(&hiss, 0.3)
        .with_at(&first, 0.07, 1.0)
        .with_at(&second, 0.74, 0.8)
        .driven(1.8)
}
