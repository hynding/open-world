//! What is heard of things in halls and along streets as somebody uses them: what one drinks
//! from, trains on, weighs oneself on, or switches on to see what it does.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::{PI, TAU};

/// Comes up over the first seconds and goes down over the last, of something so long.
fn eased(t: f32, long_s: f32, (up_s, down_s): (f32, f32)) -> f32 {
    (t / up_s).min(1.0) * ((long_s - t) / down_s).clamp(0.0, 1.0)
}

/// A key or a button that clicks.
fn click(hz: f32, seed: u64) -> Tape {
    Tape::noise(0.03, seed)
        .band(hz, 0.8)
        .struck(0.0006, 0.004)
        .with(&Tape::ring(0.03, &[(hz * 0.6, 0.005, 0.7)]), 0.8)
}

/// Steel plates that meet.
fn plates(hz: f32) -> Tape {
    Tape::ring(
        0.7,
        &[
            (hz, 0.05, 0.7),
            (hz * 2.3, 0.11, 1.0),
            (hz * 3.7, 0.08, 0.7),
            (hz * 6.1, 0.04, 0.35),
        ],
    )
}

pub(super) fn cooler_glugs() -> Tape {
    // The tap of a water cooler, and air that climbs through the bottle in large bubbles.
    let seconds = 1.9;
    let runs = Tape::noise(seconds, 11_101)
        .band(1_500.0, 0.6)
        .shaped(move |t| eased(t, 1.35, (0.06, 0.1)));
    let mut out = runs.shaped(|_| 0.4);
    for (at_s, hz) in [(0.45, 210.0), (0.62, 245.0), (1.12, 190.0), (1.3, 228.0)] {
        let glug = Tape::tone(0.17, move |t| hz * (1.0 + 3.2 * t), &[1.0, 0.45, 0.2])
            .shaped(|t| (PI * t / 0.17).sin().powi(2));
        out = out.with_at(&glug, at_s, 1.0);
    }
    // A swallow.
    let swallow = Tape::tone(0.09, |t| 330.0 - 1_200.0 * t, &[1.0, 0.5, 0.3])
        .shaped(|t| (PI * t / 0.09).sin());
    out.with_at(&swallow, 1.56, 0.45)
        .with_at(&swallow, 1.75, 0.35)
}

pub(super) fn cup_fills() -> Tape {
    // Coffee into a cup: the note rises as the cup fills. Then a spoon.
    let (seconds, pours_s) = (2.1, 1.35);
    let stream = Tape::noise(seconds, 11_111)
        .sweeping(
            move |t| 620.0 + 1_150.0 * (t / pours_s).min(1.0).powi(2),
            3.0,
        )
        .shaped(move |t| {
            eased(t, pours_s, (0.08, 0.12)) * (0.7 + 0.3 * wander(t, 2.1, 14.0, 11_112))
        });
    let spoon = Tape::ring(
        0.16,
        &[
            (2_650.0, 0.03, 1.0),
            (4_420.0, 0.018, 0.6),
            (1_310.0, 0.014, 0.4),
        ],
    );
    let mut out = stream.shaped(|_| 2.0);
    for (at_s, loud) in [(1.5, 0.3), (1.63, 0.22), (1.76, 0.27), (1.9, 0.18)] {
        out = out.with_at(&spoon, at_s, loud);
    }
    out
}

pub(super) fn vending_drops() -> Tape {
    // Coins down a chute, a key, a screw that turns, and the thing that drops into the tray.
    let coin = Tape::ring(
        0.12,
        &[
            (3_250.0, 0.02, 1.0),
            (5_350.0, 0.012, 0.7),
            (1_700.0, 0.01, 0.4),
        ],
    );
    let motor = Tape::tone(
        0.95,
        |t| 142.0 + 4.0 * (TAU * 5.0 * t).sin(),
        &[0.6, 1.0, 0.7, 0.5, 0.35, 0.2],
    )
    .with(&Tape::noise(0.95, 11_121).band(1_300.0, 0.8), 0.5)
    .shaped(|t| eased(t, 0.95, (0.05, 0.06)));
    let drop = Tape::ring(
        0.4,
        &[(118.0, 0.05, 1.0), (292.0, 0.045, 0.9), (640.0, 0.025, 0.5)],
    )
    .with(
        &Tape::noise(0.4, 11_122)
            .band(900.0, 0.5)
            .struck(0.001, 0.02),
        1.0,
    );
    let flap = Tape::ring(0.14, &[(430.0, 0.02, 1.0), (980.0, 0.014, 0.7)]);
    Tape::blank(2.5)
        .with(&coin, 0.5)
        .with_at(&coin, 0.11, 0.4)
        .with_at(&coin, 0.17, 0.3)
        .with_at(&click(1_900.0, 11_123), 0.42, 0.7)
        .with_at(&motor, 0.55, 0.45)
        .with_at(&drop, 1.55, 1.6)
        .with_at(&flap, 2.05, 0.6)
        .with_at(&flap, 2.2, 0.35)
}

