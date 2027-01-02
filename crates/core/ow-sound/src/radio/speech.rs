//! A speaking voice, worked out from how a mouth is shaped for each sound of
//! speech.
//!
//! A throat's buzz, or breath, goes through five resonances one after the
//! other. Where the first three are is what makes one vowel another; hisses
//! and bursts are laid beside them. It is a plain voice, and it is only ever
//! heard from a car's loudspeaker.

use super::RADIO_HZ;
use ow_math::SeededRng;
use std::f32::consts::{PI, TAU};

const RATE: f32 = RADIO_HZ as f32;
/// How often the mouth's shape is worked out again, in samples: about every
/// two thousandths of a second.
const SHAPED_EVERY: u32 = 48;
/// How long the mouth takes to go from one shape to the next, in seconds.
const GLIDES_S: f32 = 0.055;
/// How much longer a stressed sound is held and how much higher it is.
const STRESS_LONGER: f32 = 1.3;
const STRESS_HIGHER: f32 = 1.13;
/// How much the voice sinks over each phrase, as a share of its pitch.
const SINKS: f32 = 0.2;
/// The pause at a comma and at the end of a sentence, in seconds.
const COMMA_S: f32 = 0.16;
const STOP_S: f32 = 0.42;
/// The resonances above the three that move, in hertz, and how wide each of
/// the five is, in hertz.
const HIGHER_HZ: [f32; 2] = [3_600.0, 4_700.0];
const WIDTHS_HZ: [f32; 5] = [70.0, 95.0, 140.0, 240.0, 320.0];

/// Whose voice it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Voice {
    /// How high it is, in hertz.
    pub(crate) pitch_hz: f32,
    /// How much shorter the way from throat to lips is than a tall man's:
    /// every resonance is this much higher.
    pub(crate) smaller: f32,
    /// How fast they speak: 1 is unhurried.
    pub(crate) pace: f32,
    /// How much louder they are made: a low voice has fewer pulses to it.
    pub(crate) loud: f32,
}

/// One held shape of a mouth.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Shape {
    /// The three resonances that move, in hertz.
    peaks_hz: [f32; 3],
    /// How much buzz and how much breath goes through them, 0 to 1.
    buzz: f32,
    breath: f32,
    /// A hiss made at the teeth or lips: how loud, where in hertz, and how
    /// narrow.
    hiss: (f32, f32, f32),
    /// How long it is held, in seconds.
    held_s: f32,
}

const NO_HISS: (f32, f32, f32) = (0.0, 4_000.0, 1.0);

const fn vowel(a: f32, b: f32, c: f32, held_s: f32) -> Shape {
    Shape {
        peaks_hz: [a, b, c],
        buzz: 1.0,
        breath: 0.02,
        hiss: NO_HISS,
        held_s,
    }
}

const fn soft(a: f32, b: f32, c: f32, buzz: f32, held_s: f32) -> Shape {
    Shape {
        buzz,
        ..vowel(a, b, c, held_s)
    }
}

const fn hiss(buzz: f32, loud: f32, hz: f32, q: f32, held_s: f32) -> Shape {
    Shape {
        peaks_hz: [300.0, 1_700.0, 2_600.0],
        buzz,
        breath: 0.0,
        hiss: (loud, hz, q),
        held_s,
    }
}

const fn shut(buzz: f32, b: f32, held_s: f32) -> Shape {
    Shape {
        peaks_hz: [220.0, b, 2_500.0],
        buzz,
        breath: 0.0,
        hiss: NO_HISS,
        held_s,
    }
}

/// The breath that follows a burst, through a mouth on its way to a vowel.
const fn puff(b: f32, held_s: f32) -> Shape {
    Shape {
        peaks_hz: [500.0, b, 2_500.0],
        buzz: 0.0,
        breath: 0.5,
        hiss: NO_HISS,
        held_s,
    }
}

