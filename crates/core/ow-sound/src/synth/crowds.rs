//! What is heard where people gather and where things run by themselves outdoors: horns and
//! cowbells at a race, cameras at a red carpet, barrier arms, fans and vanes.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::TAU;

pub(super) fn air_horn() -> Tape {
    // Gas out of a can through two small trumpets that are not quite in tune.
    let seconds = 1.3;
    let brass = [0.6, 1.0, 0.9, 0.75, 0.6, 0.45, 0.35, 0.25, 0.18];
    let rises = |hz: f32| move |t: f32| hz * (1.0 - 0.06 * (-t / 0.03).exp());
    let low = Tape::tone(seconds, rises(422.0), &brass);
    let high = Tape::tone(seconds, rises(531.0), &brass);
    let gas = Tape::noise(seconds, 7_301).band(3_400.0, 0.6);
    low.with(&high, 0.9)
        .driven(0.9)
        .with(&gas, 0.3)
        .shaped(move |t| (t / 0.02).min(1.0) * ((seconds - t) / 0.16).clamp(0.0, 1.0))
}

pub(super) fn cowbells() -> Tape {
    // A handful of them, each shaken at its own pace by somebody who stops now and then to
    // rest their arm.
    let seconds = 6.0;
    let mut out = Tape::blank(seconds);
    for (bell, (hz, a_second, loud)) in [(812.0, 5.5, 1.0), (1_034.0, 6.5, 0.7), (668.0, 4.5, 0.8)]
        .into_iter()
        .enumerate()
    {
        let clonk = Tape::ring(
            0.3,
            &[
                (hz, 0.05, 1.0),
                (hz * 1.48, 0.04, 0.8),
                (hz * 2.63, 0.02, 0.5),
                (hz * 4.1, 0.01, 0.25),
            ],
        );
        let many = (seconds * a_second) as usize;
        for stroke in 0..many {
            let at = stroke as f32 / a_second;
            let eager = wander(at, seconds, 2.0, 7_311 + bell as u64);
            let other_way = if stroke % 2 == 0 { 1.0 } else { 0.7 };
            out = out.round(&clonk, at + 0.03 * eager, loud * other_way * (0.25 + eager));
        }
    }
    out
}

pub(super) fn cameras() -> Tape {
    // Shutters in bursts from several sides, and the whine of a flash that loads again.
    let seconds = 5.0;
    let shutter = Tape::noise(0.05, 7_321)
        .band(3_100.0, 0.8)
        .struck(0.0004, 0.005)
        .with(&Tape::ring(0.05, &[(1_450.0, 0.005, 1.0)]), 0.6);
    let mut out = Tape::noise(seconds + 0.3, 7_322)
        .band(1_600.0, 0.5)
        .seamless(0.3)
        .shaped(|_| 0.012);
    for (burst, size) in scattered(seconds, 2.6, 7_323) {
        let many = 2 + (size * 6.0) as usize;
        for one in 0..many {
            let at = burst + one as f32 * (0.085 + 0.05 * size);
            out = out.round(&shutter, at, 0.4 + 0.6 * size).round(
                &shutter,
                at + 0.032,
                0.3 * (0.4 + 0.6 * size),
            );
        }
    }
    for (at, size) in scattered(seconds, 0.6, 7_324) {
        let loads = Tape::tone(0.5, |t| 2_600.0 + 2_400.0 * t, &[1.0])
            .shaped(|t| (t / 0.1).min(1.0) * ((0.5 - t) / 0.1).clamp(0.0, 1.0));
        out = out.round(&loads, at, 0.02 + 0.03 * size);
    }
    out
}

pub(super) fn arm_motor() -> Tape {
    // A small motor in a steel box that raises a long light arm through a gear.
    let seconds = 1.0;
    let motor = Tape::tone(
        seconds,
        |_| 176.0,
        &[0.6, 1.0, 0.5, 0.7, 0.3, 0.35, 0.15, 0.1],
    );
    let gear = Tape::noise(seconds + 0.2, 7_331)
        .band(1_300.0, 1.2)
        .seamless(0.2)
        .shaped(|t| 0.55 + 0.45 * (TAU * 22.0 * t).sin());
    motor.with(&gear, 0.8)
}

pub(super) fn blower() -> Tape {
    // A fan in a round housing: its blades, its motor and the air it throws.
    let seconds = 4.0;
    let air = Tape::noise(seconds + 0.5, 7_341)
        .band(620.0, 0.45)
        .seamless(0.5);
    let hiss = Tape::noise(seconds + 0.5, 7_342)
        .band(2_500.0, 0.5)
        .seamless(0.5);
    let blades = Tape::tone(seconds, |_| 232.0, &[1.0, 0.5, 0.25, 0.12]);
    let motor = Tape::tone(seconds, |_| 120.0, &[0.6, 0.5, 0.2, 0.3]);
    air.with(&hiss, 0.3)
        .with(&blades, 0.14)
        .with(&motor, 0.1)
        .shaped(move |t| 1.0 + 0.06 * (TAU * 3.0 * t / seconds).sin())
}

pub(super) fn vane_squeak() -> Tape {
    // Dry bearings: two squeaks as the wind turns the thing and lets it back, and the rod that
    // knocks in its guide.
    let seconds = 5.0;
    let squeak = |from: f32, to: f32, long_s: f32| {
        Tape::tone(
            long_s,
            move |t| from + (to - from) * t / long_s + 14.0 * (TAU * 31.0 * t).sin(),
            &[1.0, 0.5, 0.35, 0.2, 0.1],
        )
        .shaped(move |t| (t / 0.05).min(1.0) * ((long_s - t) / 0.09).clamp(0.0, 1.0))
    };
    let knock = Tape::ring(0.2, &[(310.0, 0.03, 1.0), (760.0, 0.02, 0.6)]);
    let hush = Tape::noise(seconds + 0.3, 7_351)
        .band(900.0, 0.5)
        .seamless(0.3)
        .shaped(|_| 0.05);
    hush.round(&squeak(760.0, 1_020.0, 0.55), 0.3, 0.8)
        .round(&squeak(980.0, 730.0, 0.7), 1.5, 0.6)
        .round(&knock, 2.35, 0.7)
        .round(&squeak(790.0, 990.0, 0.45), 2.9, 0.7)
        .round(&knock, 3.6, 0.5)
        .round(&squeak(1_010.0, 760.0, 0.6), 4.5, 0.5)
}
