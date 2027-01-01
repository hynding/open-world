//! What is heard under the streets, in a tent, at docks and squares, where houses are built and
//! under fireworks.

use crate::tape::{Tape, scattered, wander};
use std::f32::consts::{PI, TAU};

pub(super) fn manhole_lid() -> Tape {
    // Eighty kilograms of cast iron, tipped out of its frame, dragged over the road and let go.
    let seconds = 2.1;
    let drag = Tape::noise(1.15, 5_301)
        .sweeping(|t| 620.0 + 260.0 * (TAU * 1.7 * t).sin(), 2.2)
        .with(&Tape::noise(1.15, 5_302).band(1_900.0, 1.4), 0.5)
        .shaped(|t| {
            (t / 0.1).min(1.0)
                * ((1.15 - t) / 0.08).clamp(0.0, 1.0)
                * (0.6 + 0.4 * (TAU * 23.0 * t).sin())
        });
    let iron = Tape::ring(
        1.1,
        &[
            (212.0, 0.2, 1.0),
            (497.0, 0.26, 0.9),
            (861.0, 0.2, 0.6),
            (1_310.0, 0.12, 0.4),
            (2_240.0, 0.06, 0.25),
        ],
    )
    .with(
        &Tape::noise(0.2, 5_303).band(420.0, 0.6).struck(0.001, 0.02),
        0.9,
    );
    Tape::blank(seconds)
        .with(&iron, 0.35)
        .with_at(&drag, 0.1, 1.1)
        .with_at(&iron, 1.24, 1.0)
        .with_at(&iron, 1.4, 0.4)
}

pub(super) fn rung() -> Tape {
    // A shoe on a bar of iron that is let into concrete: it rings, but not for long.
    Tape::ring(
        0.34,
        &[
            (388.0, 0.05, 1.0),
            (1_046.0, 0.07, 0.6),
            (2_015.0, 0.04, 0.3),
        ],
    )
    .with(
        &Tape::noise(0.34, 5_311)
            .band(520.0, 0.7)
            .struck(0.003, 0.018),
        1.1,
    )
}

pub(super) fn grip() -> Tape {
    // A palm that slaps round a tube of steel and lets it hum.
    let palm = Tape::noise(0.3, 5_321)
        .band(1_150.0, 0.7)
        .struck(0.002, 0.012);
    let skin = Tape::noise(0.3, 5_322)
        .band(2_600.0, 0.8)
        .shaped(|t| 0.25 * (-((t - 0.06) / 0.03).powi(2)).exp());
    Tape::ring(0.3, &[(640.0, 0.035, 0.5), (1_720.0, 0.05, 0.3)])
        .with(&palm, 1.2)
        .with(&skin, 1.0)
}

pub(super) fn tent_up() -> Tape {
    // Cloth shaken out, poles that click together one after the other, and cloth drawn tight.
    let seconds = 2.3;
    let cloth = Tape::noise(seconds, 5_331).band(1_500.0, 0.5).shaped(|t| {
        let puff = |at: f32, wide: f32| (-((t - at) / wide).powi(2)).exp();
        (puff(0.2, 0.09) + 0.8 * puff(0.46, 0.08) + 0.7 * puff(1.95, 0.14))
            * (0.7 + 0.3 * (TAU * 31.0 * t).sin())
    });
    let pole = Tape::ring(
        0.16,
        &[
            (1_420.0, 0.022, 1.0),
            (2_870.0, 0.016, 0.7),
            (4_600.0, 0.008, 0.3),
        ],
    );
    let mut out = Tape::blank(seconds).with(&cloth, 1.0);
    for (index, at) in [0.72, 0.9, 1.06, 1.27, 1.42].into_iter().enumerate() {
        out = out.with_at(&pole, at, 0.35 + 0.06 * index as f32);
    }
    let snap = Tape::noise(0.15, 5_332)
        .band(700.0, 0.6)
        .struck(0.002, 0.025);
    out.with_at(&snap, 2.02, 1.2)
}

pub(super) fn zip() -> Tape {
    // A hundred small teeth that close faster and faster, and the slider that stops.
    let seconds = 0.95;
    let teeth = Tape::noise(0.85, 5_341)
        .sweeping(|t| 2_100.0 + 2_300.0 * (t / 0.85), 2.6)
        .shaped(|t| {
            // So many teeth have gone by.
            let gone = 60.0 * t + 55.0 * t * t;
            (t / 0.05).min(1.0) * (1.0 - gone.fract()).powi(2)
        });
    let stop = Tape::ring(0.06, &[(2_900.0, 0.008, 1.0), (4_300.0, 0.005, 0.5)]);
    Tape::blank(seconds)
        .with(&teeth, 1.0)
        .with_at(&stop, 0.85, 0.3)
}

