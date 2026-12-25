//! What sounds are made from: noise, tones, rings and filters, laid down on
//! a tape.

use crate::wave::RATE_HZ;
use ow_math::SeededRng;
use std::f32::consts::{PI, TAU};

/// Samples a second, as a number to reckon with.
const RATE: f32 = RATE_HZ as f32;

/// How many samples of a tone are made at a time.
const LANES: usize = 8;

/// How many samples some seconds take.
fn count(seconds: f32) -> usize {
    (seconds.max(0.0) * RATE).round() as usize
}

/// One pitch of something struck: how high it is in hertz, how long it takes
/// to die to a third in seconds, and how loud it is.
pub(crate) type Mode = (f32, f32, f32);

/// The shape of a mouth: where three peaks of what it lets through are, in
/// hertz.
pub(crate) type Mouth = [f32; 3];

/// A mouth open for "ah", "oh", "ee", "eh" and "oo".
pub(crate) const AH: Mouth = [780.0, 1_250.0, 2_700.0];
pub(crate) const OH: Mouth = [520.0, 920.0, 2_500.0];
pub(crate) const EE: Mouth = [320.0, 2_200.0, 2_900.0];
pub(crate) const EH: Mouth = [560.0, 1_750.0, 2_500.0];
pub(crate) const OO: Mouth = [340.0, 800.0, 2_300.0];

/// A stretch of sound being made.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Tape(Vec<f32>);

/// What a filter lets through.
#[derive(Clone, Copy)]
enum Lets {
    Low,
    High,
    Band,
}

/// The five numbers of a filter with two poles.
fn biquad(lets: Lets, hz: f32, q: f32) -> [f32; 5] {
    let turn = TAU * hz.clamp(5.0, RATE * 0.49) / RATE;
    let (sin, cos) = turn.sin_cos();
    let alpha = sin / (2.0 * q.max(0.05));
    let whole = 1.0 + alpha;
    let (b0, b1, b2) = match lets {
        Lets::Low => ((1.0 - cos) * 0.5, 1.0 - cos, (1.0 - cos) * 0.5),
        Lets::High => ((1.0 + cos) * 0.5, -(1.0 + cos), (1.0 + cos) * 0.5),
        Lets::Band => (alpha, 0.0, -alpha),
    };
    [
        b0 / whole,
        b1 / whole,
        b2 / whole,
        -2.0 * cos / whole,
        (1.0 - alpha) / whole,
    ]
}

impl Tape {
    /// Silence.
    pub(crate) fn blank(seconds: f32) -> Self {
        Self(vec![0.0; count(seconds)])
    }

    /// Noise with every pitch in it alike. The same seed gives the same.
    pub(crate) fn noise(seconds: f32, seed: u64) -> Self {
        let mut rng = SeededRng::new(seed);
        Self(
            (0..count(seconds))
                .map(|_| rng.range(-1.0, 1.0) as f32)
                .collect(),
        )
    }

    /// Whatever `wave` says at each second.
    pub(crate) fn of(seconds: f32, wave: impl FnMut(f32) -> f32) -> Self {
        let mut wave = wave;
        Self(
            (0..count(seconds))
                .map(|at| wave(at as f32 / RATE))
                .collect(),
        )
    }

    /// A tone whose pitch in hertz is `pitch` at each second and whose
    /// shape is a sum of its overtones, each as loud as `overtones` says,
    /// the first being the tone itself.
    pub(crate) fn tone(seconds: f32, pitch: impl Fn(f32) -> f32, overtones: &[f32]) -> Self {
        // Each overtone turns on from the last by the tone itself, which is as
        // good as a sine for each, and several samples are made at a time.
        let mut tape = Self::blank(seconds);
        let mut turns = 0.0_f32;
        for (chunk, samples) in tape.0.chunks_mut(LANES).enumerate() {
            let (mut hz, mut sin, mut cos) = ([0.0_f32; LANES], [0.0; LANES], [0.0; LANES]);
            for lane in 0..samples.len() {
                hz[lane] = pitch((chunk * LANES + lane) as f32 / RATE);
                turns = (turns + hz[lane] / RATE).fract();
                (sin[lane], cos[lane]) = (TAU * turns).sin_cos();
            }
            let (mut over_sin, mut over_cos) = (sin, cos);
            let mut sum = [0.0_f32; LANES];
            for (over, loud) in overtones.iter().enumerate() {
                let over = over as f32 + 1.0;
                for lane in 0..LANES {
                    let fits = hz[lane] * over < RATE * 0.48;
                    sum[lane] += if fits { over_sin[lane] * loud } else { 0.0 };
                    let next_sin = over_sin[lane] * cos[lane] + over_cos[lane] * sin[lane];
                    over_cos[lane] = over_cos[lane] * cos[lane] - over_sin[lane] * sin[lane];
                    over_sin[lane] = next_sin;
                }
            }
            for (sample, sum) in samples.iter_mut().zip(sum) {
                *sample = sum;
            }
        }
        tape
    }

