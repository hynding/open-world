//! What the score plays in each mood, one bar at a time.
//!
//! One short tune goes through all of it: slow on a piano while nothing happens, in scraps while
//! somebody is about a task, in long notes of the horns when they are hunted or in the air.
//! Everything has the same keynote, so that any mood can follow any other.

use super::voices::{Note, Voice};
use super::{Mood, SCORE_HZ, Turn};
use ow_math::SeededRng;

/// The keynote, the D above middle C, in hertz.
const KEYNOTE_HZ: f32 = 293.665;
/// Beats in a bar.
pub(super) const BEATS: u32 = 4;
/// Steps in an octave of a scale, and bars in a round of chords.
const OCTAVE: i32 = 7;
const ROUND: u32 = 4;

/// The steps of a scale, in keys of a piano above its first.
type Scale = [i32; OCTAVE as usize];
const MAJOR: Scale = [0, 2, 4, 5, 7, 9, 11];
/// Major with a low seventh, which has something of the open air in it.
const OPEN: Scale = [0, 2, 4, 5, 7, 9, 10];
const MINOR: Scale = [0, 2, 3, 5, 7, 8, 10];
/// Minor with a high sixth: neither sad nor glad.
const PLAIN: Scale = [0, 2, 3, 5, 7, 9, 10];
/// Minor with a second that leans on the keynote.
const DREAD: Scale = [0, 1, 3, 5, 7, 8, 10];

/// The chords that go round, each by the step of the scale it stands on.
type Chords = [i32; ROUND as usize];

/// The tune, twice four bars: the beat each note begins at, how many beats it is held, and its
/// step in the scale.
const TUNE: [(f32, f32, i32); 15] = [
    (0.0, 2.0, 0),
    (2.0, 2.0, 4),
    (4.0, 1.0, 5),
    (5.0, 3.0, 4),
    (8.0, 1.5, 3),
    (9.5, 0.5, 2),
    (10.0, 2.0, 1),
    (12.0, 4.0, -3),
    (16.0, 2.0, 0),
    (18.0, 2.0, 4),
    (20.0, 1.0, 5),
    (21.0, 3.0, 4),
    (24.0, 1.0, 6),
    (25.0, 3.0, 7),
    (28.0, 4.0, 4),
];
/// How long the tune is, in beats.
const TUNE_BEATS: f32 = 32.0;

/// What one piece is made of. It is chosen as the piece begins.
#[derive(Debug, Clone, Copy)]
pub(super) struct Piece {
    mood: Mood,
    /// How many bars it has, and how long nothing is played after it: the least and the most, in
    /// seconds.
    pub(super) bars: u32,
    pub(super) rests_s: (f64, f64),
    beats_a_minute: f32,
    scale: Scale,
    chords: Chords,
    /// Tells one piece of a mood from another.
    number: u64,
}

impl Piece {
    pub(super) fn new(mood: Mood, is_dark: bool, number: u64) -> Self {
        let mut rng = SeededRng::new(0x73_636f_7265).fork(number);
        let mut any = |of: &[Chords]| {
            let at = (rng.next_f64() * of.len() as f64) as usize;
            of.get(at).copied().unwrap_or_default()
        };
        const SAD: [Chords; 3] = [[0, 5, 3, 4], [0, 3, 5, 6], [0, 2, 3, 4]];
        let (bars, rests_s, beats_a_minute, scale, chords) = match mood {
            Mood::Still => (0, (0.0, 0.0), 60.0, MAJOR, [0; 4]),
            Mood::Calm if is_dark => (32, (170.0, 320.0), 62.0, MINOR, any(&SAD)),
            Mood::Calm => (
                32,
                (170.0, 320.0),
                68.0,
                MAJOR,
                any(&[[0, 3, 1, 4], [0, 5, 3, 4], [0, 3, 5, 4]]),
            ),
            Mood::Wary => (16, (14.0, 30.0), 84.0, DREAD, [0, 0, 1, 0]),
            Mood::Chase => (64, (0.0, 0.0), 138.0, MINOR, any(&SAD)),
            Mood::Soaring => (
                48,
                (40.0, 80.0),
                96.0,
                OPEN,
                any(&[[0, 6, 3, 0], [0, 4, 6, 3], [0, 3, 6, 4]]),
            ),
            Mood::Task => (
                24,
                (35.0, 70.0),
                104.0,
                PLAIN,
                any(&[[0, 0, 3, 0], [0, 6, 3, 4], [0, 2, 3, 0]]),
            ),
            Mood::Peril => (32, (0.0, 0.0), 60.0, DREAD, [0, 1, 0, 5]),
        };
        Self {
            mood,
            bars,
            rests_s,
            beats_a_minute,
            scale,
            chords,
            number,
        }
    }

