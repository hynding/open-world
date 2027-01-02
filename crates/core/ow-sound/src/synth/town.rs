//! What is heard of a town that changes and looks after itself: fire stations, warnings, cars
//! that go quiet, holes in the road, shops being fitted out and people asleep.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::{PI, TAU};

pub(super) fn station_tones() -> Tape {
    // Two long notes over the loudspeakers of the station, and a buzz to get everybody up.
    let note = |hz: f32, seconds: f32| {
        Tape::tone(seconds, move |_| hz, &[1.0, 0.22, 0.12])
            .shaped(move |t| (t / 0.015).min(1.0) * ((seconds - t) / 0.03).clamp(0.0, 1.0))
    };
    let buzz = Tape::tone(
        0.75,
        |_| 235.0,
        &[0.6, 0.5, 1.0, 0.4, 0.8, 0.3, 0.5, 0.2, 0.3],
    )
    .shaped(|t| (t / 0.01).min(1.0) * ((0.75 - t) / 0.04).clamp(0.0, 1.0));
    Tape::blank(2.9)
        .with(&note(634.0, 0.85), 1.0)
        .with_at(&note(882.0, 1.05), 0.88, 1.0)
        .with_at(&buzz, 2.05, 0.5)
}

pub(super) fn bay_door() -> Tape {
    // Slats of steel that roll up on a drum, the chain of the motor, and the stop at the end.
    let seconds = 3.4;
    let runs = move |t: f32| (t / 0.25).min(1.0) * ((3.1 - t) / 0.2).clamp(0.0, 1.0);
    let motor = Tape::tone(seconds, |_| 92.0, &[0.5, 1.0, 0.8, 0.6, 0.35, 0.3]).shaped(runs);
    let rolls = Tape::noise(seconds, 5_101).band(480.0, 0.5).shaped(runs);
    let slat = Tape::ring(
        0.14,
        &[
            (265.0, 0.03, 1.0),
            (610.0, 0.022, 0.9),
            (1_420.0, 0.012, 0.6),
        ],
    );
    let stop = Tape::ring(
        0.3,
        &[(98.0, 0.07, 1.0), (233.0, 0.05, 0.9), (700.0, 0.02, 0.5)],
    );
    let mut out = motor.shaped(|_| 0.25).with(&rolls, 0.9);
    for slat_no in 0..17 {
        let loud = 0.55 - 0.12 * (slat_no % 3) as f32;
        out = out.with_at(&slat, 0.2 + 0.168 * slat_no as f32, loud);
    }
    out.with_at(&stop, 3.06, 0.9)
}

pub(super) fn puddle() -> Tape {
    // A wheel that throws the water of a hole aside, and the drops that come down.
    let seconds = 0.9;
    let sheet = Tape::noise(seconds, 5_111)
        .sweeping(|t| 750.0 + 1_300.0 * (-t / 0.12).exp(), 0.9)
        .low(3_200.0)
        .shaped(|t| (t / 0.02).min(1.0) * (-t / 0.13).exp());
    let thump = Tape::ring(0.15, &[(150.0, 0.03, 1.0), (290.0, 0.02, 0.5)]);
    let mut out = sheet.with(&thump, 0.35);
    for (at, size) in scattered(0.55, 34.0, 5_112) {
        let hz = 1_100.0 + 1_900.0 * size;
        let drop = Tape::ring(0.05, &[(hz, 0.007, 1.0)]);
        out = out.with_at(&drop, 0.2 + at, 0.16 * (1.0 - at));
    }
    out
}

/// How long the siren of a coast is, in seconds: it is said anew after one less, so that its
/// turns go over into each other.
const WAILS_S: f32 = 7.0;

pub(super) fn coast_siren() -> Tape {
    // Two rotors with other numbers of teeth, which wind up and run down together.
    let hz = |t: f32| 265.0 + 190.0 * (PI * (t / WAILS_S)).sin().max(0.0).powf(0.7);
    let low = Tape::tone(WAILS_S, hz, &[1.0, 0.5, 0.45, 0.2, 0.16, 0.08]);
    let high = Tape::tone(WAILS_S, move |t| hz(t) * 1.2, &[1.0, 0.4, 0.35, 0.15]);
    low.with(&high, 0.8)
        .shaped(|t| ((t / 0.9).min(1.0) * ((WAILS_S - t) / 1.2).min(1.0)).max(0.0))
}

