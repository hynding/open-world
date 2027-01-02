//! What is heard of how a vehicle is handled: tyres that turn on a smooth floor, the joints of a
//! deck, and a hull that meets the next wave.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::TAU;

pub(super) fn tyre_squeal() -> Tape {
    // Rubber on a painted floor at a walking pace: two thin notes that waver, for no two tyres
    // turn on the same circle.
    let seconds = 3.0;
    let note = |hz: f32, sways: f32, turns: f32| {
        Tape::tone(
            seconds,
            move |t| hz + sways * (TAU * turns * t / 3.0).sin(),
            &[1.0, 0.45, 0.25, 0.12],
        )
    };
    let breath = Tape::noise(seconds + 0.3, 10_501)
        .band(1_450.0, 2.0)
        .seamless(0.3);
    note(1_180.0, 34.0, 4.0)
        .shaped(move |t| 0.3 + 0.7 * wander(t, seconds, 5.0, 10_502))
        .with(
            &note(1_420.0, 40.0, 5.0).shaped(move |t| 0.2 + 0.7 * wander(t, seconds, 7.0, 10_503)),
            0.6,
        )
        .with(&breath, 0.5)
}

pub(super) fn deck_joint() -> Tape {
    // Two axles over a gap between slabs, and the hollow under them.
    let axle = Tape::noise(0.25, 10_511)
        .band(330.0, 0.5)
        .struck(0.002, 0.03)
        .with(
            &Tape::ring(0.25, &[(96.0, 0.07, 1.0), (214.0, 0.05, 0.7)]),
            0.9,
        )
        .with(
            &Tape::noise(0.25, 10_512)
                .band(1_500.0, 0.6)
                .struck(0.001, 0.008),
            0.6,
        );
    Tape::blank(0.6).with(&axle, 1.0).with_at(&axle, 0.24, 0.8)
}

pub(super) fn hull_slap() -> Tape {
    // The flat of a hull comes down on the water: a hollow bang, and spray thrown out to both
    // sides.
    let seconds = 1.1;
    let bang = Tape::noise(0.4, 10_521)
        .band(290.0, 0.5)
        .struck(0.002, 0.05)
        .with(
            &Tape::ring(0.4, &[(118.0, 0.09, 1.0), (263.0, 0.05, 0.6)]),
            1.0,
        );
    let spray = Tape::noise(seconds, 10_522)
        .sweeping(|t| 2_700.0 - 900.0 * t, 0.4)
        .shaped(|t| (t / 0.06).min(1.0) * (-t / 0.25).exp());
    let mut out = spray
        .shaped(|t| 0.7 * ((1.1 - t) / 0.2).min(1.0))
        .with(&bang, 1.4);
    for (at, size) in scattered(0.7, 24.0, 10_523) {
        let hz = 900.0 + 1_600.0 * size;
        let drop = Tape::tone(0.03, move |t| hz * (1.0 + 10.0 * t), &[1.0]).struck(0.001, 0.007);
        out = out.with_at(&drop, 0.2 + at, 0.16);
    }
    out
}
