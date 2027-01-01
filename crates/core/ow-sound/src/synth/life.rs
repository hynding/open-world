//! What lives: animals and people.

use crate::tape::{AH, EE, EH, Mouth, OH, OO, Tape, scattered};
use ow_math::SeededRng;
use std::f32::consts::{PI, TAU};

/// Rising and falling over some seconds.
fn hump(t: f32, seconds: f32) -> f32 {
    (PI * (t / seconds).clamp(0.0, 1.0)).sin()
}

pub(super) fn crickets() -> Tape {
    // Each chirps two or three times a second, three rubs to a chirp.
    let seconds = 6.0;
    let mut out = Tape::blank(seconds);
    for (one, (hz, chirps, loud)) in [
        (4_350.0, 13, 1.0),
        (4_620.0, 14, 0.7),
        (4_480.0, 12, 0.45),
        (4_900.0, 15, 0.3),
    ]
    .into_iter()
    .enumerate()
    {
        let rub = Tape::tone(0.022, move |_| hz, &[1.0, 0.12]).shaped(|t| hump(t, 0.022));
        for chirp in 0..chirps {
            let at = (chirp as f32 + one as f32 * 0.23) * seconds / chirps as f32;
            for rubs in 0..3 {
                out = out.round(&rub, at + rubs as f32 * 0.038, loud);
            }
        }
    }
    out.with(
        &Tape::noise(seconds + 0.3, 501)
            .band(5_200.0, 3.0)
            .seamless(0.3),
        0.03,
    )
}

/// How many times a second the throat of a tree frog beats.
const FROG_HZ: f32 = 88.0;

pub(super) fn frogs() -> Tape {
    // Pacific tree frogs: two syllables, the second longer and rising, and each frog in
    // the gaps of the others.
    let seconds = 6.0;
    let mut out = Tape::blank(seconds);
    for (one, (hz, calls, loud)) in [
        (2_250.0, 7, 1.0),
        (2_420.0, 6, 0.75),
        (2_080.0, 7, 0.5),
        (2_560.0, 5, 0.35),
        (2_330.0, 8, 0.2),
    ]
    .into_iter()
    .enumerate()
    {
        let syllable = |long: f32, rises: f32| {
            Tape::tone(long, move |t| hz * (1.0 + rises * t / long), &[1.0, 0.1])
                .shaped(move |t| hump(t, long) * (PI * FROG_HZ * t).sin().powi(2))
        };
        let (first, second) = (syllable(0.09, 0.02), syllable(0.17, 0.12));
        for call in 0..calls {
            let at = (call as f32 + one as f32 * 0.31) * seconds / calls as f32;
            out = out.round(&first, at, loud * 0.8);
            out = out.round(&second, at + 0.13, loud);
        }
    }
    out
}

/// How many times a second the tail of a rattlesnake goes.
const RATTLES_HZ: f32 = 56.0;

pub(super) fn rattle() -> Tape {
    // Hollow rings that knock together too fast to tell apart.
    let seconds = 2.0;
    Tape::noise(seconds + 0.25, 581)
        .band(7_200.0, 1.1)
        .shaped(|t| 0.25 + 0.75 * (t * RATTLES_HZ * std::f32::consts::PI).sin().powi(2))
        .shaped(|t| 1.0 + 0.12 * (t * std::f32::consts::TAU * 1.5).sin())
        .seamless(0.25)
}

/// A call that goes from one pitch to another by way of a third.
fn call(seconds: f32, hz: [f32; 3], overtones: &[f32], rough: f32, seed: u64) -> Tape {
    let pitch = move |t: f32| {
        let share = t / seconds;
        let (a, b) = if share < 0.35 {
            (hz[0], hz[1])
        } else {
            (hz[1], hz[2])
        };
        let within = if share < 0.35 {
            share / 0.35
        } else {
            (share - 0.35) / 0.65
        };
        a + (b - a) * within
    };
    Tape::tone(seconds, pitch, overtones)
        .with(
            &Tape::noise(seconds, seed).sweeping(move |t| pitch(t) * 2.0, 3.0),
            rough,
        )
        .shaped(|t| hump(t, seconds).sqrt())
}

