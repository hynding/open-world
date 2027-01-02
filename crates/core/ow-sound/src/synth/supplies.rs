//! What is heard of what a quarter is supplied with, and of it failing: transformers, pumps, a
//! street that goes dark, a main that leaks, a telephone with no mast to talk to.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::{PI, TAU};

/// How long one turn of a leak is, in seconds. It is said anew each second, and one lies over
/// the end of the other.
const LEAKS_FOR_S: f32 = 1.25;

pub(super) fn fuse_blows() -> Tape {
    // The fuse of a transformer goes off like a gun, sparks fall, and the oil in it boils up.
    let seconds = 2.2;
    let crack = Tape::noise(0.5, 9_201)
        .band(1_500.0, 0.35)
        .struck(0.0004, 0.022)
        .with(&Tape::noise(0.5, 9_202).low(260.0).struck(0.002, 0.09), 1.6);
    let spark = Tape::noise(0.02, 9_203)
        .band(4_300.0, 0.7)
        .struck(0.0003, 0.003);
    let hiss = Tape::noise(seconds, 9_204)
        .band(2_300.0, 0.5)
        .shaped(|t| 0.1 * (t / 0.05).min(1.0) * (-t / 0.55).exp());
    let mut out = hiss.with(&crack, 1.0).with_at(&crack, 0.075, 0.35);
    for (at, size) in scattered(1.4, 55.0, 9_205) {
        out = out.with_at(&spark, 0.1 + at, (0.1 + 0.3 * size) * (-at / 0.5).exp());
    }
    out.shaped(move |t| ((seconds - t) / 0.4).clamp(0.0, 1.0))
}

pub(super) fn arcing() -> Tape {
    // Current that jumps a gap and lets go again: a harsh buzz at twice the mains, in spells.
    let seconds = 1.5;
    let on = |t: f32| {
        let spells = [(0.0, 0.42), (0.5, 0.6), (0.74, 1.3)];
        let within = spells.iter().any(|(from, to)| (*from..*to).contains(&t));
        if within { 1.0 } else { 0.0 }
    };
    let buzz = Tape::tone(
        seconds,
        |_| 120.0,
        &[
            0.4, 0.7, 0.9, 1.0, 0.95, 0.9, 0.8, 0.75, 0.65, 0.6, 0.5, 0.45, 0.4, 0.35, 0.3, 0.25,
        ],
    )
    .driven(2.0);
    let spit = Tape::noise(seconds, 9_211)
        .band(3_600.0, 0.5)
        .shaped(|t| (0.5 + 0.5 * (TAU * 120.0 * t).sin()).powi(3));
    buzz.high(300.0)
        .with(&spit, 1.9)
        .shaped(move |t| on(t) * (0.6 + 0.4 * wander(t, seconds, 9.0, 9_212)))
        // What begins at once still needs a moment.
        .low(9_000.0)
}

pub(super) fn winds_down() -> Tape {
    // All that ran in the houses of a street stops at once: coolers, fans and pumps turn
    // slower and slower, and it is quiet.
    let seconds = 2.6;
    let clack = Tape::ring(0.15, &[(260.0, 0.025, 1.0), (640.0, 0.014, 0.6)]);
    let slows = |hz: f32, over_s: f32| move |t: f32| hz * (0.12 + 0.88 * (-t / over_s).exp());
    let hum = Tape::tone(seconds, slows(240.0, 0.75), &[1.0, 0.6, 0.45, 0.3, 0.15])
        .shaped(|t| (t / 0.01).min(1.0) * (-t / 0.8).exp());
    let fans = Tape::tone(seconds, slows(415.0, 1.1), &[0.7, 0.5, 0.35, 0.2])
        .shaped(|t| (t / 0.01).min(1.0) * (-t / 0.9).exp());
    let air = Tape::noise(seconds, 9_221)
        .sweeping(|t| 180.0 + 900.0 * (-t / 0.7).exp(), 0.8)
        .shaped(|t| 0.8 * (t / 0.01).min(1.0) * (-t / 0.7).exp());
    hum.with(&fans, 0.55)
        .with(&air, 0.9)
        .with(&clack, 0.9)
        .shaped(move |t| ((seconds - t) / 0.5).clamp(0.0, 1.0))
}