    /// How long a beat is, in samples.
    pub(super) fn beat(&self) -> f64 {
        60.0 * f64::from(SCORE_HZ) / f64::from(self.beats_a_minute)
    }

    /// Writes one of its bars, which begins at sample `from`. `push` is how hard what happens
    /// presses, 0 to 1.
    pub(super) fn bar(&self, bar: u32, from: u64, push: f32, notes: &mut Vec<Note>) {
        let mut page = Page {
            notes,
            from,
            beat: self.beat(),
            scale: self.scale,
            rng: SeededRng::new(self.number).fork(u64::from(bar)),
        };
        let round = (bar % ROUND) as usize;
        let chord = self.chords.get(round).copied().unwrap_or(0);
        match self.mood {
            Mood::Still => {}
            Mood::Calm => calm(&mut page, bar, chord),
            Mood::Wary => wary(&mut page, bar, push),
            Mood::Chase => chase(&mut page, bar, chord, push),
            Mood::Soaring => soaring(&mut page, bar, chord, push),
            Mood::Task => task(&mut page, bar, chord, push),
            Mood::Peril => peril(&mut page, bar, chord, push),
        }
    }

    /// Brings it to an end at sample `from`: how long that takes, in seconds. A piece that only
    /// fades away is not brought to one.
    pub(super) fn end(&self, from: u64, notes: &mut Vec<Note>) -> f64 {
        let mut page = Page {
            notes,
            from,
            beat: self.beat(),
            scale: self.scale,
            rng: SeededRng::new(self.number),
        };
        let long = (2.4 * f64::from(SCORE_HZ) / page.beat) as f32;
        match self.mood {
            Mood::Chase | Mood::Peril | Mood::Soaring => {
                page.put(Voice::Deep, 0.0, 1.0, page.key(-14), 0.5, 0.0);
                for (step, side) in [(-14, 0.0), (-7, -0.5), (-3, 0.5), (0, 0.2)] {
                    page.put(Voice::Strings, 0.0, long, page.key(step), 0.17, side);
                }
                4.0
            }
            Mood::Task => {
                page.put(Voice::Felt, 0.0, long, page.key(-7), 0.3, -0.2);
                page.put(Voice::Felt, 0.0, long, page.key(0), 0.22, 0.2);
                2.5
            }
            Mood::Still | Mood::Calm | Mood::Wary => 0.0,
        }
    }
}

/// Where the notes of one bar are written.
struct Page<'a> {
    notes: &'a mut Vec<Note>,
    from: u64,
    /// How long a beat is, in samples.
    beat: f64,
    scale: Scale,
    rng: SeededRng,
}

