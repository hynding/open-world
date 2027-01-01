//! The instruments of the score.
//!
//! As with those of the radio, each is a function of how long ago its note began. They play into
//! two channels, for they sit in a half circle before whoever listens.

use super::SCORE_HZ;
use crate::radio::tones::{Wave, hiss, look_up, summed, thin_hiss};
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

/// A wave that goes round: where it is in its turn, and how far it goes each sample.
#[derive(Clone, Copy)]
struct Round {
    at: f32,
    step: f32,
}

impl Round {
    /// So many times a second, `age` samples after it began at `at` of a turn.
    fn new(hz: f64, age: u64, at: f64) -> Self {
        let step = hz / f64::from(SCORE_HZ);
        Self {
            at: (at + step * age as f64).fract() as f32,
            step: step as f32,
        }
    }

    fn next(&mut self) -> f32 {
        let now = self.at;
        self.at += self.step;
        if self.at >= 1.0 {
            self.at -= 1.0;
        }
        now
    }
}

/// Rises in `rises_s`, then dies to a third every `dies_s`.
fn dying(t: f32, rises_s: f32, dies_s: f32) -> f32 {
    (t / rises_s).min(1.0) * (-t / dies_s).exp()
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
        let age = (at + skip as u64).saturating_sub(self.from);
        let (rises_s, rings_s) = self.edges_s();
        let cut_s = self
            .cut
            .map(|cut| cut.saturating_sub(self.from) as f32 / RATE);
        let whole_s = self.held_s + rings_s;
        let edge = |t: f32| {
            let rises = (t / rises_s).min(1.0);
            let falls = ((whole_s - t) / rings_s).clamp(0.0, 1.0);
            let cut = cut_s.map_or(1.0, |cut_s| (1.0 - (t - cut_s) / CUT_S).clamp(0.0, 1.0));
            // A straight line down is heard to end, a bent one is not.
            rises * falls * falls * cut
        };
        // As loud in the middle as at the sides.
        let (right, left) = ((self.side.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4).sin_cos();
        let (left, right) = (left * self.loud, right * self.loud);
        self.sound(turns, age, out.len(), &mut |index, t, sample| {
            let edge = edge(t);
            if let Some([to_left, to_right]) = out.get_mut(index) {
                *to_left += sample[0] * edge * left;
                *to_right += sample[1] * edge * right;
            }
        });
    }

    /// Works out `many` samples of it from `age` on, and hands on the number of each, how long
    /// after the beginning it is in seconds, and what it is on the left and on the right.
    fn sound(
        &self,
        turns: &Turns,
        age: u64,
        many: usize,
        hand_on: &mut dyn FnMut(usize, f32, [f32; 2]),
    ) {
        let hz = f64::from(self.hz);
        let seconds = |index: usize| (age + index as u64) as f32 / RATE;
        let round = |ratio: f64, at: f64| Round::new(hz * ratio, age, at);
        match self.voice {
            Voice::Strings => {
                let wave = turns.bowed_up_to(self.hz);
                let (mut low, mut mid, mut high) = (
                    round(1.0 - APART, 0.0),
                    round(1.0, 0.37),
                    round(1.0 + APART, 0.71),
                );
                let mut hand = Round::new(SHAKES.0, age, 0.0);
                for index in 0..many {
                    let t = seconds(index);
                    // The hand comes to rest on the string first.
                    let shakes =
                        look_up(&turns.sine, hand.next()) * SHAKES.1 * (t - 0.3).clamp(0.0, 1.0);
                    // A bow is drawn harder in the middle of its stroke.
                    let along = (t / self.held_s).min(1.0);
                    let drawn = 0.72 + 1.12 * along * (1.0 - along);
                    let middle = look_up(wave, mid.next() + shakes) * 0.5;
                    let sides = [
                        look_up(wave, low.next() + shakes),
                        look_up(wave, high.next() - shakes),
                    ];
                    hand_on(index, t, sides.map(|side| (side + middle) * drawn * 0.72));
                }
            }
            Voice::Strokes => {
                let (bright, dull) = (turns.up_to(self.hz), turns.bowed_up_to(self.hz));
                let (mut low, mut high) = (round(1.0 - APART, 0.0), round(1.0 + APART, 0.4));
                for index in 0..many {
                    let t = seconds(index);
                    let bites = (-t / 0.05).exp();
                    let dies = (-t / 0.22).exp();
                    let both = [low.next(), high.next()].map(|at| {
                        let dull = look_up(dull, at);
                        (dull + (look_up(bright, at) - dull) * bites) * dies
                    });
                    hand_on(index, t, [both[0] + both[1] * 0.4, both[1] + both[0] * 0.4]);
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
                for index in 0..many {
                    let t = seconds(index);
                    let (at, beside) = (string.next(), other.next());
                    let struck = (-t / if is_harp { 0.10 } else { 0.16 }).exp();
                    let dull_now = look_up(dull, at);
                    let edge = (look_up(bright, at) - dull_now) * struck;
                    let wood = hiss((age + index as u64) / 5) * knock * (-t / 0.012).exp();
                    let dies = (-t / dies_s).exp();
                    let left = (dull_now + edge) * dies + wood;
                    hand_on(
                        index,
                        t,
                        [left, (look_up(dull, beside) + edge) * dies + wood],
                    );
                }
            }
            Voice::Bell => {
                let mut parts = [(1.0, 1.0, 1.7), (2.76, 0.42, 0.9), (5.4, 0.2, 0.35)]
                    .map(|(ratio, loud, dies_s)| (round(ratio, 0.0), loud, dies_s));
                for index in 0..many {
                    let t = seconds(index);
                    let sum: f32 = parts
                        .iter_mut()
                        .map(|(round, loud, dies_s)| {
                            look_up(&turns.sine, round.next()) * *loud * (-t / *dies_s).exp()
                        })
                        .sum();
                    hand_on(index, t, [sum * 0.8; 2]);
                }
            }
            Voice::Brass => {
                let (bright, dull) = (turns.up_to(self.hz), &turns.soft);
                let (mut one, mut two) = (round(1.0, 0.0), round(1.0022, 0.3));
                let mut lip = Round::new(4.8, age, 0.0);
                for index in 0..many {
                    let t = seconds(index);
                    // It opens as it is blown harder, and closes a little again.
                    let opens =
                        (t / 0.12).min(1.0) * (0.42 + 0.38 * (-t / 0.5).exp()) * (0.5 + self.loud);
                    let opens = opens.min(1.0);
                    let shakes =
                        look_up(&turns.sine, lip.next()) * 0.02 * (t - 0.5).clamp(0.0, 1.0);
                    let both = [one.next(), two.next()].map(|at| {
                        let dull = look_up(dull, at + shakes);
                        dull + (look_up(bright, at + shakes) - dull) * opens
                    });
                    hand_on(index, t, [both[0] + both[1] * 0.6, both[1] + both[0] * 0.6]);
                }
            }
            Voice::Low => {
                let (mut pipe, mut string) = (round(1.0, 0.0), round(1.003, 0.2));
                let mut slow = Round::new(0.31, age, 0.0);
                for index in 0..many {
                    let heaves = 0.85 + 0.15 * look_up(&turns.sine, slow.next());
                    let pipe = look_up(&turns.sine, pipe.next()) * 0.6;
                    let string = look_up(&turns.bowed, string.next()) * 0.6;
                    hand_on(
                        index,
                        seconds(index),
                        [(pipe + string) * heaves, (pipe + string * 0.7) * heaves],
                    );
                }
            }
            Voice::Deep | Voice::Skin => {
                let is_deep = self.voice == Voice::Deep;
                let (dies_s, bends, slap) = if is_deep {
                    (0.34, 1.6, 0.30)
                } else {
                    (0.13, 1.0, 0.45)
                };
                for index in 0..many {
                    let t = seconds(index);
                    // The skin is tightest as it is struck.
                    let turn = self.hz * t + bends * (1.0 - (-t / 0.035).exp());
                    let skin = look_up(&turns.sine, turn) * dying(t, 0.002, dies_s);
                    let over = look_up(&turns.sine, turn * 1.59) * 0.35 * (-t / 0.09).exp();
                    let stick = hiss((age + index as u64) / 2) * slap * (-t / 0.008).exp();
                    hand_on(index, t, [skin + over + stick; 2]);
                }
            }
            Voice::Seeds => {
                for index in 0..many {
                    let t = seconds(index);
                    let sample = thin_hiss(age + index as u64) * dying(t, 0.012, 0.035);
                    hand_on(index, t, [sample; 2]);
                }
            }
            Voice::Roll => {
                for index in 0..many {
                    let t = seconds(index);
                    let along = (t / self.held_s).min(1.0);
                    let swells = along * along * along;
                    let at = age + index as u64;
                    let both = [thin_hiss(at), thin_hiss(at + 77_777)];
                    hand_on(index, t, both.map(|it| it * swells));
                }
            }
        }
    }
}
