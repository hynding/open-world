//! What trains and level crossings sound like.

use crate::tape::{Tape, wander};
use std::f32::consts::TAU;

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

pub(super) fn brake_squeal() -> Tape {
    // Blocks of iron pressed on the treads of the wheels: each wheel sings at a pitch of its
    // own, and swells and fades as it turns.
    let seconds = 3.0;
    let mut out = Tape::noise(seconds + 0.3, 2_121)
        .band(1_500.0, 0.8)
        .seamless(0.3)
        .shaped(|_| 0.35);
    // Whole numbers of waves go round, so that the end meets the start.
    for (index, (waves, loud, quick)) in [
        (6_390.0_f32, 1.0, 5.0),
        (6_420.0, 0.8, 4.0),
        (8_130.0, 0.5, 7.0),
        (12_810.0, 0.25, 6.0),
    ]
    .into_iter()
    .enumerate()
    {
        let sings = Tape::of(seconds, move |t| (TAU * waves / seconds * t).sin());
        let seed = 2_122 + index as u64;
        out = out.with(
            &sings.shaped(move |t| 0.25 + 0.75 * wander(t, seconds, quick, seed)),
            0.3 * loud,
        );
    }
    out
}

pub(super) fn train_doors() -> Tape {
    // Two notes that tell people to stand clear, and doors that slide and meet.
    let note = |hz: f32| {
        Tape::ring(
            0.7,
            &[
                (hz, 0.16, 1.0),
                (hz * 2.0, 0.09, 0.4),
                (hz * 3.0, 0.05, 0.15),
            ],
        )
    };
    let slides = Tape::noise(1.0, 2_131)
        .band(620.0, 0.6)
        .with(&Tape::noise(1.0, 2_132).band(1_900.0, 1.0), 0.4)
        .shaped(|t| (t / 0.1).min(1.0) * ((1.0 - t) / 0.12).clamp(0.0, 1.0));
    let meets = Tape::ring(0.25, &[(170.0, 0.04, 1.0), (430.0, 0.025, 0.7)]);
    Tape::blank(2.3)
        .with(&note(784.0), 0.8)
        .with_at(&note(622.3), 0.3, 0.8)
        .with_at(&slides, 0.85, 0.9)
        .with_at(&meets, 1.8, 0.9)
}

pub(super) fn tram_bell() -> Tape {
    // A gong under the floor of the cab, struck twice.
    let gong = Tape::ring(
        1.4,
        &[
            (590.0, 0.4, 0.8),
            (1_110.0, 0.34, 1.0),
            (1_730.0, 0.2, 0.55),
            (2_640.0, 0.1, 0.3),
        ],
    )
    .with(
        &Tape::noise(1.4, 2_141)
            .band(2_400.0, 0.8)
            .struck(0.0008, 0.008),
        0.5,
    );
    Tape::blank(1.75)
        .with(&gong, 1.0)
        .with_at(&gong, 0.32, 0.85)
        .shaped(|t| ((1.75 - t) / 0.3).clamp(0.0, 1.0))
}

pub(super) fn coupling() -> Tape {
    // The slack between two cars of a freight train runs out: tonnes of steel are caught by a
    // knuckle, and the empty car booms.
    let knuckle = Tape::ring(
        1.3,
        &[
            (92.0, 0.16, 1.0),
            (215.0, 0.14, 0.9),
            (470.0, 0.1, 0.8),
            (1_060.0, 0.05, 0.45),
        ],
    )
    .with(
        &Tape::noise(1.3, 2_151).band(700.0, 0.5).struck(0.001, 0.03),
        1.2,
    );
    Tape::blank(1.5)
        .with(&knuckle, 1.0)
        .with_at(&knuckle, 0.07, 0.5)
}
