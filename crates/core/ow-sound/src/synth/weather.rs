//! The air, the sea, the ground, fire, and a town from far off.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::{PI, TAU};

pub(super) fn rain() -> Tape {
    let seconds = 6.0;
    let mut out = Tape::noise(seconds + 0.5, 301)
        .band(5_200.0, 0.35)
        .seamless(0.5)
        .shaped(|t| 0.42 + 0.12 * wander(t, seconds, 4.0, 301));
    // The drops that fall near enough to be told apart.
    let drops: Vec<Tape> = (0..6)
        .map(|at| {
            Tape::noise(0.012, 302 + at)
                .band(1_800.0 + 900.0 * at as f32, 2.0)
                .struck(0.0005, 0.0025)
        })
        .collect();
    for (at, size) in scattered(seconds, 230.0, 303) {
        let drop = &drops[(size * 5.99) as usize];
        out = out.round(drop, at, 0.5 + size * size * 2.0);
    }
    out
}

pub(super) fn hail() -> Tape {
    let seconds = 6.0;
    let mut out = Tape::noise(seconds + 0.5, 305)
        .band(4_200.0, 0.5)
        .seamless(0.5)
        .shaped(|t| 0.2 + 0.07 * wander(t, seconds, 4.0, 306));
    // Hard lumps that click on stone, and each bounces once or twice.
    let clicks: Vec<Tape> = (0..6)
        .map(|at| {
            Tape::noise(0.02, 307 + at)
                .band(2_300.0 + 620.0 * at as f32, 3.5)
                .struck(0.0003, 0.0038)
        })
        .collect();
    for (at, size) in scattered(seconds, 120.0, 308) {
        let click = &clicks[(size * 5.99) as usize];
        out = out.round(click, at, 0.7 + size * size * 2.6);
        out = out.round(click, at + 0.07 + 0.05 * size, 0.3 + size * 0.5);
    }
    out
}

pub(super) fn rain_on_roof() -> Tape {
    let seconds = 6.0;
    let mut out = Tape::noise(seconds + 0.5, 311)
        .band(1_300.0, 0.4)
        .seamless(0.5)
        .shaped(|_| 0.2);
    let drops: Vec<Tape> = (0..5)
        .map(|at| {
            let hz = 420.0 + 260.0 * at as f32;
            Tape::ring(
                0.04,
                &[
                    (hz, 0.009, 1.0),
                    (hz * 2.3, 0.005, 0.7),
                    (hz * 4.1, 0.002, 0.4),
                ],
            )
        })
        .collect();
    for (at, size) in scattered(seconds, 170.0, 312) {
        out = out.round(&drops[(size * 4.99) as usize], at, 0.15 + size * size * 0.8);
    }
    out
}

pub(super) fn wind() -> Tape {
    // It is what the wind goes round that is heard, and its pitch goes up
    // and down with the gusts.
    let seconds = 14.0;
    let gust = move |t: f32| wander(t, seconds, 3.0, 321);
    Tape::noise(seconds + 1.0, 321)
        .sweeping(move |t| 220.0 + 420.0 * gust(t), 1.6)
        .shaped(move |t| 0.35 + 1.1 * gust(t))
        .with(&Tape::noise(seconds + 1.0, 322).low(200.0), 0.35)
        .seamless(1.0)
}

pub(super) fn leaves() -> Tape {
    let seconds = 12.0;
    let gust = move |t: f32| wander(t, seconds, 4.0, 331);
    let hiss = Tape::noise(seconds + 1.0, 331)
        .band(3_800.0, 0.5)
        .shaped(move |t| 0.25 + 1.2 * gust(t).powi(2))
        .seamless(1.0);
    let leaf = Tape::noise(0.02, 332)
        .band(5_000.0, 1.2)
        .struck(0.002, 0.004);
    let mut out = hiss;
    for (at, size) in scattered(seconds, 60.0, 333) {
        out = out.round(&leaf, at, size * gust(at) * 1.2);
    }
    out
}

pub(super) fn thunder(near: bool) -> Tape {
    let seconds = if near { 8.0 } else { 9.0 };
    // The bolt is miles long, so its far end is heard long after the near:
    // a rumble that comes and goes.
    let mut rumble = Tape::blank(seconds);
    let claps = scattered(1.0, if near { 26.0 } else { 18.0 }, 341);
    for (index, (at, size)) in claps.into_iter().enumerate() {
        let late = at.powf(1.4) * seconds * 0.62;
        let clap = Tape::noise(2.2, 342 + index as u64)
            .low(if near { 260.0 } else { 105.0 } * (1.3 - 0.6 * at))
            .struck(if near { 0.02 } else { 0.25 }, 0.45);
        rumble = rumble.with_at(&clap, late, (0.5 + size) * (1.0 - 0.75 * at));
    }
    if !near {
        return rumble;
    }
    // Near by it begins with a tearing crack.
    let mut crack = Tape::blank(1.2);
    for (index, (at, size)) in scattered(0.32, 60.0, 381).into_iter().enumerate() {
        let snap = Tape::noise(0.25, 390 + index as u64)
            .high(500.0)
            .low(6_000.0)
            .struck(0.001, 0.02 + 0.05 * size);
        crack = crack.with_at(&snap, at, 0.4 + size);
    }
    rumble.with(&crack, 0.55).driven(0.7)
}