pub(super) fn gull() -> Tape {
    // A long cry and then quicker ones, each falling.
    let mut out = Tape::blank(2.4);
    let mut at = 0.0;
    for (index, seconds) in [0.55, 0.3, 0.26, 0.24, 0.24].into_iter().enumerate() {
        let high = 1.0 - 0.05 * index as f32;
        let cry = call(
            seconds,
            [1_050.0 * high, 1_550.0 * high, 1_000.0 * high],
            &[0.8, 1.0, 0.6, 0.3, 0.15],
            0.35,
            510 + index as u64,
        );
        out = out.with_at(&cry, at, 1.0 - 0.1 * index as f32);
        at += seconds + 0.09;
    }
    out
}

pub(super) fn crow() -> Tape {
    let caw = |seed: u64| {
        Tape::tone(
            0.32,
            |t| 470.0 - 120.0 * t,
            &[0.4, 0.8, 1.0, 0.9, 0.6, 0.4, 0.2],
        )
        .with(&Tape::noise(0.32, seed).band(1_500.0, 1.0), 1.6)
        .shaped(|t| hump(t, 0.32).sqrt() * (0.6 + 0.4 * (TAU * 68.0 * t).sin()))
    };
    Tape::blank(1.5)
        .with(&caw(521), 1.0)
        .with_at(&caw(522), 0.52, 0.9)
        .with_at(&caw(523), 1.05, 0.8)
}

pub(super) fn hawk() -> Tape {
    // One hoarse scream that falls away.
    Tape::tone(1.9, |t| 2_900.0 - 480.0 * t, &[1.0, 0.45, 0.15])
        .with(
            &Tape::noise(1.9, 531).sweeping(|t| 3_100.0 - 450.0 * t, 1.6),
            1.6,
        )
        .shaped(|t| (t / 0.08).min(1.0) * (1.0 - t / 1.9).powf(0.7))
}

pub(super) fn wing_claps() -> Tape {
    // A dozen birds clap their wings together as they go up, each at its own pace and fainter
    // as it gets away, with the rush of the air under them.
    let seconds = 1.8;
    let clap = |seed: u64| {
        Tape::noise(0.05, seed)
            .band(900.0, 0.8)
            .with(&Tape::noise(0.05, seed + 400).band(2_400.0, 0.9), 0.5)
            .struck(0.003, 0.012)
    };
    let mut out = Tape::noise(seconds, 171)
        .band(600.0, 0.6)
        .shaped(|t| 0.12 * (t * 9.0).min(1.0) * (-t * 2.2).exp());
    for bird in 0..12_u64 {
        let turn = bird as f32;
        let (from_s, every_s) = (0.03 * (turn * 1.7).rem_euclid(5.0), 0.088 + 0.0021 * turn);
        for beat in 0..14_u64 {
            let at = from_s + beat as f32 * every_s;
            if at < seconds - 0.06 {
                let loud = 0.5 * (-at * 1.9).exp();
                out = out.with_at(&clap(180 + bird * 20 + beat), at, loud);
            }
        }
    }
    out
}

pub(super) fn songbird() -> Tape {
    // Three clear notes, a trill, and a flourish.
    let note = |seconds: f32, from: f32, to: f32| {
        Tape::tone(
            seconds,
            move |t| from + (to - from) * t / seconds,
            &[1.0, 0.06],
        )
        .shaped(move |t| hump(t, seconds))
    };
    let mut out = Tape::blank(2.4);
    for (at, seconds, from, to) in [
        (0.0, 0.14, 3_600.0, 3_500.0),
        (0.22, 0.14, 3_600.0, 3_500.0),
        (0.44, 0.16, 4_700.0, 4_300.0),
        (1.42, 0.12, 3_300.0, 5_200.0),
        (1.58, 0.2, 5_200.0, 3_800.0),
        (1.86, 0.1, 4_100.0, 4_900.0),
    ] {
        out = out.with_at(&note(seconds, from, to), at, 1.0);
    }
    let trill = note(0.04, 5_300.0, 4_300.0);
    for at in 0..12 {
        out = out.with_at(&trill, 0.7 + at as f32 * 0.055, 0.8);
    }
    out
}

pub(super) fn bark() -> Tape {
    let one = |seed: u64| {
        Tape::voice(
            0.19,
            |t| 330.0 + 260.0 * hump(t, 0.13) - 500.0 * t,
            (EH, AH),
            1.2,
            seed,
        )
        .struck(0.012, 0.055)
        .driven(3.0)
    };
    Tape::blank(0.8)
        .with(&one(541), 1.0)
        .with_at(&one(542), 0.34, 0.9)
}