    /// Something struck once: each of its pitches dying away.
    pub(crate) fn ring(seconds: f32, modes: &[Mode]) -> Self {
        Self::of(seconds, |t| {
            // Nothing starts with a click of its own.
            let start = (t * 4_000.0).min(1.0);
            modes
                .iter()
                .map(|(hz, dies_s, loud)| (TAU * hz * t).sin() * (-t / dies_s).exp() * loud)
                .sum::<f32>()
                * start
        })
    }

    /// A voice with no words: a throat at `pitch` hertz through a mouth that
    /// moves from one shape to another, with a share of `breath`.
    pub(crate) fn voice(
        seconds: f32,
        pitch: impl Fn(f32) -> f32,
        mouths: (Mouth, Mouth),
        breath: f32,
        seed: u64,
    ) -> Self {
        // A throat opens and snaps shut: many overtones, each weaker.
        let throat: Vec<f32> = (1..=24).map(|over| 1.0 / (over as f32).powf(1.1)).collect();
        let mut source = Self::tone(seconds, pitch, &throat);
        source = source.with(&Self::noise(seconds, seed).high(800.0), breath);
        let length = seconds.max(1e-3);
        let through = |mouth: Mouth| {
            let mut out = Self::blank(seconds);
            for (peak, loud) in mouth.into_iter().zip([1.0, 0.7, 0.35]) {
                out = out.with(&source.clone().band(peak, peak / 110.0), loud);
            }
            out
        };
        let (from, to) = (through(mouths.0), through(mouths.1));
        from.shaped(|t| 1.0 - t / length)
            .with(&to.shaped(|t| t / length), 1.0)
    }

    /// How long it is, in seconds.
    pub(crate) fn seconds(&self) -> f32 {
        self.0.len() as f32 / RATE
    }

    fn filtered(mut self, lets: Lets, hz: f32, q: f32) -> Self {
        let [b0, b1, b2, a1, a2] = biquad(lets, hz, q);
        let (mut s1, mut s2) = (0.0, 0.0);
        for sample in &mut self.0 {
            let x = *sample;
            let y = b0 * x + s1;
            s1 = b1 * x - a1 * y + s2;
            s2 = b2 * x - a2 * y;
            *sample = y;
        }
        self
    }

    /// Without what is higher than this.
    pub(crate) fn low(self, hz: f32) -> Self {
        self.filtered(Lets::Low, hz, 0.707)
    }

    /// Without what is lower than this.
    pub(crate) fn high(self, hz: f32) -> Self {
        self.filtered(Lets::High, hz, 0.707)
    }

    /// Only what is near this pitch: the higher `q`, the nearer.
    pub(crate) fn band(self, hz: f32, q: f32) -> Self {
        self.filtered(Lets::Band, hz, q)
    }

    /// Only what is near a pitch that moves, in hertz at each second.
    pub(crate) fn sweeping(mut self, hz: impl Fn(f32) -> f32, q: f32) -> Self {
        // A state variable filter, which can be moved without clicking.
        let (mut low, mut band) = (0.0_f32, 0.0_f32);
        let damp = 1.0 / q.max(0.3);
        for (at, sample) in self.0.iter_mut().enumerate() {
            let f = 2.0 * (PI * hz(at as f32 / RATE).clamp(10.0, RATE * 0.16) / RATE).sin();
            low += f * band;
            let high = *sample - low - damp * band;
            band += f * high;
            *sample = band * damp;
        }
        self
    }

    /// As loud as `gain` says at each second.
    pub(crate) fn shaped(mut self, gain: impl Fn(f32) -> f32) -> Self {
        for (at, sample) in self.0.iter_mut().enumerate() {
            *sample *= gain(at as f32 / RATE);
        }
        self
    }

    /// Rising over some seconds and then dying to a third over some more.
    pub(crate) fn struck(self, rises_s: f32, dies_s: f32) -> Self {
        self.shaped(|t| {
            if t < rises_s {
                t / rises_s
            } else {
                (-(t - rises_s) / dies_s).exp()
            }
        })
    }

