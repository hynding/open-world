//! What is heard of large troubles in a street: a bridge that gives way, a car that loses its
//! fuel and burns, and the tape that a crew hangs round it.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::TAU;

/// From nothing to all of it and back to nothing at both ends of some seconds.
fn faded(t: f32, long_s: f32, (rises_s, falls_s): (f32, f32)) -> f32 {
    (t / rises_s).min(1.0) * ((long_s - t) / falls_s).clamp(0.0, 1.0)
}

pub(super) fn span_cracks() -> Tape {
    // Concrete splits with a crack like a shot, and again; the steel in it is drawn out with a
    // groan, one bar after another snaps, and grit runs out of the cracks.
    let seconds = 2.6;
    let crack = Tape::noise(0.3, 10_001)
        .band(1_500.0, 0.35)
        .struck(0.0006, 0.022)
        .with(
            &Tape::ring(0.3, &[(188.0, 0.06, 0.9), (431.0, 0.035, 0.5)]),
            1.0,
        );
    let bar = Tape::ring(
        0.5,
        &[
            (742.0, 0.09, 0.7),
            (1_910.0, 0.07, 1.0),
            (3_480.0, 0.05, 0.6),
        ],
    );
    let groan = Tape::tone(
        1.7,
        |t| 142.0 - 26.0 * t + 7.0 * (TAU * 1.3 * t).sin(),
        &[0.5, 0.9, 1.0, 0.7, 0.8, 0.4, 0.5, 0.25, 0.3],
    )
    .shaped(|t| (0.55 + 0.45 * (TAU * 21.0 * t).sin()) * faded(t, 1.7, (0.4, 0.5)));
    let grit = Tape::noise(seconds, 10_002)
        .high(2_400.0)
        .shaped(|t| 0.12 * faded(t, seconds, (0.5, 1.2)));
    let mut out = grit.with_at(&groan, 0.5, 0.5);
    for (at_s, share) in [
        (0.0, 1.0),
        (0.09, 0.55),
        (0.62, 0.8),
        (1.31, 0.6),
        (1.44, 0.9),
    ] {
        out = out.with_at(&crack, at_s, share);
    }
    for (at_s, share) in [(0.66, 0.35), (1.06, 0.28), (1.5, 0.4)] {
        out = out.with_at(&bar, at_s, share);
    }
    out
}

pub(super) fn span_falls() -> Tape {
    // One slab as long as a house comes down flat: a boom that is felt, the slab breaking its
    // back, the air driven out from under it, lumps that roll, and bars that ring to the end.
    let seconds = 5.0;
    let boom = Tape::noise(seconds, 10_011)
        .low(150.0)
        .shaped(|t| (t / 0.012).min(1.0) * (-t / 0.55).exp());
    let body = Tape::noise(seconds, 10_012)
        .sweeping(|t| 900.0 - 110.0 * t, 0.35)
        .shaped(|t| (t / 0.006).min(1.0) * (0.8 * (-t / 0.16).exp() + 0.3 * (-t / 0.9).exp()));
    let air = Tape::noise(seconds, 10_013)
        .band(2_100.0, 0.4)
        .shaped(|t| (t / 0.35).min(1.0) * (-(t - 0.35).max(0.0) / 1.1).exp());
    let back = Tape::noise(0.5, 10_014)
        .band(760.0, 0.4)
        .struck(0.002, 0.07)
        .with(&Tape::ring(0.5, &[(118.0, 0.12, 0.8)]), 1.0);
    let bar = Tape::ring(
        0.9,
        &[(610.0, 0.2, 0.8), (1_530.0, 0.16, 1.0), (2_870.0, 0.1, 0.5)],
    );
    let mut out = boom
        .with(&body, 1.3)
        .with(&air, 0.22)
        .with_at(&back, 0.27, 0.9)
        .with_at(&back, 0.61, 0.5);
    for (at_s, share) in [(0.2, 0.16), (0.9, 0.12), (1.7, 0.07)] {
        out = out.with_at(&bar, at_s, share);
    }
    for (number, (at, size)) in scattered(3.0, 16.0, 10_015).into_iter().enumerate() {
        let hz = 420.0 + 900.0 * size;
        let lump = Tape::noise(0.14, 10_020 + number as u64 % 7)
            .band(hz, 0.8)
            .struck(0.001, 0.02)
            .with(&Tape::ring(0.14, &[(hz * 0.45, 0.025, 0.8)]), 0.9);
        out = out.with_at(&lump, 0.5 + at, 0.34 * (1.0 - at / 3.3));
    }
    out
}

pub(super) fn fuel_runs() -> Tape {
    // A thin stream that falls a hand's breadth onto tar and breaks up into drops.
    let seconds = 3.0;
    let stream = Tape::noise(seconds + 0.3, 10_031)
        .band(2_300.0, 0.7)
        .seamless(0.3)
        .shaped(move |t| 0.2 + 0.3 * wander(t, seconds, 9.0, 10_032));
    let mut out = stream;
    for (at, size) in scattered(seconds, 26.0, 10_033) {
        let hz = 900.0 + 1_500.0 * size;
        let drop =
            Tape::tone(0.05, move |t| hz * (1.0 + 7.0 * t), &[1.0, 0.25]).struck(0.001, 0.009);
        out = out.round(&drop, at, 0.3 + 0.35 * size);
    }
    out
}

