//! What the stations play: songs written as they are asked for.
//!
//! A song follows from its station and its number alone. Each has a key, a
//! speed, chords for its verse and its chorus and a tune for each, and
//! [`Song::bar`] writes any one bar of it.

use super::tones::{Note, Tone};
use super::{RADIO_HZ, Station};
use ow_math::SeededRng;

/// How long every song lasts, in seconds. It is stretched to fit.
pub(super) const SONG_S: f32 = 86.0;
/// Beats in a bar, of every song.
const BEATS: u32 = 4;
/// Bars in each part of a song, and in the chords that go round.
const PART_BARS: u32 = 8;
const ROUND_BARS: usize = 4;
/// Middle C, in hertz.
const MIDDLE_C_HZ: f32 = 261.626;

/// How high a key of a piano is, counted from middle C, in hertz.
fn key_hz(from_middle_c: i32) -> f32 {
    MIDDLE_C_HZ * 2.0_f32.powf(from_middle_c as f32 / 12.0)
}

/// A chord: its root above the song's key, and its notes above its root, in
/// keys of a piano.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Chord(i32, &'static [i32]);

const MAJOR: &[i32] = &[0, 4, 7];
const MINOR: &[i32] = &[0, 3, 7];
const SEVENTH: &[i32] = &[0, 4, 7, 10];
const MAJOR_7: &[i32] = &[0, 4, 7, 11];
const MINOR_7: &[i32] = &[0, 3, 7, 10];
const NINTH: &[i32] = &[0, 4, 10, 14];
const MINOR_9: &[i32] = &[0, 3, 10, 14];

type Round = [Chord; ROUND_BARS];

/// What the songs of a station have in common.
struct Style {
    /// The slowest and the fastest, in beats a minute.
    beats_a_minute: (f64, f64),
    /// Where the second of two quavers falls in its beat, 0 to 1.
    swing: f32,
    /// The notes a tune is made of, above the key.
    scale: &'static [i32],
    /// Chords for verses and for choruses.
    verses: &'static [Round],
    choruses: &'static [Round],
    /// What plays the tune, how loud, and how many keys above middle C it
    /// lies about.
    tune: (Tone, f32, i32),
    /// How likely the tune is to move on each half beat.
    busy: f64,
}