pub(super) fn organ_bars() -> Tape {
    // Pipes that speak one after another under a held chord, in a stone room.
    let seconds = 4.2;
    let pipe = |hz: f32, long_s: f32| {
        Tape::tone(
            long_s,
            move |t| hz * (1.0 + 0.0012 * (TAU * 5.2 * t).sin()),
            &[1.0, 0.62, 0.3, 0.34, 0.1, 0.16, 0.05, 0.12],
        )
        .with(&Tape::noise(long_s, 11_131).band(hz * 2.0, 1.5), 0.06)
        .shaped(move |t| (t / 0.06).min(1.0) * ((long_s - t) / 0.5).clamp(0.0, 1.0))
    };
    let mut out = Tape::blank(seconds);
    for (hz, at_s, long_s, loud) in [
        (130.8, 0.0, 4.1, 0.55),
        (196.0, 0.0, 4.1, 0.35),
        (261.6, 0.0, 1.3, 0.5),
        (329.6, 0.45, 1.2, 0.5),
        (392.0, 0.9, 1.4, 0.5),
        (523.3, 1.4, 1.3, 0.5),
        (493.9, 2.0, 1.1, 0.45),
        (523.3, 2.45, 1.7, 0.55),
        (329.6, 2.45, 1.7, 0.4),
    ] {
        out = out.with_at(&pipe(hz, long_s), at_s, loud);
    }
    out
}

pub(super) fn harp_runs() -> Tape {
    // A hand drawn over the strings and back: each rings on under the next.
    let string = |hz: f32| {
        Tape::ring(
            1.9,
            &[
                (hz, 0.55, 1.0),
                (hz * 2.0, 0.3, 0.38),
                (hz * 3.0, 0.16, 0.16),
            ],
        )
    };
    // The five notes of an old scale, over three octaves.
    const NOTES: [f32; 13] = [
        196.0, 220.0, 261.6, 293.7, 329.6, 392.0, 440.0, 523.3, 587.3, 659.3, 784.0, 880.0, 1_046.5,
    ];
    let mut out = Tape::blank(3.2);
    for (number, hz) in NOTES.into_iter().enumerate() {
        out = out.with_at(&string(hz), 0.075 * number as f32, 0.55);
    }
    for (number, hz) in NOTES.into_iter().rev().skip(1).step_by(2).enumerate() {
        out = out.with_at(&string(hz), 1.25 + 0.14 * number as f32, 0.6);
    }
    out.shaped(|t| ((3.2 - t) / 0.5).clamp(0.0, 1.0))
}

pub(super) fn cello_bars() -> Tape {
    // A bow on gut: rosin catches as each stroke begins, and the hand on the string rocks.
    let bowed = |hz: f32, long_s: f32| {
        let overtones: Vec<f32> = (1..=14)
            .map(|over| {
                // The wood of the body lifts what is near 220 and 480 Hz.
                let at_hz = hz * over as f32;
                let body = 1.0 + 0.9 * (-((at_hz - 220.0) / 70.0).powi(2)).exp();
                let body = body + 1.1 * (-((at_hz - 480.0) / 110.0).powi(2)).exp();
                body / (over as f32).powf(1.15)
            })
            .collect();
        Tape::tone(
            long_s,
            move |t| hz * (1.0 + 0.006 * (t / 0.4).min(1.0) * (TAU * 5.6 * t).sin()),
            &overtones,
        )
        .with(&Tape::noise(long_s, 11_141).band(2_100.0, 0.7), 0.12)
        .shaped(move |t| (t / 0.09).min(1.0) * ((long_s - t) / 0.14).clamp(0.0, 1.0))
    };
    let mut out = Tape::blank(4.0);
    for (hz, at_s, long_s, loud) in [
        (98.0, 0.0, 0.95, 0.8),
        (146.8, 0.9, 0.5, 0.75),
        (196.0, 1.35, 0.5, 0.8),
        (220.0, 1.8, 0.95, 0.9),
        (196.0, 2.7, 0.35, 0.7),
        (146.8, 3.0, 0.98, 0.85),
    ] {
        out = out.with_at(&bowed(hz, long_s), at_s, loud);
    }
    out
}

pub(super) fn band_bars() -> Tape {
    // One man with a drum on his back, cymbals at his knees and a mouth organ.
    let drum = Tape::ring(0.35, &[(74.0, 0.09, 1.0), (128.0, 0.05, 0.5)]).with(
        &Tape::noise(0.35, 11_151)
            .band(300.0, 0.5)
            .struck(0.002, 0.02),
        0.9,
    );
    let cymbal = Tape::noise(0.4, 11_152).high(4_200.0).struck(0.001, 0.07);
    let reed = |hz: f32, long_s: f32| {
        Tape::tone(
            long_s,
            move |t| hz * (1.0 + 0.004 * (TAU * 6.0 * t).sin()),
            &[0.8, 1.0, 0.7, 0.55, 0.3, 0.3, 0.15, 0.12],
        )
        .shaped(move |t| (t / 0.03).min(1.0) * ((long_s - t) / 0.05).clamp(0.0, 1.0))
    };
    let mut out = Tape::blank(3.1);
    for beat in 0..6 {
        let at_s = 0.48 * beat as f32;
        out = out
            .with_at(&drum, at_s, 1.3)
            .with_at(&cymbal, at_s + 0.24, 0.35);
    }
    for (hz, at_s, long_s) in [
        (523.3, 0.0, 0.22),
        (523.3, 0.24, 0.22),
        (659.3, 0.48, 0.45),
        (784.0, 0.96, 0.22),
        (659.3, 1.2, 0.22),
        (587.3, 1.44, 0.45),
        (523.3, 1.92, 0.22),
        (587.3, 2.16, 0.22),
        (523.3, 2.4, 0.6),
    ] {
        out = out.with_at(&reed(hz, long_s), at_s, 0.28).with_at(
            &reed(hz * 0.75, long_s),
            at_s,
            0.14,
        );
    }
    out
}