pub(super) fn breaker() -> Tape {
    let seconds = 6.5;
    // It stands up, falls over, runs up the sand, and sinks into it.
    let fall_s = 1.3;
    let roar = Tape::noise(seconds, 401)
        .sweeping(
            move |t| {
                if t < fall_s {
                    180.0 + 300.0 * t
                } else {
                    570.0 + 900.0 * (1.0 - (-(t - fall_s) * 1.4).exp())
                }
            },
            0.6,
        )
        .shaped(move |t| {
            if t < fall_s {
                0.08 + 0.92 * (t / fall_s).powi(4)
            } else {
                (-(t - fall_s) / 1.1).exp()
            }
        });
    let thud = Tape::noise(1.2, 402).low(170.0).struck(0.03, 0.25);
    let hiss = Tape::noise(seconds, 403)
        .band(4_200.0, 0.5)
        .shaped(move |t| {
            let on = t - fall_s;
            if on < 0.0 {
                0.0
            } else {
                (on / 0.9).min(1.0) * (-on / 1.7).exp()
            }
        });
    roar.with_at(&thud, fall_s - 0.03, 2.0)
        .with(&hiss, 0.27)
        .shaped(move |t| ((seconds - t) / 0.8).min(1.0))
}

pub(super) fn surf() -> Tape {
    // Many of them, far enough off to run together.
    let seconds = 16.0;
    let one = breaker();
    let mut out = Tape::noise(seconds + 1.0, 411)
        .band(600.0, 0.35)
        .seamless(1.0)
        .shaped(|_| 0.12);
    for (at, size) in scattered(seconds, 0.75, 412) {
        out = out.round(&one, at, 0.35 + 0.5 * size);
    }
    out.low(3_200.0).high(60.0).seamless(0.6)
}

pub(super) fn underwater() -> Tape {
    let seconds = 8.0;
    let mut out = Tape::noise(seconds + 0.8, 421)
        .low(260.0)
        .with(&Tape::noise(seconds + 0.8, 422).band(380.0, 1.0), 0.3)
        .seamless(0.8)
        .shaped(|t| 0.7 + 0.5 * wander(t, seconds, 3.0, 421));
    for (at, size) in scattered(seconds, 3.0, 423) {
        let hz = 260.0 + 500.0 * size;
        let bubble = Tape::tone(0.09, move |t| hz * (1.0 + 4.0 * t), &[1.0]).struck(0.004, 0.02);
        out = out.round(&bubble, at, 0.22);
    }
    out
}

pub(super) fn brook() -> Tape {
    // Water that falls from stone to stone, and the air it takes under with it: each
    // bubble rings, and higher as it comes up.
    let seconds = 8.0;
    let mut out = Tape::noise(seconds + 0.8, 461)
        .band(900.0, 0.45)
        .with(&Tape::noise(seconds + 0.8, 462).band(2_600.0, 0.6), 0.3)
        .seamless(0.8)
        .shaped(|t| 0.3 + 0.12 * wander(t, seconds, 5.0, 461));
    let bubbles: Vec<Tape> = (0..9)
        .map(|at| {
            let hz = 420.0 + 170.0 * at as f32;
            let dies_s = 0.028 - 0.002 * at as f32;
            Tape::tone(0.12, move |t| hz * (1.0 + 2.5 * t), &[1.0]).struck(0.002, dies_s)
        })
        .collect();
    for (at, size) in scattered(seconds, 38.0, 463) {
        let bubble = &bubbles[(size * 8.99) as usize];
        out = out.round(bubble, at, 0.5 - 0.35 * size);
    }
    out
}

pub(super) fn running_tap() -> Tape {
    // A thin fall of water into a basin: mostly hiss, and the drops that ring as they land.
    let seconds = 4.0;
    let mut out = Tape::noise(seconds + 0.5, 481)
        .band(3_200.0, 0.4)
        .with(&Tape::noise(seconds + 0.5, 482).band(1_100.0, 0.7), 0.6)
        .seamless(0.5)
        .shaped(|t| 0.5 + 0.08 * wander(t, seconds, 7.0, 481));
    let drop = Tape::tone(0.06, |t| 900.0 + 9_000.0 * t, &[1.0]).struck(0.001, 0.012);
    for (at, size) in scattered(seconds, 30.0, 483) {
        out = out.round(&drop, at, 0.1 + 0.25 * size);
    }
    out
}

