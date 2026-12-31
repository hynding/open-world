//! Caves, the weather that comes and hot days, and what is heard of them.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::{PI, TAU};

pub(super) fn drip() -> Tape {
    // A drop hits a pool: a click, and the bubble it takes under, whose ring climbs as the
    // bubble shrinks. Then a smaller one that was thrown up.
    let plink = |hz: f32, dies_s: f32| {
        Tape::tone(0.16, move |t| hz * (1.0 + 2.6 * t), &[1.0, 0.22, 0.08]).struck(0.002, dies_s)
    };
    let click = Tape::noise(0.02, 3_001)
        .band(3_600.0, 0.8)
        .struck(0.0005, 0.0018);
    Tape::blank(0.34)
        .with(&click, 0.7)
        .with_at(&plink(980.0, 0.034), 0.006, 1.0)
        .with_at(&plink(1_420.0, 0.02), 0.13, 0.34)
}

pub(super) fn moan() -> Tape {
    // Wind over the mouth of a cave has the air in it swing, as one's breath does over the
    // neck of a bottle: two low notes that come and go with the gusts.
    let seconds = 12.0;
    let gust = move |t: f32| wander(t, seconds, 3.0, 3_011);
    let note = |hz: f32, q: f32, seed: u64| {
        Tape::noise(seconds + 1.0, seed).sweeping(move |t| hz * (1.0 + 0.16 * gust(t)), q)
    };
    note(172.0, 14.0, 3_011)
        .with(&note(331.0, 18.0, 3_012), 0.8)
        .with(&Tape::noise(seconds + 1.0, 3_013).band(620.0, 0.5), 0.12)
        .shaped(move |t| 0.45 + 0.9 * gust(t))
        .seamless(1.0)
}

pub(super) fn surge() -> Tape {
    // A swell runs into a cave, shuts the air in and slams on its end; the water falls back
    // off the walls and gurgles out.
    let seconds = 5.5;
    let slams_s = 0.75;
    let comes = Tape::noise(seconds, 3_021)
        .sweeping(|t| 240.0 + 260.0 * (t / 0.75).min(1.0), 0.8)
        .shaped(move |t| (t / slams_s).min(1.0).powi(2) * (-(t - slams_s).max(0.0) / 0.35).exp());
    let boom = Tape::noise(1.6, 3_022).low(150.0).struck(0.012, 0.24).with(
        &Tape::ring(1.6, &[(74.0, 0.3, 0.7), (118.0, 0.22, 0.6)]),
        0.8,
    );
    let spray = Tape::noise(seconds, 3_023)
        .band(1_900.0, 0.4)
        .shaped(move |t| {
            let on = t - slams_s;
            if on < 0.0 {
                0.0
            } else {
                (on / 0.05).min(1.0) * (-on / 0.7).exp()
            }
        });
    let mut out = comes.with_at(&boom, slams_s, 2.2).with(&spray, 0.75);
    let gurgles: Vec<Tape> = (0..5)
        .map(|size| {
            let hz = 210.0 + 95.0 * size as f32;
            Tape::tone(0.12, move |t| hz * (1.0 + 4.0 * t), &[1.0, 0.3]).struck(0.008, 0.026)
        })
        .collect();
    for (at_s, size) in scattered(3.1, 17.0, 3_024) {
        let share = 0.5 * (PI * at_s / 3.1).sin();
        out = out.with_at(
            &gurgles[(size * 4.99) as usize],
            1.7 + at_s,
            share * (0.4 + size),
        );
    }
    out.shaped(move |t| ((seconds - t) / 0.4).clamp(0.0, 1.0))
}

pub(super) fn step_stone() -> Tape {
    // A sole on bare rock, with grit that turns under it.
    let heel = Tape::noise(0.2, 3_031)
        .band(820.0, 0.6)
        .struck(0.001, 0.016)
        .with(&Tape::ring(0.2, &[(540.0, 0.014, 0.5)]), 0.7);
    let grain = Tape::noise(0.012, 3_032)
        .band(2_300.0, 0.9)
        .low(3_200.0)
        .struck(0.0005, 0.0026);
    let mut out = heel;
    for (at_s, size) in scattered(0.13, 120.0, 3_033) {
        out = out.with_at(
            &grain,
            0.02 + at_s,
            (0.2 + 0.6 * size) * (1.0 - at_s / 0.17),
        );
    }
    out
}

pub(super) fn downpour() -> Tape {
    // Rain that comes over the roofs from some way off: what is left is a low, broad roar
    // that swells and sinks, without a drop to be told from the next.
    let seconds = 14.0;
    let heavier = move |t: f32| wander(t, seconds, 3.0, 3_041);
    Tape::noise(seconds + 1.0, 3_041)
        .band(620.0, 0.4)
        .low(1_500.0)
        .with(&Tape::noise(seconds + 1.0, 3_042).low(320.0), 0.4)
        .with(&Tape::noise(seconds + 1.0, 3_043).band(2_100.0, 0.5), 0.07)
        .shaped(move |t| 0.7 + 0.45 * heavier(t))
        .seamless(1.0)
}

pub(super) fn grit() -> Tape {
    // Sand that the wind drives along: a thin hiss in waves, and single grains that tick
    // on whatever stands in the way.
    let seconds = 10.0;
    let gust = move |t: f32| wander(t, seconds, 5.0, 3_051);
    let hiss = Tape::noise(seconds + 1.0, 3_051)
        .band(5_600.0, 0.7)
        .shaped(move |t| 0.16 + 0.75 * gust(t).powi(2))
        .seamless(1.0);
    let grain = Tape::noise(0.01, 3_052)
        .band(4_200.0, 1.4)
        .struck(0.0004, 0.0016);
    let mut out = hiss;
    for (at_s, size) in scattered(seconds, 75.0, 3_053) {
        out = out.round(&grain, at_s, 1.3 * size * (0.3 + gust(at_s)));
    }
    out
}

pub(super) fn cicadas() -> Tape {
    // Several of them in the brush, each a run of clicks so quick that it is a buzz, which
    // swells and sinks on its own.
    let seconds = 8.0;
    let voice = |hz: f32, clicks_hz: f32, turns: f32, seed: u64| {
        Tape::noise(seconds + 0.5, seed)
            .band(hz, 7.0)
            .seamless(0.5)
            .shaped(move |t| {
                let click = (0.5 + 0.5 * (TAU * clicks_hz * t).sin()).powi(3);
                let swells = 0.55 + 0.45 * (TAU * turns * t / seconds + seed as f32).sin();
                click * swells
            })
    };
    voice(6_100.0, 118.0, 2.0, 3_061)
        .with(&voice(6_900.0, 141.0, 3.0, 3_062), 0.7)
        .with(&voice(5_300.0, 97.0, 1.0, 3_063), 0.6)
}
