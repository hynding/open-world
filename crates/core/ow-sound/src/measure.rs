//! What a sound is like, in numbers.

use std::f32::consts::PI;

/// The edges of the bands loudness is measured in, in hertz.
pub const BANDS_HZ: [f32; 10] = [
    0.0, 60.0, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 24_000.0,
];
/// How many samples are looked at together for their pitches.
const WINDOW: usize = 4_096;
/// A pitch below this is one that small loudspeakers do not play, in hertz.
const SMALL_SPEAKER_HZ: f32 = 150.0;

/// What a sound measures like.
#[derive(Debug, Clone, PartialEq)]
pub struct Measured {
    /// How long it is, in seconds.
    pub seconds: f32,
    /// Its highest peak, as a share of full scale.
    pub peak: f32,
    /// How loud it is on the whole, in decibels under full scale.
    pub rms_db: f32,
    /// The pitch that half of its power is below, in hertz.
    pub middle_hz: f32,
    /// The strongest single pitch in it, in hertz.
    pub strongest_hz: f32,
    /// The share of its power in each of the bands of [`BANDS_HZ`].
    pub bands: [f32; 9],
    /// From 0 for a pure tone to 1 for noise with every pitch in it alike.
    pub noisiness: f32,
    /// The share of its power that small loudspeakers play.
    pub on_small_speakers: f32,
    /// How long it takes to come to its loudest, in seconds.
    pub rises_s: f32,
}

/// The power at each pitch of a window of samples, in place.
fn power(real: &mut [f32], imaginary: &mut [f32]) {
    let count = real.len();
    let mut to = 0;
    for from in 1..count {
        let mut bit = count >> 1;
        while to & bit != 0 {
            to ^= bit;
            bit >>= 1;
        }
        to |= bit;
        if from < to {
            real.swap(from, to);
        }
    }
    let mut size = 2;
    while size <= count {
        let turn = -2.0 * PI / size as f32;
        for start in (0..count).step_by(size) {
            for at in 0..size / 2 {
                let (sin, cos) = (turn * at as f32).sin_cos();
                let (a, b) = (start + at, start + at + size / 2);
                let re = real[b] * cos - imaginary[b] * sin;
                let im = real[b] * sin + imaginary[b] * cos;
                real[b] = real[a] - re;
                imaginary[b] = imaginary[a] - im;
                real[a] += re;
                imaginary[a] += im;
            }
        }
        size *= 2;
    }
}

impl Measured {
    /// Measures samples of one channel.
    pub fn of(samples: &[f32], rate_hz: u32) -> Self {
        let rate = rate_hz.max(1) as f32;
        let mut at_pitch = vec![0.0_f64; WINDOW / 2];
        let step = WINDOW / 2;
        let mut start = 0;
        while start == 0 || start + step < samples.len() {
            let mut real = vec![0.0; WINDOW];
            let mut imaginary = vec![0.0; WINDOW];
            for (at, slot) in real.iter_mut().enumerate() {
                let hann = 0.5 - 0.5 * (2.0 * PI * at as f32 / WINDOW as f32).cos();
                *slot = samples.get(start + at).copied().unwrap_or(0.0) * hann;
            }
            power(&mut real, &mut imaginary);
            for (at, sum) in at_pitch.iter_mut().enumerate() {
                *sum += f64::from(real[at] * real[at] + imaginary[at] * imaginary[at]);
            }
            start += step;
        }
        let hz = |at: usize| at as f32 * rate / WINDOW as f32;
        let total: f64 = at_pitch.iter().sum::<f64>().max(1e-30);
        let share = |from_hz: f32, to_hz: f32| {
            let sum: f64 = at_pitch
                .iter()
                .enumerate()
                .filter(|(at, _)| (from_hz..to_hz).contains(&hz(*at)))
                .map(|(_, power)| power)
                .sum();
            (sum / total) as f32
        };
        let mut so_far = 0.0;
        let middle = at_pitch
            .iter()
            .position(|power| {
                so_far += power;
                so_far >= total * 0.5
            })
            .unwrap_or(0);
        let strongest = at_pitch
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map_or(0, |(at, _)| at);
        // How flat the spectrum is between 100 Hz and 10 kHz.
        let heard: Vec<f64> = at_pitch
            .iter()
            .enumerate()
            .filter(|(at, _)| (100.0..10_000.0).contains(&hz(*at)))
            .map(|(_, power)| power.max(1e-30))
            .collect();
        let many = heard.len().max(1) as f64;
        let mean = heard.iter().sum::<f64>() / many;
        let typical = (heard.iter().map(|power| power.ln()).sum::<f64>() / many).exp();

        let square: f32 = samples.iter().map(|one| one * one).sum();
        let part = (rate * 0.01) as usize;
        let loudest = samples
            .chunks(part.max(1))
            .map(|part| part.iter().map(|one| one * one).sum::<f32>())
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(0, |(at, _)| at);
        Self {
            seconds: samples.len() as f32 / rate,
            peak: samples.iter().map(|one| one.abs()).fold(0.0, f32::max),
            rms_db: 10.0 * (square / samples.len().max(1) as f32).max(1e-12).log10(),
            middle_hz: hz(middle),
            strongest_hz: hz(strongest),
            bands: std::array::from_fn(|band| share(BANDS_HZ[band], BANDS_HZ[band + 1])),
            noisiness: (typical / mean.max(1e-30)) as f32,
            on_small_speakers: share(SMALL_SPEAKER_HZ, f32::INFINITY),
            rises_s: loudest as f32 * 0.01,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_and_noise_measure_as_what_they_are() {
        let tone: Vec<f32> = (0..32_000)
            .map(|at| (at as f32 * 1_000.0 * 2.0 * PI / 32_000.0).sin() * 0.5)
            .collect();
        let tone = Measured::of(&tone, 32_000);
        assert!((tone.strongest_hz - 1_000.0).abs() < 10.0, "{tone:?}");
        assert!((tone.middle_hz - 1_000.0).abs() < 10.0);
        assert!(tone.noisiness < 0.01 && tone.on_small_speakers > 0.99);
        assert!((tone.rms_db + 9.03).abs() < 0.05, "{}", tone.rms_db);
        let mut rng = ow_math::SeededRng::new(4);
        let noise: Vec<f32> = (0..64_000).map(|_| rng.range(-0.5, 0.5) as f32).collect();
        let noise = Measured::of(&noise, 32_000);
        assert!(noise.noisiness > 0.7, "{noise:?}");
        assert!((noise.middle_hz - 8_000.0).abs() < 500.0);
        // Nothing at all is measured without a fuss.
        assert_eq!(Measured::of(&[], 32_000).peak, 0.0);
    }
}
