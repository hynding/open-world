//! One thing against another.

use crate::tape::{Mode, Tape, scattered};
use ow_destruction::Material;

/// The pitches a thing of about a metre rings with when it is struck, for
/// how long, and how loud and how high the knock itself is.
fn rings(material: Material) -> (&'static [Mode], f32, (f32, f32)) {
    match material {
        Material::Glass => (
            &[
                (2_150.0, 0.09, 0.8),
                (3_720.0, 0.07, 1.0),
                (5_480.0, 0.05, 0.7),
                (8_100.0, 0.03, 0.4),
            ],
            0.5,
            (0.3, 5_000.0),
        ),
        Material::Steel => (
            &[
                (285.0, 0.22, 0.6),
                (610.0, 0.3, 0.9),
                (1_130.0, 0.24, 1.0),
                (1_790.0, 0.17, 0.7),
                (2_860.0, 0.1, 0.5),
                (4_300.0, 0.05, 0.3),
            ],
            1.3,
            (0.8, 2_400.0),
        ),
        Material::Aluminium => (
            &[
                (720.0, 0.12, 0.7),
                (1_490.0, 0.1, 1.0),
                (2_640.0, 0.07, 0.8),
                (4_150.0, 0.04, 0.5),
            ],
            0.7,
            (0.8, 3_000.0),
        ),
        Material::Concrete => (
            &[(140.0, 0.03, 1.0), (310.0, 0.02, 0.7), (820.0, 0.008, 0.4)],
            0.3,
            (1.6, 700.0),
        ),
        Material::Masonry => (
            &[
                (170.0, 0.03, 1.0),
                (420.0, 0.02, 0.7),
                (1_100.0, 0.008, 0.4),
            ],
            0.3,
            (1.5, 850.0),
        ),
        Material::Wood => (
            &[
                (240.0, 0.05, 1.0),
                (530.0, 0.035, 0.9),
                (960.0, 0.02, 0.5),
                (1_700.0, 0.01, 0.3),
            ],
            0.35,
            (0.8, 1_200.0),
        ),
        Material::Plastic => (
            &[
                (390.0, 0.03, 1.0),
                (870.0, 0.02, 0.8),
                (1_650.0, 0.012, 0.5),
            ],
            0.25,
            (0.8, 1_500.0),
        ),
        Material::Fabric => (&[(85.0, 0.03, 0.5)], 0.25, (3.2, 380.0)),
        Material::Rope => (&[(260.0, 0.02, 0.15)], 0.2, (2.0, 1_300.0)),
        Material::Soil => (&[(72.0, 0.04, 0.5), (130.0, 0.03, 0.4)], 0.3, (3.6, 420.0)),
        Material::Plant => (&[(190.0, 0.03, 0.5)], 0.45, (1.8, 1_500.0)),
    }
}

pub(super) fn struck(material: Material) -> Tape {
    let (modes, seconds, (knock, about_hz)) = rings(material);
    let seed = 800 + u64::from(material.number());
    let dies_s = if material == Material::Plant {
        0.07
    } else {
        0.012
    };
    Tape::ring(seconds, modes).with(
        &Tape::noise(seconds, seed)
            .band(about_hz, 0.6)
            .struck(0.001, dies_s),
        knock,
    )
}

/// Pieces coming down after something broke: how many, over how long, and
/// what each sounds like at a size from 0 to 1.
fn pieces(
    out: Tape,
    (many, over_s): (f32, f32),
    from_s: f32,
    seed: u64,
    piece: impl Fn(f32) -> Tape,
) -> Tape {
    // A few sizes are enough to sound like many.
    let sizes: Vec<Tape> = (0..7).map(|size| piece(size as f32 / 6.0)).collect();
    let mut out = out;
    for (at, size) in scattered(1.0, many, seed) {
        // Most of them early.
        let at_s = from_s + at * at * over_s;
        let which = (size * 6.99) as usize;
        out = out.with_at(&sizes[which], at_s, (1.0 - 0.75 * at) * (0.4 + 0.6 * size));
    }
    out
}

