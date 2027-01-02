//! People on the move: what slides, rustles and swishes.

use crate::tape::{Tape, scattered, wander};

pub(super) fn scuff() -> Tape {
    // Cloth and shoes dragged along the ground.
    let seconds = 2.0;
    let drag = Tape::noise(seconds + 0.3, 1_401)
        .band(1_300.0, 0.4)
        .seamless(0.3)
        .shaped(|t| 0.55 + 0.7 * wander(t, seconds, 9.0, 1_401));
    let low = Tape::noise(seconds + 0.3, 1_402).low(260.0).seamless(0.3);
    let mut out = drag.with(&low, 0.9);
    let grain = Tape::noise(0.01, 1_403)
        .band(3_300.0, 0.9)
        .struck(0.0004, 0.002);
    for (at_s, size) in scattered(seconds, 70.0, 1_404) {
        out = out.round(&grain, at_s, 0.3 + 0.9 * size);
    }
    out
}

pub(super) fn rustle() -> Tape {
    // Cloth pulled tight, a hand that takes hold, and what is in the bag.
    let seconds = 0.55;
    let cloth = Tape::noise(seconds, 1_411)
        .band(2_300.0, 0.45)
        .shaped(|t| (t / 0.09).min(1.0) * (-(t - 0.09).max(0.0) / 0.13).exp());
    let hand = Tape::noise(0.12, 1_412)
        .band(520.0, 0.5)
        .struck(0.002, 0.018);
    let bag = Tape::ring(0.08, &[(1_750.0, 0.008, 0.5), (2_900.0, 0.006, 0.4)]);
    cloth
        .with_at(&hand, 0.05, 1.3)
        .with_at(&bag, 0.17, 0.25)
        .with_at(&bag, 0.27, 0.15)
}

pub(super) fn whoosh() -> Tape {
    // Air that parts before something swung, and closes behind it.
    let seconds = 0.34;
    let peak_s = 0.15;
    let near = move |t: f32| (-((t - peak_s) / 0.06).powi(2)).exp();
    Tape::noise(seconds, 1_421)
        .sweeping(move |t| 420.0 + 1_050.0 * near(t), 1.7)
        .shaped(near)
}

pub(super) fn rolling() -> Tape {
    // Four small hard wheels, and the joints of the pavement under them.
    let seconds = 3.0;
    let hum = Tape::noise(seconds + 0.3, 1_431)
        .band(420.0, 0.7)
        .with(&Tape::noise(seconds + 0.3, 1_432).band(1_500.0, 0.6), 0.5)
        .seamless(0.3)
        .shaped(|t| 0.7 + 0.4 * wander(t, seconds, 8.0, 1_431));
    let joint = Tape::noise(0.08, 1_433)
        .band(700.0, 0.6)
        .struck(0.0008, 0.009);
    let mut out = hum;
    for slab in 0..6 {
        let at_s = slab as f32 * 0.5 + 0.1;
        // The front wheels, and then the back ones.
        out = out.round(&joint, at_s, 1.3).round(&joint, at_s + 0.11, 1.1);
    }
    out
}

pub(super) fn scuttle() -> Tape {
    // Eight hard legs that tap over wet sand, faster than they can be counted.
    let seconds = 0.6;
    let tap = Tape::ring(0.02, &[(3_400.0, 0.002, 0.7), (5_100.0, 0.0015, 0.5)]).with(
        &Tape::noise(0.02, 1_441)
            .band(3_000.0, 0.6)
            .struck(0.0005, 0.003),
        1.0,
    );
    let mut out = Tape::blank(seconds);
    for (at_s, size) in scattered(seconds - 0.05, 75.0, 1_442) {
        out = out.with_at(
            &tap,
            at_s,
            (0.4 + 0.6 * size) * (1.0 - 0.6 * at_s / seconds),
        );
    }
    out
}
