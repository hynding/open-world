//! The instruments of the radio.
//!
//! Each is a function of how long ago its note began, with no memory of its
//! own. So a song can be joined at any moment, by anyone, and is the same.

use super::RADIO_HZ;
use std::f32::consts::TAU;
use std::sync::OnceLock;

const RATE: f32 = RADIO_HZ as f32;
/// The samples of one turn of a kept wave.
pub(crate) const TURN: usize = 1_024;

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

/// One turn of a wave, and its first sample again.
pub(crate) type Wave = [f32; TURN + 1];

/// Waves that are looked up, since a sine is slow to work out.
pub(super) struct Waves {
    sine: Wave,
    /// Every overtone, each weaker than the last: many for low notes, few
    /// for high ones, which have no room for more.
    saw: [Wave; 2],
    /// Mostly the odd overtones, as a reed has.
    reed: [Wave; 2],
}

/// Above this pitch the waves with few overtones are used, in hertz.
const FEW_FROM_HZ: f32 = 620.0;

pub(crate) fn look_up(wave: &Wave, turns: f32) -> f32 {
    // What is over a whole turn, as `rem_euclid` has it, which is slow. No song lasts for more
    // turns than an `i32` counts.
    let part = turns - turns as i32 as f32;
    let part = if part < 0.0 { part + 1.0 } else { part };
    let at = part * TURN as f32;
    let index = at as i32;
    let along = at - index as f32;
    let index = index as usize % TURN;
    let a = wave.get(index).copied().unwrap_or(0.0);
    let b = wave.get(index + 1).copied().unwrap_or(0.0);
    a + (b - a) * along
}

/// One turn of a wave of so many overtones, each as loud as `loud` says of its number.
pub(crate) fn summed(loud: &dyn Fn(u32) -> f32, many: u32) -> Wave {
    let louds: Vec<(f32, f32)> = (1..=many).map(|over| (over as f32, loud(over))).collect();
    std::array::from_fn(|at| {
        let turn = TAU * (at % TURN) as f32 / TURN as f32;
        (louds.iter())
            .map(|(over, loud)| loud * (turn * over).sin())
            .sum()
    })
}

impl Waves {
    /// The waves, which every radio looks up. They are worked out for the
    /// first one that is tuned.
    pub(super) fn shared() -> &'static Self {
        static WAVES: OnceLock<Waves> = OnceLock::new();
        WAVES.get_or_init(Self::new)
    }

    fn new() -> Self {
        let saw = |over: u32| 0.6 / over as f32;
        let reed = |over: u32| {
            let even = if over.is_multiple_of(2) { 0.45 } else { 1.0 };
            0.55 * even / (over as f32).powf(0.85)
        };
        Self {
            sine: summed(&|_| 1.0, 1),
            saw: [summed(&saw, 16), summed(&saw, 5)],
            reed: [summed(&reed, 16), summed(&reed, 5)],
        }
    }

    fn sine(&self, turns: f32) -> f32 {
        look_up(&self.sine, turns)
    }

    fn rich(waves: &[Wave; 2], hz: f32) -> &Wave {
        let [many, few] = waves;
        if hz < FEW_FROM_HZ { many } else { few }
    }
}

/// Noise that is the same each time: a number from -1 to 1 for each sample.
pub(crate) fn hiss(at: u64) -> f32 {
    let mut mixed = at
        .wrapping_add(0x9e37_79b9)
        .wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed ^= mixed >> 27;
    mixed = mixed.wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^= mixed >> 31;
    (mixed >> 40) as f32 / (1_u64 << 23) as f32 - 1.0
}

/// Noise with little that is low in it.
pub(crate) fn thin_hiss(at: u64) -> f32 {
    (hiss(at) - 1.4 * hiss(at + 1) + 0.6 * hiss(at + 2)) * 0.5
}

/// How many samples what dies away is followed for before it is worked out anew.
pub(crate) const STRIDE: u64 = 64;

/// What dies to a third every so often, sample after sample. It is worked out at every sample
/// whose number is a whole number of strides, and multiplied on from there, so that whoever
/// joins a song late has the same.
pub(crate) struct Dying {
    now: f32,
    each: f32,
}

impl Dying {
    /// From `age` samples after it began. It dies to a third every `dies_s`.
    pub(crate) fn from(age: u64, dies_s: f32) -> Self {
        let over = age % STRIDE;
        let each = (-1.0 / (RATE * dies_s)).exp();
        let worked_out = (-((age - over) as f32 / RATE) / dies_s).exp();
        Self {
            now: worked_out * each.powi(over as i32),
            each,
        }
    }

    /// What is left at this sample, 0 to 1. The next is asked for next.
    pub(crate) fn next(&mut self) -> f32 {
        let now = self.now;
        self.now *= self.each;
        now
    }
}