pub(super) fn chirp() -> Tape {
    // A car that says its alarm is off: two short ones.
    let one = Tape::tone(0.07, |t| 1_950.0 + 1_500.0 * t, &[1.0, 0.3, 0.2])
        .shaped(|t| (t / 0.004).min(1.0) * ((0.07 - t) / 0.012).clamp(0.0, 1.0));
    Tape::blank(0.3).with(&one, 1.0).with_at(&one, 0.15, 1.0)
}

pub(super) fn fitting_out() -> Tape {
    // Somebody who nails shelves up, saws a board, and drills: one after the other, all day.
    let seconds = 12.0;
    let room = Tape::noise(seconds + 0.5, 5_121)
        .band(420.0, 0.5)
        .seamless(0.5)
        .shaped(|t| 0.05 + 0.03 * wander(t, 12.0, 3.0, 5_122));
    let nail = Tape::ring(
        0.2,
        &[
            (340.0, 0.03, 1.0),
            (760.0, 0.02, 0.8),
            (2_350.0, 0.012, 0.5),
        ],
    )
    .with(
        &Tape::noise(0.2, 5_123)
            .band(1_400.0, 0.6)
            .struck(0.0008, 0.01),
        0.7,
    );
    let mut out = room;
    // A nail goes in with four blows, each of them higher than the one before.
    for first_s in [0.3, 2.3, 9.9] {
        for blow in 0..4 {
            out = out.round(&nail, first_s + 0.38 * blow as f32, 0.7 + 0.1 * blow as f32);
        }
    }
    for stroke in 0..7 {
        let long = if stroke % 2 == 0 { 0.26 } else { 0.22 };
        let hz = if stroke % 2 == 0 { 1_500.0 } else { 2_000.0 };
        let saw = Tape::noise(long, 5_130 + stroke)
            .band(hz, 0.9)
            .shaped(move |t| (PI * t / long).sin().max(0.0) * (0.6 + 0.4 * (TAU * 85.0 * t).sin()));
        out = out.round(&saw, 4.3 + 0.3 * stroke as f32, 0.75);
    }
    let drill = Tape::tone(
        1.7,
        |t| 290.0 + 210.0 * (t / 0.25).min(1.0) - 60.0 * (t / 1.7),
        &[1.0, 0.7, 0.5, 0.4, 0.3, 0.2],
    )
    .with(&Tape::noise(1.7, 5_141).band(2_400.0, 0.8), 0.9)
    .shaped(|t| (t / 0.06).min(1.0) * ((1.7 - t) / 0.12).clamp(0.0, 1.0));
    out.round(&drill, 7.3, 0.16)
}

pub(super) fn snore() -> Tape {
    // In through the nose, with a palate that flaps, and out again more quietly.
    let seconds = 3.0;
    let flaps = Tape::tone(
        1.2,
        |t| 58.0 + 14.0 * t,
        &[0.7, 0.9, 1.0, 1.0, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2],
    )
    .band(360.0, 0.8)
    .shaped(|t| (PI * t / 1.2).sin().max(0.0).powf(0.7));
    let draws = Tape::noise(1.2, 5_151)
        .band(700.0, 0.7)
        .shaped(|t| (PI * t / 1.2).sin().max(0.0));
    let sighs = Tape::noise(1.3, 5_152)
        .band(520.0, 0.5)
        .shaped(|t| (t / 0.15).min(1.0) * (-t / 0.4).exp());
    Tape::blank(seconds)
        .with_at(&flaps, 0.05, 1.0)
        .with_at(&draws, 0.05, 0.5)
        .with_at(&sighs, 1.55, 0.35)
}

pub(super) fn rip_current() -> Tape {
    // Water that runs out through the breakers: a steady rush, and small waves that stand up
    // against it and slap over.
    let seconds = 6.0;
    let rush = Tape::noise(seconds + 0.5, 5_161)
        .band(720.0, 0.45)
        .seamless(0.5)
        .shaped(move |t| 0.55 + 0.35 * wander(t, seconds, 2.0, 5_162));
    let mut out = rush;
    for (number, (at, size)) in scattered(seconds, 3.2, 5_163).into_iter().enumerate() {
        let hz = 420.0 + 700.0 * size;
        let slap = Tape::noise(0.3, 5_170 + number as u64)
            .band(hz, 1.1)
            .shaped(|t| (t / 0.03).min(1.0) * (-t / 0.07).exp());
        out = out.round(&slap, at, 0.9 + 1.1 * size);
    }
    out
}
