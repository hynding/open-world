//! What is heard where people move for the good of it: on a lawn, on a diving board and in the
//! surf.

use crate::tape::{AH, EE, EH, Mouth, OH, OO, Tape, scattered};
use std::f32::consts::{PI, TAU};

fn faded(t: f32, long_s: f32, (rises_s, falls_s): (f32, f32)) -> f32 {
    (t / rises_s).min(1.0) * ((long_s - t) / falls_s).clamp(0.0, 1.0)
}

/// A word, as long in seconds as it is, that falls from a pitch in hertz by a share of it.
pub(super) fn word(
    hz: f32,
    falls: f32,
    long_s: f32,
    mouths: (Mouth, Mouth),
    breath: f32,
    seed: u64,
) -> Tape {
    Tape::voice(
        long_s,
        move |t| hz * (1.0 + falls * (0.5 - t / long_s)),
        mouths,
        breath,
        seed,
    )
    .shaped(move |t| faded(t, long_s, (0.03, 0.07)))
}

pub(super) fn breaths() -> Tape {
    // Several people who breathe in together and let it go together, slower than anyone does by
    // themselves.
    let seconds = 7.0;
    let mut out = Tape::blank(seconds);
    for one in 0..5_u64 {
        let late = 0.11 * ((one * 3) % 5) as f32;
        let bright = 1.0 + 0.09 * one as f32;
        let goes_in = Tape::noise(2.4, 10_301 + one)
            .sweeping(move |t| (1_500.0 + 330.0 * t) * bright, 0.9)
            .shaped(|t| (PI * t / 2.4).sin().powi(2));
        let goes_out = Tape::noise(3.2, 10_311 + one)
            .sweeping(move |t| (1_100.0 - 130.0 * t) * bright, 0.7)
            .shaped(|t| (t / 0.35).min(1.0) * ((3.2 - t) / 2.7).clamp(0.0, 1.0));
        out = out
            .round(&goes_in, late, 0.55)
            .round(&goes_out, 2.9 + late, 1.0);
    }
    // The grass and their clothes are never quite still.
    let still = Tape::noise(seconds + 0.3, 10_321)
        .band(2_200.0, 0.4)
        .seamless(0.3);
    out.with(&still, 0.07)
}

pub(super) fn coaches() -> Tape {
    // Counts out loud, on the beat: three, two, one, go.
    let said = [
        (196.0_f32, 0.2_f32, (EH, EE)),
        (202.0, 0.19, (OO, OO)),
        (212.0, 0.21, (AH, EH)),
        (262.0, 0.36, (OH, OH)),
    ];
    let mut out = Tape::blank(1.95);
    for (number, (hz, long_s, mouths)) in said.into_iter().enumerate() {
        let one = word(hz, 0.28, long_s, mouths, 0.3, 10_331 + number as u64);
        let puff = Tape::noise(0.03, 10_341 + number as u64)
            .band(2_500.0, 0.6)
            .struck(0.002, 0.008);
        let at_s = 0.02 + 0.5 * number as f32;
        let loud = if number == 3 { 1.2 } else { 0.9 };
        out = out
            .with_at(&puff, at_s - 0.012, 0.3)
            .with_at(&one, at_s, loud);
    }
    out.driven(1.3)
}

pub(super) fn guides() -> Tape {
    // Somebody who says low and slowly what comes next, with a breath in the voice.
    let said = [
        (0.24_f32, 0.0_f32, (EE, EH)),
        (0.42, 0.06, (OH, AH)),
        (0.2, 0.34, (EH, EH)),
        (0.34, 0.04, (AH, EE)),
        (0.7, 0.1, (AH, OO)),
    ];
    let mut out = Tape::blank(2.75);
    let mut at_s = 0.02;
    for (number, (long_s, waits_s, mouths)) in said.into_iter().enumerate() {
        let hz = 186.0 - 7.0 * number as f32;
        let one = word(hz, 0.12, long_s, mouths, 0.55, 10_351 + number as u64);
        out = out.with_at(&one, at_s, 1.0 - 0.07 * number as f32);
        at_s += long_s + waits_s;
    }
    out
}

pub(super) fn singing_bowl() -> Tape {
    // A bronze bowl struck with a padded stick: pairs of pitches so near each other that they
    // beat.
    Tape::ring(
        6.5,
        &[
            (262.0, 2.2, 1.0),
            (263.1, 2.2, 0.8),
            (713.0, 1.3, 0.5),
            (715.3, 1.3, 0.4),
            (1_342.0, 0.7, 0.2),
            (2_130.0, 0.35, 0.08),
        ],
    )
    .with(
        &Tape::noise(0.1, 10_361)
            .band(480.0, 0.7)
            .struck(0.004, 0.02),
        0.5,
    )
    .shaped(|t| (t / 0.012).min(1.0) * ((6.5 - t) / 2.0).clamp(0.0, 1.0))
}