pub(super) fn howl() -> Tape {
    // It climbs, holds, and slides off; then a few yips.
    let long = Tape::tone(
        3.0,
        |t| {
            let climb = 480.0 + 560.0 * (t / 0.7).min(1.0);
            let slide = 330.0 * ((t - 1.9) / 1.1).clamp(0.0, 1.0);
            climb - slide + 9.0 * (TAU * 5.2 * t).sin()
        },
        &[1.0, 0.35, 0.12, 0.05],
    )
    .shaped(|t| (t / 0.25).min(1.0) * ((3.0 - t) / 0.6).min(1.0));
    let yip = call(0.16, [620.0, 1_250.0, 760.0], &[1.0, 0.5, 0.2], 0.1, 551);
    let mut out = Tape::blank(4.4).with(&long, 1.0);
    for (at, loud) in [(3.15, 0.8), (3.45, 0.7), (3.68, 0.8), (4.0, 0.5)] {
        out = out.with_at(&yip, at, loud);
    }
    out
}

pub(super) fn hoot() -> Tape {
    // When each begins and how long it is, in seconds.
    let mut out = Tape::blank(3.4);
    for (at, long, loud) in [
        (0.0, 0.42, 0.8),
        (0.62, 0.16, 0.7),
        (0.85, 0.2, 0.8),
        (1.6, 0.5, 1.0),
        (2.45, 0.5, 0.95),
    ] {
        let one = Tape::tone(long, |t| 318.0 - 22.0 * t / long, &[1.0, 0.09, 0.03])
            .shaped(|t| (t / 0.06).min(1.0) * ((long - t) / 0.1).clamp(0.0, 1.0));
        out = out.with_at(&one, at, loud);
    }
    out
}

pub(super) fn parakeets() -> Tape {
    // Many short harsh screeches from birds of a flock, over one another.
    let mut out = Tape::blank(2.0);
    for bird in 0..11_u64 {
        let turn = bird as f32;
        let high = 1.0 + 0.09 * (turn * 2.4).sin();
        let seconds = 0.11 + 0.035 * (turn * 1.3).cos();
        let screech = call(
            seconds,
            [2_300.0 * high, 3_100.0 * high, 2_200.0 * high],
            &[1.0, 0.6, 0.35],
            0.9,
            640 + bird,
        );
        let at = (turn * 0.618).fract() * 1.75;
        out = out.with_at(&screech, at, 0.55 + 0.4 * (turn * 0.77).fract());
    }
    out
}

pub(super) fn quail() -> Tape {
    // "Chi-ca-go", the middle of it the highest and the longest.
    let mut out = Tape::blank(1.1);
    for (index, (at, seconds, hz, loud)) in [
        (0.0, 0.12, [850.0, 1_050.0, 950.0], 0.7),
        (0.19, 0.3, [1_000.0, 1_650.0, 1_250.0], 1.0),
        (0.58, 0.22, [1_000.0, 1_100.0, 750.0], 0.75),
    ]
    .into_iter()
    .enumerate()
    {
        let note = call(seconds, hz, &[1.0, 0.5, 0.2], 0.25, 660 + index as u64);
        out = out.with_at(&note, at, loud);
    }
    out
}

pub(super) fn mew() -> Tape {
    let seconds = 0.75;
    call(
        seconds,
        [620.0, 860.0, 560.0],
        &[0.7, 1.0, 0.7, 0.35, 0.15],
        0.08,
        670,
    )
}

pub(super) fn snort() -> Tape {
    Tape::noise(0.5, 561)
        .band(1_700.0, 0.6)
        .struck(0.012, 0.09)
        .with(&Tape::noise(0.5, 562).low(400.0).struck(0.004, 0.03), 0.8)
}

pub(super) fn dolphin_whistle() -> Tape {
    Tape::tone(
        1.0,
        |t| 7_600.0 + 3_300.0 * (TAU * 1.5 * t).sin() + 1_400.0 * t,
        &[1.0],
    )
    .shaped(|t| hump(t, 1.0).sqrt())
}

pub(super) fn dolphin_blow() -> Tape {
    Tape::noise(0.9, 571)
        .band(2_400.0, 0.45)
        .struck(0.03, 0.13)
        .with_at(
            &Tape::noise(0.4, 572).band(1_300.0, 0.7).struck(0.12, 0.05),
            0.35,
            0.35,
        )
}