pub(super) fn rain_on_tent() -> Tape {
    // Each drop drums on tight cloth just over the head.
    let seconds = 5.0;
    let hiss = Tape::noise(seconds + 0.4, 5_351)
        .band(1_900.0, 0.5)
        .seamless(0.4)
        .shaped(|t| 0.16 + 0.05 * wander(t, 5.0, 4.0, 5_352));
    let mut out = hiss;
    for (index, (at, size)) in scattered(seconds, 62.0, 5_353).into_iter().enumerate() {
        let drop = Tape::noise(0.06, 5_360 + (index % 9) as u64)
            .band(480.0 + 700.0 * (1.0 - size), 1.3)
            .struck(0.001, 0.011);
        out = out.round(&drop, at, 0.35 + 0.9 * size * size);
    }
    out
}

pub(super) fn culvert() -> Tape {
    // Storm water that fills half a concrete pipe, and the pipe that roars with it.
    let seconds = 6.0;
    let roar = Tape::noise(seconds + 0.6, 5_371)
        .band(240.0, 0.7)
        .with(&Tape::noise(seconds + 0.6, 5_372).band(118.0, 4.0), 1.2)
        .seamless(0.6);
    let splash = Tape::noise(seconds + 0.6, 5_373)
        .band(1_250.0, 0.5)
        .seamless(0.6)
        .shaped(|t| 0.6 + 0.5 * wander(t, 6.0, 6.0, 5_374));
    roar.with(&splash, 0.3)
}

pub(super) fn mortar() -> Tape {
    // A shell that is thrown out of its pipe: a hollow thump, and the air that follows it.
    let pipe = Tape::ring(
        0.5,
        &[(92.0, 0.07, 1.0), (188.0, 0.05, 0.9), (301.0, 0.035, 0.6)],
    );
    let gas = Tape::noise(0.5, 5_381)
        .band(560.0, 0.5)
        .struck(0.002, 0.035);
    let air = Tape::noise(0.5, 5_382)
        .band(1_100.0, 0.7)
        .struck(0.05, 0.09);
    pipe.with(&gas, 2.6).with(&air, 0.5)
}

pub(super) fn crackle() -> Tape {
    // Hundreds of sparks that each go off once, thick at first and then here and there.
    let seconds = 2.6;
    let mut out = Tape::blank(seconds);
    for (index, (at, size)) in scattered(1.0, 210.0, 5_391).into_iter().enumerate() {
        let snap = Tape::noise(0.03, 5_400 + (index % 23) as u64)
            .band(1_900.0 + 2_600.0 * size, 0.8)
            .struck(0.0004, 0.004 + 0.003 * size);
        // More of them early than late.
        out = out.with_at(&snap, 0.02 + 2.45 * at.powf(1.5), 0.4 + 0.6 * size);
    }
    out
}

pub(super) fn shell_whistle() -> Tape {
    // A whistle in the tail of a shell, which sinks as it slows down.
    let seconds = 1.9;
    let whistle = Tape::tone(
        seconds,
        |t| 2_950.0 - 900.0 * (t / seconds).powf(1.3) + 45.0 * (TAU * 9.0 * t).sin(),
        &[1.0, 0.18, 0.06],
    );
    let fizz = Tape::noise(seconds, 5_431).band(3_600.0, 0.6);
    whistle
        .with(&fizz, 0.35)
        .shaped(|t| (t / 0.12).min(1.0) * ((seconds - t) / 0.7).clamp(0.0, 1.0).powf(1.4))
}

pub(super) fn sizzle() -> Tape {
    // Fat on a hot plate: a steady hiss, with spits in it, and a spatula now and then.
    let seconds = 6.0;
    let hiss = Tape::noise(seconds + 0.4, 5_441)
        .band(4_200.0, 0.6)
        .seamless(0.4)
        .shaped(|t| 0.4 + 0.35 * wander(t, 6.0, 7.0, 5_442));
    let mut out = hiss;
    for (index, (at, size)) in scattered(seconds, 30.0, 5_443).into_iter().enumerate() {
        let spit = Tape::noise(0.03, 5_450 + (index % 11) as u64)
            .band(2_300.0 + 2_200.0 * size, 1.0)
            .struck(0.0006, 0.005);
        out = out.round(&spit, at, 0.5 + 1.1 * size * size);
    }
    let spatula = Tape::noise(0.16, 5_462)
        .sweeping(|t| 2_500.0 + 5_000.0 * t, 3.0)
        .shaped(|t| (PI * t / 0.16).sin().max(0.0))
        .with(&Tape::ring(0.16, &[(3_150.0, 0.03, 0.5)]), 0.5);
    for at in [1.7, 2.0, 4.6] {
        out = out.round(&spatula, at, 0.8);
    }
    out
}