pub(super) fn rope_bell() -> Tape {
    // A bronze bell half a metre across, rung twice by its rope: it swings back a little softer.
    let stroke = Tape::ring(
        3.4,
        &[
            // The hum, the note, the third over it that makes it sad, and what is above them.
            (262.0, 1.2, 0.5),
            (524.0, 0.85, 0.8),
            (629.0, 0.65, 0.75),
            (786.0, 0.4, 0.45),
            (1_052.0, 0.5, 0.9),
            (1_580.0, 0.25, 0.5),
            (2_210.0, 0.14, 0.35),
            (2_950.0, 0.07, 0.2),
        ],
    );
    Tape::blank(4.2)
        .with(&stroke, 1.0)
        .with_at(&stroke, 0.82, 0.7)
        .shaped(|t| ((4.2 - t) / 0.6).clamp(0.0, 1.0))
}

pub(super) fn hand_bells() -> Tape {
    // Small bells with leather clappers, one in each hand of a row of people: a run of five.
    let bell = |hz: f32| {
        Tape::ring(
            1.8,
            &[
                (hz, 0.42, 1.0),
                (hz * 3.0, 0.12, 0.32),
                (hz * 5.1, 0.03, 0.1),
            ],
        )
    };
    let mut out = Tape::blank(2.9);
    for (hz, at_s) in [
        (1_046.5, 0.0),
        (987.8, 0.24),
        (880.0, 0.48),
        (784.0, 0.72),
        (1_046.5, 1.1),
        (659.3, 1.1),
    ] {
        out = out.with_at(&bell(hz), at_s, 0.7);
    }
    out.shaped(|t| ((2.9 - t) / 0.5).clamp(0.0, 1.0))
}

pub(super) fn belt_runs() -> Tape {
    // A belt that comes up to speed under somebody who runs on it, and down again.
    let seconds = 3.6;
    let speed = move |t: f32| eased(t, seconds, (0.9, 0.8));
    let motor = Tape::tone(
        seconds,
        move |t| 62.0 + 74.0 * speed(t),
        &[0.5, 1.0, 0.8, 0.5, 0.45, 0.3, 0.2],
    )
    .shaped(move |t| 0.25 + 0.75 * speed(t));
    let belt = Tape::noise(seconds, 11_161)
        .band(1_150.0, 0.5)
        .shaped(move |t| speed(t) * (0.8 + 0.2 * (TAU * 9.0 * t).sin()));
    let foot = Tape::ring(0.16, &[(92.0, 0.03, 1.0), (205.0, 0.02, 0.7)]).with(
        &Tape::noise(0.16, 11_162)
            .band(700.0, 0.5)
            .struck(0.002, 0.014),
        1.0,
    );
    let mut out = motor
        .shaped(move |t| ((seconds - t) / 0.1).min(1.0))
        .shaped(|_| 0.35)
        .with(&belt, 0.5);
    for step in 0..8 {
        out = out.with_at(&foot, 0.55 + 0.33 * step as f32, 1.0);
    }
    out
}

pub(super) fn flywheel() -> Tape {
    // Somebody leans into the pedals and a heavy wheel takes it up: a whirr that swells with
    // each push, and the chain over its teeth.
    let seconds = 3.2;
    let speed = move |t: f32| (t / 1.2).min(1.0) * ((seconds - t) / 1.1).clamp(0.0, 1.0);
    let push = |t: f32| 0.72 + 0.28 * (TAU * 1.9 * t).sin();
    let whirr = Tape::noise(seconds, 11_171)
        .sweeping(move |t| 380.0 + 900.0 * speed(t), 2.2)
        .shaped(move |t| speed(t) * push(t));
    let hum = Tape::tone(
        seconds,
        move |t| 70.0 + 190.0 * speed(t),
        &[1.0, 0.5, 0.35, 0.15],
    )
    .shaped(move |t| speed(t) * push(t));
    let tooth = Tape::ring(0.02, &[(2_700.0, 0.003, 1.0)]);
    let mut out = whirr.shaped(|_| 1.6).with(&hum, 0.3);
    let mut at = 0.1;
    while at < seconds - 0.15 {
        out = out.with_at(&tooth, at, 0.12);
        at += 0.16 - 0.11 * speed(at);
    }
    out
}

pub(super) fn weights_clank() -> Tape {
    // Plates on a bar that is lifted from its hooks and set back: a breath is held between.
    let (near, far) = (plates(212.0), plates(236.0));
    let breath = Tape::noise(0.5, 11_181)
        .band(1_500.0, 0.6)
        .shaped(|t| (PI * t / 0.5).sin().powi(2));
    Tape::blank(2.5)
        .with(&near, 0.5)
        .with_at(&far, 0.06, 0.35)
        .with_at(&breath, 0.75, 0.22)
        .with_at(&near, 1.55, 1.0)
        .with_at(&far, 1.61, 0.8)
        .with_at(&near, 1.74, 0.22)
}