const fn style(station: Station) -> Style {
    match station {
        Station::Undertow | Station::Stage => Style {
            beats_a_minute: (148.0, 168.0),
            swing: 0.5,
            scale: &[0, 2, 3, 5, 7, 8, 11],
            verses: &[
                [
                    Chord(0, MINOR),
                    Chord(0, MINOR),
                    Chord(5, MINOR),
                    Chord(0, MINOR),
                ],
                [
                    Chord(0, MINOR),
                    Chord(10, MAJOR),
                    Chord(8, MAJOR),
                    Chord(7, MAJOR),
                ],
                [
                    Chord(0, MINOR),
                    Chord(3, MAJOR),
                    Chord(5, MINOR),
                    Chord(7, MAJOR),
                ],
            ],
            choruses: &[
                [
                    Chord(8, MAJOR),
                    Chord(10, MAJOR),
                    Chord(0, MINOR),
                    Chord(0, MINOR),
                ],
                [
                    Chord(5, MINOR),
                    Chord(0, MINOR),
                    Chord(8, MAJOR),
                    Chord(7, SEVENTH),
                ],
            ],
            tune: (Tone::Twang, 0.42, 5),
            busy: 0.72,
        },
        Station::Porchlight => Style {
            beats_a_minute: (76.0, 90.0),
            swing: 0.58,
            scale: &[0, 2, 4, 7, 9],
            verses: &[
                [
                    Chord(5, MAJOR_7),
                    Chord(4, MINOR_7),
                    Chord(2, MINOR_9),
                    Chord(0, MAJOR_7),
                ],
                [
                    Chord(0, MAJOR_7),
                    Chord(9, MINOR_7),
                    Chord(2, MINOR_9),
                    Chord(7, NINTH),
                ],
            ],
            choruses: &[
                [
                    Chord(2, MINOR_9),
                    Chord(7, NINTH),
                    Chord(4, MINOR_7),
                    Chord(9, MINOR_7),
                ],
                [
                    Chord(5, MAJOR_7),
                    Chord(7, NINTH),
                    Chord(0, MAJOR_7),
                    Chord(9, MINOR_7),
                ],
            ],
            tune: (Tone::Vibes, 0.26, 12),
            busy: 0.38,
        },
        Station::DosMareas => Style {
            beats_a_minute: (90.0, 100.0),
            swing: 0.5,
            scale: &[0, 2, 3, 5, 7, 8, 10],
            verses: &[
                [
                    Chord(0, MINOR),
                    Chord(0, MINOR),
                    Chord(7, SEVENTH),
                    Chord(0, MINOR),
                ],
                [
                    Chord(0, MINOR),
                    Chord(5, MINOR),
                    Chord(7, SEVENTH),
                    Chord(0, MINOR),
                ],
            ],
            choruses: &[
                [
                    Chord(8, MAJOR),
                    Chord(3, MAJOR),
                    Chord(7, SEVENTH),
                    Chord(0, MINOR),
                ],
                [
                    Chord(5, MINOR),
                    Chord(0, MINOR),
                    Chord(7, SEVENTH),
                    Chord(0, MINOR),
                ],
            ],
            tune: (Tone::Reeds, 0.27, 10),
            busy: 0.66,
        },
        Station::Halogen => Style {
            beats_a_minute: (120.0, 128.0),
            swing: 0.5,
            scale: &[0, 3, 5, 7, 10],
            verses: &[
                [
                    Chord(0, MINOR_7),
                    Chord(8, MAJOR),
                    Chord(3, MAJOR),
                    Chord(10, MAJOR),
                ],
                [
                    Chord(0, MINOR_7),
                    Chord(0, MINOR_7),
                    Chord(8, MAJOR),
                    Chord(10, MAJOR),
                ],
            ],
            choruses: &[
                [
                    Chord(8, MAJOR),
                    Chord(10, MAJOR),
                    Chord(0, MINOR),
                    Chord(3, MAJOR),
                ],
                [
                    Chord(5, MINOR),
                    Chord(8, MAJOR),
                    Chord(0, MINOR),
                    Chord(10, MAJOR),
                ],
            ],
            tune: (Tone::Saws, 0.24, 12),
            busy: 0.6,
        },
        Station::LampRoom => Style {
            beats_a_minute: (126.0, 156.0),
            swing: 0.66,
            scale: &[0, 2, 4, 5, 7, 9, 11],
            verses: &[
                [
                    Chord(2, MINOR_7),
                    Chord(7, SEVENTH),
                    Chord(0, MAJOR_7),
                    Chord(9, SEVENTH),
                ],
                [
                    Chord(0, MAJOR_7),
                    Chord(9, SEVENTH),
                    Chord(2, MINOR_7),
                    Chord(7, SEVENTH),
                ],
            ],
            choruses: &[
                [
                    Chord(5, MAJOR_7),
                    Chord(5, MINOR_7),
                    Chord(4, MINOR_7),
                    Chord(9, SEVENTH),
                ],
                [
                    Chord(4, SEVENTH),
                    Chord(9, SEVENTH),
                    Chord(2, SEVENTH),
                    Chord(7, SEVENTH),
                ],
            ],
            tune: (Tone::Vibes, 0.34, 9),
            busy: 0.52,
        },
        // Drums have a beat and nothing else: the rest of this is not heard.
        Station::Drums => Style {
            beats_a_minute: (104.0, 112.0),
            swing: 0.5,
            scale: &[0],
            verses: &[[Chord(0, MAJOR); ROUND_BARS]],
            choruses: &[[Chord(0, MAJOR); ROUND_BARS]],
            tune: (Tone::Bass, 0.0, 0),
            busy: 0.0,
        },
        Station::Street => Style {
            beats_a_minute: (88.0, 116.0),
            swing: 0.54,
            scale: &[0, 2, 4, 7, 9],
            verses: &[
                [
                    Chord(0, MAJOR),
                    Chord(7, MAJOR),
                    Chord(9, MINOR),
                    Chord(5, MAJOR),
                ],
                [
                    Chord(0, MAJOR),
                    Chord(5, MAJOR),
                    Chord(0, MAJOR),
                    Chord(7, MAJOR),
                ],
                [
                    Chord(9, MINOR),
                    Chord(5, MAJOR),
                    Chord(0, MAJOR),
                    Chord(7, MAJOR),
                ],
            ],
            choruses: &[
                [
                    Chord(5, MAJOR),
                    Chord(7, MAJOR),
                    Chord(0, MAJOR),
                    Chord(9, MINOR),
                ],
                [
                    Chord(5, MAJOR),
                    Chord(0, MAJOR),
                    Chord(5, MAJOR),
                    Chord(7, SEVENTH),
                ],
            ],
            tune: (Tone::Gut, 0.42, 5),
            busy: 0.55,
        },
    }
}

