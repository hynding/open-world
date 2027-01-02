//! What is heard in shops and halls as people take things, break them and knock them over.

use crate::tape::{AH, EH, Tape, scattered};
use std::f32::consts::PI;

/// Pieces that ring as they come to rest on a floor: how many, over how long, and how high the
/// largest and the smallest of them are, in hertz.
fn tinkles(
    out: Tape,
    (many, over_s): (f32, f32),
    (least_hz, most_hz): (f32, f32),
    (dies_s, seed): (f32, u64),
) -> Tape {
    let sizes: Vec<Tape> = (0..6)
        .map(|size| {
            let hz = most_hz - (most_hz - least_hz) * size as f32 / 5.0;
            Tape::ring(
                dies_s * 6.0,
                &[
                    (hz, dies_s, 0.9),
                    (hz * 1.58, dies_s * 0.6, 0.6),
                    (hz * 2.33, dies_s * 0.3, 0.25),
                ],
            )
        })
        .collect();
    let mut out = out;
    for (at, size) in scattered(1.0, many, seed) {
        let which = (size * 5.99) as usize;
        let loud = (1.0 - 0.8 * at) * (0.35 + 0.5 * size);
        out = out.with_at(&sizes[which], 0.02 + at * at * over_s, loud);
    }
    out
}

pub(super) fn glass_up() -> Tape {
    // A bottle leaves the others on its shelf and touches one of them on the way.
    let touch = |hz: f32| {
        Tape::ring(
            0.35,
            &[
                (hz, 0.055, 1.0),
                (hz * 2.13, 0.03, 0.6),
                (hz * 3.4, 0.014, 0.3),
            ],
        )
    };
    let slides = Tape::noise(0.14, 11_001)
        .band(1_900.0, 0.7)
        .shaped(|t| (PI * t / 0.14).sin());
    Tape::blank(0.55)
        .with(&slides, 0.25)
        .with_at(&touch(1_820.0), 0.09, 1.0)
        .with_at(&touch(2_140.0), 0.17, 0.45)
}

pub(super) fn packet_up() -> Tape {
    // Foil and paper that give under fingers: many small cracks, in two squeezes.
    let crack = Tape::noise(0.012, 11_011)
        .band(4_300.0, 0.7)
        .struck(0.0004, 0.0025);
    let soft = Tape::noise(0.02, 11_012)
        .band(2_300.0, 0.6)
        .struck(0.0008, 0.005);
    let mut out = Tape::blank(0.62);
    for (at, size) in scattered(1.0, 90.0, 11_013) {
        // More of them in the middle of each squeeze.
        let (from_s, long_s) = if at < 0.55 { (0.0, 0.3) } else { (0.33, 0.24) };
        let within = if at < 0.55 {
            at / 0.55
        } else {
            (at - 0.55) / 0.45
        };
        let loud = (PI * within).sin() * (0.25 + 0.75 * size * size);
        let piece = if size > 0.45 { &crack } else { &soft };
        out = out.with_at(piece, from_s + within * long_s, loud);
    }
    out
}

pub(super) fn bottle_breaks() -> Tape {
    // The body of it goes with one note and a crack, the pieces skate, and what was in it
    // slaps the floor.
    let pop = Tape::ring(0.2, &[(1_340.0, 0.018, 1.0), (2_790.0, 0.014, 0.8)]);
    let crack = Tape::noise(1.3, 11_021).high(2_200.0).struck(0.0008, 0.022);
    let slap = Tape::noise(0.3, 11_022)
        .band(760.0, 0.6)
        .struck(0.004, 0.035);
    let out = crack.with(&pop, 0.9).with_at(&slap, 0.006, 0.7);
    tinkles(out, (38.0, 0.9), (2_500.0, 6_900.0), (0.026, 11_023))
}

pub(super) fn crockery_breaks() -> Tape {
    // Fired clay is thicker than glass and dies sooner: a dull clack, and shards that clatter
    // and rock until they lie.
    let clack = Tape::ring(
        1.1,
        &[
            (870.0, 0.02, 1.0),
            (1_690.0, 0.015, 0.8),
            (2_880.0, 0.008, 0.5),
        ],
    );
    let crack = Tape::noise(1.1, 11_031)
        .band(2_100.0, 0.5)
        .struck(0.0008, 0.018);
    let out = clack.with(&crack, 1.3);
    let mut out = tinkles(out, (20.0, 0.55), (1_150.0, 3_100.0), (0.013, 11_032));
    // The largest of them rocks to and fro, quicker and quicker.
    let rock = Tape::ring(0.06, &[(1_420.0, 0.009, 1.0), (2_350.0, 0.006, 0.6)]);
    let (mut at, mut gap) = (0.42, 0.085);
    while gap > 0.018 {
        out = out.with_at(&rock, at, 0.16 + gap * 2.0);
        at += gap;
        gap *= 0.82;
    }
    out
}