/// The shapes each sound of speech goes through, by its usual two letters.
fn shapes(sound: &str) -> Option<&'static [Shape]> {
    Some(match sound {
        "AA" => const { &[vowel(730.0, 1_090.0, 2_440.0, 0.14)] },
        "AE" => const { &[vowel(670.0, 1_760.0, 2_450.0, 0.14)] },
        "AH" => const { &[vowel(620.0, 1_200.0, 2_400.0, 0.085)] },
        "AX" => const { &[vowel(500.0, 1_450.0, 2_450.0, 0.055)] },
        "AO" => const { &[vowel(580.0, 880.0, 2_420.0, 0.14)] },
        "EH" => const { &[vowel(540.0, 1_840.0, 2_500.0, 0.10)] },
        "ER" => const { &[vowel(480.0, 1_320.0, 1_660.0, 0.13)] },
        "IH" => const { &[vowel(400.0, 1_980.0, 2_560.0, 0.075)] },
        "IY" => const { &[vowel(285.0, 2_280.0, 3_000.0, 0.12)] },
        "UH" => const { &[vowel(450.0, 1_050.0, 2_250.0, 0.08)] },
        "UW" => const { &[vowel(310.0, 920.0, 2_250.0, 0.12)] },
        "AW" => {
            const {
                &[
                    vowel(730.0, 1_250.0, 2_450.0, 0.10),
                    vowel(420.0, 900.0, 2_300.0, 0.08),
                ]
            }
        }
        "AY" => {
            const {
                &[
                    vowel(730.0, 1_180.0, 2_450.0, 0.10),
                    vowel(380.0, 2_050.0, 2_600.0, 0.08),
                ]
            }
        }
        "EY" => {
            const {
                &[
                    vowel(500.0, 1_850.0, 2_500.0, 0.08),
                    vowel(320.0, 2_200.0, 2_750.0, 0.07),
                ]
            }
        }
        "OW" => {
            const {
                &[
                    vowel(520.0, 1_000.0, 2_350.0, 0.09),
                    vowel(360.0, 820.0, 2_300.0, 0.07),
                ]
            }
        }
        "OY" => {
            const {
                &[
                    vowel(540.0, 860.0, 2_400.0, 0.10),
                    vowel(380.0, 1_980.0, 2_550.0, 0.08),
                ]
            }
        }
        "W" => const { &[soft(300.0, 650.0, 2_200.0, 0.7, 0.06)] },
        "Y" => const { &[soft(270.0, 2_250.0, 3_000.0, 0.7, 0.05)] },
        "R" => const { &[soft(330.0, 1_120.0, 1_500.0, 0.8, 0.065)] },
        "L" => const { &[soft(350.0, 1_050.0, 2_800.0, 0.7, 0.065)] },
        "M" => const { &[soft(260.0, 1_000.0, 2_200.0, 0.45, 0.075)] },
        "N" => const { &[soft(260.0, 1_600.0, 2_600.0, 0.45, 0.065)] },
        "NG" => const { &[soft(260.0, 2_000.0, 2_700.0, 0.45, 0.075)] },
        "HH" => const { &[puff(1_500.0, 0.06)] },
        "S" => const { &[hiss(0.0, 0.42, 6_400.0, 1.6, 0.10)] },
        "Z" => const { &[hiss(0.35, 0.24, 6_200.0, 1.6, 0.075)] },
        "SH" => const { &[hiss(0.0, 0.42, 2_900.0, 1.6, 0.10)] },
        "F" => const { &[hiss(0.0, 0.11, 6_000.0, 0.4, 0.09)] },
        "V" => const { &[hiss(0.5, 0.05, 5_500.0, 0.4, 0.055)] },
        "TH" => const { &[hiss(0.0, 0.09, 5_500.0, 0.4, 0.085)] },
        "DH" => {
            const {
                &[Shape {
                    peaks_hz: [280.0, 1_350.0, 2_600.0],
                    ..hiss(0.55, 0.03, 5_000.0, 0.4, 0.045)
                }]
            }
        }
        "P" => {
            const {
                &[
                    shut(0.0, 900.0, 0.065),
                    hiss(0.0, 0.18, 1_100.0, 0.5, 0.010),
                    puff(1_000.0, 0.035),
                ]
            }
        }
        "T" => {
            const {
                &[
                    shut(0.0, 1_750.0, 0.05),
                    hiss(0.0, 0.40, 4_600.0, 0.8, 0.014),
                    puff(1_800.0, 0.035),
                ]
            }
        }
        "K" => {
            const {
                &[
                    shut(0.0, 1_900.0, 0.055),
                    hiss(0.0, 0.40, 2_000.0, 1.6, 0.018),
                    puff(1_700.0, 0.035),
                ]
            }
        }
        "B" => const { &[shut(0.22, 800.0, 0.055), hiss(0.3, 0.08, 900.0, 0.5, 0.007)] },
        "D" => {
            const {
                &[
                    shut(0.22, 1_750.0, 0.045),
                    hiss(0.3, 0.18, 4_200.0, 0.8, 0.009),
                ]
            }
        }
        "G" => {
            const {
                &[
                    shut(0.22, 2_000.0, 0.05),
                    hiss(0.3, 0.18, 2_000.0, 1.6, 0.012),
                ]
            }
        }
        "CH" => {
            const {
                &[
                    shut(0.0, 1_800.0, 0.05),
                    hiss(0.0, 0.42, 3_000.0, 1.4, 0.075),
                ]
            }
        }
        "JH" => {
            const {
                &[
                    shut(0.22, 1_800.0, 0.045),
                    hiss(0.35, 0.28, 3_000.0, 1.4, 0.05),
                ]
            }
        }
        _ => return None,
    })
}

