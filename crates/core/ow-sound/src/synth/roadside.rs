//! Cars that are filled up, break down and are put right, and the machines that run in shops
//! and homes.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::TAU;

/// How long what is said anew each second lasts, in seconds: a little more, so that one lies
/// over the end of the other.
const TURN_S: f32 = 1.25;

/// Swells and dies away at its ends, so that one that is laid over the end of another goes on.
fn in_turn(tape: Tape) -> Tape {
    tape.shaped(|t| ((t / 0.12).min(1.0) * ((TURN_S - t) / 0.25).min(1.0)).max(0.0))
}

pub(super) fn flat_tyre() -> Tape {
    // The slack side of the tyre slaps the road once in each turn of the wheel, and the rim
    // presses it flat between.
    let (seconds, turns_s) = (2.0, 4.0);
    let slap = Tape::noise(0.16, 3_101)
        .band(420.0, 0.5)
        .struck(0.002, 0.028)
        .with(
            &Tape::ring(0.16, &[(132.0, 0.03, 0.9), (285.0, 0.02, 0.6)]),
            0.8,
        );
    let mut out = Tape::noise(seconds + 0.3, 3_102)
        .band(900.0, 0.5)
        .seamless(0.3)
        .shaped(move |t| 0.10 + 0.10 * (TAU * turns_s * t).sin());
    for turn in 0..8 {
        // No two slaps are quite alike.
        let share = 1.0 - 0.12 * (turn % 3) as f32;
        let at_s = turn as f32 / turns_s;
        out = out
            .round(&slap, at_s + 0.05, share)
            .round(&slap, at_s + 0.115, 0.45 * share);
    }
    out
}

pub(super) fn burst() -> Tape {
    // The tyre lets go with a crack, and what air is left hisses out.
    let seconds = 1.6;
    let crack = Tape::noise(0.3, 3_111)
        .band(900.0, 0.35)
        .struck(0.0008, 0.024)
        .with(&Tape::noise(0.3, 3_112).low(260.0).struck(0.002, 0.05), 1.0);
    let hiss = Tape::noise(seconds, 3_113)
        .sweeping(|t| 2_900.0 - 1_100.0 * t, 0.7)
        .low(3_000.0)
        .shaped(move |t| (t / 0.02).min(1.0) * (-t / 0.42).exp());
    Tape::blank(seconds)
        .with(&crack.low(4_500.0), 2.2)
        .with(&hiss, 0.4)
        .shaped(move |t| ((seconds - t) / 0.2).clamp(0.0, 1.0))
}

pub(super) fn cranking() -> Tape {
    // A starter turns an engine that does not catch: it labours at each stroke, coughs once,
    // and is let go.
    let seconds = 2.6;
    let strokes = |t: f32| 6.2 * t;
    let labours = move |t: f32| 0.5 + 0.5 * (TAU * strokes(t)).sin();
    let motor = Tape::tone(
        seconds,
        move |t| 205.0 + 46.0 * labours(t) - 14.0 * t,
        &[0.7, 1.0, 0.6, 0.5, 0.3, 0.3, 0.2],
    );
    let gears = Tape::noise(seconds, 3_121).band(1_350.0, 0.9);
    let chug = Tape::noise(0.14, 3_122).low(330.0).struck(0.006, 0.03);
    let mut out = motor
        .with(&gears, 0.5)
        .shaped(move |t| 0.35 + 0.65 * labours(t));
    for stroke in 0..14 {
        out = out.with_at(&chug, 0.02 + stroke as f32 / 6.2, 1.1);
    }
    let cough = Tape::noise(0.22, 3_123)
        .band(240.0, 0.5)
        .struck(0.004, 0.045);
    out.with_at(&cough, 1.62, 2.6)
        .with_at(&cough, 1.77, 1.7)
        .shaped(move |t| (t / 0.03).min(1.0) * ((2.42 - t) / 0.1).clamp(0.0, 1.0))
}

pub(super) fn steam() -> Tape {
    // Steam that finds its way out of a hose, in puffs, over water that boils.
    let seconds = 4.0;
    let puffs = move |t: f32| wander(t, seconds, 11.0, 3_131);
    let hiss = Tape::noise(seconds + 0.4, 3_131)
        .band(4_600.0, 0.5)
        .seamless(0.4)
        .shaped(move |t| 0.6 + 0.5 * puffs(t));
    let bubble = Tape::tone(0.06, |t| 330.0 * (1.0 + 6.0 * t), &[1.0, 0.3]).struck(0.005, 0.014);
    let mut out = hiss;
    for (at_s, size) in scattered(seconds, 14.0, 3_132) {
        out = out.round(&bubble, at_s, 0.25 + 0.5 * size);
    }
    out
}

pub(super) fn fuel_pump() -> Tape {
    // The motor in the pump, its wheel of vanes, and petrol that runs through the hose.
    let motor = Tape::tone(
        TURN_S,
        |_| 118.0,
        &[0.8, 1.0, 0.6, 0.5, 0.3, 0.3, 0.2, 0.15],
    );
    let vanes = Tape::noise(TURN_S, 3_141)
        .band(760.0, 1.0)
        .shaped(|t| 0.7 + 0.3 * (TAU * 19.0 * t).sin());
    let runs = Tape::noise(TURN_S, 3_142).band(2_300.0, 0.6);
    in_turn(motor.with(&vanes, 0.9).with(&runs, 0.4))
}

