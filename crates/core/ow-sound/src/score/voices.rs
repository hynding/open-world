//! The instruments of the score.
//!
//! As with those of the radio, each is a function of how long ago its note began. They play into
//! two channels, for they sit in a half circle before whoever listens.

use super::SCORE_HZ;
use crate::radio::tones::{Dying, STRIDE, TURN, Wave, hiss, summed, thin_hiss};
use std::f32::consts::FRAC_PI_4;
use std::sync::OnceLock;

const RATE: f32 = SCORE_HZ as f32;
/// How long a note takes to be gone when another mood breaks in, in seconds.
const CUT_S: f32 = 0.35;
/// How far apart the players of one group of strings are tuned, as a share of the pitch.
const APART: f64 = 0.0028;
/// How fast a hand shakes on a string and how far, in hertz and in turns of the wave.
const SHAKES: (f64, f32) = (5.3, 0.035);

/// What plays a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Voice {
    /// Many strings, bowed slowly.
    Strings,
    /// The same, with short strokes.
    Strokes,
    /// A piano with felt on its hammers.
    Felt,
    /// A harp.
    Harp,
    /// Small bells.
    Bell,
    /// Horns and trombones.
    Brass,
    /// Something very low that goes on: basses, and an organ's longest pipes.
    Low,
    /// A large drum with a deep skin, and a smaller one.
    Deep,
    Skin,
    /// Seeds in a shell.
    Seeds,
    /// A cymbal that is rolled, louder and louder.
    Roll,
}

/// One note of the score.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Note {
    pub(super) voice: Voice,
    /// The sample it begins at, counted from when the score began.
    pub(super) from: u64,
    /// How long it is held, in seconds.
    pub(super) held_s: f32,
    pub(super) hz: f32,
    /// 0 to 1.
    pub(super) loud: f32,
    /// Where it sits, from -1 at the left to 1 at the right.
    pub(super) side: f32,
    /// The sample from which it is hushed, if something else breaks in.
    pub(super) cut: Option<u64>,
}

/// One turn of each wave that is looked up, from the dullest to the brightest.
pub(super) struct Turns {
    sine: Wave,
    soft: Wave,
    bowed: Wave,
    bright: Wave,
}

impl Turns {
    /// The waves, which are worked out once.
    pub(super) fn shared() -> &'static Self {
        static TURNS: OnceLock<Turns> = OnceLock::new();
        TURNS.get_or_init(|| Self {
            sine: summed(&|_| 1.0, 1),
            soft: summed(&|over| 0.8 / (over as f32).powf(2.1), 6),
            bowed: summed(&|over| 0.62 / (over as f32).powf(1.35), 12),
            bright: summed(&|over| 0.5 / (over as f32).powf(0.9), 12),
        })
    }

    /// The brightest that a pitch has room for.
    fn up_to(&self, hz: f32) -> &Wave {
        if hz * 12.0 < RATE * 0.5 {
            &self.bright
        } else {
            self.bowed_up_to(hz)
        }
    }

    fn bowed_up_to(&self, hz: f32) -> &Wave {
        if hz * 12.0 < RATE * 0.5 {
            &self.bowed
        } else if hz * 6.0 < RATE * 0.5 {
            &self.soft
        } else {
            &self.sine
        }
    }
}

/// The bits of a whole turn that say where in a wave it is, and what is left of them: how far
/// it is between two samples of the wave.
const PLACE_BITS: u32 = TURN.trailing_zeros();
const BETWEEN_BITS: u32 = u32::BITS - PLACE_BITS;
/// Turns as they are counted in a [`Round`]: what is over a whole one falls off the top.
const WHOLE_TURN: f64 = 4_294_967_296.0;

/// What a wave is at a place in its turn, counted as in a [`Round`].
#[inline]
fn look_up(wave: &Wave, turn: u32) -> f32 {
    let index = (turn >> BETWEEN_BITS) as usize;
    let along = (turn & ((1 << BETWEEN_BITS) - 1)) as f32 * (1.0 / (1_u32 << BETWEEN_BITS) as f32);
    let (Some(a), Some(b)) = (wave.get(index), wave.get(index + 1)) else {
        return 0.0;
    };
    a + (b - a) * along
}