/// A part of a song.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Intro,
    Verse,
    Chorus,
    Outro,
}

/// A note of a tune: the half beat of the round it falls on, how many half
/// beats it is held, and its place on the scale.
type Step = (u32, u32, i32);

/// One song.
pub(super) struct Song {
    station: Station,
    style: Style,
    /// Its key, in keys above middle C.
    key: i32,
    pub(super) bars: u32,
    /// How long a bar is, in samples.
    bar_samples: f64,
    verse: (Round, Vec<Step>),
    chorus: (Round, Vec<Step>),
    seed: u64,
}

/// A tune over four bars. The first two are answered by the next two, which
/// begin the same way.
fn tune(rng: &mut SeededRng, chords: &Round, style: &Style) -> Vec<Step> {
    let halves = BEATS * 2;
    let mut place = rng.range(0.0, style.scale.len() as f64) as i32;
    let mut out: Vec<Step> = Vec::new();
    let mut phrase = |from_bar: u32, rng: &mut SeededRng| {
        let first = out.len();
        let mut half = 0;
        while half < halves * 2 {
            let is_on_beat = half % 2 == 0;
            let chance = if is_on_beat {
                style.busy + 0.2
            } else {
                style.busy - 0.1
            };
            // It breathes before the next phrase.
            if half >= halves * 2 - 3 || rng.next_f64() > chance {
                half += 1;
                continue;
            }
            place = (place + rng.range(-2.5, 2.5).round() as i32).clamp(-3, 9);
            let bar = (from_bar + half / halves) as usize;
            if half % 4 == 0 {
                place = on_chord(place, chords.get(bar).copied(), style.scale);
            }
            let held = 1 + (rng.next_f64() * 2.6) as u32;
            out.push((from_bar * halves + half, held, place));
            half += held;
        }
        (first, out.len())
    };
    let (_, asked) = phrase(0, rng);
    let _ = phrase(2, rng);
    // The answer repeats the first bar of the question.
    let question: Vec<Step> = out[..asked]
        .iter()
        .filter(|(half, ..)| *half < halves)
        .copied()
        .collect();
    out.retain(|(half, ..)| !(halves * 2..halves * 3).contains(half));
    out.extend(question.into_iter().map(|(half, held, place)| {
        let bar = 2;
        let place = if half % 4 == 0 {
            on_chord(place, chords.get(bar).copied(), style.scale)
        } else {
            place
        };
        (half + halves * 2, held, place)
    }));
    out.sort_unstable();
    out
}

/// The key above the song's own that a place on a scale is.
fn on_scale(place: i32, scale: &[i32]) -> i32 {
    let many = scale.len().max(1) as i32;
    let step = scale
        .get(place.rem_euclid(many) as usize)
        .copied()
        .unwrap_or(0);
    place.div_euclid(many) * 12 + step
}