pub(super) fn sea_lion_bark() -> Tape {
    // Hoarse, lower than a dog, and never only once.
    let one = |seed: u64| {
        Tape::voice(
            0.26,
            |t| 210.0 + 90.0 * hump(t, 0.2) - 160.0 * t,
            (OH, AH),
            1.6,
            seed,
        )
        .struck(0.02, 0.09)
        .driven(4.0)
    };
    Tape::blank(2.0)
        .with(&one(573), 1.0)
        .with_at(&one(574), 0.42, 0.9)
        .with_at(&one(575), 0.85, 1.0)
        .with_at(&one(576), 1.3, 0.8)
}

pub(super) fn whale_blow() -> Tape {
    Tape::noise(2.4, 577)
        .band(900.0, 0.5)
        .struck(0.08, 0.5)
        .with(&Tape::noise(2.4, 578).low(350.0).struck(0.05, 0.3), 0.7)
}

/// One syllable of someone's talk.
fn syllable(hz: f32, mouths: (Mouth, Mouth), seed: u64) -> Tape {
    Tape::voice(0.2, move |t| hz * (1.06 - 0.5 * t), mouths, 0.25, seed).shaped(|t| hump(t, 0.2))
}

pub(super) fn murmur() -> Tape {
    // A dozen people, none of whom can be made out.
    let seconds = 9.0;
    let mouths = [AH, OH, EE, EH, OO];
    let mut rng = SeededRng::new(581);
    let mut out = Tape::blank(seconds);
    for one in 0..12_u64 {
        let low = one % 2 == 0;
        let hz = if low {
            rng.range(95.0, 135.0)
        } else {
            rng.range(180.0, 235.0)
        } as f32;
        // Each has a few syllables of their own, said over and over in a
        // different order.
        let said: Vec<Tape> = (0..4)
            .map(|at| {
                let from = mouths[(rng.next_u64() % 5) as usize];
                let to = mouths[(rng.next_u64() % 5) as usize];
                let lilt = rng.range(0.9, 1.15) as f32;
                syllable(hz * lilt, (from, to), 590 + one * 8 + at)
            })
            .collect();
        let near = rng.range(0.4, 1.0) as f32;
        let mut at = rng.range(0.0, 1.0) as f32;
        while at < seconds {
            for _ in 0..3 + rng.next_u64() % 7 {
                let which = (rng.next_u64() % 4) as usize;
                out = out.round(&said[which], at, near * rng.range(0.6, 1.1) as f32);
                at += rng.range(0.15, 0.24) as f32;
            }
            at += rng.range(0.3, 1.8) as f32;
        }
    }
    let feet = Tape::noise(seconds + 0.5, 691)
        .band(900.0, 0.5)
        .seamless(0.5);
    out.with(&feet, 0.05)
}

pub(super) fn oof() -> Tape {
    Tape::voice(0.42, |t| 165.0 - 130.0 * t, (AH, OO), 1.4, 701).struck(0.02, 0.1)
}

pub(super) fn yelp() -> Tape {
    Tape::voice(
        0.5,
        |t| 420.0 + 420.0 * hump(t, 0.4) - 160.0 * t,
        (AH, EH),
        0.3,
        711,
    )
    .shaped(|t| (t / 0.03).min(1.0) * (1.0 - t / 0.5).powf(0.6))
}

pub(super) fn screams() -> Tape {
    let mut out = Tape::blank(3.2);
    for (index, (at, hz, seconds)) in [
        (0.0, 720.0, 2.6),
        (0.12, 890.0, 2.3),
        (0.3, 640.0, 2.7),
        (0.45, 1_020.0, 1.9),
        (0.2, 330.0, 2.4),
    ]
    .into_iter()
    .enumerate()
    {
        let one = Tape::voice(
            seconds,
            move |t| {
                let slide = 1.0 + 0.22 * hump(t, seconds) - 0.1 * t / seconds;
                hz * slide * (1.0 + 0.018 * (TAU * 6.3 * t + index as f32).sin())
            },
            (AH, EH),
            0.5,
            720 + index as u64,
        )
        .shaped(move |t| (t / 0.1).min(1.0) * ((seconds - t) / 0.7).min(1.0));
        out = out.with_at(&one, at, 1.0);
    }
    out
}