pub(super) fn bag_thuds() -> Tape {
    // Left, right, and a harder left into sand and leather, and the chain it hangs from.
    let thud = Tape::ring(0.3, &[(78.0, 0.05, 1.0), (146.0, 0.03, 0.8)]).with(
        &Tape::noise(0.3, 11_191)
            .band(620.0, 0.5)
            .struck(0.002, 0.022),
        9.0,
    );
    let link = Tape::ring(
        0.12,
        &[
            (1_650.0, 0.02, 1.0),
            (2_930.0, 0.014, 0.8),
            (4_200.0, 0.008, 0.4),
        ],
    );
    let mut out = Tape::blank(1.9);
    for (at_s, loud) in [(0.0, 0.75), (0.24, 0.7), (0.72, 1.0)] {
        out = out.with_at(&thud, at_s, loud);
        for (late, size) in scattered(0.5, 12.0, 11_192) {
            out = out.with_at(&link, at_s + 0.04 + late, 0.1 * loud * (0.4 + size));
        }
    }
    out
}

pub(super) fn ropes_slap() -> Tape {
    // Two thick ropes whipped along the floor, hand over hand.
    let slap = Tape::noise(0.2, 11_201)
        .band(520.0, 0.5)
        .struck(0.003, 0.026)
        .with(&Tape::ring(0.2, &[(104.0, 0.025, 1.0)]), 0.12);
    let swish = Tape::noise(0.18, 11_202)
        .sweeping(|t| 900.0 + 5_000.0 * t, 1.2)
        .shaped(|t| (PI * t / 0.18).sin());
    let mut out = Tape::blank(2.4);
    for beat in 0..9 {
        let at_s = 0.25 * beat as f32;
        let loud = if beat % 2 == 0 { 1.0 } else { 0.82 };
        out = out
            .with_at(&slap, at_s + 0.06, loud)
            .with_at(&swish, at_s, 0.35);
    }
    out
}

pub(super) fn bar_creaks() -> Tape {
    // Hands close round a bar, the frame gives under the weight, and somebody drops off it.
    let grip = Tape::noise(0.08, 11_211)
        .band(1_300.0, 0.6)
        .struck(0.004, 0.016);
    let creak = |from_hz: f32| {
        Tape::tone(
            0.34,
            move |t| from_hz * (1.0 + 0.35 * t),
            &[1.0, 0.7, 0.6, 0.35, 0.25],
        )
        .shaped(|t| (PI * t / 0.34).sin() * (0.35 + 0.65 * (TAU * 34.0 * t).sin().max(0.0)))
    };
    let feet = Tape::ring(0.2, &[(88.0, 0.03, 1.0), (190.0, 0.02, 0.6)]).with(
        &Tape::noise(0.2, 11_212)
            .band(560.0, 0.5)
            .struck(0.002, 0.02),
        1.4,
    );
    Tape::blank(2.2)
        .with(&grip, 0.7)
        .with_at(&creak(390.0), 0.16, 0.5)
        .with_at(&creak(460.0), 0.72, 0.38)
        .with_at(&creak(405.0), 1.2, 0.5)
        .with_at(&feet, 1.85, 0.9)
}

pub(super) fn trampoline() -> Tape {
    // The mat goes down with a boom, and forty springs stretch and go back.
    let boom =
        Tape::tone(0.5, |t| 92.0 + 46.0 * (-t / 0.1).exp(), &[1.0, 0.4, 0.2]).struck(0.012, 0.13);
    let spring = |hz: f32| {
        Tape::tone(
            0.42,
            move |t| hz * (1.0 + 0.55 * (PI * (t / 0.42)).sin()),
            &[1.0, 0.5, 0.6, 0.2, 0.25],
        )
        .shaped(|t| (PI * t / 0.42).sin() * (0.5 + 0.5 * (TAU * 21.0 * t).sin()))
    };
    let jingle = Tape::ring(0.08, &[(2_350.0, 0.012, 1.0), (3_700.0, 0.008, 0.5)]);
    let mut out = Tape::blank(0.95)
        .with(&boom, 1.0)
        .with_at(&spring(410.0), 0.03, 0.28)
        .with_at(&spring(533.0), 0.06, 0.2);
    for (at, size) in scattered(0.55, 20.0, 11_222) {
        out = out.with_at(&jingle, 0.1 + at, 0.1 * (0.4 + size));
    }
    out
}

pub(super) fn soft_bounce() -> Tape {
    // Air that is pressed out from under somebody through the seams of a bouncy castle, and
    // vinyl that rubs.
    let whump = Tape::noise(0.6, 11_231).low(300.0).struck(0.02, 0.1);
    let sighs = Tape::noise(0.6, 11_232)
        .band(1_500.0, 0.6)
        .shaped(|t| (PI * (t / 0.45).min(1.0)).sin());
    let rubs = Tape::tone(0.14, |t| 560.0 + 1_500.0 * t, &[1.0, 0.6, 0.4, 0.2])
        .shaped(|t| (PI * t / 0.14).sin());
    Tape::blank(0.8)
        .with(&whump, 2.6)
        .with(&sighs, 0.35)
        .with_at(&rubs, 0.3, 0.2)
}

