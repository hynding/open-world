//! Things that give way: a building coming down, timber that is about to, and the parts of a
//! car that hang loose or drag.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::TAU;

pub(super) fn collapse() -> Tape {
    // The frame lets go in a few great cracks, the floors come down one on another, and what
    // was thrown up patters down for a while after.
    let seconds = 7.0;
    let rumble = Tape::noise(seconds, 1_301)
        .low(170.0)
        .shaped(|t| (t / 0.25).min(1.0) * (-(t - 1.6).max(0.0) / 0.9).exp());
    let roar = Tape::noise(seconds, 1_302)
        .band(650.0, 0.35)
        .shaped(|t| (t / 0.4).min(1.0) * (-(t - 1.3).max(0.0) / 0.8).exp());
    let dust = Tape::noise(seconds, 1_303)
        .band(2_700.0, 0.4)
        .shaped(|t| (t / 1.2).min(1.0) * (-(t - 1.8).max(0.0) / 1.5).exp());
    let mut out = rumble.with(&roar, 0.8).with(&dust, 0.16);
    let crack = Tape::noise(0.25, 1_304)
        .band(1_300.0, 0.4)
        .struck(0.001, 0.035)
        .with(&Tape::ring(0.25, &[(210.0, 0.05, 0.8)]), 1.0);
    for (at_s, share) in [(0.0, 1.0), (0.17, 0.7), (0.41, 0.9), (0.62, 0.5)] {
        out = out.with_at(&crack, at_s, share);
    }
    let floor = Tape::noise(0.9, 1_305).low(240.0).struck(0.004, 0.16);
    for (at_s, share) in [(0.35, 1.6), (0.95, 2.0), (1.5, 1.3)] {
        out = out.with_at(&floor, at_s, share);
    }
    // A few sizes of piece are enough to sound like many.
    let sizes: Vec<Tape> = (0..6)
        .map(|size| {
            let hz = 1_500.0 - 220.0 * size as f32;
            Tape::noise(0.12, 1_310 + size)
                .band(hz, 0.8)
                .struck(0.0008, 0.011)
                .with(&Tape::ring(0.12, &[(hz * 0.4, 0.016, 0.6)]), 0.8)
        })
        .collect();
    for (at, size) in scattered(1.0, 170.0, 1_320) {
        let at_s = 0.3 + at.powf(1.5) * 5.4;
        let share = (1.0 - 0.85 * at) * (0.2 + 0.7 * size);
        out = out.with_at(&sizes[(size * 5.99) as usize], at_s, share);
    }
    out.driven(0.7)
}

pub(super) fn great_fall() -> Tape {
    // A frame of many storeys: its columns snap one after another, each floor comes down on
    // the next, faster and faster, then all of it is on the ground, and glass and rubble rain
    // down for long after.
    let seconds = 12.0;
    let rumble = Tape::noise(seconds, 3_301)
        .low(120.0)
        .shaped(|t| (t / 1.6).min(1.0).powi(2) * (-(t - 3.6).max(0.0) / 1.5).exp());
    let roar = Tape::noise(seconds, 3_302)
        .sweeping(|t| 700.0 - 38.0 * t, 0.4)
        .shaped(|t| (t / 2.2).min(1.0).powi(2) * (-(t - 3.3).max(0.0) / 1.3).exp());
    let dust = Tape::noise(seconds, 3_303)
        .band(2_300.0, 0.4)
        .shaped(|t| (t / 3.0).min(1.0) * (-(t - 3.8).max(0.0) / 2.3).exp());
    let mut out = rumble.with(&roar, 0.95).with(&dust, 0.17);
    let snap = Tape::noise(0.4, 3_304)
        .band(1_050.0, 0.4)
        .struck(0.001, 0.05)
        .with(
            &Tape::ring(0.4, &[(164.0, 0.1, 0.9), (397.0, 0.08, 0.5)]),
            1.0,
        );
    for (at_s, share) in [(0.0, 1.0), (0.38, 0.6), (0.61, 0.8), (0.97, 0.55)] {
        out = out.with_at(&snap, at_s, share);
    }
    let floor = Tape::noise(1.2, 3_305).low(210.0).struck(0.006, 0.2);
    for (at_s, share) in [
        (0.9, 0.9),
        (1.5, 1.2),
        (2.0, 1.5),
        (2.42, 1.8),
        (2.78, 2.0),
        (3.1, 2.6),
    ] {
        out = out.with_at(&floor, at_s, share);
    }
    let sizes: Vec<Tape> = (0..6)
        .map(|size| {
            let hz = 1_350.0 - 190.0 * size as f32;
            Tape::noise(0.14, 3_310 + size)
                .band(hz, 0.8)
                .struck(0.0008, 0.013)
                .with(&Tape::ring(0.14, &[(hz * 0.4, 0.018, 0.6)]), 0.8)
        })
        .collect();
    for (at, size) in scattered(1.0, 230.0, 3_320) {
        let at_s = 2.4 + at.powf(1.4) * 9.0;
        let share = (1.0 - 0.9 * at) * (0.2 + 0.7 * size);
        out = out.with_at(&sizes[(size * 5.99) as usize], at_s, share);
    }
    let pane = Tape::ring(
        0.12,
        &[
            (3_150.0, 0.018, 0.8),
            (4_700.0, 0.012, 0.6),
            (6_900.0, 0.007, 0.4),
        ],
    );
    for (at, size) in scattered(1.0, 60.0, 3_321) {
        out = out.with_at(&pane, 1.0 + at * 7.5, (1.0 - at) * (0.1 + 0.3 * size));
    }
    out.driven(0.7)
        .shaped(move |t| ((seconds - t) / 0.5).clamp(0.0, 1.0))
}

