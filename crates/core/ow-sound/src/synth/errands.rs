//! What people work with: hitches, winches, doorbells, phones and radios.

use super::life;
use crate::tape::Tape;
use std::f32::consts::TAU;

pub(super) fn clank() -> Tape {
    // The coupling drops over the ball, and its latch snaps shut.
    let drop = Tape::ring(
        0.5,
        &[
            (310.0, 0.05, 0.8),
            (790.0, 0.07, 1.0),
            (1_640.0, 0.05, 0.7),
            (2_870.0, 0.025, 0.4),
        ],
    )
    .with(
        &Tape::noise(0.5, 2_001)
            .band(1_100.0, 0.5)
            .struck(0.0008, 0.012),
        1.0,
    );
    let latch = Tape::ring(0.12, &[(1_950.0, 0.012, 1.0), (3_400.0, 0.007, 0.6)]);
    drop.with_at(&latch, 0.16, 0.7).with_at(&latch, 0.21, 0.4)
}

pub(super) fn winch() -> Tape {
    // An electric motor through its gears, and a drum whose ratchet ticks. It swells and
    // dies away, so that one laid over the end of another goes on.
    let seconds = 1.25;
    let motor = Tape::tone(
        seconds,
        |t| 285.0 + 5.0 * (TAU * 3.0 * t).sin(),
        &[0.8, 1.0, 0.45, 0.5, 0.2, 0.25],
    );
    let gears = Tape::noise(seconds, 2_011)
        .band(1_500.0, 1.2)
        .shaped(|t| 0.7 + 0.3 * (TAU * 16.0 * t).sin());
    let tooth = Tape::ring(0.03, &[(1_250.0, 0.005, 1.0), (2_600.0, 0.003, 0.6)]);
    let mut out = motor.with(&gears, 0.8);
    for at in 0..20 {
        out = out.with_at(&tooth, 0.0625 * at as f32, 0.6);
    }
    out.shaped(|t| ((t / 0.12).min(1.0) * ((seconds - t) / 0.25).min(1.0)).max(0.0))
}

pub(super) fn police_radio() -> Tape {
    // A key pressed, a few words squeezed through a small loudspeaker, and the hiss that is
    // cut off as the key is let go.
    let words = life::talk();
    let said_s = words.seconds();
    let seconds = said_s + 0.32;
    let squeezed = words
        .high(700.0)
        .band(1_700.0, 0.9)
        .driven(6.0)
        .shaped(|t| if t < 0.02 { t / 0.02 } else { 1.0 });
    let hiss = Tape::noise(seconds, 2_021)
        .band(1_900.0, 0.7)
        .shaped(|t| match t {
            t if t < 0.1 => 0.6,
            t if t < said_s + 0.1 => 0.12,
            t if t < said_s + 0.26 => 0.8,
            _ => 0.0,
        });
    let key = Tape::ring(0.03, &[(1_800.0, 0.004, 1.0)]);
    Tape::blank(seconds)
        .with_at(&squeezed, 0.1, 1.0)
        .with(&hiss, 0.9)
        .with_at(&key, 0.0, 0.8)
        .with_at(&key, said_s + 0.26, 0.8)
}

pub(super) fn school_bell() -> Tape {
    // A steel gong on an outer wall, with a clapper that a magnet drives.
    const STROKES_A_S: f32 = 22.0;
    let (seconds, rings_s) = (3.2, 2.5);
    let stroke = Tape::ring(
        0.7,
        &[
            (1_180.0, 0.2, 0.8),
            (1_960.0, 0.16, 1.0),
            (2_890.0, 0.1, 0.7),
            (4_310.0, 0.05, 0.35),
        ],
    );
    let mut out = Tape::blank(seconds);
    for number in 0..(rings_s * STROKES_A_S) as usize {
        let loud = if number % 2 == 0 { 1.0 } else { 0.8 };
        out = out.with_at(&stroke, number as f32 / STROKES_A_S, loud);
    }
    out
}

pub(super) fn piano_bars() -> Tape {
    // A short tune of struck strings, each note with the partials of a string, which die the
    // sooner the higher they are, over a low one that is held.
    let string = |hz: f32, rings_s: f32| {
        Tape::ring(
            rings_s * 2.0,
            &[
                (hz, rings_s * 0.5, 1.0),
                (hz * 2.0, rings_s * 0.32, 0.5),
                (hz * 3.01, rings_s * 0.2, 0.28),
                (hz * 4.03, rings_s * 0.12, 0.12),
            ],
        )
        .shaped(|t| (t / 0.004).min(1.0))
    };
    const TUNE: [(f32, f32); 7] = [
        (392.0, 0.0),
        (440.0, 0.25),
        (523.3, 0.5),
        (659.3, 0.75),
        (587.3, 1.25),
        (523.3, 1.5),
        (392.0, 1.9),
    ];
    let mut out =
        Tape::blank(3.0)
            .with(&string(130.8, 1.4), 0.7)
            .with_at(&string(98.0, 1.4), 1.25, 0.7);
    for (hz, at_s) in TUNE {
        out = out.with_at(&string(hz, 0.55), at_s, 0.9);
    }
    out.shaped(|t| ((3.0 - t) / 0.3).clamp(0.0, 1.0))
}

pub(super) fn door_bell() -> Tape {
    // Two bars struck one after the other, the second lower.
    let bar = |hz: f32| {
        Tape::ring(
            1.5,
            &[
                (hz, 0.35, 1.0),
                (hz * 2.76, 0.1, 0.35),
                (hz * 5.4, 0.03, 0.15),
            ],
        )
    };
    Tape::blank(2.0)
        .with(&bar(659.3), 1.0)
        .with_at(&bar(523.3), 0.5, 1.0)
}

pub(super) fn shutter() -> Tape {
    // It opens and it shuts.
    let blade = Tape::noise(0.05, 2_031)
        .band(3_200.0, 0.8)
        .struck(0.0008, 0.006)
        .with(&Tape::ring(0.05, &[(1_450.0, 0.006, 0.7)]), 1.0);
    Tape::blank(0.16)
        .with(&blade, 1.0)
        .with_at(&blade, 0.075, 0.75)
}

pub(super) fn buzz() -> Tape {
    // A weight that turns off its middle shakes the case it is in, twice.
    let seconds = 0.95;
    let shakes = Tape::tone(seconds, |_| 172.0, &[1.0, 0.8, 0.55, 0.4, 0.25, 0.15]);
    let rattles = Tape::noise(seconds, 2_041)
        .band(1_300.0, 0.8)
        .shaped(|t| (TAU * 172.0 * t).sin().max(0.0));
    let on = |t: f32, from: f32| {
        ((t - from) / 0.03).clamp(0.0, 1.0) * ((from + 0.38 - t) / 0.05).clamp(0.0, 1.0)
    };
    shakes
        .with(&rattles, 0.35)
        .shaped(|t| on(t, 0.0) + on(t, 0.52))
}