pub(super) fn pages_turn() -> Tape {
    // Two leaves are lifted, go over, and lie down.
    let leaf = |seed: u64| {
        Tape::noise(0.42, seed)
            .low(5_200.0)
            .sweeping(|t| 1_900.0 + 2_100.0 * (PI * t / 0.42).sin(), 0.9)
            .shaped(|t| {
                let goes = (PI * t / 0.42).sin().powi(2);
                let lies = (-((t - 0.36) / 0.02).powi(2)).exp();
                0.6 * goes + 0.8 * lies
            })
    };
    let bends = Tape::noise(0.02, 11_243)
        .band(3_300.0, 0.7)
        .struck(0.0005, 0.004);
    Tape::blank(1.35)
        .with(&leaf(11_241), 1.0)
        .with_at(&bends, 0.12, 0.6)
        .with_at(&bends, 0.19, 0.4)
        .with_at(&leaf(11_242), 0.78, 0.9)
        .with_at(&bends, 0.93, 0.5)
}

pub(super) fn hands_washed() -> Tape {
    // A tap that is turned on, hands that cut its stream, drops off fingers, and the tap shut.
    let seconds = 2.9;
    let stream = Tape::noise(seconds, 11_251)
        .band(2_700.0, 0.45)
        .shaped(move |t| {
            let cut = 0.55 + 0.45 * wander(t, seconds, 9.0, 11_252);
            eased(t, 2.4, (0.1, 0.12)) * cut
        });
    let basin = Tape::noise(seconds, 11_253)
        .band(540.0, 0.7)
        .shaped(move |t| {
            eased(t, 2.4, (0.15, 0.1)) * (0.4 + 0.6 * wander(t, seconds, 13.0, 11_254))
        });
    let handle = Tape::tone(0.12, |t| 1_250.0 + 500.0 * t, &[1.0, 0.4])
        .shaped(|t| (PI * t / 0.12).sin())
        .with(&click(1_500.0, 11_255), 0.8);
    let mut out = stream.with(&basin, 0.8).with_at(&handle, 2.3, 0.25);
    for (at, size) in scattered(0.4, 14.0, 11_256) {
        let hz = 1_000.0 + 900.0 * size;
        let drop = Tape::tone(0.03, move |t| hz * (1.0 + 9.0 * t), &[1.0]).struck(0.001, 0.007);
        out = out.with_at(&drop, 2.42 + at, 0.3);
    }
    out
}

pub(super) fn shower_runs() -> Tape {
    // A head full of holes over stone, and somebody who stands under it.
    let seconds = 3.4;
    let rain = Tape::noise(seconds, 11_261)
        .band(3_600.0, 0.35)
        .shaped(move |t| {
            eased(t, 3.1, (0.2, 0.25)) * (0.8 + 0.2 * wander(t, seconds, 7.0, 11_262))
        });
    let splash = Tape::noise(seconds, 11_263)
        .band(900.0, 0.5)
        .shaped(move |t| {
            eased(t, 3.2, (0.35, 0.3)) * (0.35 + 0.65 * wander(t, seconds, 11.0, 11_264))
        });
    let knock = Tape::ring(0.2, &[(310.0, 0.03, 1.0), (820.0, 0.02, 0.6)]);
    rain.with(&splash, 0.8)
        .with_at(&knock, 0.0, 0.25)
        .with_at(&knock, 2.95, 0.3)
}

pub(super) fn sauna_hisses() -> Tape {
    // A ladle of water over hot stones: it bursts into steam, crackles, and the stones tick.
    let seconds = 2.9;
    let steam = Tape::noise(seconds, 11_271)
        .high(2_100.0)
        .low(7_000.0)
        .shaped(|t| (t / 0.05).min(1.0) * (-t / 0.75).exp());
    let body = Tape::noise(seconds, 11_272)
        .band(900.0, 0.5)
        .shaped(|t| (t / 0.08).min(1.0) * (-t / 0.35).exp());
    let mut out = steam.with(&body, 0.9);
    for (number, (at, size)) in scattered(2.5, 20.0, 11_273).into_iter().enumerate() {
        let tick = Tape::noise(0.02, 11_274 + number as u64)
            .band(1_700.0 + 2_500.0 * size, 1.2)
            .struck(0.0005, 0.003);
        out = out.with_at(&tick, 0.1 + at, 0.6 * (1.0 - at / 3.2));
    }
    out.shaped(move |t| ((seconds - t) / 0.4).clamp(0.0, 1.0))
}

pub(super) fn heater_lights() -> Tape {
    // A heater for gas: two sparks, and the burner takes with a soft whoof and roars quietly.
    let seconds = 2.8;
    let whoof = Tape::noise(0.6, 11_281).low(330.0).struck(0.03, 0.12);
    let roar = Tape::noise(seconds, 11_282)
        .band(460.0, 0.5)
        .shaped(move |t| {
            ((t - 0.55) / 0.1).clamp(0.0, 1.0)
                * ((seconds - t) / 0.9).clamp(0.0, 1.0)
                * (0.8 + 0.2 * wander(t, seconds, 15.0, 11_283))
        });
    let hiss = Tape::noise(seconds, 11_284)
        .band(4_100.0, 0.8)
        .shaped(move |t| eased(t, seconds, (0.05, 0.9)));
    let spark = click(3_300.0, 11_285);
    roar.shaped(|_| 1.3)
        .with(&hiss, 0.16)
        .with_at(&spark, 0.15, 1.0)
        .with_at(&spark, 0.42, 1.0)
        .with_at(&whoof, 0.5, 2.6)
}