pub(super) fn pour() -> Tape {
    // A can that is emptied gulps for air, and what runs down the pipe splashes.
    let runs = Tape::noise(TURN_S, 3_151)
        .band(1_500.0, 0.6)
        .shaped(|t| 0.24 + 0.1 * (TAU * 4.0 * t).sin());
    let mut out = runs;
    for gulp in 0..5 {
        let hz = 250.0 + 22.0 * (gulp % 3) as f32;
        let gulps =
            Tape::tone(0.17, move |t| hz * (1.0 + 2.2 * t), &[1.0, 0.45, 0.2]).struck(0.014, 0.045);
        out = out.with_at(&gulps, 0.02 + 0.25 * gulp as f32, 1.0);
    }
    in_turn(out)
}

pub(super) fn jack() -> Tape {
    // One turn of the handle: the screw squeals under the weight, and the frame gives.
    let seconds = 1.0;
    let squeal = Tape::noise(seconds, 3_161)
        .sweeping(|t| 1_350.0 + 260.0 * (TAU * 1.4 * t).sin(), 11.0)
        .shaped(|t| (std::f32::consts::PI * t / 0.7).sin().max(0.0) * f32::from(t < 0.7));
    let clunk = Tape::ring(
        0.25,
        &[
            (260.0, 0.035, 1.0),
            (610.0, 0.03, 0.7),
            (1_480.0, 0.014, 0.4),
        ],
    );
    Tape::blank(seconds)
        .with(&squeal, 3.0)
        .with_at(&clunk, 0.0, 0.4)
        .with_at(&clunk, 0.68, 0.6)
}

pub(super) fn charger() -> Tape {
    // The current whines in the charger's coils, and a small fan cools it.
    let hum = Tape::tone(
        TURN_S,
        |_| 120.0,
        &[0.35, 0.8, 0.2, 0.6, 0.1, 0.35, 0.05, 0.2],
    );
    let whine = Tape::tone(TURN_S, |_| 960.0, &[1.0, 0.3]);
    let fan = Tape::noise(TURN_S, 3_171).band(620.0, 0.6);
    in_turn(hum.with(&whine, 0.12).with(&fan, 0.35))
}

pub(super) fn put_down() -> Tape {
    // Something set down where it is to stand: its foot, its other foot, and that it holds.
    let foot = Tape::noise(0.16, 3_181)
        .band(330.0, 0.6)
        .struck(0.0015, 0.024)
        .with(
            &Tape::ring(0.16, &[(188.0, 0.03, 0.8), (447.0, 0.018, 0.6)]),
            1.0,
        );
    Tape::blank(0.32).with(&foot, 1.0).with_at(&foot, 0.07, 0.5)
}

pub(super) fn compressor() -> Tape {
    // The hum of what keeps food cold, a rattle in its back and the fan that blows.
    let seconds = 6.0;
    let hum = Tape::tone(
        seconds,
        |_| 60.0,
        &[0.3, 1.0, 0.35, 0.8, 0.25, 0.5, 0.15, 0.3],
    );
    let fan = Tape::noise(seconds + 0.5, 3_191)
        .band(520.0, 0.5)
        .seamless(0.5);
    hum.with(&fan, 0.42)
        .shaped(move |t| 1.0 + 0.12 * (TAU * 5.0 * t / seconds).sin())
}

pub(super) fn clockwork() -> Tape {
    // One second of a large clock and the next: a tick and a tock.
    let beat = |hz: f32| {
        Tape::ring(0.08, &[(hz, 0.008, 1.0), (hz * 2.4, 0.005, 0.7)]).with(
            &Tape::noise(0.08, 3_201)
                .band(2_600.0, 0.9)
                .struck(0.0004, 0.0024),
            0.7,
        )
    };
    let hush = Tape::noise(2.3, 3_202).band(900.0, 0.5).seamless(0.3);
    hush.shaped(|_| 0.02)
        .round(&beat(1_180.0), 0.5, 1.0)
        .round(&beat(960.0), 1.5, 0.9)
}

pub(super) fn arcade() -> Tape {
    // A game that nobody plays shows itself off: a run of square notes, shots, and a fall.
    let seconds = 8.0;
    let square = [1.0, 0.0, 0.33, 0.0, 0.2, 0.0, 0.14];
    let note = |hz: f32, long_s: f32| Tape::tone(long_s, move |_| hz, &square).struck(0.003, 0.07);
    let mut out = Tape::blank(seconds);
    let run = [
        523.3, 659.3, 784.0, 1_046.5, 784.0, 1_046.5, 1_318.5, 1_046.5,
    ];
    for bar in 0..4 {
        for (step, hz) in run.into_iter().enumerate() {
            let lower = if bar % 2 == 0 { 1.0 } else { 0.8909 };
            let at_s = bar as f32 * 2.0 + step as f32 * 0.125;
            out = out.round(&note(hz * lower, 0.2), at_s, 0.8);
        }
        for shot in 0..3 {
            let falls = Tape::tone(0.18, |t| 1_900.0 * (-t * 9.0).exp() + 180.0, &square)
                .struck(0.002, 0.06);
            let at_s = bar as f32 * 2.0 + 1.15 + shot as f32 * 0.24;
            out = out.round(&falls, at_s, 0.6);
        }
    }
    // A small loudspeaker behind a panel.
    out.band(1_400.0, 0.5)
}