impl Page<'_> {
    /// A step of the scale in keys above the keynote. Steps go on over the octave and below.
    fn key(&self, step: i32) -> i32 {
        let within = self.scale.get(step.rem_euclid(OCTAVE) as usize);
        step.div_euclid(OCTAVE) * 12 + within.copied().unwrap_or(0)
    }

    /// A note that begins and is held for so many beats, so many keys above the keynote.
    fn put(&mut self, voice: Voice, at: f32, long: f32, key: i32, loud: f32, side: f32) {
        let beat_s = self.beat / f64::from(SCORE_HZ);
        self.notes.push(Note {
            voice,
            from: self.from + (f64::from(at) * self.beat) as u64,
            held_s: (f64::from(long) * beat_s) as f32,
            hz: KEYNOTE_HZ * 2.0_f32.powf(key as f32 / 12.0),
            loud,
            side,
            cut: None,
        });
    }

    /// As people play: never twice as loud, nor quite on the beat.
    fn by_hand(&mut self, voice: Voice, at: f32, long: f32, key: i32, loud: f32, side: f32) {
        let late = self.rng.range(0.0, 0.03) as f32;
        let loud = loud * self.rng.range(0.82, 1.08) as f32;
        self.put(voice, at + late, long, key, loud, side);
    }

    /// The notes of the tune that begin in bar `bar` of it, played `slower` times as slowly and
    /// so many steps higher.
    fn tune(&mut self, bar: u32, slower: f32, higher: i32, (voice, loud, side): (Voice, f32, f32)) {
        let from = (bar * BEATS) as f32 % (TUNE_BEATS * slower);
        for (at, long, step) in TUNE {
            let at = at * slower - from;
            if (0.0..BEATS as f32).contains(&at) {
                let key = self.key(step + higher);
                self.put(voice, at, long * slower * 0.97, key, loud, side);
            }
        }
    }

    fn is_likely(&mut self, share: f64) -> bool {
        self.rng.next_f64() < share
    }
}

fn calm(page: &mut Page<'_>, bar: u32, chord: i32) {
    let part = bar / 8;
    let in_part = bar % 8;
    let is_last = bar >= 30;
    let chord = if is_last { 0 } else { chord };
    // Strings lie under it, and come in with the third bar.
    if bar >= 2 {
        let loud = [0.06, 0.07, 0.085, 0.06].get(part as usize);
        let loud = loud.copied().unwrap_or(0.06);
        for (step, side) in [(chord - 7, -0.6), (chord - 3, 0.6), (chord + 2, 0.2)] {
            page.put(Voice::Strings, 0.0, 3.9, page.key(step), loud, side);
        }
    }
    if part == 1 || part == 2 {
        page.put(Voice::Low, 0.0, 3.6, page.key(chord - 14), 0.11, 0.0);
    }
    // A hand that wanders over the chord.
    let steps = [
        chord - 7,
        chord - 3,
        chord,
        chord + 2,
        chord + 4,
        chord + 2,
        chord,
        chord - 3,
    ];
    let share = if is_last {
        0.0
    } else if part == 2 {
        0.85
    } else {
        0.62
    };
    for (eighth, step) in steps.into_iter().enumerate() {
        if eighth == 0 || page.is_likely(share) {
            let at = eighth as f32 * 0.5;
            let side = -0.35 + eighth as f32 * 0.09;
            page.by_hand(Voice::Felt, at, 2.5, page.key(step), 0.15, side);
        }
    }
    match part {
        1 => page.tune(in_part, 1.0, OCTAVE, (Voice::Felt, 0.30, 0.1)),
        2 => {
            page.tune(in_part, 1.0, OCTAVE, (Voice::Strings, 0.15, -0.2));
            page.tune(in_part, 1.0, OCTAVE * 2, (Voice::Bell, 0.05, 0.45));
        }
        // It is begun once more, and left open.
        3 if in_part < 3 => page.tune(in_part, 1.0, OCTAVE, (Voice::Felt, 0.24, 0.1)),
        _ => {}
    }
}