pub(super) fn hands_rubbed() -> Tape {
    // Palms rubbed together before something warm, and blown into once.
    let rub = |seed: u64| {
        Tape::noise(0.17, seed)
            .band(2_400.0, 0.5)
            .shaped(|t| (PI * t / 0.17).sin())
    };
    let mut out = Tape::blank(2.0);
    for stroke in 0..7 {
        let loud = if stroke % 2 == 0 { 1.0 } else { 0.75 };
        out = out.with_at(&rub(11_291 + stroke), 0.15 * stroke as f32, loud);
    }
    let blows = Tape::noise(0.65, 11_299)
        .band(880.0, 0.7)
        .shaped(|t| (PI * t / 0.65).sin().powf(1.5));
    out.with_at(&blows, 1.25, 0.9)
}

pub(super) fn scale_settles() -> Tape {
    // The plate of a scale gives, its spring rings, and the hand swings until it stays.
    let plate = Tape::ring(
        0.5,
        &[(164.0, 0.05, 1.0), (402.0, 0.06, 0.9), (930.0, 0.04, 0.5)],
    );
    let mut out = Tape::blank(1.6).with(&plate, 0.9);
    let spring = Tape::tone(
        1.3,
        |t| 640.0 + 90.0 * (-t / 0.35).exp() * (TAU * 5.0 * t).sin(),
        &[1.0, 0.0, 0.3],
    )
    .shaped(|t| (t / 0.01).min(1.0) * (-t / 0.3).exp());
    let tick = click(2_200.0, 11_301);
    out = out.with_at(&spring, 0.05, 0.3);
    for (at_s, loud) in [(0.35, 0.6), (0.57, 0.5), (0.8, 0.4), (1.04, 0.3)] {
        out = out.with_at(&tick, at_s, loud);
    }
    out
}

pub(super) fn cash_keys() -> Tape {
    // A card goes in, four keys that beep, and the slip that is printed.
    let card = Tape::noise(0.2, 11_311)
        .band(1_700.0, 0.8)
        .shaped(|t| (PI * t / 0.2).sin());
    let key = |hz: f32| {
        Tape::tone(0.1, move |_| hz, &[1.0, 0.2, 0.1])
            .shaped(|t| (t / 0.005).min(1.0) * ((0.1 - t) / 0.02).clamp(0.0, 1.0))
    };
    let slip = Tape::noise(0.65, 11_312)
        .band(2_900.0, 1.0)
        .shaped(|t| eased(t, 0.65, (0.02, 0.03)) * (0.45 + 0.55 * (TAU * 31.0 * t).sin().abs()))
        .with(
            &Tape::tone(0.65, |_| 248.0, &[1.0, 0.6, 0.5, 0.3])
                .shaped(|t| eased(t, 0.65, (0.02, 0.03))),
            0.2,
        );
    let mut out = Tape::blank(2.5)
        .with(&card, 0.45)
        .with_at(&click(1_300.0, 11_313), 0.2, 0.6);
    for (at_s, hz) in [
        (0.55, 1_209.0),
        (0.75, 1_336.0),
        (0.93, 1_209.0),
        (1.18, 1_477.0),
    ] {
        out = out.with_at(&key(hz), at_s, 0.35);
    }
    out.with_at(&slip, 1.65, 0.8)
}

pub(super) fn photocopies() -> Tape {
    // The lamp runs out under the glass and back, and the sheet is rolled into its tray.
    let seconds = 2.9;
    let lamp = Tape::tone(
        seconds,
        |t| if t < 1.0 { 305.0 } else { 372.0 },
        &[1.0, 0.45, 0.4, 0.2, 0.15],
    )
    .shaped(|t| {
        let out = eased(t, 1.0, (0.08, 0.06));
        let back = eased((t - 1.05).max(0.0), 0.7, (0.05, 0.05));
        out + back
    });
    let fan = Tape::noise(seconds, 11_321)
        .band(700.0, 0.5)
        .shaped(move |t| eased(t, seconds, (0.2, 0.3)));
    let sheet = Tape::noise(0.45, 11_322)
        .sweeping(|t| 1_700.0 + 3_000.0 * t, 1.0)
        .shaped(|t| eased(t, 0.45, (0.05, 0.05)));
    let lands = Tape::noise(0.08, 11_323)
        .band(1_200.0, 0.6)
        .struck(0.002, 0.015);
    lamp.shaped(|_| 0.3)
        .with(&fan, 0.4)
        .with_at(&click(1_100.0, 11_324), 0.0, 0.9)
        .with_at(&sheet, 1.9, 1.0)
        .with_at(&lands, 2.4, 1.0)
        .with_at(&click(900.0, 11_325), 1.02, 0.7)
}

pub(super) fn shreds() -> Tape {
    // Two rolls of blades take a sheet: the motor drops as they bite, and runs free after.
    let seconds = 2.3;
    let bites = |t: f32| eased((t - 0.35).max(0.0), 1.35, (0.05, 0.08));
    let motor = Tape::tone(
        seconds,
        move |t| (196.0 - 38.0 * bites(t)) * (t / 0.2).min(1.0),
        &[0.5, 1.0, 0.8, 0.7, 0.5, 0.45, 0.3, 0.3],
    )
    .shaped(move |t| eased(t, seconds, (0.1, 0.25)));
    let paper = Tape::noise(seconds, 11_331)
        .band(2_500.0, 0.5)
        .shaped(move |t| bites(t) * (0.3 + 0.7 * (TAU * 43.0 * t).sin().abs()));
    motor.shaped(|_| 0.35).with(&paper, 1.4)
}

