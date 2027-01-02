//! What is heard of what people fire: a bow, a sling, a marker and a net, and where it goes in
//! or through.

use crate::tape::{Tape, scattered};
use std::f32::consts::{PI, TAU};

pub(super) fn bow_string() -> Tape {
    // A string that is caught by its own stretch, the limbs that hum after it, and the arrow
    // past a cheek.
    let string = Tape::tone(
        0.45,
        |t| 148.0 + 46.0 * (-t / 0.02).exp(),
        &[0.7, 1.0, 0.8, 0.6, 0.45, 0.3, 0.2],
    )
    .shaped(|t| (t * 2_000.0).min(1.0) * (-t / 0.07).exp());
    let limbs = Tape::ring(0.45, &[(96.0, 0.09, 1.0), (415.0, 0.03, 0.6)]);
    let slap = Tape::noise(0.45, 12_401)
        .band(1_700.0, 0.6)
        .struck(0.0006, 0.008);
    let goes = Tape::noise(0.25, 12_402)
        .sweeping(|t| 3_400.0 - 7_000.0 * t, 1.5)
        .shaped(|t| (t / 0.02).min(1.0) * (-t / 0.06).exp());
    string
        .with(&limbs, 0.3)
        .with(&slap, 3.0)
        .with_at(&goes, 0.02, 0.5)
}

pub(super) fn band_snaps() -> Tape {
    // Two bands of rubber shrink back to what they were and slap on a fork.
    let snap = Tape::noise(0.2, 12_411)
        .band(2_300.0, 0.6)
        .struck(0.0004, 0.006);
    let rubber = Tape::tone(0.2, |t| 520.0 - 900.0 * t, &[1.0, 0.6, 0.4, 0.2])
        .shaped(|t| (t * 1_500.0).min(1.0) * (-t / 0.025).exp());
    Tape::blank(0.25)
        .with(&rubber, 0.9)
        .with(&snap, 2.6)
        .with_at(&snap, 0.022, 1.6)
}

pub(super) fn marker_pops() -> Tape {
    // A breath of gas behind a ball of paint, through a long tube.
    let gas = Tape::noise(0.22, 12_421)
        .band(1_350.0, 0.5)
        .struck(0.0008, 0.02);
    let tube = Tape::ring(
        0.22,
        &[
            (310.0, 0.018, 1.0),
            (930.0, 0.018, 1.0),
            (1_550.0, 0.012, 0.5),
        ],
    );
    let bolt = Tape::ring(0.08, &[(2_900.0, 0.008, 1.0), (1_700.0, 0.008, 0.6)]);
    Tape::blank(0.28)
        .with(&gas.low(1_900.0), 1.6)
        .with(&tube, 1.8)
        .with_at(&bolt, 0.06, 0.35)
}

pub(super) fn net_flies() -> Tape {
    // A charge of gas throws out four weights, and cord unfolds behind them.
    let charge = Tape::noise(0.4, 12_431)
        .low(900.0)
        .struck(0.002, 0.05)
        .with(&Tape::ring(0.4, &[(118.0, 0.05, 1.0)]), 0.3);
    let cord = Tape::noise(0.6, 12_432)
        .band(1_500.0, 0.6)
        .shaped(|t| (PI * t / 0.6).sin() * (0.5 + 0.5 * (TAU * 17.0 * t).sin()));
    Tape::blank(0.75)
        .with(&charge, 1.4)
        .with_at(&cord, 0.08, 0.42)
}

pub(super) fn arrow_sticks() -> Tape {
    // A point goes in, and the shaft behind it shakes itself still.
    let goes_in = Tape::ring(0.15, &[(182.0, 0.016, 1.0), (430.0, 0.012, 0.8)]).with(
        &Tape::noise(0.15, 12_441)
            .band(1_100.0, 0.6)
            .struck(0.0006, 0.008),
        4.0,
    );
    let shakes = Tape::tone(0.5, |t| 62.0 + 8.0 * t, &[0.5, 1.0, 0.9, 0.7, 0.5, 0.3])
        .shaped(|t| (t / 0.01).min(1.0) * (-t / 0.11).exp());
    Tape::blank(0.55)
        .with(&goes_in, 1.0)
        .with_at(&shakes, 0.008, 0.5)
}

pub(super) fn through_boards() -> Tape {
    // A board is holed before it can bend: a crack, splinters, and the fence that knocks.
    let crack = Tape::noise(0.3, 12_451)
        .band(1_900.0, 0.5)
        .struck(0.0003, 0.009);
    let board = Tape::ring(
        0.3,
        &[
            (286.0, 0.022, 0.5),
            (640.0, 0.022, 1.0),
            (1_460.0, 0.014, 0.8),
        ],
    );
    let splinter = Tape::noise(0.03, 12_452)
        .band(3_200.0, 0.9)
        .struck(0.0004, 0.004);
    let mut out = Tape::blank(0.6).with(&crack, 7.0).with(&board, 0.7);
    for (at, size) in scattered(0.3, 34.0, 12_453) {
        out = out.with_at(
            &splinter,
            0.02 + at,
            0.45 * size * (1.0 - 2.5 * at).max(0.1),
        );
    }
    out
}

pub(super) fn through_leaves() -> Tape {
    // Leaves torn in a straight line, twigs that snap, and the rest of the hedge that settles.
    let rips = Tape::noise(0.3, 12_461)
        .band(3_300.0, 0.5)
        .struck(0.003, 0.05);
    let settles = Tape::noise(0.9, 12_462)
        .band(4_200.0, 0.5)
        .shaped(|t| (t / 0.08).min(1.0) * (-t / 0.25).exp());
    let twig = Tape::ring(0.04, &[(1_500.0, 0.005, 1.0), (2_700.0, 0.004, 0.7)]);
    Tape::blank(0.95)
        .with(&rips, 1.4)
        .with_at(&settles, 0.05, 0.5)
        .with_at(&twig, 0.006, 0.7)
        .with_at(&twig, 0.03, 0.5)
        .with_at(&twig, 0.07, 0.35)
}

pub(super) fn through_steel() -> Tape {
    // In at one side of a car and out at the other: two thin sheets, and the cab rings between
    // them.
    let sheet = |hz: f32, seed: u64| {
        Tape::ring(
            0.6,
            &[
                (hz, 0.07, 0.5),
                (hz * 1.7, 0.08, 1.0),
                (hz * 3.1, 0.055, 0.9),
                (hz * 5.2, 0.02, 0.35),
            ],
        )
        .with(
            &Tape::noise(0.6, seed)
                .band(2_600.0, 0.5)
                .struck(0.0003, 0.009),
            6.0,
        )
    };
    let cab = Tape::noise(0.5, 12_473).low(260.0).struck(0.004, 0.06);
    Tape::blank(0.8)
        .with(&sheet(395.0, 12_471), 1.0)
        .with_at(&sheet(460.0, 12_472), 0.03, 0.8)
        .with_at(&cab, 0.01, 1.5)
}
