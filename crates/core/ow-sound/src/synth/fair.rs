//! The pier: its rides, its organ, its games. And the sounds of lists and
//! money, which are played to one player alone.

use crate::tape::{Tape, wander};
use std::f32::consts::TAU;

pub(super) fn lift() -> Tape {
    // The catch that would hold the train drops over tooth after tooth.
    let seconds = 2.0;
    let teeth = 15;
    let mut out = Tape::noise(seconds + 0.2, 1_001)
        .band(380.0, 0.7)
        .seamless(0.2)
        .shaped(|_| 0.12);
    let motor = Tape::of(seconds, |t| {
        (TAU * 118.0 * t).sin() + 0.6 * (TAU * 236.0 * t).sin() + 0.3 * (TAU * 354.0 * t).sin()
    });
    out = out.with(&motor, 0.06);
    let clack = Tape::ring(
        0.1,
        &[
            (480.0, 0.014, 0.8),
            (1_240.0, 0.012, 1.0),
            (2_380.0, 0.008, 0.7),
        ],
    )
    .with(
        &Tape::noise(0.1, 1_002)
            .band(2_200.0, 0.7)
            .struck(0.0006, 0.005),
        0.8,
    );
    for tooth in 0..teeth {
        let loud = if tooth % 2 == 0 { 1.0 } else { 0.8 };
        out = out.round(&clack, tooth as f32 * seconds / teeth as f32, loud);
    }
    out
}

pub(super) fn bell() -> Tape {
    // The partials a bell is tuned to: its hum an octave under what one hears it as, the minor
    // third that makes it sound like a bell, the fifth, the octave and those over it. The higher
    // they are the sooner they die away, and each is two that beat, for no bell is quite round.
    let seconds = 7.0;
    let heard_hz = 311.0;
    let partials = [
        (0.5, 3.4, 0.55),
        (1.0, 2.2, 0.8),
        (1.19, 1.7, 0.75),
        (1.5, 1.1, 0.35),
        (2.0, 1.2, 1.0),
        (2.51, 0.7, 0.4),
        (3.01, 0.55, 0.45),
        (4.1, 0.32, 0.35),
        (5.4, 0.18, 0.22),
    ];
    let modes: Vec<_> = partials
        .iter()
        .flat_map(|(times, dies_s, loud)| {
            let hz = heard_hz * times;
            [(hz, *dies_s, *loud), (hz * 1.0021, *dies_s, *loud * 0.5)]
        })
        .collect();
    Tape::ring(seconds, &modes)
        .with(
            // The clapper.
            &Tape::noise(seconds, 1_015)
                .band(1_900.0, 0.8)
                .struck(0.001, 0.012),
            0.5,
        )
        .shaped(|t| ((seconds - t) / 0.8).min(1.0))
}

pub(super) fn coaster() -> Tape {
    // Wheels on steel tube, and the steel answering.
    let seconds = 3.0;
    Tape::noise(seconds + 0.4, 1_011)
        .band(340.0, 0.6)
        .with(&Tape::noise(seconds + 0.4, 1_012).band(760.0, 3.0), 0.9)
        .with(&Tape::noise(seconds + 0.4, 1_013).band(1_900.0, 1.0), 0.25)
        .with(&Tape::noise(seconds + 0.4, 1_014).low(120.0), 0.6)
        .seamless(0.4)
        .shaped(|t| {
            // Over a joint four times a second.
            let joint = (t * 12.0 / seconds).fract();
            0.65 + 0.6 * (-joint * 9.0).exp() + 0.2 * wander(t, seconds, 3.0, 1_011)
        })
}

pub(super) fn big_wheel() -> Tape {
    let seconds = 5.0;
    let motor = Tape::of(seconds, |t| {
        [(120.0, 1.0), (180.0, 0.5), (240.0, 0.6), (480.0, 0.25)]
            .iter()
            .map(|(hz, loud)| (TAU * hz * t).sin() * loud)
            .sum()
    });
    let creak = Tape::noise(0.8, 1_021)
        .sweeping(|t| 520.0 + 240.0 * t, 9.0)
        .shaped(|t| (t / 0.2).min(1.0) * (1.0 - t / 0.8));
    motor
        .with(
            &Tape::noise(seconds + 0.4, 1_022)
                .band(260.0, 0.6)
                .seamless(0.4),
            1.4,
        )
        .round(&creak, 1.1, 5.0)
        .round(&creak, 3.7, 3.5)
}