pub(super) fn broken(material: Material) -> Tape {
    let seed = 850 + 10 * u64::from(material.number());
    match material {
        Material::Glass => {
            let burst = Tape::noise(1.6, seed).high(1_800.0).struck(0.001, 0.05);
            pieces(burst, (75.0, 1.2), 0.01, seed + 1, |size| {
                let hz = 7_800.0 - 4_800.0 * size;
                Tape::ring(
                    0.16,
                    &[
                        (hz, 0.03, 0.8),
                        (hz * 1.51, 0.02, 0.6),
                        (hz * 0.73, 0.02, 0.3),
                    ],
                )
            })
        }
        Material::Steel | Material::Aluminium => {
            // A car's worth of sheet folding up, and what falls off it.
            let high = if material == Material::Steel {
                1.0
            } else {
                1.5
            };
            let boom = Tape::ring(2.0, &[(88.0 * high, 0.12, 1.0), (176.0 * high, 0.08, 0.7)]);
            let crunch = Tape::noise(2.0, seed)
                .band(950.0 * high, 0.4)
                .struck(0.004, 0.13)
                .driven(2.0);
            let out = boom.with(&crunch, 1.3).with(&struck(material), 0.6);
            pieces(out, (26.0, 1.2), 0.04, seed + 1, |size| {
                let hz = (2_300.0 - 1_500.0 * size) * high;
                Tape::ring(
                    0.4,
                    &[
                        (hz, 0.06, 0.6),
                        (hz * 1.83, 0.04, 0.5),
                        (hz * 2.71, 0.02, 0.3),
                    ],
                )
                .with(
                    &Tape::noise(0.4, seed + 2)
                        .band(hz, 0.7)
                        .struck(0.001, 0.012),
                    0.7,
                )
            })
        }
        Material::Concrete | Material::Masonry => {
            let boom = Tape::noise(2.6, seed).low(190.0).struck(0.008, 0.2).with(
                &Tape::noise(2.6, seed + 1)
                    .band(800.0, 0.4)
                    .struck(0.003, 0.1),
                1.0,
            );
            let dust = Tape::noise(2.6, seed + 2)
                .band(2_600.0, 0.5)
                .struck(0.2, 0.5);
            pieces(
                boom.with(&dust, 0.12),
                (70.0, 1.9),
                0.05,
                seed + 3,
                |size| {
                    let hz = 900.0 - 720.0 * size;
                    Tape::ring(0.12, &[(hz, 0.018, 0.9), (hz * 2.2, 0.01, 0.5)]).with(
                        &Tape::noise(0.12, seed + 4)
                            .band(hz * 2.0, 0.6)
                            .struck(0.001, 0.01),
                        0.9,
                    )
                },
            )
        }
        Material::Wood | Material::Plastic => {
            let crack = Tape::noise(1.3, seed)
                .band(1_700.0, 0.4)
                .struck(0.001, 0.03);
            let out = crack.with(&struck(material), 0.8);
            pieces(out, (24.0, 0.8), 0.015, seed + 1, |size| {
                let hz = 2_000.0 - 1_500.0 * size;
                Tape::noise(0.09, seed + 2)
                    .band(hz * 1.4, 0.9)
                    .struck(0.0006, 0.006)
                    .with(&Tape::ring(0.09, &[(hz, 0.014, 0.5)]), 0.8)
            })
        }
        Material::Plant => {
            // The trunk snaps, the crown comes down, and it hits the ground.
            let snap = pieces(Tape::blank(3.0), (16.0, 0.5), 0.0, seed, |size| {
                Tape::noise(0.12, seed + 1)
                    .band(1_900.0 - 1_100.0 * size, 0.7)
                    .struck(0.0006, 0.012)
            });
            let falling = Tape::noise(3.0, seed + 2)
                .band(3_200.0, 0.5)
                .shaped(|t| (t / 1.2).min(1.0).powi(2) * (1.0 - (t - 1.2).max(0.0) / 0.9).max(0.0));
            let ground = struck(Material::Soil);
            snap.with(&falling, 0.6).with_at(&ground, 1.25, 0.3)
        }
        Material::Fabric | Material::Rope => {
            // Threads going one after another, faster and faster.
            let mut out = Tape::blank(0.7);
            let thread = Tape::noise(0.006, seed)
                .band(2_600.0, 0.6)
                .struck(0.0004, 0.0012);
            let mut at = 0.0;
            let mut gap = 0.012;
            while at < 0.5 {
                out = out.with_at(&thread, at, 0.6 + at);
                at += gap;
                gap = (gap * 0.985).max(0.003);
            }
            out
        }
        Material::Soil => Tape::noise(1.2, seed).low(330.0).struck(0.02, 0.24).with(
            &Tape::noise(1.2, seed + 1)
                .band(1_200.0, 0.4)
                .struck(0.08, 0.2),
            0.22,
        ),
    }
}

