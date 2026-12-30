//! The instruments of the radio.
//!
//! Each is a function of how long ago its note began, with no memory of its
//! own. So a song can be joined at any moment, by anyone, and is the same.

use super::RADIO_HZ;
use std::f32::consts::TAU;
use std::sync::OnceLock;

const RATE: f32 = RADIO_HZ as f32;
/// The samples of one turn of a kept wave.
const TURN: usize = 1_024;

/// What plays a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tone {
    /// A bright guitar with a shaking amplifier.
    Twang,
    /// A guitar damped with the side of the hand.
    Chop,
    /// A guitar with no amplifier, picked with the fingers.
    Gut,
    /// An electric piano.
    Keys,
    /// Bars struck with soft mallets.
    Vibes,
    /// Reeds: an accordion.
    Reeds,
    /// Three strings of a synthesiser a little apart.
    Saws,
    /// The same, slow to come and go.
    Pad,
    /// A bass guitar, and a double bass that is plucked.
    Bass,
    Upright,
    Kick,
    Snare,
    /// Brushes on a snare drum.
    Brush,
    Clap,
    /// A cymbal closed, let ring, and ridden.
    Hat,
    OpenHat,
    Ride,
    /// A metal tube that is scraped.
    Scraper,
    /// A drum struck by hand.
    Conga,
}

/// One note of a song.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Note {
    pub(super) tone: Tone,
    /// The sample it begins at, counted from the start of the slot.
    pub(super) from: u64,
    /// How long it is held, in seconds.
    pub(super) held_s: f32,
    pub(super) hz: f32,
    /// 0 to 1.
    pub(super) loud: f32,
}

/// Waves that are looked up, since a sine is slow to work out.
pub(super) struct Waves {
    sine: Vec<f32>,
    /// Every overtone, each weaker than the last: many for low notes, few
    /// for high ones, which have no room for more.
    saw: [Vec<f32>; 2],
    /// Mostly the odd overtones, as a reed has.
    reed: [Vec<f32>; 2],
}

/// Above this pitch the waves with few overtones are used, in hertz.
const FEW_FROM_HZ: f32 = 620.0;

fn look_up(wave: &[f32], turns: f32) -> f32 {
    // What is over a whole turn, as `rem_euclid` has it, which is slow. No song lasts for more
    // turns than an `i32` counts.
    let part = turns - turns as i32 as f32;
    let part = if part < 0.0 { part + 1.0 } else { part };
    let at = part * TURN as f32;
    let index = at as usize;
    let along = at - index as f32;
    let a = wave.get(index % TURN).copied().unwrap_or(0.0);
    let b = wave.get((index + 1) % TURN).copied().unwrap_or(0.0);
    a + (b - a) * along
}

impl Waves {
    /// The waves, which every radio looks up. They are worked out for the
    /// first one that is tuned.
    pub(super) fn shared() -> &'static Self {
        static WAVES: OnceLock<Waves> = OnceLock::new();
        WAVES.get_or_init(Self::new)
    }

    fn new() -> Self {
        let sum = |loud: &dyn Fn(u32) -> f32, many: u32| -> Vec<f32> {
            let louds: Vec<(f32, f32)> = (1..=many).map(|over| (over as f32, loud(over))).collect();
            (0..TURN)
                .map(|at| {
                    let turn = TAU * at as f32 / TURN as f32;
                    louds
                        .iter()
                        .map(|(over, loud)| loud * (turn * over).sin())
                        .sum()
                })
                .collect()
        };
        let saw = |over: u32| 0.6 / over as f32;
        let reed = |over: u32| {
            let even = if over.is_multiple_of(2) { 0.45 } else { 1.0 };
            0.55 * even / (over as f32).powf(0.85)
        };
        Self {
            sine: sum(&|_| 1.0, 1),
            saw: [sum(&saw, 16), sum(&saw, 5)],
            reed: [sum(&reed, 16), sum(&reed, 5)],
        }
    }

    fn sine(&self, turns: f32) -> f32 {
        look_up(&self.sine, turns)
    }

    fn rich(waves: &[Vec<f32>; 2], hz: f32) -> &[f32] {
        let [many, few] = waves;
        if hz < FEW_FROM_HZ { many } else { few }
    }
}

