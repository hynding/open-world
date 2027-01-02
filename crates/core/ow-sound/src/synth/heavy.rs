//! What is heard as large things go over: boxes of steel that boom, and stone.

use crate::tape::{Tape, scattered};
use std::f32::consts::TAU;

pub(super) fn hollow_boom() -> Tape {
    // An empty box of sheet steel as large as a room: its walls boom, its doors rattle, and it
    // rocks once more before it lies still.
    let walls = Tape::ring(
        2.0,
        &[
            (64.0, 0.32, 1.0),
            (117.0, 0.3, 0.9),
            (203.0, 0.26, 0.8),
            (338.0, 0.2, 0.7),
            (611.0, 0.13, 0.45),
            (1_180.0, 0.07, 0.3),
        ],
    )
    .with(
        &Tape::noise(2.0, 12_601)
            .band(620.0, 0.4)
            .struck(0.002, 0.05),
        2.2,
    );
    let doors = Tape::ring(0.2, &[(740.0, 0.03, 1.0), (1_690.0, 0.02, 0.7)]);
    let mut out = Tape::blank(2.5)
        .with(&walls, 1.0)
        .with_at(&walls, 0.42, 0.45)
        .with_at(&walls, 0.66, 0.2);
    for (at, size) in scattered(0.9, 14.0, 12_602) {
        out = out.with_at(&doors, 0.05 + at, 0.35 * size * (1.0 - at));
    }
    out.shaped(|t| ((2.5 - t) / 0.5).clamp(0.0, 1.0))
}

pub(super) fn stone_falls() -> Tape {
    // A block of stone or concrete on paving: no ring in it at all, a crack at the edge, grit
    // that runs on.
    let thud = Tape::noise(0.6, 12_611)
        .band(260.0, 0.5)
        .struck(0.003, 0.05)
        .with(
            &Tape::ring(
                0.6,
                &[(88.0, 0.05, 0.5), (205.0, 0.045, 1.0), (440.0, 0.02, 0.6)],
            ),
            0.7,
        );
    let crack = Tape::noise(0.3, 12_612)
        .band(1_400.0, 0.5)
        .struck(0.0006, 0.018);
    let grains = Tape::noise(0.02, 12_613)
        .band(2_900.0, 0.8)
        .struck(0.0004, 0.003);
    let mut out = Tape::blank(1.4)
        .with(&thud, 1.4)
        .with(&crack, 6.5)
        .with_at(&thud, 0.3, 0.7)
        .with_at(&crack, 0.3, 2.6);
    for (at, size) in scattered(0.9, 46.0, 12_614) {
        out = out.with_at(&grains, 0.06 + at, 0.35 * size * (1.0 - at));
    }
    out
}

pub(super) fn frame_falls() -> Tape {
    // A frame of light tubes, or a table with its chairs: it clatters down in several blows,
    // and the last piece spins on its rim.
    let tube = |hz: f32, seed: u64| {
        Tape::ring(
            0.35,
            &[
                (hz, 0.05, 1.0),
                (hz * 2.1, 0.04, 0.8),
                (hz * 3.9, 0.02, 0.5),
            ],
        )
        .with(
            &Tape::noise(0.35, seed)
                .band(hz * 2.5, 0.6)
                .struck(0.0005, 0.01),
            1.3,
        )
    };
    let mut out = Tape::blank(1.6);
    for (number, (at_s, hz, loud)) in [
        (0.0_f32, 330.0_f32, 1.0_f32),
        (0.09, 520.0, 0.7),
        (0.17, 410.0, 0.8),
        (0.31, 680.0, 0.5),
        (0.44, 455.0, 0.5),
        (0.62, 590.0, 0.3),
    ]
    .into_iter()
    .enumerate()
    {
        out = out.with_at(&tube(hz, 12_621 + number as u64), at_s, loud);
    }
    let spins = Tape::tone(0.9, |t| 505.0 + 40.0 * t, &[1.0, 0.6, 0.3]).shaped(|t| {
        let turns = 7.0 * t + 8.0 * t * t;
        (TAU * turns).sin().max(0.0).powi(3) * ((0.9 - t) / 0.9).max(0.0)
    });
    out.with_at(&spins, 0.66, 0.3)
}