pub(super) fn cheer() -> Tape {
    let mut out = Tape::blank(2.4);
    let mut rng = SeededRng::new(731);
    for one in 0..7 {
        let hz = rng.range(190.0, 460.0) as f32;
        let shout = Tape::voice(
            1.3,
            move |t| hz * (1.0 + 0.25 * hump(t, 1.3)),
            if one % 2 == 0 { (OO, AH) } else { (EH, AH) },
            0.5,
            740 + one,
        )
        .shaped(|t| hump(t, 1.3).sqrt());
        out = out.with_at(&shout, rng.range(0.0, 0.5) as f32, 0.7);
    }
    let clap = Tape::noise(0.04, 751)
        .band(1_400.0, 1.2)
        .struck(0.001, 0.008);
    for (at, size) in scattered(1.9, 26.0, 752) {
        out = out.with_at(&clap, 0.3 + at, 1.2 * (0.4 + size));
    }
    out
}

pub(super) fn ooh() -> Tape {
    // A crowd that looks up, each a little after the other: the breath goes up and sinks away.
    const LASTS_S: f32 = 1.5;
    let mut out = Tape::blank(2.1);
    let mut rng = SeededRng::new(5_421);
    for one in 0..9 {
        let hz = rng.range(135.0, 330.0) as f32;
        let sigh = Tape::voice(
            LASTS_S,
            move |t| hz * (1.0 + 0.22 * hump(t, 0.9) - 0.12 * t / LASTS_S),
            if one % 3 == 0 { (AH, AH) } else { (OO, OO) },
            0.35,
            5_422 + one,
        )
        .shaped(|t| (t / 0.16).min(1.0) * ((LASTS_S - t) / 1.1).clamp(0.0, 1.0));
        out = out.with_at(&sigh, rng.range(0.0, 0.45) as f32, 0.7);
    }
    out
}

/// How the pitch goes over a few words: to where, as a share of where it began, over how much
/// of their end.
type Lilt = (f32, f32);

/// A few words of one person, without any that could be made out. The pitch drifts down as
/// the breath goes, and does as `lilt` says at the end.
fn words(syllables: &[(f32, Mouth, Mouth)], lilt: Lilt, seed: u64) -> Tape {
    const EACH_S: f32 = 0.155;
    /// A voice between a low one and a high one, in hertz: whoever plays it moves it to
    /// where the speaker's is.
    const HZ: f32 = 155.0;
    let seconds = syllables.len() as f32 * EACH_S + 0.2;
    let mut out = Tape::blank(seconds);
    let many = syllables.len() as f32;
    for (at, (stress, from, to)) in syllables.iter().enumerate() {
        let along = at as f32 / (many - 1.0).max(1.0);
        let end = ((along - (1.0 - lilt.1)) / lilt.1).clamp(0.0, 1.0);
        let hz = HZ * (1.1 - 0.16 * along) * (1.0 + 0.13 * stress) * (1.0 + (lilt.0 - 1.0) * end);
        let voice = syllable(hz, (*from, *to), seed + at as u64);
        // Most syllables begin with the lips or the tongue.
        let start = Tape::noise(0.035, seed + 40 + at as u64)
            .band(if at % 3 == 0 { 3_600.0 } else { 1_900.0 }, 0.8)
            .struck(0.003, 0.009);
        let at_s = at as f32 * EACH_S + 0.02;
        out = out
            .with_at(&voice, at_s + 0.012, 0.6 + 0.4 * stress)
            .with_at(&start, at_s, 0.05 + 0.03 * stress);
    }
    out
}

pub(super) fn talk() -> Tape {
    words(
        &[
            (0.4, EH, AH),
            (1.0, AH, OH),
            (0.2, EH, EE),
            (0.7, OH, OO),
            (0.3, EH, EH),
            (1.0, EE, AH),
            (0.1, AH, EH),
            (0.6, OH, OH),
        ],
        (0.8, 0.3),
        1_601,
    )
}

pub(super) fn ask() -> Tape {
    words(
        &[
            (0.8, AH, OO),
            (0.2, EH, AH),
            (0.9, OO, EE),
            (0.4, EE, EH),
            (0.8, AH, EE),
        ],
        (1.45, 0.45),
        1_701,
    )
}

pub(super) fn help() -> Tape {
    // One long word, shouted so that it carries: up at its beginning and down at its end.
    let seconds = 1.15;
    let shout = Tape::voice(
        seconds,
        |t| 330.0 + 120.0 * hump(t, 0.7) - 70.0 * t,
        (EH, AH),
        0.35,
        1_711,
    )
    .high(520.0)
    .shaped(|t| (t / 0.05).min(1.0) * ((seconds - t) / 0.35).clamp(0.0, 1.0));
    // The lips shut on it.
    let lips = Tape::noise(0.03, 1_712)
        .band(1_300.0, 0.7)
        .struck(0.001, 0.007);
    shout.with_at(&lips, seconds - 0.06, 0.3)
}