pub(super) fn city() -> Tape {
    // Tyres and engines by the thousand, dulled by a mile of air.
    let seconds = 16.0;
    let mut out = Tape::noise(seconds + 1.0, 431)
        .low(330.0)
        .with(&Tape::noise(seconds + 1.0, 432).band(620.0, 0.7), 0.35)
        .seamless(1.0)
        .high(50.0)
        .shaped(|t| 0.75 + 0.4 * wander(t, seconds, 3.0, 431));
    // Now and then one goes by that is nearer.
    for (index, (at, size)) in scattered(seconds, 0.4, 433).into_iter().enumerate() {
        let passing = Tape::noise(3.0, 434 + index as u64)
            .band(420.0 + 300.0 * size, 0.8)
            .shaped(|t| (PI * t / 3.0).sin().powi(3));
        out = out.round(&passing, at, 0.4 + 0.4 * size);
    }
    out.seamless(0.4)
}

pub(super) fn fire() -> Tape {
    let seconds = 8.0;
    let mut out = Tape::noise(seconds + 0.6, 441)
        .band(320.0, 0.5)
        .seamless(0.6)
        .shaped(|t| 0.7 + 0.9 * wander(t, seconds, 9.0, 441));
    let snaps: Vec<Tape> = (0..5)
        .map(|at| {
            Tape::noise(0.03, 442 + at)
                .band(1_100.0 + 800.0 * at as f32, 1.0)
                .struck(0.0004, 0.003 + 0.001 * at as f32)
        })
        .collect();
    for (at, size) in scattered(seconds, 24.0, 443) {
        out = out.round(&snaps[(size * 4.99) as usize], at, 0.3 + 2.4 * size.powi(3));
    }
    out
}

pub(super) fn quake() -> Tape {
    let seconds = 8.0;
    let rumble = Tape::noise(seconds + 0.8, 451)
        .band(48.0, 0.8)
        .with(&Tape::noise(seconds + 0.8, 452).band(130.0, 0.7), 0.6)
        .seamless(0.8)
        .shaped(|t| 0.7 + 0.6 * wander(t, seconds, 5.0, 451));
    // Everything loose rattles with it.
    let rattle = Tape::noise(seconds + 0.8, 453)
        .band(850.0, 0.8)
        .seamless(0.8)
        .shaped(|t| (TAU * 9.0 * t).sin().max(0.0).powi(2) * wander(t, seconds, 7.0, 453));
    rumble.with(&rattle, 0.5)
}

pub(super) fn swash() -> Tape {
    // The thin sheet of a spent wave: foam whose bubbles burst by the thousand.
    let seconds = 5.0;
    let sheet = Tape::noise(seconds + 0.5, 1_501)
        .band(3_300.0, 0.4)
        .with(&Tape::noise(seconds + 0.5, 1_502).band(900.0, 0.5), 0.35)
        .seamless(0.5)
        .shaped(|t| 0.75 + 0.35 * wander(t, seconds, 6.0, 1_501));
    let bubbles: Vec<Tape> = (0..5)
        .map(|size| {
            let hz = 2_200.0 + 1_100.0 * size as f32;
            Tape::ring(0.01, &[(hz, 0.0018, 1.0)])
        })
        .collect();
    let mut out = sheet;
    for (at_s, size) in scattered(seconds, 260.0, 1_503) {
        out = out.round(&bubbles[(size * 4.99) as usize], at_s, 0.25 + 0.6 * size);
    }
    out
}

pub(super) fn gale() -> Tape {
    // Wind that whistles round eaves and wires: three of them, each of which finds its pitch
    // as a gust comes and lets it go again.
    let seconds = 12.0;
    let mut out = Tape::noise(seconds + 1.0, 1_511)
        .band(260.0, 0.5)
        .seamless(1.0)
        .shaped(|t| 0.25 + 0.6 * wander(t, seconds, 3.0, 1_512));
    for (at, hz) in [(0_u64, 390.0), (1, 610.0), (2, 940.0)] {
        let gust = move |t: f32| wander(t, seconds, 4.0 + at as f32, 1_512 + 11 * at);
        let howl = Tape::noise(seconds + 1.0, 1_520 + at)
            .sweeping(move |t| hz * (0.8 + 0.45 * gust(t)), 14.0)
            .seamless(1.0)
            .shaped(move |t| (gust(t) - 0.35).max(0.0) * 4.0);
        out = out.with(&howl, 1.0 - 0.2 * at as f32);
    }
    out
}

pub(super) fn bubbles() -> Tape {
    // Air that leaves something under water: each bubble rings lower the larger it is, and
    // higher as it comes away.
    let seconds = 3.0;
    let sizes: Vec<Tape> = (0..7)
        .map(|size| {
            let hz = 290.0 + 150.0 * size as f32;
            Tape::of(0.09, |t| {
                let turn = TAU * (hz * t + hz * 2.4 * t * t);
                turn.sin() * (t / 0.004).min(1.0) * (-t / 0.018).exp()
            })
        })
        .collect();
    let mut out = Tape::noise(seconds + 0.3, 1_531)
        .band(480.0, 0.6)
        .seamless(0.3)
        .shaped(|t| 0.04 + 0.1 * wander(t, seconds, 5.0, 1_531));
    for (at_s, size) in scattered(seconds, 34.0, 1_532) {
        out = out.round(&sizes[(size * 6.99) as usize], at_s, 1.0 - 0.6 * size);
    }
    out
}
