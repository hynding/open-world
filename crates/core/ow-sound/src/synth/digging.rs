//! What is heard of spades and buckets in the ground: sand, earth, clay and rock are told apart
//! by ear as much as by eye.

use crate::tape::{Tape, scattered};
use std::f32::consts::TAU;

fn faded(t: f32, long_s: f32, (rises_s, falls_s): (f32, f32)) -> f32 {
    (t / rises_s).min(1.0) * ((long_s - t) / falls_s).clamp(0.0, 1.0)
}

/// Steel that is struck, and hardly rings for what it is stuck in.
fn blade(rings_s: f32) -> Tape {
    Tape::ring(
        0.6,
        &[
            (690.0, rings_s, 0.7),
            (1_580.0, rings_s * 0.8, 1.0),
            (2_930.0, rings_s * 0.55, 0.7),
            (4_610.0, rings_s * 0.35, 0.4),
        ],
    )
}

/// Grains that fall for some seconds from some second on, so bright in hertz.
fn patters(out: Tape, (from_s, for_s): (f32, f32), hz: f32, each_s: f32, seed: u64) -> Tape {
    let mut out = out;
    for (at, size) in scattered(for_s, each_s, seed) {
        let grain = Tape::noise(0.04, seed + 1 + (size * 6.0) as u64)
            .band(hz * (0.6 + 0.8 * size), 0.9)
            .struck(0.0008, 0.006);
        out = out.with_at(
            &grain,
            from_s + at,
            (0.5 + 0.4 * size) * (1.0 - 0.6 * at / for_s),
        );
    }
    out
}

pub(super) fn spade_sand() -> Tape {
    // It hisses in, lifts with a hush, and the sand runs off it.
    let seconds = 1.25;
    let goes_in = Tape::noise(0.28, 10_401)
        .band(2_900.0, 0.6)
        .shaped(|t| faded(t, 0.28, (0.06, 0.1)));
    let falls = Tape::noise(0.7, 10_402)
        .band(3_700.0, 0.5)
        .shaped(|t| faded(t, 0.7, (0.12, 0.5)));
    Tape::blank(seconds)
        .with(&goes_in, 1.0)
        .with_at(&falls, 0.5, 0.55)
}

pub(super) fn spade_earth() -> Tape {
    // A foot drives it in, roots part, and crumbs fall where the spadeful lands.
    let goes_in = Tape::noise(0.25, 10_411)
        .band(950.0, 0.5)
        .struck(0.02, 0.05);
    let roots = Tape::noise(0.25, 10_412)
        .band(1_900.0, 0.7)
        .shaped(|t| faded(t, 0.25, (0.05, 0.1)) * (0.4 + 0.6 * (TAU * 47.0 * t).sin().abs()));
    let lands = Tape::noise(0.25, 10_413)
        .band(360.0, 0.6)
        .struck(0.004, 0.045);
    let out = Tape::blank(1.2)
        .with(&goes_in, 1.0)
        .with(&blade(0.016), 0.16)
        .with_at(&roots, 0.16, 0.6)
        .with_at(&lands, 0.68, 1.0);
    patters(out, (0.7, 0.4), 1_700.0, 42.0, 10_414)
}

pub(super) fn spade_clay() -> Tape {
    // It slices, sticks, comes away with a smack, and the lump lands like a wet cloth.
    let slices = Tape::noise(0.22, 10_421)
        .band(1_150.0, 1.1)
        .shaped(|t| faded(t, 0.22, (0.03, 0.12)));
    let sucks = Tape::noise(0.3, 10_422)
        .sweeping(|t| 420.0 + 1_900.0 * t, 2.0)
        .shaped(|t| (t / 0.3).powi(2));
    let smack = Tape::tone(0.09, |t| 330.0 + 2_600.0 * t, &[1.0, 0.5]).struck(0.002, 0.02);
    let lands = Tape::noise(0.25, 10_423)
        .band(300.0, 0.6)
        .struck(0.003, 0.04)
        .with(
            &Tape::noise(0.25, 10_424)
                .band(1_300.0, 0.5)
                .struck(0.002, 0.016),
            0.6,
        );
    Tape::blank(1.3)
        .with(&slices, 0.8)
        .with_at(&sucks, 0.28, 0.9)
        .with_at(&smack, 0.57, 0.8)
        .with_at(&lands, 0.95, 1.4)
}