/// Whether some letters name a sound of speech or a pause.
#[cfg(test)]
pub(crate) fn is_sound(letters: &str) -> bool {
    matches!(letters, "," | ".") || shapes(letters.trim_end_matches('1')).is_some()
}

/// A shape in its place in what is said.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Step {
    shape: Shape,
    until_s: f32,
    pitch_hz: f32,
}

/// One resonance.
#[derive(Debug, Clone, Copy, Default)]
struct Peak {
    a: f32,
    b: f32,
    c: f32,
    before: [f32; 2],
}

impl Peak {
    fn set(&mut self, hz: f32, width_hz: f32) {
        let r = (-PI * width_hz / RATE).exp();
        self.c = -r * r;
        self.b = 2.0 * r * (TAU * hz.min(RATE * 0.47) / RATE).cos();
        self.a = 1.0 - self.b - self.c;
    }

    fn pass(&mut self, x: f32) -> f32 {
        let y = self.a * x + self.b * self.before[0] + self.c * self.before[1];
        self.before = [y, self.before[0]];
        y
    }
}

/// What lets one band of noise through.
#[derive(Debug, Clone, Copy, Default)]
struct Hiss {
    low: f32,
    band: f32,
}

impl Hiss {
    fn pass(&mut self, x: f32, hz: f32, q: f32) -> f32 {
        // Two half steps keep it steady up to the highest hiss.
        let f = (PI * hz / (RATE * 2.0)).sin() * 2.0;
        let damp = (1.0 / q).min(1.6);
        for _ in 0..2 {
            self.low += f * self.band;
            let high = x - self.low - damp * self.band;
            self.band += f * high;
        }
        self.band * damp
    }
}

/// Someone saying something, a sample at a time.
#[derive(Debug, Clone)]
pub(crate) struct Speaker {
    steps: Vec<Step>,
    at: usize,
    sample: u32,
    voice: Voice,
    now: Shape,
    pitch_hz: f32,
    turn: f32,
    peaks: [Peak; 5],
    hiss: Hiss,
    /// What the lips lose of low sounds: the sample before.
    lips: f32,
    slope: f32,
    rng: SeededRng,
}

impl Speaker {
    /// Gets ready to say sounds given by their letters, each followed by a
    /// space. `1` after one stresses it, `,` and `.` are pauses.
    pub(crate) fn new(voice: Voice, sounds: &str, seed: u64) -> Self {
        let silent = shut(0.0, 1_500.0, 0.05);
        let mut steps = vec![Step {
            shape: silent,
            until_s: silent.held_s,
            pitch_hz: voice.pitch_hz,
        }];
        let mut until_s = silent.held_s;
        for phrase in sounds.split_inclusive(['.', ',']) {
            let many = phrase.split_whitespace().count().max(1) as f32;
            for (index, letters) in phrase.split_whitespace().enumerate() {
                let pause_s = match letters {
                    "," => Some(COMMA_S),
                    "." => Some(STOP_S),
                    _ => None,
                };
                let sinks = 1.08 - SINKS * index as f32 / many;
                let is_stressed = letters.ends_with('1');
                let (longer, higher) = if is_stressed {
                    (STRESS_LONGER, STRESS_HIGHER)
                } else {
                    (1.0, 1.0)
                };
                // The last sounds of a phrase are drawn out.
                let ends = if index as f32 > many - 4.0 { 1.25 } else { 1.0 };
                let pause;
                let list = if let Some(pause_s) = pause_s {
                    pause = [Shape {
                        held_s: pause_s,
                        ..silent
                    }];
                    &pause[..]
                } else {
                    shapes(letters.trim_end_matches('1')).unwrap_or(&[])
                };
                for shape in list {
                    let is_vowel = shape.buzz >= 1.0;
                    let stretch = if is_vowel { longer * ends } else { 1.0 };
                    until_s += shape.held_s * stretch / voice.pace.max(0.3);
                    steps.push(Step {
                        shape: *shape,
                        until_s,
                        pitch_hz: voice.pitch_hz * sinks * higher,
                    });
                }
            }
        }
        Self {
            steps,
            at: 0,
            sample: 0,
            voice,
            now: silent,
            pitch_hz: voice.pitch_hz,
            turn: 0.0,
            peaks: [Peak::default(); 5],
            hiss: Hiss::default(),
            lips: 0.0,
            slope: 0.0,
            rng: SeededRng::new(seed),
        }
    }

    /// How long it takes to say, in seconds.
    #[cfg(test)]
    pub(crate) fn seconds(&self) -> f32 {
        self.steps.last().map_or(0.0, |step| step.until_s)
    }