pub(super) fn punch() -> Tape {
    Tape::ring(0.22, &[(95.0, 0.03, 1.0), (185.0, 0.02, 0.8)]).with(
        &Tape::noise(0.22, 951).band(950.0, 0.6).struck(0.001, 0.016),
        4.0,
    )
}

pub(super) fn ball() -> Tape {
    Tape::ring(
        0.25,
        &[(205.0, 0.03, 1.0), (430.0, 0.02, 0.7), (790.0, 0.01, 0.4)],
    )
    .with(
        &Tape::noise(0.25, 961)
            .band(1_600.0, 0.7)
            .struck(0.001, 0.007),
        1.2,
    )
}

pub(super) fn hook() -> Tape {
    // A charge of gas, then the line running out.
    let bang = Tape::ring(0.2, &[(150.0, 0.03, 1.0)]).with(
        &Tape::noise(0.2, 971).band(1_200.0, 0.5).struck(0.001, 0.03),
        1.6,
    );
    let line = Tape::noise(0.9, 972)
        .sweeping(|t| 3_600.0 - 2_100.0 * t, 2.5)
        .shaped(|t| (t / 0.05).min(1.0) * (1.0 - t / 0.9));
    Tape::blank(1.0).with(&bang, 1.0).with_at(&line, 0.04, 0.5)
}

pub(super) fn blast() -> Tape {
    // The front of it cracks, the air it drove out rushes back, streets away it is
    // thrown back from walls, and what it threw up comes down.
    let crack = Tape::noise(0.4, 1_001).high(300.0).struck(0.001, 0.035);
    let boom = Tape::noise(3.6, 1_002).low(190.0).struck(0.004, 0.42);
    let rush = Tape::noise(3.6, 1_003).band(420.0, 0.5).struck(0.05, 0.3);
    let mut out = boom.with(&crack, 0.8).with(&rush, 0.5);
    let echo = Tape::noise(1.6, 1_004).low(260.0).struck(0.05, 0.25);
    for (late, share) in [(0.38, 0.35), (0.71, 0.22), (1.18, 0.14)] {
        out = out.with_at(&echo, late, share);
    }
    for (index, (at, size)) in scattered(1.9, 26.0, 1_005).into_iter().enumerate() {
        let clod = Tape::noise(0.12, 1_010 + index as u64)
            .band(700.0 + 900.0 * size, 0.6)
            .struck(0.002, 0.02);
        out = out.with_at(&clod, 0.8 + at, 0.05 + 0.07 * size);
    }
    out.driven(0.8)
}

pub(super) fn firework() -> Tape {
    // A thump that is felt, thrown back once from the town, and sparks that crackle.
    let thump = Tape::noise(2.4, 1_101).low(260.0).struck(0.002, 0.2);
    let crack = Tape::noise(0.3, 1_102).band(900.0, 0.4).struck(0.001, 0.03);
    let echo = Tape::noise(1.2, 1_103).low(220.0).struck(0.04, 0.2);
    let mut out = thump.with(&crack, 0.7).with_at(&echo, 0.55, 0.25);
    for (index, (at, size)) in scattered(1.3, 45.0, 1_104).into_iter().enumerate() {
        let snap = Tape::noise(0.05, 1_110 + index as u64)
            .band(1_800.0 + 1_600.0 * size, 0.7)
            .struck(0.0005, 0.007);
        out = out.with_at(&snap, 0.35 + at, 0.05 + 0.1 * size);
    }
    out.driven(0.6)
}

pub(super) fn canopy() -> Tape {
    // A rustle, a crack as it fills, and a few flaps.
    let rustle = Tape::noise(1.2, 981)
        .band(1_900.0, 0.5)
        .shaped(|t| if t < 0.35 { t / 0.35 * 0.4 } else { 0.0 });
    let whump = Tape::noise(0.6, 982).low(420.0).struck(0.006, 0.07);
    let flap = Tape::noise(0.15, 983).band(700.0, 0.5).struck(0.01, 0.025);
    rustle
        .with_at(&whump, 0.35, 2.0)
        .with_at(&flap, 0.55, 0.7)
        .with_at(&flap, 0.7, 0.5)
        .with_at(&flap, 0.83, 0.3)
}