/// Rises in `rises_s`, in seconds, from 0 to 1, where it stays.
fn rising(t: f32, rises_s: f32) -> f32 {
    (t / rises_s).min(1.0)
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
        let (mut age, mut rest) = (began, out);
        while !rest.is_empty() {
            let many = ((STRIDE - age % STRIDE) as usize).min(rest.len());
            let (stride, after) = rest.split_at_mut(many);
            self.add(waves, age, stride);
            (age, rest) = (age + many as u64, after);
        }
    }

    /// Adds what `sample` makes of each sample's age and of the seconds since the note began.
    fn each(&self, from: u64, out: &mut [f32], mut sample: impl FnMut(u64, f32) -> f32) {
        let rings_s = self.rings_s().max(0.004);
        let whole_s = self.held_s + self.rings_s();
        let ends_t = (from + out.len() as u64) as f32 / RATE;
        let is_held = (whole_s - ends_t) / rings_s > 1.0;
        for (index, out) in (0_u16..).zip(out) {
            let age = from + u64::from(index);
            let t = (age as i32) as f32 / RATE;
            let let_go = if is_held {
                1.0
            } else {
                ((whole_s - t) / rings_s).clamp(0.0, 1.0)
            };
            *out += sample(age, t) * self.loud * let_go;
        }
    }

    /// Adds a stride of it, or a part of one, from `from` samples after it began.
    fn add(&self, waves: &Waves, from: u64, out: &mut [f32]) {
        let hz = self.hz;
        let dying = |dies_s| Dying::from(from, dies_s);
        match self.tone {
            Tone::Twang => {
                let (mut bright, mut third, mut all) = (dying(0.18), dying(0.12), dying(0.9));
                self.each(from, out, |_, t| {
                    let turns = hz * t;
                    let bright = 2.4 * bright.next() + 0.5;
                    let shakes = 0.78 + 0.22 * waves.sine(t * 6.2);
                    let string = waves.sine(turns + bright * 0.16 * waves.sine(turns * 2.0))
                        + 0.35 * waves.sine(turns * 3.0) * third.next();
                    string * shakes * rising(t, 0.003) * all.next()
                });
            }
            Tone::Chop => {
                let (mut bright, mut all) = (dying(0.03), dying(0.07));
                self.each(from, out, |_, t| {
                    let turns = hz * t;
                    let string = waves.sine(turns + 0.3 * bright.next() * waves.sine(turns));
                    string * rising(t, 0.002) * all.next()
                });
            }
            Tone::Gut => {
                // The higher an overtone the sooner it dies, and the box
                // hums under the lowest.
                let mut overs = [
                    (1.0, 0.8, dying(1.3)),
                    (2.0, 0.42, dying(0.7)),
                    (3.0, 0.26, dying(0.4)),
                    (4.0, 0.13, dying(0.22)),
                    (5.0, 0.09, dying(0.14)),
                    (7.0, 0.05, dying(0.08)),
                ];
                let mut pick = dying(0.004);
                self.each(from, out, |age, t| {
                    let turns = hz * t;
                    let mut string = 0.0;
                    for (many, loud, left) in &mut overs {
                        string += *loud * waves.sine(turns * *many) * left.next();
                    }
                    string * rising(t, 0.002) + hiss(age) * 0.08 * pick.next()
                });
            }
            Tone::Keys => {
                let (mut tine, mut body, mut all) = (dying(0.05), dying(0.7), dying(1.1));
                self.each(from, out, |_, t| {
                    let turns = hz * t;
                    let tine = 0.10 * tine.next() * waves.sine(turns * 14.0);
                    let body = 0.28 * body.next() + 0.05;
                    waves.sine(turns + body * waves.sine(turns) + tine)
                        * rising(t, 0.004)
                        * all.next()
                });
            }
            Tone::Vibes => {
                let (mut fourth, mut all) = (dying(0.2), dying(1.2));
                self.each(from, out, |_, t| {
                    let turns = hz * t;
                    let turns_in_tube = 0.82 + 0.18 * waves.sine(t * 5.0);
                    let bar = waves.sine(turns) + 0.3 * waves.sine(turns * 4.0) * fourth.next();
                    bar * turns_in_tube * rising(t, 0.003) * all.next()
                });
            }
            Tone::Reeds => {
                // Two reeds a little apart beat against each other.
                let wave = Waves::rich(&waves.reed, hz);
                self.each(from, out, |_, t| {
                    let turns = hz * t;
                    let beats = look_up(wave, turns * 1.004) + look_up(wave, turns * 0.997);
                    beats * 0.5 * rising(t, 0.02)
                });
            }
            Tone::Saws | Tone::Pad => {
                let wave = Waves::rich(&waves.saw, hz);
                let three = |turns: f32| {
                    look_up(wave, turns)
                        + look_up(wave, turns * 1.006 + 0.3)
                        + look_up(wave, turns * 0.994 + 0.6)
                };
                if self.tone == Tone::Pad {
                    self.each(from, out, |_, t| three(hz * t) * 0.35 * rising(t, 0.35));
                } else {
                    let mut all = dying(0.28);
                    self.each(from, out, |_, t| {
                        three(hz * t) * 0.45 * rising(t, 0.004) * all.next()
                    });
                }
            }
            Tone::Bass => {
                let (mut growl, mut all) = (dying(0.15), dying(1.0));
                self.each(from, out, |_, t| {
                    let turns = hz * t;
                    let growl = 0.22 * growl.next() + 0.06;
                    let string = waves.sine(turns + growl * waves.sine(turns));
                    string * 0.75 * rising(t, 0.005) * all.next()
                });
            }
            Tone::Upright => {
                let (mut finger, mut all) = (dying(0.05), dying(0.45));
                self.each(from, out, |_, t| {
                    let turns = hz * t;
                    let finger = 0.3 * finger.next() + 0.08;
                    let string = waves.sine(turns + finger * waves.sine(turns))
                        + 0.25 * waves.sine(turns * 2.0);
                    string * 0.65 * rising(t, 0.008) * all.next()
                });
            }
            Tone::Kick => {
                // The skin is tightest as it is struck.
                let (mut tight, mut all, mut strike) = (dying(0.028), dying(0.11), dying(0.003));
                self.each(from, out, |age, t| {
                    let turns = 48.0 * t + 5.0 * (1.0 - tight.next());
                    waves.sine(turns) * rising(t, 0.001) * all.next()
                        + hiss(age) * 0.25 * strike.next()
                });
            }
            Tone::Snare => {
                let (mut skin, mut wires) = (dying(0.05), dying(0.075));
                self.each(from, out, |age, t| {
                    let skin = waves.sine(190.0 * t) * 0.5 * skin.next();
                    skin + thin_hiss(age) * 0.75 * rising(t, 0.001) * wires.next()
                });
            }
            Tone::Brush => {
                let mut all = dying(0.09);
                self.each(from, out, |age, t| {
                    thin_hiss(age) * 0.6 * rising(t, 0.03) * all.next()
                });
            }
            Tone::Clap => self.each(from, out, |age, t| {
                // Several hands, not quite together.
                let first = (t * 90.0).fract() / 90.0;
                let apart = if t < 0.033 { first } else { t - 0.033 };
                (thin_hiss(age) + 0.5 * hiss(age / 3)) * 0.6 * (-apart / 0.045).exp()
            }),
            Tone::Hat => {
                let mut all = dying(0.022);
                self.each(from, out, |age, _| thin_hiss(age) * 0.7 * all.next());
            }
            Tone::OpenHat => {
                let mut all = dying(0.12);
                self.each(from, out, |age, _| thin_hiss(age) * 0.6 * all.next());
            }
            Tone::Ride => {
                let (mut metal, mut wash) = (dying(0.25), dying(0.09));
                self.each(from, out, |age, t| {
                    let rung =
                        waves.sine(3_170.0 * t) + waves.sine(4_270.0 * t) + waves.sine(5_890.0 * t);
                    rung * 0.10 * metal.next() + thin_hiss(age) * 0.4 * wash.next()
                });
            }
            Tone::Scraper => self.each(from, out, |age, t| {
                let ridge = 0.5 + 0.5 * waves.sine(t * 95.0);
                let along = t / self.held_s.max(0.01);
                thin_hiss(age) * ridge * (0.4 + 0.6 * along) * (1.0 - along).max(0.0).sqrt()
            }),
            Tone::Conga => {
                let (mut tight, mut all, mut strike) = (dying(0.02), dying(0.10), dying(0.005));
                self.each(from, out, |age, t| {
                    let turns = hz * t + 0.6 * (1.0 - tight.next());
                    waves.sine(turns) * rising(t, 0.001) * all.next()
                        + hiss(age) * 0.2 * strike.next()
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_dies_away_is_the_same_from_wherever_it_is_followed() {
        for dies_s in [0.003, 0.05, 1.3] {
            let mut all = Dying::from(0, dies_s);
            for age in 0..3_000 {
                if age % STRIDE == 0 {
                    all = Dying::from(age, dies_s);
                }
                let exactly = (-(age as f32) / RATE / dies_s).exp();
                let (followed, joined) = (all.next(), Dying::from(age, dies_s).next());
                assert!((followed - exactly).abs() < 2.0e-5, "{age}: {followed}");
                assert!((joined - exactly).abs() < 2.0e-5, "{age}: {joined}");
            }
        }
    }
}
