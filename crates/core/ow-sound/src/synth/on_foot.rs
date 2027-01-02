//! What is heard of a large race on foot: hundreds of shoes, those who clap, cups from a table,
//! a voice from loudspeakers, the mat at the line and the medal.

use super::lawns::word;
use crate::tape::{AH, EE, EH, OH, OO, Tape, scattered, wander};
use std::f32::consts::PI;

pub(super) fn many_feet() -> Tape {
    // Rubber on a street, some fifteen pairs of shoes that keep no step with one another.
    let seconds = 4.0;
    let step = Tape::noise(0.13, 12_201)
        .band(760.0, 0.55)
        .struck(0.002, 0.018)
        .with(
            &Tape::noise(0.13, 12_202)
                .band(2_400.0, 0.6)
                .struck(0.004, 0.02),
            0.3,
        );
    let mut out = Tape::noise(seconds + 0.4, 12_203)
        .band(1_500.0, 0.5)
        .seamless(0.4)
        .shaped(|_| 0.03);
    for (at, size) in scattered(seconds, 42.0, 12_204) {
        out = out.round(&step, at, 0.25 + 0.75 * size * size);
    }
    out
}

pub(super) fn clapping() -> Tape {
    // A dozen people along a kerb, each of whom claps at their own pace and tires of it.
    let seconds = 5.0;
    let mut out = Tape::blank(seconds);
    for person in 0..12_u64 {
        let high = (person * 7 % 12) as f32 / 12.0;
        let clap = Tape::noise(0.06, 12_211 + person)
            .band(950.0 + 1_100.0 * high, 0.9)
            .struck(0.0006, 0.009 + 0.004 * high);
        let many = 15 + (person * 5 % 9) as usize;
        for one in 0..many {
            let at = (one as f32 + 0.17 * person as f32) * seconds / many as f32;
            let eager = wander(at, seconds, 2.0, 12_231 + person);
            let early = 0.02 * ((one * 31 % 7) as f32 / 7.0);
            out = out.round(&clap, at + early, eager * (0.5 + 0.5 * high));
        }
    }
    out
}

pub(super) fn cup_taken() -> Tape {
    // A paper cup snatched off a table: it slops over, is crushed in a fist and lands on the
    // street.
    let slop = Tape::noise(0.25, 12_251)
        .sweeping(|t| 900.0 + 2_200.0 * t, 1.4)
        .shaped(|t| (PI * t / 0.25).sin());
    let fold = Tape::noise(0.02, 12_252)
        .band(3_100.0, 0.7)
        .struck(0.0004, 0.004);
    let lands = Tape::ring(0.1, &[(820.0, 0.012, 1.0), (1_730.0, 0.008, 0.6)]);
    let mut out = Tape::blank(1.0).with(&slop, 0.8);
    for (at, size) in scattered(0.28, 60.0, 12_253) {
        out = out.with_at(&fold, 0.3 + at, 0.4 + 0.8 * size);
    }
    out.with_at(&lands, 0.78, 0.5).with_at(&lands, 0.88, 0.25)
}

pub(super) fn race_voice() -> Tape {
    // Somebody with a microphone on two loudspeakers: what comes from the farther one comes
    // later.
    let said = [
        (0.26_f32, 0.04_f32, (EH, AH), 210.0_f32),
        (0.2, 0.03, (AH, EE), 232.0),
        (0.38, 0.16, (OO, AH), 222.0),
        (0.16, 0.03, (EE, EH), 214.0),
        (0.24, 0.03, (OH, EE), 240.0),
        (0.2, 0.03, (AH, EH), 228.0),
        (0.6, 0.0, (EE, AH), 262.0),
    ];
    let mut words = Tape::blank(3.3);
    let mut at_s = 0.03;
    for (number, (long_s, waits_s, mouths, hz)) in said.into_iter().enumerate() {
        let one = word(hz, 0.2, long_s, mouths, 0.3, 12_261 + number as u64);
        words = words.with_at(&one, at_s, 1.0);
        at_s += long_s + waits_s;
    }
    let horn = words.high(420.0).low(3_600.0).driven(2.2);
    let far = horn.clone().low(1_900.0);
    horn.with_at(&far, 0.19, 0.5)
        .with_at(&far, 0.41, 0.22)
        .shaped(|t| ((3.3 - t) / 0.3).clamp(0.0, 1.0))
}

pub(super) fn mat_beeps() -> Tape {
    // The box beside the mat reads the chip on a shoe.
    Tape::tone(0.14, |_| 2_730.0, &[1.0, 0.15, 0.25])
        .shaped(|t| (t / 0.004).min(1.0) * ((0.14 - t) / 0.01).clamp(0.0, 1.0))
}

pub(super) fn medal_hangs() -> Tape {
    // A ribbon over a head, and a disc of metal that knocks on a button and swings back.
    let ribbon = Tape::noise(0.45, 12_281)
        .band(3_300.0, 0.6)
        .shaped(|t| (PI * t / 0.45).sin().powi(2));
    let clink = Tape::ring(
        0.9,
        &[
            (1_870.0, 0.16, 1.0),
            (3_140.0, 0.12, 0.6),
            (4_960.0, 0.06, 0.35),
        ],
    );
    Tape::blank(1.45)
        .with(&ribbon, 0.5)
        .with_at(&clink, 0.42, 0.8)
        .with_at(&clink, 0.71, 0.35)
        .with_at(&clink, 0.9, 0.15)
}
