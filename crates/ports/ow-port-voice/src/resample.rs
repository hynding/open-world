//! From whatever rate a device samples at to the rate of all speech.

use crate::VOICE_RATE_HZ;

/// How many samples of speech the filter reaches to each side.
const REACH: f64 = 12.0;
/// The highest pitch kept, as a share of the highest the slower of the two
/// rates can carry. What is above it would come back as noise.
const KEPT: f64 = 0.92;

/// Turns sound sampled at a device's rate into speech at [`VOICE_RATE_HZ`],
/// a piece at a time.
#[derive(Debug, Clone)]
pub struct Resampler {
    /// Samples of the device to one of speech.
    step: f64,
    /// What came and may still be needed.
    held: Vec<f32>,
    /// Where the next sample of speech falls, in samples of `held`.
    at: f64,
}

impl Resampler {
    /// From a device that samples `rate_hz` times a second. `None` when that
    /// is no rate for speech.
    pub fn from_rate(rate_hz: u32) -> Option<Self> {
        (4_000..=768_000).contains(&rate_hz).then(|| Self {
            step: f64::from(rate_hz) / f64::from(VOICE_RATE_HZ),
            held: Vec::new(),
            at: 0.0,
        })
    }

    /// Takes what the device heard next and gives the speech it completes.
    /// Speech is kept back by less than 4 ms.
    pub fn take(&mut self, heard: &[f32]) -> Vec<f32> {
        if self.step == 1.0 {
            return heard.to_vec();
        }
        self.held.extend_from_slice(heard);
        // The slower rate decides what can be kept, and how wide to look.
        let wide = self.step.max(1.0);
        let reach = REACH * wide;
        let mut speech = Vec::new();
        while self.at + reach < self.held.len() as f64 {
            let first = (self.at - reach).ceil().max(0.0) as usize;
            let last = (self.at + reach).floor() as usize;
            let (mut sum, mut weights) = (0.0, 0.0);
            for (index, sample) in self.held.iter().enumerate().take(last + 1).skip(first) {
                let off = index as f64 - self.at;
                let turn = std::f64::consts::PI * off * KEPT / wide;
                let ring = if turn.abs() < 1e-9 {
                    1.0
                } else {
                    turn.sin() / turn
                };
                // A raised cosine, so that the filter ends softly.
                let edge = 0.5 + 0.5 * (std::f64::consts::PI * off / reach).cos();
                sum += f64::from(*sample) * ring * edge;
                weights += ring * edge;
            }
            speech.push((sum / weights) as f32);
            self.at += self.step;
        }
        let done = (self.at - reach).floor().max(0.0) as usize;
        self.held.drain(..done.min(self.held.len()));
        self.at -= done as f64;
        speech
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How loud one pitch comes out, from a second of it in uneven pieces.
    fn loudness(rate_hz: u32, pitch_hz: f64) -> (usize, f64) {
        let mut resampler = Resampler::from_rate(rate_hz).unwrap();
        let sound: Vec<f32> = (0..rate_hz)
            .map(|at| {
                (f64::from(at) / f64::from(rate_hz) * pitch_hz * std::f64::consts::TAU).sin() as f32
            })
            .collect();
        let speech: Vec<f32> = sound
            .chunks(441)
            .flat_map(|piece| resampler.take(piece))
            .collect();
        let middle = &speech[speech.len() / 4..speech.len() * 3 / 4];
        let power = middle.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>();
        (speech.len(), (power / middle.len() as f64 * 2.0).sqrt())
    }

    #[test]
    fn speech_is_kept_and_what_is_too_high_for_it_is_not() {
        for rate_hz in [16_000, 24_000, 44_100, 48_000, 96_000] {
            let (samples, kept) = loudness(rate_hz, 1_000.0);
            assert!((23_800..=24_000).contains(&samples), "{samples}");
            assert!((0.98..1.02).contains(&kept), "{rate_hz} Hz: {kept}");
        }
        for rate_hz in [44_100, 48_000] {
            let (_, left) = loudness(rate_hz, 15_000.0);
            assert!(left < 0.02, "{rate_hz} Hz: {left} of 15 kHz is left");
        }
        assert!(Resampler::from_rate(0).is_none());
    }
}