/// So many turns, fewer than half of one either way, to add to a place.
#[inline]
fn aside(turns: f32) -> u32 {
    (turns * WHOLE_TURN as f32) as i32 as u32
}

/// So many turns, of which only what is over whole ones counts.
fn place(turns: f64) -> u32 {
    (turns.rem_euclid(1.0) * WHOLE_TURN) as u32
}

/// A wave that goes round: where it is in its turn, and how far it goes each sample.
#[derive(Clone, Copy)]
struct Round {
    at: u32,
    step: u32,
}

impl Round {
    /// So many times a second, `age` samples after it began at `at` of a turn.
    fn new(hz: f64, age: u64, at: f64) -> Self {
        let step = hz / f64::from(SCORE_HZ);
        Self {
            at: place(at + step * age as f64),
            step: place(step),
        }
    }

    #[inline]
    fn next(&mut self) -> u32 {
        let now = self.at;
        self.at = self.at.wrapping_add(self.step);
        now
    }
}

/// A few samples of a note, left and right.
type Stretch = [[f32; 2]; STRIDE as usize];

/// How much of a note is left at each of the samples of a stretch.
struct Edge {
    rises_s: f32,
    rings_s: f32,
    whole_s: f32,
    /// When something else breaks in.
    cut_s: Option<f32>,
}

impl Edge {
    /// Whether all of it is there from one time to another, in seconds after it began.
    fn is_whole(&self, from_s: f32, to_s: f32) -> bool {
        from_s >= self.rises_s
            && to_s <= self.whole_s - self.rings_s
            && self.cut_s.is_none_or(|cut_s| to_s <= cut_s)
    }

    fn at(&self, t: f32) -> f32 {
        let rises = (t / self.rises_s).min(1.0);
        let falls = ((self.whole_s - t) / self.rings_s).clamp(0.0, 1.0);
        let cut = (self.cut_s).map_or(1.0, |cut_s| (1.0 - (t - cut_s) / CUT_S).clamp(0.0, 1.0));
        // A straight line down is heard to end, a bent one is not.
        rises * falls * falls * cut
    }
}

/// How long after its beginning a sample is, in seconds.
#[inline]
fn seconds(age: u64) -> f32 {
    age as u32 as f32 / RATE
}

impl Note {
    /// How long it takes to rise and how long it rings after it is let go, in seconds.
    fn edges_s(&self) -> (f32, f32) {
        match self.voice {
            // A short note has no time to rise slowly.
            Voice::Strings => ((self.held_s * 0.4).min(0.55), 0.9),
            Voice::Strokes => (0.014, 0.12),
            Voice::Felt | Voice::Harp => (0.004, 0.45),
            Voice::Bell => (0.003, 1.6),
            Voice::Brass => ((self.held_s * 0.25).min(0.09), 0.28),
            Voice::Low => ((self.held_s * 0.4).min(1.3), 1.8),
            Voice::Deep => (0.002, 0.9),
            Voice::Skin | Voice::Seeds => (0.001, 0.15),
            Voice::Roll => (0.01, 0.12),
        }
    }

    /// The sample after its last.
    pub(super) fn until(&self) -> u64 {
        let (_, rings_s) = self.edges_s();
        let until = self.from + ((self.held_s + rings_s) * RATE) as u64;
        self.cut
            .map_or(until, |cut| until.min(cut + (CUT_S * RATE) as u64))
    }