pub(super) fn jets() -> Tape {
    // Jets of water that fall back on stone and into a basin.
    let seconds = 5.0;
    let falls = Tape::noise(seconds + 0.5, 5_471)
        .band(1_700.0, 0.4)
        .seamless(0.5)
        .shaped(|t| 0.55 + 0.3 * wander(t, 5.0, 8.0, 5_472));
    let basin = Tape::noise(seconds + 0.5, 5_473)
        .band(430.0, 0.8)
        .seamless(0.5);
    let mut out = falls.with(&basin, 0.55);
    for (index, (at, size)) in scattered(seconds, 26.0, 5_474).into_iter().enumerate() {
        let hz = 520.0 + 900.0 * size;
        let plop = Tape::tone(0.05, move |t| hz * (1.0 + 7.0 * t), &[1.0])
            .struck(0.002, 0.012 + 0.0004 * (index % 5) as f32);
        out = out.round(&plop, at, 0.22);
    }
    out
}

pub(super) fn halyards() -> Tape {
    // Lines and shackles that the wind knocks against hollow masts, each mast with its own note.
    let seconds = 8.0;
    let mut out = Tape::noise(seconds + 0.5, 5_481)
        .band(900.0, 0.5)
        .seamless(0.5)
        .shaped(|_| 0.02);
    for (mast, hz) in [1_180.0, 1_490.0, 1_930.0].into_iter().enumerate() {
        let knock = Tape::ring(
            0.5,
            &[
                (hz, 0.07, 1.0),
                (hz * 2.71, 0.045, 0.45),
                (hz * 0.37, 0.03, 0.5),
            ],
        );
        for (at, size) in scattered(seconds / 2.0, 1.1, 5_490 + mast as u64) {
            // A line that has begun to swing knocks twice or three times.
            let from = 2.0 * at;
            let apart = 0.23 + 0.06 * mast as f32;
            for (again, loud) in [1.0, 0.6, 0.3].into_iter().enumerate() {
                out = out.round(
                    &knock,
                    from + apart * again as f32,
                    loud * (0.3 + 0.6 * size),
                );
            }
        }
    }
    out
}

pub(super) fn dock() -> Tape {
    // Water that slaps under the floats, and the hinges and collars that they hang on.
    let seconds = 9.0;
    let mut out = Tape::noise(seconds + 0.6, 5_501)
        .band(380.0, 0.6)
        .seamless(0.6)
        .shaped(|t| 0.08 + 0.1 * wander(t, 9.0, 5.0, 5_502));
    for (index, (at, size)) in scattered(seconds, 1.5, 5_503).into_iter().enumerate() {
        let hz = 420.0 + 380.0 * size;
        let slap = Tape::noise(0.32, 5_510 + index as u64)
            .sweeping(move |t| hz * (1.0 + 1.6 * t), 1.6)
            .struck(0.02, 0.07);
        out = out.round(&slap, at, 0.9 + 0.8 * size);
    }
    for (at, hz) in [(1.3, 330.0), (4.4, 410.0), (7.2, 290.0)] {
        let groan = Tape::noise(0.9, 5_530 + hz as u64)
            .sweeping(move |t| hz * (1.0 + 0.5 * (PI * t / 0.9).sin()), 18.0)
            .shaped(|t| (PI * t / 0.9).sin().max(0.0) * (0.6 + 0.4 * (TAU * 19.0 * t).sin()));
        out = out.round(&groan, at, 2.4);
    }
    out
}

pub(super) fn ship_bell() -> Tape {
    // A small bell of brass whose clapper the wind moves.
    Tape::ring(
        2.6,
        &[
            (1_046.0, 0.7, 1.0),
            (1_052.0, 0.6, 0.5),
            (2_210.0, 0.45, 0.6),
            (3_130.0, 0.3, 0.45),
            (4_420.0, 0.16, 0.25),
            (523.0, 0.5, 0.25),
        ],
    )
}