pub(super) fn winds_up() -> Tape {
    // A switch falls in with a thump, and everything in the street takes up its hum again.
    let seconds = 2.3;
    let thump = Tape::noise(0.3, 9_231)
        .low(300.0)
        .struck(0.002, 0.045)
        .with(
            &Tape::ring(
                0.3,
                &[(118.0, 0.06, 1.0), (377.0, 0.035, 0.8), (905.0, 0.015, 0.5)],
            ),
            0.8,
        );
    let starts = |hz: f32, over_s: f32| move |t: f32| hz * (1.0 - 0.75 * (-t / over_s).exp());
    let held = move |t: f32| (t / 0.5).min(1.0) * ((seconds - t) / 1.2).clamp(0.0, 1.0);
    let hum = Tape::tone(seconds, starts(240.0, 0.22), &[1.0, 0.6, 0.45, 0.3, 0.15]).shaped(held);
    let fans = Tape::tone(seconds, starts(415.0, 0.5), &[0.7, 0.5, 0.35, 0.2]).shaped(held);
    let air = Tape::noise(seconds, 9_232)
        .sweeping(|t| 1_050.0 - 800.0 * (-t / 0.45).exp(), 0.8)
        .shaped(held);
    hum.with(&fans, 0.5)
        .with(&air, 0.6)
        .with(&thump, 1.5)
        .with_at(&thump, 0.11, 0.5)
}

pub(super) fn water_pumps() -> Tape {
    // Two large electric pumps in a small house, not quite at one speed, and the water in the
    // pipes.
    let seconds = 4.0;
    let motor = |hz: f32| {
        Tape::tone(
            seconds,
            move |_| hz,
            &[0.4, 1.0, 0.35, 0.6, 0.2, 0.3, 0.12, 0.18],
        )
    };
    let water = Tape::noise(seconds + 0.5, 9_241)
        .band(640.0, 0.5)
        .seamless(0.5)
        .shaped(move |t| 0.8 + 0.2 * wander(t, seconds, 6.0, 9_242));
    // A whole number of turns in the loop, or there is a seam.
    motor(147.5)
        .with(&motor(148.25), 0.8)
        .with(&Tape::tone(seconds, |_| 885.0, &[1.0, 0.3]), 0.12)
        .with(&water, 1.3)
}

pub(super) fn main_leaks() -> Tape {
    // Water under pressure that comes up through the joints of a valve, and runs off.
    let seconds = LEAKS_FOR_S;
    let jet = Tape::noise(seconds, 9_251).band(2_700.0, 0.6);
    let wells = Tape::noise(seconds, 9_252)
        .band(520.0, 0.7)
        .shaped(move |t| 0.6 + 0.4 * (TAU * 5.0 * t).sin());
    jet.with(&wells, 1.5).shaped(move |t| {
        let into = (t / 0.25).min(1.0);
        let out = ((seconds - t) / 0.25).clamp(0.0, 1.0);
        // Of two that are not in step, what adds up is power.
        (PI * 0.5 * into).sin() * (PI * 0.5 * out).sin()
    })
}

pub(super) fn no_service() -> Tape {
    // The three rising tones of an exchange that cannot put a call through, out of the small
    // loudspeaker of a phone.
    let tone = |hz: f32, long_s: f32| {
        Tape::tone(long_s, move |_| hz, &[1.0, 0.18, 0.1])
            .shaped(move |t| (t / 0.012).min(1.0) * ((long_s - t) / 0.02).clamp(0.0, 1.0))
    };
    Tape::blank(1.15)
        .with_at(&tone(914.0, 0.28), 0.02, 0.9)
        .with_at(&tone(1_371.0, 0.28), 0.34, 0.9)
        .with_at(&tone(1_777.0, 0.36), 0.66, 0.9)
}
