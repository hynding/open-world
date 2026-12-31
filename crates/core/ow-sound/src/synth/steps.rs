//! Feet, on the ground and in the water.

use crate::tape::{Tape, scattered};

/// A heel, and the sole after it.
fn foot(heel: &Tape, sole: &Tape, apart_s: f32) -> Tape {
    Tape::blank(apart_s + sole.seconds().max(heel.seconds()))
        .with(heel, 1.0)
        .with_at(sole, apart_s, 0.6)
}

pub(super) fn paving() -> Tape {
    let heel = Tape::ring(
        0.12,
        &[
            (180.0, 0.012, 0.7),
            (620.0, 0.008, 0.7),
            (1_450.0, 0.005, 0.5),
        ],
    )
    .with(
        &Tape::noise(0.12, 11)
            .band(1_700.0, 0.7)
            .struck(0.001, 0.007),
        1.2,
    );
    let sole = Tape::noise(0.12, 12)
        .band(1_300.0, 0.6)
        .struck(0.012, 0.022);
    foot(&heel, &sole, 0.045)
}

pub(super) fn sand() -> Tape {
    // Grains sliding over each other: a soft press and a crunch.
    let mut grains = Tape::noise(0.3, 21).band(2_200.0, 0.5).struck(0.04, 0.06);
    for (at, size) in scattered(0.16, 260.0, 22) {
        let grain = Tape::noise(0.004, (at * 1e6) as u64).struck(0.0005, 0.001);
        grains = grains.with_at(&grain, at, 0.25 * size);
    }
    grains
        .low(6_000.0)
        .with(&Tape::noise(0.3, 23).low(300.0).struck(0.01, 0.03), 1.2)
}

pub(super) fn grass() -> Tape {
    let blades = Tape::noise(0.3, 31).band(3_000.0, 0.6).struck(0.03, 0.05);
    Tape::noise(0.3, 32)
        .low(420.0)
        .struck(0.004, 0.025)
        .with(&blades, 0.5)
}

pub(super) fn boards() -> Tape {
    // Planks over nothing: a knock with a hollow under it.
    let heel = Tape::ring(
        0.3,
        &[
            (165.0, 0.055, 1.0),
            (310.0, 0.04, 0.8),
            (540.0, 0.022, 0.5),
            (980.0, 0.01, 0.3),
        ],
    )
    .with(
        &Tape::noise(0.3, 41).band(900.0, 0.7).struck(0.001, 0.008),
        0.6,
    );
    let sole = Tape::ring(0.25, &[(210.0, 0.04, 0.6), (400.0, 0.02, 0.4)]);
    foot(&heel, &sole, 0.05)
}

pub(super) fn wet() -> Tape {
    let mut slap = Tape::noise(0.4, 51).band(1_600.0, 0.5).struck(0.004, 0.04);
    for (at, size) in scattered(0.22, 90.0, 52) {
        slap = slap.with_at(&drop(1_200.0 + 3_000.0 * size), 0.03 + at, 0.25);
    }
    slap
}

/// One drop falling into water: the bubble under it sings, rising.
fn drop(hz: f32) -> Tape {
    Tape::tone(0.03, |t| hz * (1.0 + t * 12.0), &[1.0]).struck(0.001, 0.007)
}

pub(super) fn land() -> Tape {
    Tape::ring(0.35, &[(92.0, 0.05, 1.0), (170.0, 0.035, 0.7)])
        .with(
            &Tape::noise(0.35, 61).band(460.0, 0.6).struck(0.002, 0.035),
            3.0,
        )
        .with(
            &Tape::noise(0.35, 62).band(1_500.0, 0.6).struck(0.02, 0.04),
            0.4,
        )
}

pub(super) fn splash() -> Tape {
    // The slap, the cavity closing, then what was thrown up coming down.
    let slap = Tape::noise(1.6, 71).band(1_100.0, 0.4).struck(0.004, 0.07);
    let cavity = Tape::tone(0.5, |t| 90.0 + 260.0 * t, &[1.0, 0.4]).struck(0.05, 0.09);
    let spray = Tape::noise(1.6, 72).band(3_600.0, 0.5).struck(0.14, 0.24);
    let mut out = slap.with_at(&cavity, 0.05, 0.35).with(&spray, 0.55);
    for (at, size) in scattered(0.9, 90.0, 73) {
        out = out.with_at(&drop(700.0 + 2_600.0 * size), 0.25 + at, 0.12 * (1.0 - at));
    }
    out
}

pub(super) fn stroke() -> Tape {
    let mut out = Tape::noise(0.75, 81)
        .sweeping(|t| 500.0 + 1_600.0 * t, 0.8)
        .shaped(|t| (std::f32::consts::PI * t / 0.75).sin().powi(2));
    for (at, size) in scattered(0.5, 40.0, 82) {
        out = out.with_at(&drop(600.0 + 1_600.0 * size), 0.15 + at, 0.18);
    }
    out
}

pub(super) fn paddle() -> Tape {
    // The blade goes in with a plop, pulls the water round itself, and drips as it comes out.
    let seconds = 0.95;
    let dip = Tape::tone(0.12, |t| 260.0 + 1_900.0 * t, &[1.0, 0.3]).struck(0.004, 0.03);
    let pull = Tape::noise(seconds, 91)
        .sweeping(|t| 420.0 + 700.0 * t, 0.8)
        .shaped(|t| (std::f32::consts::PI * (t / 0.7).min(1.0)).sin().powi(2));
    let mut out = pull.with_at(&dip, 0.02, 0.9);
    for (at, size) in scattered(0.3, 45.0, 92) {
        out = out.with_at(&drop(800.0 + 1_800.0 * size), 0.6 + at, 0.3 * (1.0 - at));
    }
    out
}
