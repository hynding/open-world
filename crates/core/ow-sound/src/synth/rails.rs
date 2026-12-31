//! What trains and level crossings sound like.

use crate::tape::{Tape, wander};

pub(super) fn train_horn() -> Tape {
    // Five trumpets blown by one valve: D sharp, F sharp, G sharp, B and the D sharp above.
    let seconds = 2.6;
    let trumpet = |hz: f32, late_s: f32, wide: f32| {
        let overtones: Vec<f32> = (1..=14)
            .map(|over| {
                let favoured = 1.0 / (1.0 + ((over as f32 * hz - 1_300.0) / 900.0).powi(2));
                (0.3 + favoured) / (over as f32).powf(0.7)
            })
            .collect();
        Tape::tone(
            seconds,
            // The pitch comes up as the plate begins to swing.
            move |t| hz * (1.0 - 0.03 * (-(t - late_s).max(0.0) * 14.0).exp()) * wide,
            &overtones,
        )
        .shaped(move |t| ((t - late_s) / 0.09).clamp(0.0, 1.0))
    };
    let chord = [
        (311.1, 0.0, 1.0),
        (370.0, 0.012, 1.002),
        (415.3, 0.02, 0.998),
        (493.9, 0.008, 1.001),
        (622.3, 0.028, 0.999),
    ];
    let mut out = Tape::blank(seconds);
    for (hz, late_s, wide) in chord {
        out = out.with(&trumpet(hz, late_s, wide), 0.5);
    }
    let breath = Tape::noise(seconds, 2_101).band(2_600.0, 0.7);
    out.with(&breath, 0.12)
        .shaped(move |t| ((seconds - t) / 0.35).clamp(0.0, 1.0).powf(1.5))
}

pub(super) fn train_wheels() -> Tape {
    // Heavy steel rolling on steel, and two axles at a time over a joint.
    let seconds = 4.0;
    let knock = Tape::ring(
        0.25,
        &[
            (140.0, 0.04, 1.0),
            (390.0, 0.03, 0.7),
            (1_150.0, 0.012, 0.35),
        ],
    );
    let mut out = Tape::noise(seconds + 0.4, 2_111)
        .band(230.0, 0.6)
        .with(&Tape::noise(seconds + 0.4, 2_112).band(620.0, 1.2), 0.5)
        .with(&Tape::noise(seconds + 0.4, 2_113).low(90.0), 0.7)
        .with(&Tape::noise(seconds + 0.4, 2_114).band(2_900.0, 6.0), 0.12)
        .seamless(0.4)
        .shaped(|t| 0.8 + 0.3 * wander(t, seconds, 2.0, 2_111));
    for joint in 0..4 {
        let at_s = joint as f32;
        for axle_s in [0.05, 0.2, 0.55, 0.7] {
            out = out.round(&knock, at_s + axle_s, 1.3);
        }
    }
    out
}

pub(super) fn crossing_bell() -> Tape {
    // A clapper on a small steel gong a little over three times a second.
    let (seconds, blows) = (1.8, 6);
    let gong = Tape::ring(
        0.8,
        &[
            (740.0, 0.3, 0.8),
            (1_290.0, 0.22, 1.0),
            (2_080.0, 0.12, 0.5),
            (3_350.0, 0.06, 0.25),
        ],
    );
    let mut out = Tape::blank(seconds);
    for blow in 0..blows {
        out = out.round(&gong, seconds * blow as f32 / blows as f32, 0.6);
    }
    out
}