    /// With another laid over it from the start.
    pub(crate) fn with(self, other: &Self, gain: f32) -> Self {
        self.with_at(other, 0.0, gain)
    }

    /// With another laid over it from some second on. What runs past the end
    /// is cut.
    pub(crate) fn with_at(mut self, other: &Self, at_s: f32, gain: f32) -> Self {
        for (sample, more) in self.0.iter_mut().skip(count(at_s)).zip(&other.0) {
            *sample += more * gain;
        }
        self
    }

    /// With another laid over it from some second on; what runs past the end
    /// goes on from the start, as it must on a loop.
    pub(crate) fn round(mut self, other: &Self, at_s: f32, gain: f32) -> Self {
        let length = self.0.len();
        if length > 0 {
            let from = count(at_s);
            for (at, more) in other.0.iter().enumerate() {
                self.0[(from + at) % length] += more * gain;
            }
        }
        self
    }

    /// With its last seconds blended into its first, so that it can go round
    /// and round without a seam. It is that much shorter.
    pub(crate) fn seamless(mut self, blend_s: f32) -> Self {
        let blend = count(blend_s).min(self.0.len() / 2);
        let length = self.0.len() - blend;
        for at in 0..blend {
            // Of noise, what adds up is power.
            let (out, into) = (PI * 0.5 * at as f32 / blend as f32).sin_cos();
            self.0[at] = self.0[at] * out + self.0[length + at] * into;
        }
        self.0.truncate(length);
        self
    }

    /// Driven hard, so that its peaks round off and grow overtones.
    pub(crate) fn driven(mut self, gain: f32) -> Self {
        for sample in &mut self.0 {
            *sample = (*sample * gain).tanh();
        }
        self
    }

    /// Fades the first and the last few milliseconds, so that a sound that
    /// is played once neither starts nor ends with a click.
    pub(crate) fn trimmed(mut self) -> Self {
        let (into, out) = (count(0.001), count(0.012));
        let length = self.0.len();
        for (at, sample) in self.0.iter_mut().enumerate() {
            let from_end = length - 1 - at;
            if at < into {
                *sample *= at as f32 / into as f32;
            }
            if from_end < out {
                *sample *= from_end as f32 / out as f32;
            }
        }
        self
    }

    /// The loudest it is over any twentieth of a second, as a share of full
    /// scale.
    fn loudest(&self) -> f32 {
        let window = count(0.05).min(self.0.len()).max(1);
        self.0
            .chunks(window)
            .map(|part| part.iter().map(|one| one * one).sum::<f32>() / window as f32)
            .fold(0.0, f32::max)
            .sqrt()
    }

    /// The samples, brought to the level every sound is kept at: `loudest`
    /// as a share of full scale, unless its peaks would not fit.
    pub(crate) fn kept(self, loudest: f32) -> Vec<f32> {
        let mean = self.0.iter().sum::<f32>() / self.0.len().max(1) as f32;
        let peak = self
            .0
            .iter()
            .map(|one| (one - mean).abs())
            .fold(0.0, f32::max);
        let gain = (loudest / self.loudest().max(1e-6)).min(0.95 / peak.max(1e-6));
        self.0.iter().map(|one| (one - mean) * gain).collect()
    }
}

/// Happenings that come at random, `each_s` a second on average, over some
/// seconds: when each is, and a number from 0 to 1 to make it with.
pub(crate) fn scattered(seconds: f32, each_s: f32, seed: u64) -> Vec<(f32, f32)> {
    let mut rng = SeededRng::new(seed);
    let many = (seconds * each_s).round() as usize;
    (0..many)
        .map(|_| {
            (
                rng.range(0.0, f64::from(seconds)) as f32,
                rng.next_f64() as f32,
            )
        })
        .collect()
}

/// A slow wandering between 0 and 1 that is back where it began after
/// `round_s` seconds: `quick` is how many times it goes up and down.
pub(crate) fn wander(t: f32, round_s: f32, quick: f32, seed: u64) -> f32 {
    let turn = TAU * t / round_s.max(1e-3);
    let start = (seed % 97) as f32 * 0.7;
    let (a, b, c) = (quick.max(1.0), (quick * 1.6).ceil(), (quick * 2.7).ceil());
    0.5 + 0.22 * (turn * a.round() + start).sin()
        + 0.17 * (turn * b + start * 2.1).sin()
        + 0.11 * (turn * c + start * 3.7).sin()
}