fn wary(page: &mut Page<'_>, bar: u32, push: f32) {
    if bar.is_multiple_of(4) {
        page.put(Voice::Low, 0.0, 15.0, page.key(-14), 0.12, 0.0);
    }
    // A pulse that limps.
    for (eighth, beats) in [1.0, 0.0, 0.45, 0.7, 0.0, 0.55, 0.8, 0.0]
        .into_iter()
        .enumerate()
    {
        let fills = if beats == 0.0 { push * 0.45 } else { beats };
        if bar >= 1 && fills > 0.15 {
            let at = eighth as f32 * 0.5;
            let step = if eighth == 6 && bar % 4 == 2 {
                -13
            } else {
                -14
            };
            let loud = (0.13 + 0.09 * push) * fills;
            page.by_hand(Voice::Strokes, at, 0.3, page.key(step), loud, -0.35);
            page.by_hand(Voice::Strokes, at, 0.3, page.key(step + OCTAVE), loud, 0.35);
        }
    }
    // Two notes too close to each other.
    if bar % 4 == 2 {
        for (step, side) in [(4, -0.6), (5, 0.6)] {
            let loud = 0.07 + 0.06 * push;
            page.put(Voice::Strings, 0.0, 7.0, page.key(step), loud, side);
        }
    }
    if bar % 4 == 1 && page.is_likely(0.7) {
        let step = [14, 15, 18][(page.rng.next_f64() * 3.0) as usize % 3];
        let at = page.rng.range(0.0, 3.0) as f32;
        page.put(Voice::Bell, at, 1.0, page.key(step), 0.05, 0.5);
    }
    // Scraps of the tune, deep down.
    if bar % 8 == 4 || bar % 8 == 5 {
        let part = bar % 8 - 4;
        page.tune(part, 1.0, -OCTAVE, (Voice::Strokes, 0.16, 0.3));
    }
    if push > 0.3 {
        for (at, loud) in [(0.0, 0.22), (0.5, 0.14)] {
            page.by_hand(Voice::Deep, at, 0.5, -28, loud * (0.5 + push), 0.0);
        }
    }
}

fn chase(page: &mut Page<'_>, bar: u32, chord: i32, push: f32) {
    // Bass and strings drive. Of the sixteenths those are struck hard that lie three, three and
    // two apart.
    const HARD: [bool; 16] = [
        true, false, false, true, false, false, true, false, true, false, false, true, false,
        false, true, false,
    ];
    const WAY: [i32; 16] = [0, 0, 0, 2, 0, 0, 4, 0, 5, 0, 0, 4, 0, 0, 2, 1];
    for (at, (hard, way)) in HARD.into_iter().zip(WAY).enumerate() {
        let beat = at as f32 * 0.25;
        let loud = if hard { 0.30 } else { 0.15 };
        let key = page.key(chord + way - OCTAVE);
        page.by_hand(Voice::Strokes, beat, 0.2, key, loud, -0.45);
        if hard {
            let key = page.key(chord - 2 * OCTAVE);
            page.by_hand(Voice::Strokes, beat, 0.3, key, 0.16, 0.3);
            if push > 0.55 {
                let key = page.key(chord + way);
                page.by_hand(Voice::Strokes, beat, 0.2, key, 0.22, 0.5);
            }
        }
        if push > 0.4 {
            let loud = if at % 4 == 2 { 0.09 } else { 0.05 };
            page.by_hand(Voice::Seeds, beat, 0.05, 0, loud, 0.6);
        }
    }
    for (at, loud) in [(0.0, 0.40), (1.5, 0.25), (3.0, 0.29)] {
        page.by_hand(Voice::Deep, at, 0.5, -26, loud * (0.6 + 0.4 * push), -0.1);
    }
    if push > 0.3 {
        for (at, loud) in [(1.0, 0.3), (2.5, 0.2), (3.5, 0.24)] {
            page.by_hand(Voice::Skin, at, 0.3, -13, loud, 0.3);
        }
    }
    if bar % 4 == 3 {
        // Into the next four bars.
        for at in 8..16_u8 {
            let at = f32::from(at) * 0.25;
            let loud = 0.10 + 0.08 * (at - 2.0);
            page.by_hand(Voice::Skin, at, 0.2, -15, loud, 0.3 - at * 0.15);
        }
        if push > 0.5 {
            page.put(Voice::Roll, 0.0, 4.0, 0, 0.22, 0.0);
        }
    }
    // The tune in long notes, where there is most to run from.
    if push > 0.55 && bar % 32 >= 8 {
        let part = bar % 16;
        page.tune(part, 2.0, -OCTAVE, (Voice::Brass, 0.25, 0.15));
        if push > 0.8 {
            page.tune(part, 2.0, 0, (Voice::Brass, 0.17, -0.25));
        }
    } else {
        for (step, side) in [(chord, -0.5), (chord + 2, 0.5)] {
            page.put(Voice::Strings, 0.0, 3.9, page.key(step), 0.11, side);
        }
    }
}