pub(super) fn spade_rings() -> Tape {
    // Nothing gives: the blade rings, skids and rings once more.
    let skids = Tape::noise(0.16, 10_431)
        .band(3_500.0, 0.8)
        .shaped(|t| faded(t, 0.16, (0.01, 0.1)));
    let chip = Tape::noise(0.05, 10_432)
        .band(2_200.0, 0.5)
        .struck(0.0005, 0.007);
    Tape::blank(0.85)
        .with(&blade(0.13), 1.0)
        .with(&chip, 1.2)
        .with_at(&skids, 0.05, 0.35)
        .with_at(&blade(0.09), 0.21, 0.4)
}

pub(super) fn bucket_bites() -> Tape {
    // Teeth go into the ground with a ton behind them, the earth tears, and lumps drop into a
    // steel box.
    let seconds = 2.3;
    let tears = Tape::noise(1.2, 10_441)
        .sweeping(|t| 300.0 + 420.0 * t, 0.5)
        .shaped(|t| faded(t, 1.2, (0.15, 0.4)) * (0.5 + 0.5 * (TAU * 13.0 * t).sin().abs()));
    let box_of_steel = Tape::ring(
        0.5,
        &[(142.0, 0.09, 1.0), (338.0, 0.06, 0.7), (820.0, 0.035, 0.4)],
    );
    let mut out = Tape::blank(seconds).with(&tears, 1.1);
    for (at_s, loud) in [
        (0.02, 0.5),
        (0.9, 0.55),
        (1.12, 0.8),
        (1.37, 0.5),
        (1.6, 0.25),
    ] {
        out = out.with_at(&box_of_steel, at_s, loud);
    }
    patters(out, (0.95, 1.1), 900.0, 34.0, 10_442)
}

pub(super) fn bucket_scrapes() -> Tape {
    // Steel teeth across rock: a screech that jumps, and the arm shakes with it.
    let seconds = 1.5;
    let screech = Tape::tone(
        seconds,
        |t| 1_240.0 + 190.0 * (TAU * 2.3 * t).sin() + 60.0 * (TAU * 31.0 * t).sin(),
        &[0.8, 1.0, 0.5, 0.4, 0.2],
    );
    let grinds = Tape::noise(seconds, 10_451).band(2_100.0, 0.5);
    let shakes = Tape::tone(seconds, |_| 58.0, &[0.5, 1.0, 0.7, 0.5, 0.4]);
    grinds
        .with(&screech, 0.55)
        .shaped(|t| 0.35 + 0.65 * (TAU * 14.0 * t).sin().abs())
        .with(&shakes, 0.4)
        .shaped(move |t| faded(t, seconds, (0.05, 0.35)))
}

pub(super) fn earth_falls() -> Tape {
    // A bucket is tipped: it slides out with a rush, thumps, and the last crumbs run down the
    // heap.
    let seconds = 2.0;
    let slides = Tape::noise(0.9, 10_461)
        .band(1_300.0, 0.4)
        .shaped(|t| faded(t, 0.9, (0.3, 0.4)));
    let thumps = Tape::noise(0.9, 10_462)
        .band(190.0, 0.4)
        .shaped(|t| faded(t, 0.9, (0.02, 0.6)));
    let out = Tape::blank(seconds)
        .with(&slides, 0.8)
        .with_at(&thumps, 0.38, 1.0);
    patters(out, (0.6, 1.2), 1_500.0, 50.0, 10_463)
}