pub(super) fn tearing_down() -> Tape {
    // Nails drawn out of old boards, boards that break, and what falls into the skip.
    let seconds = 11.0;
    let mut out = Tape::noise(seconds + 0.5, 5_541)
        .band(500.0, 0.5)
        .seamless(0.5)
        .shaped(|t| 0.03 + 0.03 * wander(t, 11.0, 4.0, 5_542));
    for (at, hz) in [(0.5, 900.0), (1.6, 1_150.0), (5.4, 820.0), (6.3, 1_040.0)] {
        let nail = Tape::noise(0.6, 5_550 + hz as u64)
            .sweeping(move |t| hz * (1.0 + 0.7 * t), 20.0)
            .shaped(|t| (PI * t / 0.6).sin().max(0.0) * (0.5 + 0.5 * (TAU * 27.0 * t).sin()));
        out = out.round(&nail, at, 2.6);
    }
    let board = Tape::ring(
        0.35,
        &[
            (235.0, 0.05, 1.0),
            (520.0, 0.035, 0.8),
            (1_120.0, 0.02, 0.5),
        ],
    )
    .with(
        &Tape::noise(0.35, 5_561)
            .band(1_300.0, 0.5)
            .struck(0.001, 0.02),
        0.9,
    );
    for (at, loud) in [
        (2.35, 0.9),
        (2.52, 0.5),
        (7.1, 1.0),
        (7.24, 0.6),
        (7.45, 0.35),
    ] {
        out = out.round(&board, at, loud);
    }
    // Rubble that slides down the side of a skip of sheet steel.
    let skip = Tape::ring(
        0.5,
        &[(168.0, 0.1, 1.0), (377.0, 0.08, 0.8), (742.0, 0.05, 0.5)],
    );
    for (index, (at, size)) in scattered(1.3, 17.0, 5_562).into_iter().enumerate() {
        let lump = Tape::noise(0.08, 5_570 + index as u64)
            .band(600.0 + 900.0 * size, 0.8)
            .struck(0.001, 0.014);
        for from in [3.5, 8.7] {
            out = out.round(&lump, from + at, 0.5 + 0.5 * size);
            out = out.round(&skip, from + at, 0.07 * size);
        }
    }
    out
}

pub(super) fn framing() -> Tape {
    // A circular saw that goes through a beam, and a nail gun with its compressor.
    let seconds = 12.0;
    let pump = Tape::tone(1.0, |_| 58.0, &[0.6, 1.0, 0.7, 0.5, 0.35, 0.25, 0.15]);
    let mut out = Tape::blank(seconds);
    for second in 0..12 {
        out = out.round(&pump, second as f32, 0.035);
    }
    for (at, load) in [(0.6, 0.0), (6.9, 0.05)] {
        let blade = Tape::tone(
            2.5,
            move |t| {
                let up = (t / 0.35).min(1.0);
                let down = ((2.5 - t) / 0.6).clamp(0.0, 1.0);
                // It slows while it is in the wood.
                let bites = if (0.7..1.7).contains(&t) {
                    0.84 - load
                } else {
                    1.0
                };
                880.0 * up.sqrt() * down.sqrt().max(0.3) * bites
            },
            &[1.0, 0.7, 0.55, 0.4, 0.3, 0.2, 0.12],
        );
        let dust = Tape::noise(2.5, 5_581)
            .band(3_000.0, 0.6)
            .shaped(|t| if (0.7..1.7).contains(&t) { 1.0 } else { 0.25 });
        let cut = blade
            .with(&dust, 1.1)
            .shaped(|t| (t / 0.15).min(1.0) * ((2.5 - t) / 0.5).clamp(0.0, 1.0));
        out = out.round(&cut, at, 0.2);
    }
    let shot = Tape::ring(0.22, &[(210.0, 0.03, 1.0), (640.0, 0.02, 0.8)]).with(
        &Tape::noise(0.22, 5_582)
            .band(1_700.0, 0.4)
            .struck(0.0006, 0.012),
        1.4,
    );
    for at in [3.9, 4.35, 4.75, 5.5, 5.85, 10.2, 10.6, 10.95, 11.3] {
        out = out.round(&shot, at, 0.85);
    }
    out
}

pub(super) fn cement_mixer() -> Tape {
    // A drum that goes round every two seconds and lifts stones which fall back, over the motor
    // that turns it.
    let seconds = 8.0;
    let motor = Tape::of(seconds, |t| {
        (1..=9)
            .map(|over| (TAU * 50.0 * over as f32 * t).sin() / over as f32)
            .sum::<f32>()
    });
    let slush = Tape::noise(seconds + 0.4, 5_591)
        .band(780.0, 0.5)
        .seamless(0.4)
        .shaped(|t| 0.35 + 0.3 * (TAU * 0.5 * t).sin().max(0.0));
    let mut out = slush.with(&motor, 0.09);
    for (index, (at, size)) in scattered(seconds, 17.0, 5_592).into_iter().enumerate() {
        let stone = Tape::noise(0.06, 5_600 + (index % 13) as u64)
            .band(1_000.0 + 1_500.0 * size, 1.2)
            .struck(0.0008, 0.009);
        let lifts = 0.4 + 0.6 * (TAU * 0.5 * at).sin().max(0.0);
        out = out.round(&stone, at, lifts * (0.5 + 0.8 * size));
    }
    out
}
