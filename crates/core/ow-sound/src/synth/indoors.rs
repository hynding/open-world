//! What is heard in buildings: lifts, doors between rooms, steps on a floor and machines that
//! wash.

use crate::tape::{Tape, wander};
use std::f32::consts::{PI, TAU};

/// How long the sound of a lift that runs lasts, in seconds: a little more than the second after
/// which it is said anew, so that one lies over the end of the other.
const RUNS_S: f32 = 1.25;

pub(super) fn lift_motor() -> Tape {
    // The hum of the motor over the shaft, and the shoes of the cabin along its rails.
    let motor = Tape::tone(RUNS_S, |_| 98.0, &[0.6, 1.0, 0.7, 0.55, 0.4, 0.25, 0.2]);
    let whine = Tape::tone(RUNS_S, |_| 588.0, &[1.0, 0.3]);
    let shoes = Tape::noise(RUNS_S, 4_001)
        .band(420.0, 0.5)
        .shaped(|t| 0.8 + 0.2 * (TAU * 6.0 * t).sin());
    motor
        .with(&whine, 0.12)
        .with(&shoes, 0.8)
        .shaped(|t| ((t / 0.12).min(1.0) * ((RUNS_S - t) / 0.25).min(1.0)).max(0.0))
}

pub(super) fn lift_doors() -> Tape {
    // Two leaves that roll along their sill for as long as they take, and come to rest.
    let seconds = 1.3;
    let rolls = Tape::noise(seconds, 4_011)
        .band(480.0, 0.5)
        .with(&Tape::noise(seconds, 4_012).band(1_500.0, 1.2), 0.45)
        .shaped(|t| (PI * (t / 1.12).min(1.0)).sin().max(0.0).powf(0.6));
    let rests = Tape::ring(0.2, &[(150.0, 0.035, 1.0), (390.0, 0.022, 0.7)]);
    let latch = Tape::ring(0.08, &[(1_250.0, 0.008, 1.0), (2_300.0, 0.005, 0.5)]);
    Tape::blank(seconds)
        .with(&latch, 0.4)
        .with(&rolls, 0.8)
        .with_at(&rests, 1.08, 0.8)
}

pub(super) fn lift_bell() -> Tape {
    // One soft bar that tells which floor has come.
    Tape::ring(
        1.5,
        &[
            (880.0, 0.36, 1.0),
            (1_760.0, 0.18, 0.3),
            (2_430.0, 0.07, 0.2),
        ],
    )
    .shaped(|t| (t / 0.003).min(1.0) * ((1.5 - t) / 0.3).clamp(0.0, 1.0))
}

pub(super) fn lift_alarm() -> Tape {
    // The bell on the roof of the cabin, for as long as somebody leans on the button.
    let blow = Tape::ring(
        0.3,
        &[
            (1_420.0, 0.09, 1.0),
            (2_310.0, 0.07, 0.7),
            (3_900.0, 0.03, 0.35),
        ],
    );
    let (seconds, blows) = (1.6, 22);
    let mut out = Tape::blank(seconds);
    for one in 0..blows {
        out = out.with_at(&blow, one as f32 * 0.06, 0.5);
    }
    out.shaped(move |t| ((seconds - t) / 0.2).clamp(0.0, 1.0))
}

pub(super) fn room_door() -> Tape {
    // The handle and its latch, hinges that want oil, and the leaf against its stop.
    let latch = Tape::ring(
        0.09,
        &[
            (740.0, 0.012, 1.0),
            (1_620.0, 0.008, 0.8),
            (2_700.0, 0.004, 0.4),
        ],
    );
    let hinges = Tape::noise(0.5, 4_021)
        .sweeping(|t| 560.0 + 420.0 * (PI * t / 0.5).sin(), 14.0)
        .shaped(|t| (PI * t / 0.5).sin().max(0.0));
    let stop = Tape::ring(0.2, &[(135.0, 0.04, 1.0), (310.0, 0.025, 0.7)]).with(
        &Tape::noise(0.2, 4_022).band(500.0, 0.6).struck(0.002, 0.02),
        0.5,
    );
    Tape::blank(0.9)
        .with(&latch, 0.8)
        .with_at(&latch, 0.07, 0.5)
        .with_at(&hinges, 0.12, 2.4)
        .with_at(&stop, 0.62, 0.6)
}

pub(super) fn step_floor() -> Tape {
    // A sole on boards laid on joists, or on tiles: harder than earth and less hollow than a pier.
    let heel = Tape::ring(
        0.18,
        &[
            (190.0, 0.022, 1.0),
            (420.0, 0.014, 0.7),
            (980.0, 0.006, 0.4),
        ],
    )
    .with(
        &Tape::noise(0.18, 4_031)
            .band(900.0, 0.6)
            .struck(0.0012, 0.01),
        0.7,
    );
    let toe = Tape::noise(0.12, 4_032)
        .band(1_300.0, 0.7)
        .struck(0.003, 0.012);
    Tape::blank(0.24).with(&heel, 1.0).with_at(&toe, 0.07, 0.35)
}

pub(super) fn washer() -> Tape {
    // The drum turns the wash over and over, water slaps in it, and the motor changes its way.
    let seconds = 6.0;
    let turns = 9.0;
    let motor = Tape::of(seconds, |t| {
        [(110.0, 1.0), (220.0, 0.7), (330.0, 0.4), (550.0, 0.15)]
            .iter()
            .map(|(hz, loud)| (TAU * hz * t).sin() * loud)
            .sum()
    });
    let slosh = Tape::noise(seconds + 0.4, 4_041)
        .band(520.0, 0.6)
        .seamless(0.4)
        .shaped(move |t| {
            let lifts = 0.5 - 0.5 * (TAU * turns * t / seconds).cos();
            lifts.powi(3) * (0.7 + 0.3 * wander(t, seconds, 4.0, 4_042))
        });
    let falls = Tape::noise(0.3, 4_043).low(260.0).struck(0.01, 0.06);
    let mut out = motor.shaped(|_| 0.16).with(&slosh, 1.4);
    for turn in 0..turns as usize {
        out = out.round(&falls, (turn as f32 + 0.62) * seconds / turns, 1.1);
    }
    out
}