pub(super) fn groan() -> Tape {
    // Steel that bends under more than it bears: it sticks and slips so slowly that each
    // slip is heard, drops in pitch as it gives, and a bolt goes.
    let seconds = 3.4;
    let bends = |t: f32| 118.0 - 34.0 * (t / 3.4) + 9.0 * (TAU * 0.9 * t).sin();
    let voice = Tape::tone(
        seconds,
        bends,
        &[0.5, 0.9, 1.0, 0.8, 0.9, 0.5, 0.6, 0.3, 0.35, 0.2],
    )
    .shaped(|t| 0.62 + 0.38 * (TAU * 17.0 * t).sin());
    let rasp = Tape::noise(seconds, 3_331).sweeping(move |t| bends(t) * 5.0, 3.0);
    let bolt = Tape::ring(
        0.5,
        &[
            (530.0, 0.09, 1.0),
            (1_270.0, 0.07, 0.7),
            (2_640.0, 0.04, 0.4),
        ],
    )
    .with(
        &Tape::noise(0.5, 3_332)
            .band(1_700.0, 0.6)
            .struck(0.0008, 0.012),
        1.2,
    );
    voice
        .with(&rasp, 0.7)
        .shaped(|t| ((t / 0.5).min(1.0) * ((3.2 - t) / 0.9).clamp(0.0, 1.0)).powf(0.8))
        .with_at(&bolt, 2.1, 1.1)
        .with_at(&bolt, 2.48, 0.6)
}

pub(super) fn creak() -> Tape {
    // Wood that sticks and slips: ticks that come faster and slower, each ringing in the
    // beam, and then a crack.
    let seconds = 1.5;
    let tick = Tape::ring(
        0.05,
        &[
            (310.0, 0.012, 1.0),
            (690.0, 0.009, 0.9),
            (1_240.0, 0.006, 0.6),
        ],
    );
    let mut out = Tape::blank(seconds);
    let mut at_s = 0.01;
    while at_s < 1.15 {
        let along = at_s / 1.15;
        let loud = (along * std::f32::consts::PI).sin().max(0.0) * 0.8 + 0.1;
        out = out.with_at(&tick, at_s, loud);
        at_s += 1.0 / (46.0 + 75.0 * (along * 4.4).sin().abs());
    }
    let crack = Tape::noise(0.2, 1_331)
        .band(1_500.0, 0.5)
        .struck(0.0008, 0.016);
    out.with_at(&crack, 0.62, 1.4).with_at(&crack, 1.2, 2.4)
}