pub(super) fn prints() -> Tape {
    // A sheet is drawn in, and the head runs to and fro over it, line after line.
    let feed = Tape::noise(0.3, 11_341)
        .band(1_500.0, 0.8)
        .shaped(|t| eased(t, 0.3, (0.03, 0.03)));
    let line = |from_hz: f32, to_hz: f32| {
        Tape::tone(
            0.3,
            move |t| from_hz + (to_hz - from_hz) * t / 0.3,
            &[1.0, 0.3, 0.45, 0.15, 0.2],
        )
        .with(&Tape::noise(0.3, 11_342).band(3_600.0, 1.0), 0.7)
        .shaped(|t| eased(t, 0.3, (0.03, 0.03)))
    };
    let (goes, back) = (line(510.0, 560.0), line(600.0, 545.0));
    let step = click(850.0, 11_343);
    let mut out = Tape::blank(3.1).with(&feed, 0.9);
    for number in 0..6 {
        let at_s = 0.42 + 0.4 * number as f32;
        let head = if number % 2 == 0 { &goes } else { &back };
        out = out
            .with_at(head, at_s, 0.45)
            .with_at(&step, at_s + 0.32, 0.8);
    }
    out.with_at(&feed, 2.78, 0.8)
}

pub(super) fn coins_counted() -> Tape {
    // A drum full of coins that turns, and drops them one by one into tubes.
    let seconds = 2.6;
    let coin = |hz: f32| {
        Tape::ring(
            0.1,
            &[
                (hz, 0.017, 1.0),
                (hz * 1.63, 0.011, 0.7),
                (hz * 2.2, 0.006, 0.3),
            ],
        )
    };
    let sizes = [coin(2_700.0), coin(3_300.0), coin(4_000.0), coin(2_250.0)];
    let drum = Tape::tone(seconds, |_| 118.0, &[0.7, 1.0, 0.7, 0.5, 0.3])
        .shaped(move |t| eased(t, seconds, (0.1, 0.2)));
    let mut out = drum.shaped(|_| 0.2);
    for (at, size) in scattered(2.2, 46.0, 11_351) {
        let which = ((size * 3.99) as usize).min(3);
        out = out.with_at(&sizes[which], 0.15 + at, 0.3 + 0.4 * size);
    }
    out
}

pub(super) fn projector_whirrs() -> Tape {
    // A claw pulls the film on, frame by frame, and a fan keeps its lamp cool.
    let seconds = 3.0;
    let frame = Tape::noise(0.03, 11_361)
        .band(1_900.0, 0.8)
        .struck(0.0008, 0.006)
        .with(&Tape::ring(0.03, &[(820.0, 0.006, 1.0)]), 0.7);
    let fan = Tape::noise(seconds, 11_362)
        .band(520.0, 0.6)
        .with(&Tape::tone(seconds, |_| 196.0, &[1.0, 0.5, 0.2]), 0.12)
        .shaped(move |t| eased(t, seconds, (0.25, 0.4)));
    let mut out = fan.shaped(|_| 0.7);
    let mut at = 0.12;
    while at < 2.75 {
        out = out.with_at(&frame, at, 0.9);
        // It takes a moment to come up to its eighteen a second.
        at += 1.0 / (18.0 * (0.5 + at).min(1.0));
    }
    out
}

pub(super) fn old_computer() -> Tape {
    // Relays that drop, a reel that jerks on, and a few notes from a small loudspeaker.
    let relay = click(1_450.0, 11_371);
    let mut out = Tape::blank(3.0);
    for (at, size) in scattered(2.6, 17.0, 11_372) {
        out = out.with_at(&relay, at, 0.35 + 0.5 * size);
    }
    for (at_s, long_s) in [(0.3, 0.32), (1.1, 0.2), (1.9, 0.4)] {
        let reel = Tape::tone(
            long_s,
            move |t| 210.0 + 190.0 * (PI * t / long_s).sin(),
            &[1.0, 0.6, 0.4, 0.2],
        )
        .with(&Tape::noise(long_s, 11_373).band(1_200.0, 0.7), 0.6)
        .shaped(move |t| (PI * t / long_s).sin());
        out = out.with_at(&reel, at_s, 0.35);
    }
    for (number, hz) in [622.0, 830.0, 740.0, 988.0].into_iter().enumerate() {
        let note = Tape::tone(0.09, move |_| hz, &[1.0, 0.0, 0.33, 0.0, 0.2])
            .shaped(|t| (t / 0.004).min(1.0) * ((0.09 - t) / 0.01).clamp(0.0, 1.0));
        out = out.with_at(&note, 2.4 + 0.12 * number as f32, 0.3);
    }
    out
}