    /// Adds it to a stretch of the score that begins at sample `at`, left and right.
    pub(super) fn play(&self, turns: &Turns, at: u64, out: &mut [[f32; 2]]) {
        let skip = self.from.saturating_sub(at) as usize;
        let until = self.until().saturating_sub(at) as usize;
        let until = until.min(out.len());
        let Some(out) = out.get_mut(skip..until) else {
            return;
        };
        let (rises_s, rings_s) = self.edges_s();
        let edge = Edge {
            rises_s,
            rings_s,
            whole_s: self.held_s + rings_s,
            cut_s: (self.cut).map(|cut| seconds(cut.saturating_sub(self.from))),
        };
        // As loud in the middle as at the sides.
        let (right, left) = ((self.side.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4).sin_cos();
        let (left, right) = (left * self.loud, right * self.loud);
        let mut stretch = [[0.0; 2]; STRIDE as usize];
        let (mut age, mut rest) = ((at + skip as u64).saturating_sub(self.from), out);
        while !rest.is_empty() {
            // What dies away is worked out anew where a stride begins, whoever asks for how much.
            let many = ((STRIDE - age % STRIDE) as usize).min(rest.len());
            let (out, after) = rest.split_at_mut(many);
            self.sound(turns, age, &mut stretch, many);
            let after_age = age + many as u64;
            if edge.is_whole(seconds(age), seconds(after_age)) {
                for (out, sample) in out.iter_mut().zip(&stretch) {
                    out[0] += sample[0] * left;
                    out[1] += sample[1] * right;
                }
            } else {
                for ((out, sample), age) in out.iter_mut().zip(&stretch).zip(age..) {
                    let edge = edge.at(seconds(age));
                    out[0] += sample[0] * edge * left;
                    out[1] += sample[1] * edge * right;
                }
            }
            (age, rest) = (after_age, after);
        }
    }

    /// Works out `many` samples of it from `age` on, which are all of one stride.
    fn sound(&self, turns: &Turns, age: u64, out: &mut Stretch, many: usize) {
        let hz = f64::from(self.hz);
        let round = |ratio: f64, at: f64| Round::new(hz * ratio, age, at);
        let dying = |dies_s: f32| Dying::from(age, dies_s);
        let out = out.iter_mut().take(many).zip(age..);
        match self.voice {
            Voice::Strings => {
                let wave = turns.bowed_up_to(self.hz);
                let (mut low, mut mid, mut high) = (
                    round(1.0 - APART, 0.0),
                    round(1.0, 0.37),
                    round(1.0 + APART, 0.71),
                );
                let mut hand = Round::new(SHAKES.0, age, 0.0);
                for (out, age) in out {
                    let t = seconds(age);
                    // The hand comes to rest on the string first.
                    let shakes =
                        look_up(&turns.sine, hand.next()) * SHAKES.1 * (t - 0.3).clamp(0.0, 1.0);
                    let shakes = aside(shakes);
                    // A bow is drawn harder in the middle of its stroke.
                    let along = (t / self.held_s).min(1.0);
                    let drawn = (0.72 + 1.12 * along * (1.0 - along)) * 0.72;
                    let middle = look_up(wave, mid.next().wrapping_add(shakes)) * 0.5;
                    let left = look_up(wave, low.next().wrapping_add(shakes));
                    let right = look_up(wave, high.next().wrapping_sub(shakes));
                    *out = [(left + middle) * drawn, (right + middle) * drawn];
                }
            }
            Voice::Strokes => {
                let (bright, dull) = (turns.up_to(self.hz), turns.bowed_up_to(self.hz));
                let (mut low, mut high) = (round(1.0 - APART, 0.0), round(1.0 + APART, 0.4));
                let (mut bites, mut dies) = (dying(0.05), dying(0.22));
                for (out, _) in out {
                    let (bites, dies) = (bites.next(), dies.next());
                    let both = [low.next(), high.next()].map(|at| {
                        let dull = look_up(dull, at);
                        (dull + (look_up(bright, at) - dull) * bites) * dies
                    });
                    *out = [both[0] + both[1] * 0.4, both[1] + both[0] * 0.4];
                }
            }
            Voice::Felt | Voice::Harp => {
                let is_harp = self.voice == Voice::Harp;
                let (bright, dull) = (turns.bowed_up_to(self.hz), &turns.soft);
                // High strings die sooner.
                let dies_s = (1.9 * (220.0 / self.hz).powf(0.45)).clamp(0.35, 3.2);
                let mut string = round(1.0, 0.0);
                let mut other = round(1.0008, 0.0);
                let knock = if is_harp { 0.0 } else { 0.05 };
                let mut struck = dying(if is_harp { 0.10 } else { 0.16 });
                let (mut knocks, mut dies) = (dying(0.012), dying(dies_s));
                for (out, age) in out {
                    let (at, beside) = (string.next(), other.next());
                    let dull_now = look_up(dull, at);
                    let edge = (look_up(bright, at) - dull_now) * struck.next();
                    let wood = hiss(age / 5) * knock * knocks.next();
                    let dies = dies.next();
                    *out = [
                        (dull_now + edge) * dies + wood,
                        (look_up(dull, beside) + edge) * dies + wood,
                    ];
                }
            }
            Voice::Bell => {
                let mut parts = [(1.0, 1.0, 1.7), (2.76, 0.42, 0.9), (5.4, 0.2, 0.35)]
                    .map(|(ratio, loud, dies_s)| (round(ratio, 0.0), loud, dying(dies_s)));
                for (out, _) in out {
                    let sum: f32 = (parts.iter_mut())
                        .map(|(round, loud, dies)| {
                            look_up(&turns.sine, round.next()) * *loud * dies.next()
                        })
                        .sum();
                    *out = [sum * 0.8; 2];
                }
            }
            Voice::Brass => {
                let (bright, dull) = (turns.up_to(self.hz), &turns.soft);
                let (mut one, mut two) = (round(1.0, 0.0), round(1.0022, 0.3));
                let mut lip = Round::new(4.8, age, 0.0);
                let mut closes = dying(0.5);
                for (out, age) in out {
                    let t = seconds(age);
                    // It opens as it is blown harder, and closes a little again.
                    let opens =
                        (t / 0.12).min(1.0) * (0.42 + 0.38 * closes.next()) * (0.5 + self.loud);
                    let opens = opens.min(1.0);
                    let shakes =
                        look_up(&turns.sine, lip.next()) * 0.02 * (t - 0.5).clamp(0.0, 1.0);
                    let shakes = aside(shakes);
                    let both = [one.next(), two.next()].map(|at| {
                        let at = at.wrapping_add(shakes);
                        let dull = look_up(dull, at);
                        dull + (look_up(bright, at) - dull) * opens
                    });
                    *out = [both[0] + both[1] * 0.6, both[1] + both[0] * 0.6];
                }
            }
            Voice::Low => {
                let (mut pipe, mut string) = (round(1.0, 0.0), round(1.003, 0.2));
                let mut slow = Round::new(0.31, age, 0.0);
                for (out, _) in out {
                    let heaves = 0.85 + 0.15 * look_up(&turns.sine, slow.next());
                    let pipe = look_up(&turns.sine, pipe.next()) * 0.6;
                    let string = look_up(&turns.bowed, string.next()) * 0.6;
                    *out = [(pipe + string) * heaves, (pipe + string * 0.7) * heaves];
                }
            }
            Voice::Deep | Voice::Skin => {
                let is_deep = self.voice == Voice::Deep;
                let (dies_s, bends, slap) = if is_deep {
                    (0.34, 1.6, 0.30)
                } else {
                    (0.13, 1.0, 0.45)
                };
                let (mut eases, mut dies) = (dying(0.035), dying(dies_s));
                let (mut rings, mut slaps) = (dying(0.09), dying(0.008));
                for (out, age) in out {
                    let t = seconds(age);
                    // The skin is tightest as it is struck.
                    let turn = f64::from(self.hz * t + bends * (1.0 - eases.next()));
                    let skin =
                        look_up(&turns.sine, place(turn)) * (t / 0.002).min(1.0) * dies.next();
                    let over = look_up(&turns.sine, place(turn * 1.59)) * 0.35 * rings.next();
                    let stick = hiss(age / 2) * slap * slaps.next();
                    *out = [skin + over + stick; 2];
                }
            }
            Voice::Seeds => {
                let mut dies = dying(0.035);
                for (out, age) in out {
                    let rises = (seconds(age) / 0.012).min(1.0);
                    *out = [thin_hiss(age) * rises * dies.next(); 2];
                }
            }
            Voice::Roll => {
                for (out, age) in out {
                    let along = (seconds(age) / self.held_s).min(1.0);
                    let swells = along * along * along;
                    *out = [thin_hiss(age) * swells, thin_hiss(age + 77_777) * swells];
                }
            }
        }
    }
}