pub(super) fn food_splats() -> Tape {
    // Something soft meets a hard floor and gives, and what was in it runs out.
    let slap = Tape::noise(0.6, 11_041)
        .band(620.0, 0.5)
        .struck(0.002, 0.03)
        .with(&Tape::ring(0.6, &[(128.0, 0.03, 1.0)]), 0.7);
    let wet = Tape::noise(0.6, 11_042)
        .sweeping(|t| 2_100.0 - 2_300.0 * t, 1.6)
        .shaped(|t| ((t - 0.01) / 0.015).clamp(0.0, 1.0) * (-t / 0.07).exp());
    let mut out = slap.with(&wet, 1.1);
    for (at, size) in scattered(0.35, 30.0, 11_043) {
        let hz = 620.0 + 1_100.0 * size;
        let drop = Tape::tone(0.035, move |t| hz * (1.0 + 9.0 * t), &[1.0]).struck(0.001, 0.008);
        out = out.with_at(&drop, 0.06 + at, 0.22);
    }
    out
}

pub(super) fn goes_over() -> Tape {
    // Two feet of a piece of furniture scrape, its joints crack, what is in it slides, and it
    // comes down on its side and rocks once.
    let seconds = 1.35;
    let scrape = Tape::noise(seconds, 11_051)
        .sweeping(|t| 420.0 + 900.0 * t, 3.5)
        .shaped(|t| {
            let sticks = 0.45 + 0.55 * (PI * 27.0 * t * (1.0 + 0.7 * t)).sin().abs();
            (t / 0.03).min(1.0) * ((0.5 - t) / 0.16).clamp(0.0, 1.0) * sticks
        });
    let joint = Tape::ring(0.1, &[(510.0, 0.014, 1.0), (1_130.0, 0.009, 0.7)]).with(
        &Tape::noise(0.1, 11_052)
            .band(1_700.0, 0.7)
            .struck(0.0006, 0.007),
        0.9,
    );
    let lands = Tape::ring(
        0.4,
        &[
            (96.0, 0.05, 1.0),
            (214.0, 0.04, 0.9),
            (467.0, 0.025, 0.6),
            (980.0, 0.012, 0.35),
        ],
    )
    .with(
        &Tape::noise(0.4, 11_054)
            .band(640.0, 0.5)
            .struck(0.001, 0.03),
        1.6,
    );
    let slides = Tape::noise(0.4, 11_053)
        .band(1_250.0, 0.6)
        .shaped(|t| (t / 0.3).min(1.0).powi(2) * ((0.4 - t) / 0.06).clamp(0.0, 1.0));
    Tape::blank(seconds)
        .with(&scrape, 2.2)
        .with_at(&joint, 0.05, 0.9)
        .with_at(&joint, 0.21, 0.6)
        .with_at(&joint, 0.38, 0.8)
        .with_at(&slides, 0.34, 0.5)
        .with_at(&lands, 0.7, 2.2)
        .with_at(&lands, 0.93, 0.5)
}

pub(super) fn till() -> Tape {
    // Two things go over the glass of the counter, a key is pressed, and the drawer springs
    // open and is pushed shut.
    let beep = Tape::tone(0.085, |_| 1_960.0, &[1.0, 0.12])
        .shaped(|t| (t / 0.004).min(1.0) * ((0.085 - t) / 0.01).clamp(0.0, 1.0));
    let latch = Tape::ring(
        0.5,
        &[
            (1_240.0, 0.09, 0.8),
            (2_480.0, 0.07, 0.6),
            (3_390.0, 0.03, 0.4),
        ],
    );
    let drawer = Tape::noise(0.24, 11_061)
        .band(880.0, 0.7)
        .shaped(|t| (PI * t / 0.24).sin());
    let coin = Tape::ring(0.09, &[(3_900.0, 0.016, 1.0), (6_100.0, 0.01, 0.7)]);
    let stop = Tape::ring(0.2, &[(185.0, 0.03, 1.0), (460.0, 0.02, 0.8)]);
    let mut out = Tape::blank(1.75)
        .with(&beep, 0.55)
        .with_at(&beep, 0.3, 0.55)
        .with_at(&latch, 0.66, 0.7)
        .with_at(&drawer, 0.68, 0.9)
        .with_at(&stop, 0.88, 0.7);
    for (at, size) in scattered(0.3, 24.0, 11_062) {
        out = out.with_at(&coin, 0.92 + at, 0.12 + 0.2 * size);
    }
    out.with_at(&drawer, 1.32, 0.8).with_at(&stop, 1.5, 1.0)
}

pub(super) fn hey_there() -> Tape {
    // One word thrown after somebody who walks out, drawn out and rising, and a shorter one.
    let long_s = 0.42;
    let hey = Tape::voice(
        long_s,
        move |t| 205.0 + 95.0 * (PI * t / long_s).sin(),
        (EH, [330.0, 2_050.0, 2_800.0]),
        0.3,
        11_071,
    )
    .shaped(move |t| (t / 0.03).min(1.0) * ((long_s - t) / 0.1).clamp(0.0, 1.0));
    let breath = Tape::noise(0.06, 11_072)
        .band(1_500.0, 0.5)
        .shaped(|t| (PI * t / 0.06).sin());
    let you = Tape::voice(
        0.24,
        |t| 250.0 - 190.0 * t,
        ([340.0, 1_500.0, 2_400.0], AH),
        0.3,
        11_073,
    )
    .shaped(|t| (t / 0.02).min(1.0) * ((0.24 - t) / 0.07).clamp(0.0, 1.0));
    Tape::blank(0.88)
        .with(&breath, 0.35)
        .with_at(&hey, 0.04, 1.0)
        .with_at(&you, 0.58, 0.85)
        .driven(1.4)
}