pub(super) fn treadle() -> Tape {
    // A foot on a treadle, a crank that knocks at the top of each turn, and a wheel that hums.
    let seconds = 3.3;
    let hums = Tape::noise(seconds, 11_381)
        .band(360.0, 1.2)
        .shaped(move |t| eased(t, seconds, (0.7, 0.9)) * (0.7 + 0.3 * (TAU * 2.1 * t).sin()));
    let knock = Tape::ring(
        0.14,
        &[
            (265.0, 0.022, 1.0),
            (590.0, 0.014, 0.7),
            (1_210.0, 0.007, 0.4),
        ],
    );
    let creak = Tape::tone(0.16, |t| 520.0 + 380.0 * t, &[1.0, 0.7, 0.5, 0.3])
        .shaped(|t| (PI * t / 0.16).sin() * (0.4 + 0.6 * (TAU * 47.0 * t).sin().max(0.0)));
    let mut out = hums.shaped(|_| 2.6);
    for turn in 0..6 {
        let at_s = 0.12 + 0.476 * turn as f32;
        out = out
            .with_at(&knock, at_s, 0.8)
            .with_at(&creak, at_s + 0.2, 0.25);
    }
    out
}

pub(super) fn ice_tumbles() -> Tape {
    // A tray lets go, and a load of cubes comes down into the bin.
    let crack = Tape::noise(0.1, 11_391)
        .band(2_600.0, 0.6)
        .struck(0.0006, 0.012);
    let cube = |hz: f32| {
        Tape::ring(0.08, &[(hz, 0.008, 1.0), (hz * 1.9, 0.005, 0.7)]).with(
            &Tape::noise(0.08, 11_392)
                .band(hz * 1.3, 0.7)
                .struck(0.0006, 0.005),
            0.8,
        )
    };
    let cubes = [cube(1_350.0), cube(1_750.0), cube(2_250.0)];
    let mut out = Tape::blank(1.6)
        .with(&crack, 1.0)
        .with_at(&crack, 0.09, 0.6);
    for (at, size) in scattered(1.0, 62.0, 11_393) {
        let which = ((size * 2.99) as usize).min(2);
        out = out.with_at(
            &cubes[which],
            0.2 + at * at * 1.15,
            (1.0 - 0.7 * at) * (0.4 + 0.6 * size),
        );
    }
    out
}

pub(super) fn great_horn() -> Tape {
    // A needle in a groove, and a waltz that comes out of the throat of a horn: nothing low and
    // nothing high is left of it, and it is never quite at its speed.
    let seconds = 4.6;
    let drags = |t: f32| 1.0 + 0.007 * (TAU * 1.3 * t).sin() - 0.35 * (-t / 0.18).exp();
    let note = |hz: f32, at_s: f32, long_s: f32| {
        Tape::tone(
            long_s,
            move |t| hz * drags(at_s + t),
            &[1.0, 0.7, 0.45, 0.3, 0.2],
        )
        .shaped(move |t| (t / 0.02).min(1.0) * (-t / (long_s * 0.7)).exp())
        .shaped(move |t| ((long_s - t) / 0.03).clamp(0.0, 1.0))
    };
    let mut tune = Tape::blank(seconds);
    for bar in 0..4 {
        let at_s = 0.3 + 1.05 * bar as f32;
        let (low, chord) = [
            (261.6, 659.3),
            (196.0, 587.3),
            (196.0, 698.5),
            (261.6, 659.3),
        ][bar];
        tune = tune
            .with_at(&note(low, at_s, 0.4), at_s, 0.9)
            .with_at(&note(chord, at_s + 0.35, 0.25), at_s + 0.35, 0.4)
            .with_at(&note(chord, at_s + 0.7, 0.25), at_s + 0.7, 0.4);
    }
    for (hz, at_s, long_s) in [
        (784.0, 0.3, 0.7),
        (880.0, 1.0, 0.33),
        (784.0, 1.35, 0.7),
        (698.5, 2.05, 0.33),
        (587.3, 2.4, 0.7),
        (698.5, 3.1, 0.33),
        (659.3, 3.45, 1.0),
    ] {
        tune = tune.with_at(&note(hz, at_s, long_s), at_s, 1.0);
    }
    let groove = Tape::noise(seconds, 11_401).band(3_000.0, 0.5);
    let mut out = tune.high(420.0).band(1_050.0, 0.5).driven(2.0);
    out = out.with(&groove, 0.07);
    for (at, size) in scattered(4.4, 9.0, 11_402) {
        out = out.with_at(&click(2_600.0, 11_403), at, 0.15 + 0.2 * size);
    }
    // What is pressed out of shape leans to one side: that lean is no sound.
    out.high(90.0)
        .shaped(move |t| eased(t, seconds, (0.05, 0.3)))
}

pub(super) fn stage_wind() -> Tape {
    // A drum of slats turned under canvas, as theatres make their storms: it howls with the
    // crank.
    let seconds = 3.4;
    let crank =
        move |t: f32| (PI * (t / seconds)).sin().max(0.0) * (0.7 + 0.3 * (TAU * 0.9 * t).sin());
    let canvas = Tape::noise(seconds, 11_411)
        .sweeping(move |t| 360.0 + 780.0 * crank(t), 4.5)
        .shaped(crank);
    let slats = Tape::noise(seconds, 11_412)
        .band(1_700.0, 0.6)
        .shaped(move |t| crank(t) * (TAU * 12.0 * t).sin().max(0.0));
    canvas.shaped(|_| 2.4).with(&slats, 0.3)
}