pub(super) fn jump_feet() -> Tape {
    // Four turns of star jumps: feet go out, feet come in, two landings a turn on grass.
    let turn_s = 1.0 / 0.85;
    let seconds = turn_s * 4.0;
    let lands = Tape::noise(0.16, 10_371)
        .band(260.0, 0.6)
        .struck(0.004, 0.03)
        .with(
            &Tape::noise(0.16, 10_372)
                .band(1_900.0, 0.5)
                .struck(0.004, 0.022),
            0.5,
        );
    let cloth = Tape::noise(0.25, 10_373)
        .band(3_000.0, 0.6)
        .shaped(|t| (PI * t / 0.25).sin());
    let mut out = Tape::blank(seconds);
    for half in 0..8 {
        let at_s = turn_s * 0.5 * half as f32;
        // Several people are never quite together.
        for (number, late_s) in [0.0, 0.035, 0.07, 0.11].into_iter().enumerate() {
            let share = 0.9 - 0.15 * ((half + number) % 3) as f32;
            out = out.round(&lands, at_s + late_s, share);
        }
        out = out.round(&cloth, at_s + 0.2, 0.05);
    }
    out
}

pub(super) fn board_springs() -> Tape {
    // A plank of aluminium thrown up by whoever leaves it: it hums as it swings, and knocks on
    // its roller, faster and softer.
    let seconds = 1.5;
    let hum = Tape::tone(
        seconds,
        |t| 47.0 + 5.0 * (-t / 0.3).exp(),
        &[0.5, 0.8, 1.0, 0.9, 0.6, 0.5, 0.35, 0.25],
    )
    .struck(0.006, 0.34);
    let knock = Tape::ring(
        0.16,
        &[
            (248.0, 0.03, 1.0),
            (690.0, 0.022, 0.8),
            (1_420.0, 0.012, 0.5),
        ],
    );
    let mut out = hum;
    let (mut at_s, mut waits_s, mut loud) = (0.0, 0.14, 1.3);
    for _ in 0..9 {
        out = out.with_at(&knock, at_s, loud);
        at_s += waits_s;
        waits_s *= 0.86;
        loud *= 0.72;
    }
    out
}

pub(super) fn flat_flop() -> Tape {
    // Skin and water meet all at once, with a slap first and the splash after.
    let slap = Tape::noise(0.3, 10_381)
        .band(1_250.0, 0.3)
        .struck(0.0006, 0.016);
    let hollow = Tape::tone(0.3, |t| 150.0 - 160.0 * t, &[1.0, 0.6, 0.3]).struck(0.004, 0.06);
    let falls = Tape::noise(1.5, 10_382)
        .band(2_300.0, 0.4)
        .shaped(|t| (t / 0.09).min(1.0) * (-t / 0.33).exp());
    let mut out = falls
        .shaped(|t| 0.4 * faded(t, 1.5, (0.001, 0.2)))
        .with(&slap, 2.0)
        .with(&hollow, 0.35);
    for (at, size) in scattered(1.0, 26.0, 10_383) {
        let hz = 800.0 + 1_700.0 * size;
        let drop = Tape::tone(0.04, move |t| hz * (1.0 + 9.0 * t), &[1.0]).struck(0.001, 0.008);
        out = out.with_at(&drop, 0.25 + at, 0.2 * (1.0 - at));
    }
    out
}

pub(super) fn whoops() -> Tape {
    // Somebody who is up and away on a wave.
    let rise = |long_s: f32, from: f32, to: f32, mouths, seed| {
        Tape::voice(
            long_s,
            move |t| from + (to - from) * (t / long_s).powf(0.6),
            mouths,
            0.3,
            seed,
        )
        .shaped(move |t| faded(t, long_s, (0.03, 0.12)))
    };
    Tape::blank(1.15)
        .with(&rise(0.3, 260.0, 340.0, (AH, AH), 10_391), 0.7)
        .with_at(&rise(0.75, 330.0, 590.0, (OO, OO), 10_392), 0.34, 1.0)
        .driven(1.4)
}

pub(super) fn shrieks() -> Tape {
    // Two children as a cold wave comes up to their ribs: one shrieks, the other laughs at it.
    let shriek = Tape::voice(
        0.62,
        |t| 980.0 + 340.0 * (PI * t / 0.62).sin() + 22.0 * (TAU * 9.0 * t).sin(),
        (EE, EH),
        0.3,
        10_395,
    )
    .shaped(|t| faded(t, 0.62, (0.03, 0.16)));
    let mut out = Tape::blank(1.45).with(&shriek, 1.0);
    for beat in 0..5 {
        let hz = 610.0 - 26.0 * beat as f32;
        let ha = word(hz, 0.3, 0.1, (AH, AH), 0.5, 10_396 + beat);
        out = out.with_at(&ha, 0.5 + 0.17 * beat as f32, 0.55 - 0.06 * beat as f32);
    }
    out
}