/// The place on the scale nearest one that belongs to a chord.
fn on_chord(place: i32, chord: Option<Chord>, scale: &[i32]) -> i32 {
    let Some(Chord(root, notes)) = chord else {
        return place;
    };
    [0, 1, -1, 2, -2]
        .into_iter()
        .map(|off| place + off)
        .find(|place| {
            let key = on_scale(*place, scale) - root;
            notes.iter().any(|note| (key - note).rem_euclid(12) == 0)
        })
        .unwrap_or(place)
}

impl Song {
    /// A station's song of some number.
    pub(super) fn new(station: Station, number: u64) -> Self {
        let style = style(station);
        let mut rng = SeededRng::new(0x736f_6e67 + station as u64).fork(number);
        let (slow, fast) = style.beats_a_minute;
        let beats = rng.range(slow, fast) * f64::from(SONG_S) / 60.0;
        let parts = (beats / f64::from(BEATS * PART_BARS)).round().max(3.0) as u32;
        // Two more bars to end on.
        let bars = parts * PART_BARS + 2;
        let pick = |rounds: &'static [Round], rng: &mut SeededRng| {
            let index = (rng.next_f64() * rounds.len() as f64) as usize;
            let round = rounds
                .get(index)
                .copied()
                .unwrap_or([Chord(0, MAJOR); ROUND_BARS]);
            (round, tune(rng, &round, &style))
        };
        let verse = pick(style.verses, &mut rng);
        let chorus = pick(style.choruses, &mut rng);
        Self {
            station,
            key: rng.range(-5.0, 4.99).floor() as i32,
            bars,
            bar_samples: f64::from(SONG_S) * f64::from(RADIO_HZ) / f64::from(bars),
            verse,
            chorus,
            seed: rng.next_u64(),
            style,
        }
    }

    /// The bar that sounds at a sample of the song.
    pub(super) fn bar_at(&self, sample: u64) -> u32 {
        (sample as f64 / self.bar_samples) as u32
    }

    /// The sample of the song that a bar begins at.
    pub(super) fn bar_from(&self, bar: u32) -> u64 {
        (f64::from(bar) * self.bar_samples).ceil() as u64
    }

    fn part(&self, bar: u32) -> Part {
        let parts = (self.bars / PART_BARS).max(1);
        let part = bar / PART_BARS;
        if part == 0 && bar < PART_BARS / 2 {
            Part::Intro
        } else if part >= parts {
            Part::Outro
        } else if part % 3 == 2 {
            Part::Chorus
        } else {
            Part::Verse
        }
    }

    /// The chord of the last bars, the key itself, however it is played.
    fn home(&self) -> Chord {
        let is_minor = self.style.scale.contains(&3);
        Chord(0, if is_minor { MINOR } else { MAJOR })
    }

    /// Writes one bar. The notes begin at samples of the song.
    pub(super) fn bar(&self, bar: u32) -> Vec<Note> {
        if bar >= self.bars {
            return Vec::new();
        }
        let part = self.part(bar);
        let (round, tune) = if part == Part::Chorus {
            &self.chorus
        } else {
            &self.verse
        };
        let in_round = bar as usize % ROUND_BARS;
        let chord = if part == Part::Outro {
            self.home()
        } else {
            round.get(in_round).copied().unwrap_or(self.home())
        };
        let next = round
            .get((in_round + 1) % ROUND_BARS)
            .copied()
            .unwrap_or(chord);
        let mut page = Page {
            from: self.bar_from(bar) as f64,
            beat_samples: self.bar_samples / f64::from(BEATS),
            swing: self.style.swing,
            notes: Vec::with_capacity(48),
            rng: SeededRng::new(self.seed).fork(u64::from(bar)),
        };
        if part == Part::Outro {
            if bar + 2 == self.bars {
                self.ending(&mut page, chord);
            }
            return page.notes;
        }
        let fills = bar % PART_BARS == PART_BARS - 1;
        match self.station {
            Station::Undertow | Station::Stage => self.surf(&mut page, chord, part, fills),
            Station::Porchlight => self.mellow(&mut page, chord, part),
            Station::DosMareas => self.cumbia(&mut page, chord, part),
            Station::Halogen => self.dance(&mut page, chord, part, fills),
            Station::LampRoom => self.jazz(&mut page, chord, next, part),
            Station::Street => self.fingers(&mut page, chord, part),
            Station::Drums => Self::march(&mut page, bar, part, fills),
        }
        if part != Part::Intro && self.station != Station::Drums {
            self.sing(&mut page, tune, in_round as u32, part);
        }
        page.notes
    }

    /// The tune, over what the rest play.
    fn sing(&self, page: &mut Page, tune: &[Step], in_round: u32, part: Part) {
        let halves = BEATS * 2;
        let (tone, loud, about) = self.style.tune;
        for (half, held, place) in tune {
            if half / halves != in_round {
                continue;
            }
            let beat = (half % halves) as f32 * 0.5;
            let key = self.key + about + on_scale(*place, self.style.scale);
            let held = *held as f32 * 0.5;
            let loud = loud * if part == Part::Chorus { 1.12 } else { 1.0 };
            page.put(tone, beat, held * 0.92, key, loud);
            if self.station == Station::DosMareas {
                // Accordions like company a third below.
                let below = on_scale(place - 2, self.style.scale);
                page.put(tone, beat, held * 0.9, self.key + about + below, loud * 0.6);
            }
        }
    }

    fn ending(&self, page: &mut Page, chord: Chord) {
        if self.station == Station::Drums {
            for beat in [0.0, 1.0, 1.5, 2.0] {
                page.hit(Tone::Kick, beat, 0.6);
                page.hit(Tone::Snare, beat, 0.45);
            }
            return;
        }
        let root = self.key + chord.0;
        let (bass, chords) = match self.station {
            Station::Undertow | Station::Stage => (Tone::Bass, Tone::Twang),
            Station::Porchlight => (Tone::Bass, Tone::Keys),
            Station::DosMareas => (Tone::Bass, Tone::Reeds),
            Station::Halogen => (Tone::Bass, Tone::Pad),
            Station::LampRoom => (Tone::Upright, Tone::Keys),
            Station::Street | Station::Drums => (Tone::Gut, Tone::Gut),
        };
        page.put(bass, 0.0, 3.0, root - 24, 0.6);
        for note in chord.1 {
            page.put(chords, 0.0, 3.0, root + note, 0.2);
        }
        if self.station == Station::Street {
            return;
        }
        page.hit(Tone::Kick, 0.0, 0.6);
        page.hit(Tone::Ride, 0.0, 0.4);
    }

    /// The big drum on the step, and the small ones over it in fours, with a roll at the end
    /// of a part.
    fn march(page: &mut Page, bar: u32, part: Part, fills: bool) {
        /// How loud each quarter of a beat is struck, in one bar and the next.
        const STRUCK: [[f32; 16]; 2] = [
            [
                0.44, 0.0, 0.16, 0.16, 0.36, 0.0, 0.2, 0.0, 0.44, 0.0, 0.16, 0.16, 0.36, 0.16, 0.2,
                0.16,
            ],
            [
                0.44, 0.0, 0.2, 0.0, 0.16, 0.16, 0.42, 0.0, 0.16, 0.16, 0.42, 0.0, 0.4, 0.0, 0.4,
                0.0,
            ],
        ];
        let quarter = |step: usize| step as f32 * 0.25;
        for beat in [0.0, 1.0, 2.0, 3.0] {
            let loud = if beat == 0.0 { 0.66 } else { 0.5 };
            page.hit(Tone::Kick, beat, loud);
        }
        for (step, loud) in STRUCK[bar as usize % 2].into_iter().enumerate() {
            let rolls = fills && step >= 8;
            // They begin with taps on the beat alone.
            let is_heard = part != Part::Intro || step % 4 == 0;
            if loud > 0.0 && is_heard && !rolls {
                page.hit(Tone::Snare, quarter(step), loud);
            }
        }
        if fills {
            for step in 0..16 {
                let loud = 0.16 + 0.018 * step as f32;
                page.hit(Tone::Snare, 2.0 + step as f32 * 0.125, loud);
            }
        }
        if part == Part::Chorus {
            page.hit(Tone::Ride, 0.0, 0.3);
            page.hit(Tone::Ride, 2.0, 0.24);
        }
    }

    fn surf(&self, page: &mut Page, chord: Chord, part: Part, fills: bool) {
        let root = self.key + chord.0;
        for half in 0..8 {
            let beat = half as f32 * 0.5;
            let note = if half % 4 == 3 { 7 } else { 0 };
            page.put(Tone::Bass, beat, 0.42, low(root, -29) + note, 0.42);
        }
        if fills {
            for step in 0..8 {
                let beat = 2.0 + step as f32 * 0.25;
                let loud = 0.25 + 0.03 * step as f32;
                page.hit(Tone::Snare, beat, loud);
            }
        }
        for (tone, beat, loud) in [
            (Tone::Kick, 0.0, 0.62),
            (Tone::Snare, 1.0, 0.4),
            (Tone::Kick, 2.0, 0.55),
            (Tone::Kick, 2.5, 0.5),
            (Tone::Snare, 1.5, 0.3),
            (Tone::Snare, 3.0, 0.42),
        ] {
            if !(fills && beat >= 2.0) {
                page.hit(tone, beat, loud);
            }
        }
        for half in 0..8 {
            let beat = half as f32 * 0.5;
            page.hit(Tone::Ride, beat, if half % 2 == 0 { 0.24 } else { 0.15 });
        }
        // The rhythm guitar answers the drum.
        for beat in [0.5, 1.5, 2.5, 3.5] {
            for note in chord.1 {
                page.put(Tone::Chop, beat, 0.3, low(root, -7) + note, 0.15);
            }
        }
        if part == Part::Intro {
            // A run of one string picked fast.
            for step in 0..16 {
                let note = chord.1[step / 6 % chord.1.len()];
                let loud = if step % 4 == 0 { 0.32 } else { 0.22 };
                page.put(
                    Tone::Twang,
                    step as f32 * 0.25,
                    0.2,
                    low(root, -12) + note,
                    loud,
                );
            }
        }
    }

    /// The thumb on the low strings and the fingers on the high ones, and all
    /// of them at once in a chorus.
    fn fingers(&self, page: &mut Page, chord: Chord, part: Part) {
        let root = self.key + chord.0;
        let bass = low(root, -22);
        for (beat, above) in [(0.0, 0), (1.0, 7), (2.0, 0), (3.0, 7)] {
            page.put(Tone::Gut, beat, 1.0, bass + above, 0.42);
        }
        for half in 0..8_usize {
            let beat = half as f32 * 0.5;
            if part == Part::Chorus && matches!(half, 0 | 3 | 4 | 6) {
                for note in chord.1 {
                    page.put(Tone::Gut, beat, 0.7, low(root, -9) + note, 0.2);
                }
            }
            // Up and down over the chord.
            let string = [0, 1, 2, 1][half % 4];
            if let Some(note) = chord.1.get(string) {
                page.put(Tone::Gut, beat, 0.8, low(root, -9) + note, 0.24);
            }
        }
    }

    fn mellow(&self, page: &mut Page, chord: Chord, part: Part) {
        let root = self.key + chord.0;
        for note in chord.1 {
            page.put(Tone::Keys, 0.0, 1.9, low(root, -8) + note, 0.17);
            page.put(Tone::Keys, 2.5, 1.2, low(root, -8) + note, 0.13);
        }
        page.put(Tone::Bass, 0.0, 1.3, low(root, -29), 0.5);
        page.put(Tone::Bass, 1.75, 0.3, low(root, -29), 0.36);
        page.put(Tone::Bass, 2.5, 0.9, low(root, -29) + 7, 0.42);
        if part == Part::Intro {
            return;
        }
        for (tone, beat, loud) in [
            (Tone::Kick, 0.0, 0.6),
            (Tone::Kick, 1.5, 0.4),
            (Tone::Kick, 2.5, 0.5),
            (Tone::Snare, 1.0, 0.3),
            (Tone::Snare, 3.0, 0.32),
        ] {
            page.hit(tone, beat, loud);
        }
        for half in 0..8 {
            let loud = if half % 2 == 0 { 0.2 } else { 0.11 };
            page.hit(Tone::Hat, half as f32 * 0.5, loud);
        }
        if part == Part::Chorus {
            for note in chord.1 {
                page.put(Tone::Pad, 0.0, 3.8, low(root, 0) + note, 0.07);
            }
        }
    }

    fn cumbia(&self, page: &mut Page, chord: Chord, part: Part) {
        let root = self.key + chord.0;
        // Long, short, short.
        page.put(Tone::Bass, 0.0, 0.95, low(root, -29), 0.55);
        page.put(Tone::Bass, 1.0, 0.45, low(root, -29) + chord.1[1], 0.42);
        page.put(Tone::Bass, 1.5, 0.45, low(root, -29) + 7, 0.44);
        page.put(Tone::Bass, 2.0, 0.95, low(root, -29), 0.52);
        page.put(Tone::Bass, 3.0, 0.45, low(root, -29) + 7, 0.44);
        page.put(Tone::Bass, 3.5, 0.45, low(root, -29) + 12, 0.38);
        for beat in 0..4 {
            let beat = beat as f32;
            page.scrape(beat, 0.42, 0.34);
            page.scrape(beat + 0.5, 0.17, 0.22);
            page.scrape(beat + 0.75, 0.17, 0.22);
            page.hit(Tone::Kick, beat, 0.42);
        }
        for (beat, key, loud) in [
            (0.5, -5, 0.18),
            (1.0, 0, 0.3),
            (1.5, -8, 0.2),
            (2.5, -5, 0.18),
            (3.0, -8, 0.36),
            (3.5, -8, 0.34),
        ] {
            page.put(Tone::Conga, beat, 0.4, key, loud);
        }
        // The reeds push on every off beat.
        for beat in [0.5, 1.5, 2.5, 3.5] {
            let loud = if part == Part::Intro { 0.16 } else { 0.11 };
            for note in chord.1 {
                page.put(Tone::Reeds, beat, 0.22, low(root, -3) + note, loud);
            }
        }
    }

    fn dance(&self, page: &mut Page, chord: Chord, part: Part, fills: bool) {
        let root = self.key + chord.0;
        for note in chord.1 {
            page.put(Tone::Pad, 0.0, 3.6, low(root, -6) + note, 0.12);
        }
        for beat in 0..4 {
            let beat = beat as f32;
            page.hit(Tone::Kick, beat, 0.68);
            page.hit(Tone::OpenHat, beat + 0.5, 0.2);
            for quarter in [0.25, 0.5, 0.75] {
                page.put(Tone::Bass, beat + quarter, 0.2, low(root, -29), 0.36);
            }
        }
        if part != Part::Intro {
            page.hit(Tone::Clap, 1.0, 0.36);
            page.hit(Tone::Clap, 3.0, 0.36);
            // Broken chords, two octaves up and down.
            for step in 0..16 {
                let up = [0, 1, 2, 1][step % 4];
                let octave = if step % 8 > 3 { 12 } else { 0 };
                let note = chord.1[up % chord.1.len()] + octave;
                page.put(
                    Tone::Chop,
                    step as f32 * 0.25,
                    0.2,
                    low(root, 4) + note,
                    0.12,
                );
            }
        }
        if part == Part::Chorus {
            for beat in [0.0, 0.75, 1.5, 2.5, 3.25] {
                for note in chord.1 {
                    page.put(Tone::Saws, beat, 0.4, low(root, -2) + note, 0.13);
                }
            }
        }
        if fills {
            for step in 0..8 {
                page.hit(
                    Tone::Clap,
                    2.0 + step as f32 * 0.25,
                    0.1 + 0.03 * step as f32,
                );
            }
        }
    }

    fn jazz(&self, page: &mut Page, chord: Chord, next: Chord, part: Part) {
        let root = low(self.key + chord.0, -27);
        let to = low(self.key + next.0, -27);
        // The bass walks: its chord, and then a step from where it is going.
        let third = root + chord.1[1];
        let fifth = root + 7;
        let lead_in = if page.rng.next_f64() < 0.5 {
            to - 1
        } else {
            to + 1
        };
        let middle = if page.rng.next_f64() < 0.5 {
            (third, fifth)
        } else {
            (fifth, third)
        };
        for (beat, key) in [root, middle.0, middle.1, lead_in].into_iter().enumerate() {
            page.put(Tone::Upright, beat as f32, 0.9, key, 0.6);
        }
        for (beat, loud) in [
            (0.0, 0.34),
            (1.0, 0.4),
            (1.5, 0.24),
            (2.0, 0.34),
            (3.0, 0.4),
            (3.5, 0.24),
        ] {
            page.hit(Tone::Ride, beat, loud);
        }
        page.hit(Tone::Hat, 1.0, 0.2);
        page.hit(Tone::Hat, 3.0, 0.2);
        for beat in 0..4 {
            page.hit(Tone::Brush, beat as f32, 0.13);
        }
        // The piano drops in where it likes.
        let places: &[f32] = match (page.rng.next_f64() * 4.0) as u32 {
            0 => &[0.0, 1.5],
            1 => &[0.5, 2.5],
            2 => &[1.5, 3.0],
            _ => &[0.0, 2.5],
        };
        let loud = if part == Part::Intro { 0.17 } else { 0.12 };
        for beat in places {
            for note in &chord.1[1..] {
                page.put(
                    Tone::Keys,
                    *beat,
                    0.45,
                    low(self.key + chord.0, -6) + note,
                    loud,
                );
            }
        }
    }
}