fn soaring(page: &mut Page<'_>, bar: u32, chord: i32, push: f32) {
    let has_tune = (bar / 8) % 2 == 1;
    for (step, side) in [(chord - 7, -0.6), (chord + 2, 0.6), (chord + 4, 0.0)] {
        page.put(Voice::Strings, 0.0, 4.0, page.key(step), 0.10, side);
    }
    page.put(Voice::Low, 0.0, 3.8, page.key(chord - 14), 0.17, 0.0);
    // A harp goes up and comes down again, three to a beat.
    let steps = [0, 2, 4, 7, 9, 11, 14, 11, 9, 7, 4, 2];
    for (third, step) in steps.into_iter().enumerate() {
        let at = third as f32 / 3.0;
        let side = -0.5 + step as f32 * 0.07;
        page.by_hand(
            Voice::Harp,
            at,
            1.2,
            page.key(chord + step - OCTAVE),
            0.10 + 0.05 * push,
            side,
        );
    }
    if bar >= 4 {
        page.by_hand(Voice::Deep, 0.0, 1.0, -26, 0.28 + 0.16 * push, 0.0);
        if push > 0.5 {
            page.by_hand(Voice::Deep, 2.5, 1.0, -26, 0.22, -0.1);
            page.by_hand(Voice::Skin, 3.0, 0.5, -13, 0.20, 0.2);
        }
    }
    if has_tune {
        let part = bar % 8;
        page.tune(part, 1.0, 0, (Voice::Brass, 0.15 + 0.05 * push, 0.1));
        page.tune(part, 1.0, OCTAVE, (Voice::Strings, 0.15, -0.2));
    }
    if bar % 8 == 7 {
        page.put(Voice::Roll, 0.0, 4.0, 0, 0.20, 0.0);
    }
}

fn task(page: &mut Page<'_>, bar: u32, chord: i32, push: f32) {
    // Plucked, with room between.
    for (at, step) in [(0.0, 0), (0.75, 4), (1.5, 7), (2.5, 4), (3.25, 2)] {
        if at == 0.0 || page.is_likely(0.8) {
            let key = page.key(chord + step - OCTAVE);
            page.by_hand(Voice::Harp, at, 0.5, key, 0.16, -0.3);
        }
    }
    page.by_hand(Voice::Low, 0.0, 1.4, page.key(chord - 14), 0.16, 0.0);
    page.by_hand(Voice::Low, 2.5, 1.0, page.key(chord - 14), 0.13, 0.0);
    if bar >= 2 {
        for (at, loud) in [(0.0, 0.18), (1.5, 0.12), (2.75, 0.13)] {
            page.by_hand(Voice::Skin, at, 0.3, -15, loud, 0.25);
        }
        for eighth in 0..8_u8 {
            let loud = if eighth % 2 == 1 { 0.055 } else { 0.03 };
            let at = f32::from(eighth) * 0.5;
            page.by_hand(Voice::Seeds, at, 0.05, 0, loud, 0.55);
        }
    }
    if push > 0.45 {
        for eighth in 0..8_u8 {
            let key = page.key(chord - OCTAVE);
            let at = f32::from(eighth) * 0.5;
            page.by_hand(Voice::Strokes, at, 0.2, key, 0.09, 0.4);
        }
    }
    if bar % 8 >= 4 {
        let voice = if (bar / 8).is_multiple_of(2) {
            (Voice::Felt, 0.20, 0.15)
        } else {
            (Voice::Strings, 0.10, 0.15)
        };
        page.tune(bar % 8 - 4, 1.0, OCTAVE, voice);
    }
}