    /// Moves the mouth towards the shape it is to have next.
    fn shape(&mut self, step: Step) {
        let passed_s = SHAPED_EVERY as f32 / RATE;
        // Lips and tongue are slower than the throat, and a burst is sudden.
        let slow = 1.0 - (-passed_s * 3.2 / GLIDES_S).exp();
        let quick = 1.0 - (-passed_s / 0.006).exp();
        let sudden = 1.0 - (-passed_s / 0.002).exp();
        let to = step.shape;
        for (now, to) in self.now.peaks_hz.iter_mut().zip(to.peaks_hz) {
            *now += (to - *now) * slow;
        }
        self.now.buzz += (to.buzz - self.now.buzz) * quick;
        self.now.breath += (to.breath - self.now.breath) * quick;
        self.now.hiss = (
            self.now.hiss.0
                + (to.hiss.0 - self.now.hiss.0) * if to.hiss.0 > 0.0 { sudden } else { quick },
            if to.hiss.0 > 0.0 {
                to.hiss.1
            } else {
                self.now.hiss.1
            },
            if to.hiss.0 > 0.0 {
                to.hiss.2
            } else {
                self.now.hiss.2
            },
        );
        self.pitch_hz += (step.pitch_hz - self.pitch_hz) * slow * 0.5;
        let hz = self.now.peaks_hz;
        for (peak, (hz, width)) in self
            .peaks
            .iter_mut()
            .zip(hz.into_iter().chain(HIGHER_HZ).zip(WIDTHS_HZ))
        {
            peak.set(hz * self.voice.smaller, width);
        }
    }
}

impl Iterator for Speaker {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let now_s = self.sample as f32 / RATE;
        while self.steps.get(self.at)?.until_s < now_s {
            self.at += 1;
        }
        if self.sample.is_multiple_of(SHAPED_EVERY) {
            self.shape(*self.steps.get(self.at)?);
        }
        self.sample += 1;
        self.turn = (self.turn + self.pitch_hz / RATE).fract();
        // The throat opens slowly, shuts fast, and rests.
        let flow = if self.turn < 0.42 {
            0.5 - 0.5 * (PI * self.turn / 0.42).cos()
        } else if self.turn < 0.58 {
            (PI * 0.5 * (self.turn - 0.42) / 0.16).cos()
        } else {
            0.0
        };
        let noise = self.rng.range(-1.0, 1.0) as f32;
        let buzz = (flow - self.slope) * 9.0;
        self.slope = flow;
        let mut mouth = buzz * self.now.buzz + noise * self.now.breath * 0.22;
        for peak in &mut self.peaks {
            mouth = peak.pass(mouth);
        }
        let (loud, hz, q) = self.now.hiss;
        let hiss = self.hiss.pass(noise, hz, q) * loud;
        let out = mouth - 0.35 * self.lips;
        self.lips = mouth;
        Some((out * 0.55 + hiss) * self.voice.loud)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEAKS: Voice = Voice {
        pitch_hz: 115.0,
        smaller: 1.0,
        pace: 1.0,
        loud: 1.6,
    };

    fn level(samples: &[f32]) -> f32 {
        (samples.iter().map(|one| one * one).sum::<f32>() / samples.len().max(1) as f32).sqrt()
    }

    #[test]
    fn a_voice_speaks_and_then_stops() {
        let speaker = Speaker::new(SPEAKS, "HH EH L OW1 . ", 1);
        let seconds = speaker.seconds();
        let said: Vec<f32> = speaker.collect();
        assert!((said.len() as f32 / RATE - seconds).abs() < 0.01);
        assert!(level(&said[..said.len() / 2]) > 0.03);
        assert!(level(&said[said.len() - 2_400..]) < 0.005);
        assert!(said.iter().all(|one| one.abs() < 1.5));
    }

    #[test]
    fn vowels_differ_by_where_they_ring() {
        // "ee" has its second peak high and "oo" has it low.
        let share_high = |sounds: &str| {
            let said: Vec<f32> = Speaker::new(SPEAKS, sounds, 1).skip(3_000).collect();
            let steep: Vec<f32> = said
                .windows(3)
                .map(|three| three[2] - 2.0 * three[1] + three[0])
                .collect();
            level(&steep) / level(&said)
        };
        assert!(share_high("IY1 IY1 ") > 1.5 * share_high("UW1 UW1 "));
    }

    #[test]
    fn an_unknown_sound_is_passed_over() {
        assert!(!is_sound("QQ") && is_sound("SH") && is_sound("AY1") && is_sound(","));
        let known = Speaker::new(SPEAKS, "AA ", 1).seconds();
        assert!((Speaker::new(SPEAKS, "QQ AA ", 1).seconds() - known).abs() < 0.03);
    }
}
