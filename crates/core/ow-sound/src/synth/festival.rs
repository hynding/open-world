//! What the loudspeakers on the gates of a festival play while no band does: a tune for each of
//! the four, made up for it.

use super::fair::key;
use crate::tape::Tape;
use std::f32::consts::TAU;

/// One bar: its bass, the two notes that go with it, and its tune as keys and quarters of a bar.
/// Keys are counted from middle C, and nothing sounds at [`REST`].
type Bar = (i32, [i32; 2], &'static [(i32, u8)]);
const REST: i32 = i32::MIN;

/// How a tune is played.
struct Played {
    /// How long a quarter of a bar is, in seconds.
    quarter_s: f32,
    /// The instrument that has the tune, and the one that goes with it: a key held for so many
    /// seconds.
    leads: fn(i32, f32) -> Tape,
    goes_with: fn(i32, f32) -> Tape,
    /// Which quarters of a bar the two notes come on.
    on: &'static [u8],
    /// What keeps time, and on which quarters.
    beat: fn() -> Tape,
    beats: &'static [(u8, f32)],
}

fn played(bars: &[Bar], how: &Played) -> Tape {
    let bar_s = 4.0 * how.quarter_s;
    let mut out = Tape::blank(bars.len() as f32 * bar_s);
    let beat = (how.beat)();
    for (number, (bass, pair, tune)) in bars.iter().enumerate() {
        let start = number as f32 * bar_s;
        out = out.round(&(how.goes_with)(*bass, 2.0 * how.quarter_s), start, 0.55);
        for quarter in how.on {
            for note in pair {
                let at = start + f32::from(*quarter) * how.quarter_s;
                out = out.round(&(how.goes_with)(*note, how.quarter_s), at, 0.24);
            }
        }
        for (quarter, loud) in how.beats {
            out = out.round(&beat, start + f32::from(*quarter) * how.quarter_s, *loud);
        }
        let mut at = start;
        for (note, quarters) in *tune {
            let held_s = f32::from(*quarters) * how.quarter_s;
            if *note != REST {
                out = out.round(&(how.leads)(*note, held_s), at, 0.8);
            }
            at += held_s;
        }
    }
    out
}

/// A string that is plucked and left to ring.
fn plucked(from_middle_c: i32, held_s: f32) -> Tape {
    let hz = key(from_middle_c);
    let dies_s = (0.5 + held_s * 0.3).min(0.9) * (262.0 / hz).powf(0.3);
    Tape::ring(
        dies_s * 3.0,
        &[
            (hz, dies_s, 1.0),
            (hz * 2.002, dies_s * 0.7, 0.55),
            (hz * 3.006, dies_s * 0.45, 0.35),
            (hz * 4.012, dies_s * 0.3, 0.22),
            (hz * 5.02, dies_s * 0.18, 0.14),
        ],
    )
}

/// A wooden flute.
fn flute(from_middle_c: i32, held_s: f32) -> Tape {
    let hz = key(from_middle_c);
    let air = Tape::noise(held_s, 5_201).band(hz * 2.0, 2.0);
    Tape::tone(
        held_s,
        move |t| hz * (1.0 + 0.006 * (t / 0.3).min(1.0) * (TAU * 5.0 * t).sin()),
        &[1.0, 0.22, 0.12, 0.03],
    )
    .with(&air, 0.1)
    .shaped(move |t| (t / 0.05).min(1.0) * ((held_s - t) / 0.06).clamp(0.0, 1.0))
}

/// A pan of a steel band.
fn steel_pan(from_middle_c: i32, _: f32) -> Tape {
    let hz = key(from_middle_c);
    Tape::ring(
        0.9,
        &[
            (hz, 0.2, 1.0),
            (hz * 2.0, 0.26, 0.75),
            (hz * 3.01, 0.12, 0.3),
            (hz * 4.02, 0.08, 0.2),
        ],
    )
    .shaped(|t| (t / 0.006).min(1.0))
}

/// A fiddle with a short bow.
fn fiddle(from_middle_c: i32, held_s: f32) -> Tape {
    let hz = key(from_middle_c);
    Tape::tone(
        held_s,
        move |t| hz * (1.0 + 0.004 * (TAU * 6.0 * t).sin()),
        &[1.0, 0.75, 0.55, 0.45, 0.3, 0.22, 0.16, 0.1],
    )
    .shaped(move |t| {
        (t / 0.025).min(1.0) * ((held_s - t) / 0.03).clamp(0.0, 1.0) * (1.0 - 0.3 * t / held_s)
    })
}

/// A small drum under the palm of a hand.
fn hand_drum() -> Tape {
    Tape::ring(0.25, &[(165.0, 0.06, 1.0), (262.0, 0.04, 0.5)]).with(
        &Tape::noise(0.25, 5_211)
            .band(900.0, 0.7)
            .struck(0.001, 0.01),
        0.4,
    )
}

/// A block of wood.
fn wood_block() -> Tape {
    Tape::ring(0.12, &[(890.0, 0.016, 1.0), (1_430.0, 0.01, 0.5)])
}

/// Seeds in a gourd.
fn shaker() -> Tape {
    Tape::noise(0.09, 5_212)
        .band(4_800.0, 0.8)
        .struck(0.012, 0.018)
}

pub(super) fn lanterns() -> Tape {
    // Five notes to the octave, unhurried, for the lamps to come on by.
    const BARS: [Bar; 8] = [
        (-12, [7, 12], &[(24, 2), (21, 1), (19, 1)]),
        (-15, [4, 9], &[(21, 1), (24, 1), (19, 2)]),
        (-17, [2, 7], &[(16, 1), (19, 1), (21, 1), (19, 1)]),
        (-10, [2, 9], &[(14, 3), (REST, 1)]),
        (-12, [7, 12], &[(16, 1), (19, 1), (24, 2)]),
        (-15, [4, 9], &[(26, 1), (24, 1), (21, 2)]),
        (-17, [2, 7], &[(19, 1), (21, 1), (16, 1), (14, 1)]),
        (-12, [4, 7], &[(12, 3), (REST, 1)]),
    ];
    played(
        &BARS,
        &Played {
            quarter_s: 0.44,
            leads: plucked,
            goes_with: plucked,
            on: &[2],
            beat: wood_block,
            beats: &[(0, 0.2), (3, 0.12)],
        },
    )
}

pub(super) fn blossom() -> Tape {
    // A flute over plucked strings.
    const BARS: [Bar; 8] = [
        (-7, [9, 12], &[(17, 2), (21, 1), (24, 1)]),
        (-12, [7, 12], &[(22, 1), (21, 1), (19, 2)]),
        (-10, [9, 14], &[(21, 2), (17, 1), (14, 1)]),
        (-14, [5, 10], &[(17, 3), (19, 1)]),
        (-7, [9, 12], &[(21, 2), (24, 1), (29, 1)]),
        (-14, [5, 10], &[(26, 2), (22, 2)]),
        (-12, [4, 10], &[(24, 1), (22, 1), (21, 1), (19, 1)]),
        (-7, [9, 12], &[(17, 3), (REST, 1)]),
    ];
    played(
        &BARS,
        &Played {
            quarter_s: 0.4,
            leads: flute,
            goes_with: plucked,
            on: &[1, 2, 3],
            beat: shaker,
            beats: &[(1, 0.12), (3, 0.16)],
        },
    )
}

pub(super) fn seaside() -> Tape {
    // Steel pans that come in off the beat.
    const BARS: [Bar; 8] = [
        (-12, [4, 7], &[(12, 1), (REST, 1), (16, 1), (19, 1)]),
        (-12, [4, 7], &[(21, 1), (19, 2), (16, 1)]),
        (-7, [5, 9], &[(17, 1), (REST, 1), (21, 1), (24, 1)]),
        (-7, [5, 9], &[(21, 1), (17, 3)]),
        (-5, [2, 7], &[(19, 1), (REST, 1), (23, 1), (26, 1)]),
        (-5, [5, 11], &[(24, 1), (23, 2), (19, 1)]),
        (-12, [4, 7], &[(24, 1), (19, 1), (16, 1), (19, 1)]),
        (-5, [5, 11], &[(17, 1), (16, 1), (14, 2)]),
    ];
    played(
        &BARS,
        &Played {
            quarter_s: 0.27,
            leads: steel_pan,
            goes_with: steel_pan,
            on: &[1, 3],
            beat: shaker,
            beats: &[(0, 0.2), (1, 0.34), (2, 0.2), (3, 0.34)],
        },
    )
}

pub(super) fn harvest() -> Tape {
    // A reel for a fiddle, with a string plucked on every beat.
    const BARS: [Bar; 8] = [
        (-10, [6, 9], &[(18, 1), (21, 1), (26, 1), (21, 1)]),
        (-10, [6, 9], &[(23, 1), (21, 1), (18, 1), (14, 1)]),
        (-5, [7, 11], &[(19, 1), (23, 1), (26, 1), (23, 1)]),
        (-3, [4, 9], &[(21, 1), (19, 1), (16, 2)]),
        (-10, [6, 9], &[(18, 1), (21, 1), (26, 1), (28, 1)]),
        (-10, [6, 9], &[(30, 1), (26, 1), (21, 1), (18, 1)]),
        (-3, [4, 7], &[(19, 1), (16, 1), (13, 1), (16, 1)]),
        (-10, [6, 9], &[(14, 3), (REST, 1)]),
    ];
    played(
        &BARS,
        &Played {
            quarter_s: 0.23,
            leads: fiddle,
            goes_with: plucked,
            on: &[1, 3],
            beat: hand_drum,
            beats: &[(0, 0.4), (2, 0.28)],
        },
    )
}