/// How high a key of a piano is, counted from middle C, in hertz.
pub(super) fn key(from_middle_c: i32) -> f32 {
    261.626 * 2.0_f32.powf(from_middle_c as f32 / 12.0)
}

/// One pipe of the organ.
fn pipe(from_middle_c: i32, seconds: f32) -> Tape {
    let hz = key(from_middle_c);
    Tape::tone(
        seconds,
        move |t| hz * (1.0 + 0.004 * (TAU * 5.5 * t).sin()),
        &[1.0, 0.45, 0.3, 0.12, 0.1, 0.04],
    )
    .shaped(move |t| (t / 0.012).min(1.0) * ((seconds - t) / 0.04).clamp(0.0, 1.0))
}

pub(super) fn organ() -> Tape {
    // A waltz made up for this carousel: sixteen bars that go round. Each
    // bar is its bass, its chord, and its tune as keys and beats.
    const BEAT_S: f32 = 0.36;
    type Bar = (i32, [i32; 3], &'static [(i32, f32)]);
    const G: [i32; 3] = [-1, 2, 7];
    const C: [i32; 3] = [0, 4, 7];
    const D7: [i32; 3] = [0, 2, 6];
    const E_MINOR: [i32; 3] = [-1, 4, 7];
    const BARS: [Bar; 16] = [
        (-17, G, &[(14, 2.0), (11, 1.0)]),
        (-22, G, &[(14, 1.0), (16, 1.0), (14, 1.0)]),
        (-12, C, &[(12, 2.0), (16, 1.0)]),
        (-17, C, &[(19, 3.0)]),
        (-22, D7, &[(18, 1.0), (16, 1.0), (14, 1.0)]),
        (-15, D7, &[(12, 2.0), (9, 1.0)]),
        (-17, G, &[(11, 1.0), (14, 1.0), (19, 1.0)]),
        (-22, G, &[(14, 3.0)]),
        (-20, E_MINOR, &[(16, 2.0), (19, 1.0)]),
        (-13, E_MINOR, &[(23, 2.0), (19, 1.0)]),
        (-12, C, &[(24, 1.0), (23, 1.0), (21, 1.0)]),
        (-17, C, &[(19, 2.0), (16, 1.0)]),
        (-22, D7, &[(14, 1.0), (18, 1.0), (21, 1.0)]),
        (-15, D7, &[(24, 1.0), (21, 1.0), (18, 1.0)]),
        (-17, G, &[(19, 2.0), (14, 0.5), (16, 0.5)]),
        (-17, G, &[(19, 2.0), (18, 1.0)]),
    ];
    let mut out = Tape::blank(BARS.len() as f32 * 3.0 * BEAT_S);
    let tap = Tape::noise(0.05, 1_031)
        .band(5_200.0, 1.0)
        .struck(0.001, 0.01);
    for (bar, (bass, chord, tune)) in BARS.into_iter().enumerate() {
        let start = bar as f32 * 3.0 * BEAT_S;
        out = out.round(&pipe(bass, BEAT_S * 0.9), start, 0.9);
        for beat in [1.0, 2.0] {
            let at = start + beat * BEAT_S;
            for note in chord {
                out = out.round(&pipe(note, BEAT_S * 0.55), at, 0.24);
            }
            out = out.round(&tap, at, 0.5);
        }
        let mut at = start;
        for (note, beats) in tune {
            let held = beats * BEAT_S;
            out = out.round(&pipe(*note, held * 0.94), at, 0.75);
            out = out.round(&pipe(note + 12, held * 0.94), at, 0.2);
            at += held;
        }
    }
    out
}

/// One tooth of a music box, as a small loudspeaker gives it.
fn tooth(from_middle_c: i32, dies_s: f32) -> Tape {
    let hz = key(from_middle_c);
    Tape::ring(
        dies_s * 4.0,
        &[
            (hz, dies_s, 1.0),
            (hz * 2.0, dies_s * 0.6, 0.35),
            (hz * 5.4, dies_s * 0.2, 0.16),
        ],
    )
}

pub(super) fn chimes() -> Tape {
    // A march made up for the ice cream truck: sixteen bars of two beats that go round, each
    // its bass, its chord, and its tune as keys and half beats.
    const HALF_S: f32 = 0.21;
    type Bar = (i32, [i32; 2], &'static [(i32, u8)]);
    const C: [i32; 2] = [16, 19];
    const F: [i32; 2] = [17, 21];
    const G7: [i32; 2] = [17, 19];
    const BARS: [Bar; 16] = [
        (0, C, &[(24, 1), (28, 1), (31, 2)]),
        (7, C, &[(28, 1), (31, 1), (36, 2)]),
        (5, F, &[(33, 1), (36, 1), (33, 1), (29, 1)]),
        (0, C, &[(31, 3), (28, 1)]),
        (7, G7, &[(29, 1), (26, 1), (29, 2)]),
        (0, C, &[(28, 1), (24, 1), (28, 2)]),
        (2, G7, &[(26, 1), (28, 1), (29, 1), (33, 1)]),
        (7, G7, &[(31, 4)]),
        (0, C, &[(24, 1), (28, 1), (31, 2)]),
        (7, C, &[(28, 1), (31, 1), (36, 2)]),
        (5, F, &[(38, 1), (36, 1), (33, 1), (36, 1)]),
        (0, C, &[(31, 3), (28, 1)]),
        (5, F, &[(29, 1), (33, 1), (36, 1), (33, 1)]),
        (0, C, &[(31, 1), (28, 1), (24, 2)]),
        (7, G7, &[(26, 1), (29, 1), (28, 1), (26, 1)]),
        (0, C, &[(24, 4)]),
    ];
    let mut out = Tape::blank(BARS.len() as f32 * 4.0 * HALF_S);
    for (bar, (bass, chord, tune)) in BARS.into_iter().enumerate() {
        let start = bar as f32 * 4.0 * HALF_S;
        out = out.round(&tooth(bass, 0.3), start, 0.5);
        for note in chord {
            out = out.round(&tooth(note, 0.16), start + 2.0 * HALF_S, 0.22);
        }
        let mut at = start;
        for (note, halves) in tune {
            out = out.round(&tooth(*note, 0.34), at, 0.8);
            at += f32::from(*halves) * HALF_S;
        }
    }
    out
}

pub(super) fn whistle() -> Tape {
    // The pea goes round inside it and chops the note.
    Tape::tone(
        0.75,
        |t| 2_950.0 + 90.0 * (TAU * 38.0 * t).sin(),
        &[1.0, 0.1],
    )
    .shaped(|t| {
        let chopped = 0.62 + 0.38 * (TAU * 38.0 * t).sin();
        (t / 0.02).min(1.0) * ((0.75 - t) / 0.05).min(1.0) * chopped
    })
    .with(&Tape::noise(0.75, 1_041).band(3_000.0, 1.0), 0.08)
}

pub(super) fn beep() -> Tape {
    Tape::tone(0.16, |_| 780.0, &[1.0, 0.25, 0.08])
        .shaped(|t| (t / 0.01).min(1.0) * ((0.16 - t) / 0.03).min(1.0))
}

pub(super) fn prize_bell() -> Tape {
    // A hand bell shaken: strokes close together, each ringing into the next.
    let stroke = Tape::ring(
        1.1,
        &[
            (1_480.0, 0.32, 1.0),
            (2_960.0, 0.2, 0.55),
            (4_440.0, 0.09, 0.3),
            (6_200.0, 0.04, 0.15),
        ],
    );
    let mut bell = Tape::blank(1.7);
    for (number, level) in [1.0, 0.8, 0.95, 0.75, 0.9].into_iter().enumerate() {
        bell = bell.with_at(&stroke, 0.13 * number as f32, level);
    }
    bell.shaped(|t| ((1.7 - t) / 0.2).clamp(0.0, 1.0))
}

pub(super) fn game_blip() -> Tape {
    Tape::tone(
        0.09,
        |t| if t < 0.045 { 880.0 } else { 1_320.0 },
        &[1.0, 0.0, 0.33, 0.0, 0.2],
    )
    .shaped(|t| (t / 0.004).min(1.0) * ((0.09 - t) / 0.02).clamp(0.0, 1.0))
}

pub(super) fn game_lost() -> Tape {
    Tape::tone(
        0.6,
        |t| 620.0 * (1.0 - 0.18 * (t / 0.12).floor()).max(0.3),
        &[1.0, 0.0, 0.33, 0.0, 0.2],
    )
    .shaped(|t| (t / 0.005).min(1.0) * ((0.6 - t) / 0.1).clamp(0.0, 1.0))
}

pub(super) fn balloon_pop() -> Tape {
    Tape::noise(0.12, 1_077)
        .band(1_500.0, 0.4)
        .struck(0.0006, 0.012)
        .with(&Tape::ring(0.12, &[(1_100.0, 0.012, 1.0)]), 0.4)
}

pub(super) fn arcade_tune() -> Tape {
    // Two voices of a small chip, as square as they come: a bass that hops and a run over it.
    const NOTE_S: f32 = 0.125;
    const RUN: [i32; 14] = [12, 16, 19, 24, 19, 16, 14, 17, 21, 26, 21, 17, 19, 24];
    const BASS: [i32; 7] = [0, 12, 0, 5, 17, 5, 7];
    let chip = |from_middle_c: i32, seconds: f32| {
        let hz = key(from_middle_c);
        Tape::tone(seconds, move |_| hz, &[1.0, 0.0, 0.33, 0.0, 0.2, 0.0, 0.14]).shaped(move |t| {
            (t / 0.004).min(1.0)
                * (1.0 - 0.6 * t / seconds)
                * ((seconds - t) / 0.02).clamp(0.0, 1.0)
        })
    };
    let mut out = Tape::blank(NOTE_S * RUN.len() as f32 + 0.3);
    for (number, note) in RUN.into_iter().enumerate() {
        let last = number + 1 == RUN.len();
        let seconds = if last { 3.0 * NOTE_S } else { 0.9 * NOTE_S };
        out = out.with_at(&chip(note, seconds), number as f32 * NOTE_S, 0.7);
    }
    for (number, note) in BASS.into_iter().enumerate() {
        out = out.with_at(
            &chip(note - 12, 1.6 * NOTE_S),
            number as f32 * 2.0 * NOTE_S,
            0.5,
        );
    }
    out
}

pub(super) fn ball_rolls() -> Tape {
    // A ball of wood on a lane of boards: it rumbles, and ticks over the joints.
    let seconds = 1.2;
    let joint = Tape::ring(0.08, &[(310.0, 0.014, 1.0), (640.0, 0.008, 0.6)]);
    let mut out = Tape::noise(seconds, 1_081)
        .band(240.0, 0.8)
        .with(&Tape::noise(seconds, 1_082).band(620.0, 1.2), 0.5)
        .shaped(|t| {
            (t / 0.03).min(1.0)
                * ((seconds - t) / 0.35).clamp(0.0, 1.0)
                * (0.8 + 0.2 * (TAU * 11.0 * t).sin())
        });
    for number in 0..5 {
        out = out.with_at(&joint, 0.05 + number as f32 * 0.21, 0.5);
    }
    out
}

pub(super) fn tick() -> Tape {
    Tape::ring(0.05, &[(1_700.0, 0.006, 1.0), (2_600.0, 0.004, 0.5)])
}

pub(super) fn open() -> Tape {
    Tape::ring(0.2, &[(660.0, 0.03, 1.0), (1_320.0, 0.015, 0.3)]).with_at(
        &Tape::ring(0.14, &[(990.0, 0.035, 1.0)]),
        0.06,
        0.9,
    )
}

pub(super) fn coins() -> Tape {
    let coin = |hz: f32| {
        Tape::ring(
            0.35,
            &[
                (hz, 0.05, 1.0),
                (hz * 1.52, 0.04, 0.7),
                (hz * 2.21, 0.02, 0.4),
            ],
        )
    };
    Tape::blank(0.7)
        .with(&coin(3_350.0), 1.0)
        .with_at(&coin(3_900.0), 0.09, 0.8)
        .with_at(&coin(3_600.0), 0.21, 0.6)
}

pub(super) fn notice() -> Tape {
    let bell = |hz: f32| Tape::ring(0.6, &[(hz, 0.16, 1.0), (hz * 2.0, 0.07, 0.25)]);
    Tape::blank(0.8)
        .with(&bell(784.0), 1.0)
        .with_at(&bell(1_046.5), 0.14, 1.0)
}