pub(super) fn ratchet() -> Tape {
    // Three pulls of a wrench, and the bolt coming free.
    let click = Tape::ring(0.03, &[(2_300.0, 0.004, 1.0), (3_700.0, 0.003, 0.8)]).with(
        &Tape::noise(0.03, 1_341)
            .band(3_000.0, 0.8)
            .struck(0.0004, 0.002),
        0.8,
    );
    let mut out = Tape::blank(1.4);
    for pull in 0..3 {
        for tooth in 0..9 {
            let at_s = pull as f32 * 0.4 + tooth as f32 * 0.027;
            out = out.with_at(&click, at_s, 0.6 + 0.05 * tooth as f32);
        }
    }
    let clank = Tape::ring(0.2, &[(840.0, 0.04, 0.8), (1_910.0, 0.03, 0.7)]);
    out.with_at(&clank, 1.18, 0.9)
}

pub(super) fn scrape() -> Tape {
    // Steel dragged over the road: a screech that wanders, over grit.
    let seconds = 3.0;
    let screech = Tape::noise(seconds + 0.3, 1_351)
        .sweeping(|t| 1_500.0 + 900.0 * wander(t, seconds, 7.0, 1_351), 5.0)
        .seamless(0.3);
    let grit = Tape::noise(seconds + 0.3, 1_352)
        .band(2_600.0, 0.5)
        .seamless(0.3)
        .shaped(|t| 0.3 + wander(t, seconds, 19.0, 1_353));
    let mut out = screech.with(&grit, 0.45);
    let knock = Tape::ring(0.12, &[(430.0, 0.02, 0.8), (1_150.0, 0.018, 0.7)]);
    for (at_s, size) in scattered(seconds, 7.0, 1_354) {
        out = out.round(&knock, at_s, 0.1 + 0.25 * size);
    }
    out
}

pub(super) fn clatter() -> Tape {
    // A panel that hangs by one hinge and knocks against the body.
    let seconds = 2.4;
    let knock = Tape::ring(
        0.2,
        &[
            (240.0, 0.035, 0.8),
            (560.0, 0.03, 1.0),
            (1_320.0, 0.016, 0.6),
        ],
    )
    .with(
        &Tape::noise(0.2, 1_361)
            .band(1_900.0, 0.6)
            .struck(0.0008, 0.008),
        0.9,
    );
    let mut out = Tape::noise(seconds + 0.2, 1_362)
        .band(700.0, 0.6)
        .seamless(0.2)
        .shaped(|t| 0.05 * (1.0 + (TAU * 3.0 * t / seconds).sin()));
    for (at_s, size) in scattered(seconds, 9.0, 1_363) {
        out = out.round(&knock, at_s, 0.35 + 0.65 * size);
        // It bounces once.
        out = out.round(&knock, at_s + 0.06 + 0.03 * size, 0.2 + 0.25 * size);
    }
    out
}

pub(super) fn mudflow() -> Tape {
    // Wet earth that slides over itself, bubbles that burst in it, and stones it rolls along.
    let seconds = 5.0;
    let slides = Tape::noise(seconds + 0.5, 1_371)
        .low(260.0)
        .with(&Tape::noise(seconds + 0.5, 1_372).band(620.0, 0.5), 0.45)
        .seamless(0.5)
        .shaped(|t| 0.7 + 0.5 * wander(t, seconds, 6.0, 1_371));
    let bubble = |hz: f32| Tape::tone(0.07, move |t| hz * (1.0 + 7.0 * t), &[1.0, 0.3]);
    let sizes: Vec<Tape> = (0..4)
        .map(|size| bubble(170.0 + 80.0 * size as f32).struck(0.006, 0.018))
        .collect();
    let mut out = slides;
    for (at_s, size) in scattered(seconds, 16.0, 1_373) {
        out = out.round(&sizes[(size * 3.99) as usize], at_s, 0.35 + 0.4 * size);
    }
    let stone = Tape::ring(0.08, &[(310.0, 0.012, 0.8), (840.0, 0.008, 0.6)]);
    for (at_s, size) in scattered(seconds, 5.0, 1_374) {
        out = out.round(&stone, at_s, 0.2 + 0.5 * size);
    }
    out
}
