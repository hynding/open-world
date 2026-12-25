//! Sounds as the bytes of WAV files.

/// Samples a second of every sound made here. It carries up to 16 kHz, where
/// most of what people hear ends.
pub const RATE_HZ: u32 = 32_000;

/// Samples from -1 to 1 as a WAV file of 16 bits a sample. `channels` of them
/// make one moment.
pub fn wav_of(samples: &[f32], rate_hz: u32, channels: u16) -> Vec<u8> {
    let channels = channels.max(1);
    let data_bytes = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + samples.len() * 2);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&rate_hz.to_le_bytes());
    wav.extend_from_slice(&(rate_hz * 2 * u32::from(channels)).to_le_bytes());
    wav.extend_from_slice(&(2 * channels).to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
        wav.extend_from_slice(&value.to_le_bytes());
    }
    wav
}

/// One of the sounds made here as a WAV file.
pub fn wav(samples: &[f32]) -> Vec<u8> {
    wav_of(samples, RATE_HZ, 1)
}

/// Reads what [`wav_of`] writes: the samples a second, how many channels
/// there are and the samples. `None` for anything else.
pub fn read_wav(bytes: &[u8]) -> Option<(u32, u16, Vec<f32>)> {
    let two = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
    let four = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..16)? != b"WAVEfmt " || two(34)? != 16 {
        return None;
    }
    let samples = bytes
        .get(44..44 + four(40)? as usize)?
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| f32::from(i16::from_le_bytes([pair[0], pair[1]])) / f32::from(i16::MAX))
        .collect();
    Some((four(24)?, two(22)?, samples))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_reads_back() {
        let samples = [0.0, 0.5, -0.5, 1.0, -1.0, 0.25];
        let bytes = wav_of(&samples, 48_000, 2);
        let (rate, channels, read) = read_wav(&bytes).unwrap();
        assert_eq!((rate, channels, read.len()), (48_000, 2, 6));
        for (was, is) in samples.iter().zip(&read) {
            assert!((was - is).abs() < 1e-4);
        }
        assert!(read_wav(&bytes[..50]).is_none());
        assert!(read_wav(b"nothing of the sort").is_none());
    }
}