/// The same note at or not far above a key, whichever octave it was in.
fn low(key: i32, from: i32) -> i32 {
    from + (key - from).rem_euclid(12)
}

/// A bar being written.
struct Page {
    /// The sample it begins at, and how many a beat lasts.
    from: f64,
    beat_samples: f64,
    swing: f32,
    notes: Vec<Note>,
    rng: SeededRng,
}

impl Page {
    /// Puts down a note at a beat of the bar, held for some beats.
    fn put(&mut self, tone: Tone, beat: f32, held: f32, key: i32, loud: f32) {
        // Quavers off the beat come late when a song swings.
        let part = beat.fract();
        let late = if (part - 0.5).abs() < 0.01 {
            self.swing - 0.5
        } else {
            0.0
        };
        // Nobody plays exactly in time or twice as loud.
        let off_s = self.rng.range(0.0, 0.006);
        let loud = loud * self.rng.range(0.9, 1.08) as f32;
        let from = self.from + f64::from(beat + late) * self.beat_samples;
        let beat_s = (self.beat_samples / f64::from(RADIO_HZ)) as f32;
        self.notes.push(Note {
            tone,
            from: (from + off_s * f64::from(RADIO_HZ)) as u64,
            held_s: held * beat_s,
            hz: key_hz(key),
            loud,
        });
    }

    /// Strikes a drum or a cymbal, which rings as long as it likes.
    fn hit(&mut self, tone: Tone, beat: f32, loud: f32) {
        let beat_s = (self.beat_samples / f64::from(RADIO_HZ)) as f32;
        self.put(tone, beat, 0.6 / beat_s, 0, loud);
    }

    /// Scrapes the metal tube for some of a beat.
    fn scrape(&mut self, beat: f32, held: f32, loud: f32) {
        self.put(Tone::Scraper, beat, held, 0, loud);
    }
}