/// Noise that is the same each time: a number from -1 to 1 for each sample.
fn hiss(at: u64) -> f32 {
    let mut mixed = at
        .wrapping_add(0x9e37_79b9)
        .wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed ^= mixed >> 27;
    mixed = mixed.wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^= mixed >> 31;
    (mixed >> 40) as f32 / (1_u64 << 23) as f32 - 1.0
}

/// Noise with little that is low in it.
fn thin_hiss(at: u64) -> f32 {
    (hiss(at) - 1.4 * hiss(at + 1) + 0.6 * hiss(at + 2)) * 0.5
}

/// Rises in `rises_s`, then dies to a third every `dies_s`.
fn dying(t: f32, rises_s: f32, dies_s: f32) -> f32 {
    (t / rises_s).min(1.0) * (-t / dies_s).exp()
}

impl Note {
    /// How long it is let go for after it is held, in seconds.
    fn rings_s(&self) -> f32 {
        match self.tone {
            Tone::Twang | Tone::Upright | Tone::Bass => 0.08,
            Tone::Keys | Tone::Gut => 0.22,
            Tone::Vibes => 0.7,
            Tone::Pad => 0.5,
            Tone::Chop | Tone::Reeds | Tone::Saws => 0.05,
            _ => 0.0,
        }
    }

    /// The sample after its last.
    pub(super) fn until(&self) -> u64 {
        self.from + ((self.held_s + self.rings_s()) * RATE) as u64
    }

    /// Adds it to a stretch of the song that begins at sample `at`.
    pub(super) fn play(&self, waves: &Waves, at: u64, out: &mut [f32]) {
        let skip = self.from.saturating_sub(at) as usize;
        let until = self.until().saturating_sub(at) as usize;
        let until = until.min(out.len());
        let Some(out) = out.get_mut(skip..until) else {
            return;
        };
        let began = (at + skip as u64).saturating_sub(self.from);
        let rings_s = self.rings_s().max(0.004);
        let whole_s = self.held_s + self.rings_s();
        for (index, sample) in out.iter_mut().enumerate() {
            let age = began + index as u64;
            let t = age as f32 / RATE;
            let let_go = ((whole_s - t) / rings_s).clamp(0.0, 1.0);
            *sample += self.sample(waves, age, t) * self.loud * let_go;
        }
    }