fn peril(page: &mut Page<'_>, bar: u32, chord: i32, push: f32) {
    page.put(Voice::Low, 0.0, 4.2, page.key(chord - 14), 0.15, 0.0);
    page.put(
        Voice::Low,
        0.0,
        4.2,
        page.key(chord - 14) + 1,
        0.07 * push,
        0.2,
    );
    // A roll that comes nearer.
    for at in 0..16_u8 {
        let along = f32::from(at) / 16.0;
        let loud = (0.05 + 0.17 * along) * (0.55 + 0.45 * push);
        page.by_hand(Voice::Deep, along * 4.0, 0.3, -27, loud, 0.3 - along * 0.6);
    }
    for (step, side) in [(0, -0.7), (1, 0.7), (4, 0.0)] {
        let key = page.key(step) + (bar % 4) as i32;
        page.put(Voice::Strings, 0.0, 4.1, key, 0.13, side);
    }
    if bar % 2 == 1 {
        for (at, long, step) in [(0.0, 1.9, 1), (2.0, 2.6, 0)] {
            for (lower, side) in [(OCTAVE, 0.2), (OCTAVE + 3, -0.2)] {
                let key = page.key(step - lower);
                page.put(Voice::Brass, at, long, key, 0.21, side);
            }
        }
    }
    if bar % 4 == 3 {
        page.put(Voice::Roll, 0.0, 4.0, 0, 0.26, 0.0);
    }
}

/// Writes what is played as something turns out, from sample `from` on. Returns how long that is
/// left alone, in seconds.
pub(super) fn turn(turn: Turn, from: u64, notes: &mut Vec<Note>) -> f64 {
    let (scale, beats_a_minute) = match turn {
        Turn::Won => (MAJOR, 120.0),
        Turn::Over => (PLAIN, 84.0),
        Turn::Lost => (MINOR, 84.0),
        Turn::Down => (DREAD, 60.0),
    };
    let mut page = Page {
        notes,
        from,
        beat: 60.0 * f64::from(SCORE_HZ) / beats_a_minute,
        scale,
        rng: SeededRng::new(from),
    };
    match turn {
        Turn::Won => {
            // The tune's last steps, up and home.
            for (at, long, step) in [(0.0, 0.5, 4), (0.5, 0.5, 5), (1.0, 0.5, 6), (1.5, 4.0, 7)] {
                page.put(Voice::Brass, at, long, page.key(step), 0.2, 0.1);
                page.put(Voice::Brass, at, long, page.key(step - 3), 0.14, -0.2);
                page.put(Voice::Bell, at, 1.0, page.key(step + OCTAVE), 0.08, 0.4);
            }
            for (step, side) in [(-14, 0.0), (-7, -0.5), (-3, 0.5), (2, 0.0)] {
                page.put(Voice::Strings, 1.5, 4.0, page.key(step), 0.15, side);
            }
            page.put(Voice::Roll, 0.0, 1.5, 0, 0.2, 0.0);
            page.put(Voice::Deep, 1.5, 1.0, -24, 0.5, 0.0);
            5.5
        }
        Turn::Over => {
            for (at, long, step) in [(0.0, 1.0, 4), (1.0, 1.0, 3), (2.0, 4.0, 0)] {
                page.put(Voice::Felt, at, long, page.key(step + OCTAVE), 0.3, 0.1);
            }
            for (step, side) in [(-14, 0.0), (-7, -0.5), (-3, 0.5), (1, 0.2)] {
                page.put(Voice::Strings, 2.0, 4.0, page.key(step), 0.11, side);
            }
            7.0
        }
        Turn::Lost => {
            for (at, long, step) in [(0.0, 1.0, 2), (1.0, 1.0, 1), (2.0, 3.0, -2)] {
                page.put(Voice::Strings, at, long, page.key(step + OCTAVE), 0.3, -0.1);
                page.put(Voice::Strings, at, long, page.key(step - 2), 0.24, 0.3);
            }
            page.put(Voice::Low, 2.0, 2.5, page.key(-16), 0.15, 0.0);
            5.5
        }
        Turn::Down => {
            page.put(Voice::Deep, 0.0, 1.0, -26, 0.7, 0.0);
            page.put(Voice::Low, 0.0, 3.5, page.key(-14), 0.2, 0.0);
            for (step, side) in [(0, -0.6), (1, 0.6)] {
                page.put(Voice::Strings, 0.2, 3.5, page.key(step), 0.09, side);
            }
            page.put(Voice::Bell, 1.0, 2.0, page.key(7), 0.06, 0.2);
            6.0
        }
    }
}