pub(super) fn smoulders() -> Tape {
    // Cable and hose that cook under a hood: a hiss that comes and goes and a few dull pops.
    let seconds = 5.0;
    let hiss = Tape::noise(seconds + 0.4, 10_041)
        .band(3_100.0, 0.5)
        .seamless(0.4)
        .shaped(move |t| 0.15 + 0.5 * wander(t, seconds, 7.0, 10_042).powi(2));
    let mut out = hiss;
    for (at, size) in scattered(seconds, 3.4, 10_043) {
        let hz = 480.0 + 900.0 * size;
        let pop = Tape::noise(0.06, 10_044).band(hz, 1.2).struck(0.001, 0.012);
        out = out.round(&pop, at, 1.0 + size);
    }
    out
}

pub(super) fn car_burns() -> Tape {
    // A roar with a flutter in it, tar and plastic that spit, and glass and cans that go.
    let seconds = 7.0;
    let roar = Tape::noise(seconds + 0.5, 10_051)
        .band(260.0, 0.35)
        .seamless(0.5)
        .shaped(move |t| 0.55 + 0.6 * wander(t, seconds, 23.0, 10_052));
    let flutter = Tape::noise(seconds + 0.5, 10_053)
        .band(900.0, 0.5)
        .seamless(0.5)
        .shaped(move |t| 0.2 + 0.5 * wander(t, seconds, 61.0, 10_054).powi(2));
    let mut out = roar.with(&flutter, 0.6);
    for (at, size) in scattered(seconds, 17.0, 10_055) {
        let spit = Tape::noise(0.03, 10_056 + (size * 5.0) as u64)
            .band(1_700.0 + 2_600.0 * size, 0.9)
            .struck(0.0006, 0.004);
        out = out.round(&spit, at, 0.3 + 0.4 * size);
    }
    for (at, size) in scattered(seconds, 0.7, 10_063) {
        let pop = Tape::noise(0.3, 10_064)
            .band(420.0 + 240.0 * size, 0.6)
            .struck(0.001, 0.04);
        out = out.round(&pop, at, 1.7);
    }
    out
}

pub(super) fn flames_catch() -> Tape {
    // Vapour that has gathered takes light all at once: a soft thump of air and a rush after it.
    let seconds = 1.5;
    let thump = Tape::tone(0.5, |t| 92.0 - 70.0 * t, &[1.0, 0.7, 0.45, 0.3]).struck(0.03, 0.12);
    let rush = Tape::noise(seconds, 10_071)
        .sweeping(|t| 380.0 + 1_500.0 * (-t / 0.25).exp(), 0.5)
        .shaped(|t| (t / 0.05).min(1.0) * (-(t - 0.05).max(0.0) / 0.3).exp());
    rush.with(&thump, 1.1)
}

pub(super) fn quenched() -> Tape {
    // Water on hot iron: it goes up as steam with a hiss that thins out, and ticks as it cools.
    let seconds = 2.8;
    let steam = Tape::noise(seconds, 10_081)
        .band(3_700.0, 0.4)
        .shaped(|t| (t / 0.04).min(1.0) * (-t / 0.8).exp());
    let mut out = steam;
    let tick = Tape::ring(0.05, &[(2_350.0, 0.008, 1.0), (4_100.0, 0.004, 0.5)]);
    for (at, size) in scattered(2.2, 4.0, 10_082) {
        out = out.with_at(&tick, 0.5 + at, 0.1 + 0.14 * size);
    }
    out
}

pub(super) fn tape_pulled() -> Tape {
    // Plastic tape runs off its reel in two pulls, and snaps taut.
    let pull = |long_s: f32, seed: u64| {
        Tape::noise(long_s, seed)
            .band(3_000.0, 0.6)
            .shaped(move |t| {
                let ridges = 0.45 + 0.55 * (TAU * (64.0 + 50.0 * t) * t).sin();
                ridges * faded(t, long_s, (0.04, 0.06))
            })
    };
    let snap = Tape::noise(0.08, 10_093)
        .band(1_500.0, 0.8)
        .struck(0.001, 0.014);
    Tape::blank(0.95)
        .with(&pull(0.36, 10_091), 0.8)
        .with_at(&pull(0.38, 10_092), 0.42, 1.0)
        .with_at(&snap, 0.82, 1.4)
}

pub(super) fn tape_flutters() -> Tape {
    // A light band in the wind: it hums, and its edges crackle as it turns over.
    let seconds = 4.0;
    let hum = Tape::tone(seconds, |_| 88.0, &[0.3, 0.6, 1.0, 0.7, 0.8, 0.4, 0.3, 0.2])
        .shaped(move |t| wander(t, seconds, 6.0, 10_101).powi(2));
    let crackle = Tape::noise(seconds + 0.3, 10_102)
        .band(2_900.0, 0.5)
        .seamless(0.3)
        .shaped(move |t| {
            let turns = (0.5 + 0.5 * (TAU * 22.0 * t).sin()).powi(3);
            (0.1 + turns) * (0.2 + wander(t, seconds, 6.0, 10_101))
        });
    crackle.with(&hum, 0.16)
}

pub(super) fn tape_tears() -> Tape {
    // It stretches with a rising creak for as long as a car needs, and whips back.
    let stretch = Tape::noise(0.16, 10_111)
        .sweeping(|t| 1_200.0 + 16_000.0 * t, 1.4)
        .shaped(|t| t / 0.16);
    let whip = Tape::noise(0.3, 10_112)
        .band(3_400.0, 0.5)
        .shaped(|t| (-t / 0.05).exp() * (0.5 + 0.5 * (TAU * 38.0 * t).cos()));
    Tape::blank(0.5)
        .with(&stretch, 0.7)
        .with_at(&whip, 0.16, 1.5)
}