pub(super) fn purr() -> Tape {
    // Twenty-five small beats a second, on the breath out and, more softly, on the breath in.
    let seconds = 3.2;
    let beat = Tape::ring(0.05, &[(118.0, 0.012, 1.0), (260.0, 0.008, 0.9)]).with(
        &Tape::noise(0.05, 1_721)
            .band(480.0, 0.7)
            .struck(0.002, 0.008),
        1.0,
    );
    let mut out = Tape::blank(seconds);
    for one in 0..76 {
        let at = one as f32 * 0.0405 + 0.03;
        let breath = (at / 1.6).fract();
        let loud = if at < 1.6 { 1.0 } else { 0.65 } * hump(breath, 0.4).max(0.0);
        out = out.with_at(&beat, at, loud);
    }
    out
}

pub(super) fn parrot() -> Tape {
    // Two harsh cries, the second longer and falling.
    let cry = |seconds: f32, seed: u64| {
        Tape::tone(
            seconds,
            move |t| (840.0 + 420.0 * hump(t, seconds)) * (1.0 + 0.05 * (TAU * 62.0 * t).sin()),
            &[0.7, 1.0, 0.8, 0.5, 0.3, 0.15],
        )
        .with(&Tape::noise(seconds, seed).band(2_400.0, 0.9), 0.5)
        .shaped(move |t| hump(t, seconds))
    };
    Tape::blank(0.95)
        .with_at(&cry(0.22, 1_731), 0.02, 0.8)
        .with_at(&cry(0.5, 1_732), 0.36, 1.0)
}

pub(super) fn crunch() -> Tape {
    // Four bites, each of many small breaks.
    let snap = Tape::noise(0.012, 1_741)
        .band(2_700.0, 0.7)
        .struck(0.0006, 0.0022);
    let mut out = Tape::blank(1.1);
    for bite in 0..4_u64 {
        for (at, size) in scattered(0.13, 130.0, 1_742 + bite) {
            out = out.with_at(&snap, 0.02 + bite as f32 * 0.25 + at, 0.3 + 0.7 * size);
        }
    }
    out
}

pub(super) fn shout() -> Tape {
    // Two short words from the chest, as somebody calls who means to be obeyed.
    let word = |hz: f32, long: f32, mouth, seed: u64| {
        Tape::voice(
            long,
            move |t| hz * (1.12 - 0.3 * t / long),
            mouth,
            0.25,
            seed,
        )
        .shaped(move |t| (t / 0.025).min(1.0) * ((long - t) / 0.08).clamp(0.0, 1.0))
    };
    Tape::blank(1.15)
        .with(&word(205.0, 0.34, (OH, EE), 731), 0.85)
        .with_at(&word(225.0, 0.52, (OH, AH), 732), 0.5, 1.0)
        .driven(1.6)
}

pub(super) fn ribbit() -> Tape {
    // The Pacific tree frog's two notes, each a run of quick pulses, the second rising.
    let croak = |from_hz: f32, to_hz: f32, long: f32| {
        Tape::tone(
            long,
            move |t| from_hz + (to_hz - from_hz) * t / long,
            &[1.0, 0.7, 0.35, 0.2],
        )
        .shaped(move |t| {
            let pulse = (0.5 + 0.5 * (TAU * 82.0 * t).sin()).powi(2);
            pulse * (t / 0.02).min(1.0) * ((long - t) / 0.04).clamp(0.0, 1.0)
        })
    };
    Tape::blank(0.5)
        .with(&croak(1_250.0, 1_350.0, 0.16), 0.75)
        .with_at(&croak(1_450.0, 2_250.0, 0.23), 0.21, 1.0)
}

pub(super) fn bat_chirps() -> Tape {
    // What people hear of bats: the lowest of their chatter, a few falling chirps. What they
    // hunt by is too high.
    let chirp = |high_hz: f32| {
        Tape::tone(0.035, move |t| high_hz - 90_000.0 * t, &[1.0, 0.2]).struck(0.003, 0.01)
    };
    let mut out = Tape::blank(0.6);
    for (at, high_hz, loud) in [
        (0.0, 11_200.0, 0.8),
        (0.09, 11_800.0, 1.0),
        (0.17, 11_000.0, 0.7),
        (0.36, 12_000.0, 0.9),
        (0.44, 11_300.0, 0.6),
    ] {
        out = out.with_at(&chirp(high_hz), at, loud);
    }
    out
}