    fn sample(&self, waves: &Waves, age: u64, t: f32) -> f32 {
        let hz = self.hz;
        let turns = hz * t;
        match self.tone {
            Tone::Twang => {
                let bright = 2.4 * (-t / 0.18).exp() + 0.5;
                let shakes = 0.78 + 0.22 * waves.sine(t * 6.2);
                let string = waves.sine(turns + bright * 0.16 * waves.sine(turns * 2.0))
                    + 0.35 * waves.sine(turns * 3.0) * (-t / 0.12).exp();
                string * shakes * dying(t, 0.003, 0.9)
            }
            Tone::Chop => {
                let string = waves.sine(turns + 0.3 * (-t / 0.03).exp() * waves.sine(turns));
                string * dying(t, 0.002, 0.07)
            }
            Tone::Gut => {
                // The higher an overtone the sooner it dies, and the box
                // hums under the lowest.
                let over = |many: f32, loud: f32, dies_s: f32| {
                    loud * waves.sine(turns * many) * (-t / dies_s).exp()
                };
                let string = over(1.0, 0.8, 1.3)
                    + over(2.0, 0.42, 0.7)
                    + over(3.0, 0.26, 0.4)
                    + over(4.0, 0.13, 0.22)
                    + over(5.0, 0.09, 0.14)
                    + over(7.0, 0.05, 0.08);
                string * (t / 0.002).min(1.0) + hiss(age) * 0.08 * (-t / 0.004).exp()
            }
            Tone::Keys => {
                let tine = 0.10 * (-t / 0.05).exp() * waves.sine(turns * 14.0);
                let body = 0.28 * (-t / 0.7).exp() + 0.05;
                waves.sine(turns + body * waves.sine(turns) + tine) * dying(t, 0.004, 1.1)
            }
            Tone::Vibes => {
                let turns_in_tube = 0.82 + 0.18 * waves.sine(t * 5.0);
                let bar = waves.sine(turns) + 0.3 * waves.sine(turns * 4.0) * (-t / 0.2).exp();
                bar * turns_in_tube * dying(t, 0.003, 1.2)
            }
            Tone::Reeds => {
                // Two reeds a little apart beat against each other.
                let wave = Waves::rich(&waves.reed, hz);
                let beats = look_up(wave, turns * 1.004) + look_up(wave, turns * 0.997);
                beats * 0.5 * (t / 0.02).min(1.0)
            }
            Tone::Saws | Tone::Pad => {
                let wave = Waves::rich(&waves.saw, hz);
                let three = look_up(wave, turns)
                    + look_up(wave, turns * 1.006 + 0.3)
                    + look_up(wave, turns * 0.994 + 0.6);
                if self.tone == Tone::Pad {
                    three * 0.35 * (t / 0.35).min(1.0)
                } else {
                    three * 0.45 * dying(t, 0.004, 0.28)
                }
            }
            Tone::Bass => {
                let growl = 0.22 * (-t / 0.15).exp() + 0.06;
                waves.sine(turns + growl * waves.sine(turns)) * 0.75 * dying(t, 0.005, 1.0)
            }
            Tone::Upright => {
                let finger = 0.3 * (-t / 0.05).exp() + 0.08;
                let string =
                    waves.sine(turns + finger * waves.sine(turns)) + 0.25 * waves.sine(turns * 2.0);
                string * 0.65 * dying(t, 0.008, 0.45)
            }
            Tone::Kick => {
                // The skin is tightest as it is struck.
                let turns = 48.0 * t + 5.0 * (1.0 - (-t / 0.028).exp());
                waves.sine(turns) * dying(t, 0.001, 0.11) + hiss(age) * 0.25 * (-t / 0.003).exp()
            }
            Tone::Snare => {
                let skin = waves.sine(190.0 * t) * 0.5 * (-t / 0.05).exp();
                skin + thin_hiss(age) * 0.75 * dying(t, 0.001, 0.075)
            }
            Tone::Brush => thin_hiss(age) * 0.6 * dying(t, 0.03, 0.09),
            Tone::Clap => {
                // Several hands, not quite together.
                let first = (t * 90.0).fract() / 90.0;
                let apart = if t < 0.033 { first } else { t - 0.033 };
                (thin_hiss(age) + 0.5 * hiss(age / 3)) * 0.6 * (-apart / 0.045).exp()
            }
            Tone::Hat => thin_hiss(age) * 0.7 * (-t / 0.022).exp(),
            Tone::OpenHat => thin_hiss(age) * 0.6 * (-t / 0.12).exp(),
            Tone::Ride => {
                let metal =
                    waves.sine(3_170.0 * t) + waves.sine(4_270.0 * t) + waves.sine(5_890.0 * t);
                metal * 0.10 * (-t / 0.25).exp() + thin_hiss(age) * 0.4 * (-t / 0.09).exp()
            }
            Tone::Scraper => {
                let ridge = 0.5 + 0.5 * waves.sine(t * 95.0);
                let along = t / self.held_s.max(0.01);
                thin_hiss(age) * ridge * (0.4 + 0.6 * along) * (1.0 - along).max(0.0).sqrt()
            }
            Tone::Conga => {
                let turns = hz * t + 0.6 * (1.0 - (-t / 0.02).exp());
                waves.sine(turns) * dying(t, 0.001, 0.10) + hiss(age) * 0.2 * (-t / 0.005).exp()
            }
        }
    }
}
