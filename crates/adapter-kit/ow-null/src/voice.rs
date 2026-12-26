//! Voice adapters with no device and no library.

use ow_port_voice::{
    EchoPort, MicrophonePort, MicrophoneState, NarratorPort, NarratorState, VOICE_FRAME_SAMPLES,
    VoiceCodecPort, VoiceDecoder, VoiceEncoder, VoiceError, VoiceFormat,
};
use std::sync::{Arc, Mutex, PoisonError};

/// A microphone for a machine that has none: opening it fails.
#[derive(Debug, Default)]
pub struct NullMicrophone {
    asked: bool,
}

impl NullMicrophone {
    /// A microphone that is not there.
    pub fn new() -> Self {
        Self::default()
    }
}

impl MicrophonePort for NullMicrophone {
    fn adapter_name(&self) -> String {
        "null".to_owned()
    }
    fn open(&mut self) {
        self.asked = true;
    }
    fn close(&mut self) {
        self.asked = false;
    }
    fn state(&mut self) -> MicrophoneState {
        if self.asked {
            MicrophoneState::Failed("there is no microphone".to_owned())
        } else {
            MicrophoneState::Closed
        }
    }
    fn read(&mut self) -> Vec<f32> {
        Vec::new()
    }
    fn hears_loudspeakers(&self) -> bool {
        false
    }
}

/// A narrator for a machine that has none.
#[derive(Debug, Clone, Copy, Default)]
pub struct NullNarrator;

impl NarratorPort for NullNarrator {
    fn adapter_name(&self) -> String {
        "null".to_owned()
    }
    fn state(&mut self) -> NarratorState {
        NarratorState::Failed("there is nothing to read aloud with".to_owned())
    }
    fn say(&mut self, _text: &str, _percent: u32, _language: &str) {}
    fn is_speaking(&mut self) -> bool {
        false
    }
    fn hush(&mut self) {}
}

/// A narrator that writes down what it is given, for checks. Clones are the
/// same narrator. It goes on reading until it is told that it is done.
#[derive(Debug, Clone, Default)]
pub struct WritingNarrator {
    /// What was read, and whether the last of it still is.
    read: Arc<Mutex<(Vec<String>, bool)>>,
}

impl WritingNarrator {
    /// A narrator that has read nothing.
    pub fn new() -> Self {
        Self::default()
    }

    fn read(&self) -> std::sync::MutexGuard<'_, (Vec<String>, bool)> {
        self.read.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Comes to the end of what it is reading, and gives everything read
    /// since the last time this was called.
    pub fn finish(&self) -> Vec<String> {
        let mut read = self.read();
        read.1 = false;
        std::mem::take(&mut read.0)
    }
}

impl NarratorPort for WritingNarrator {
    fn adapter_name(&self) -> String {
        "writing".to_owned()
    }
    fn state(&mut self) -> NarratorState {
        NarratorState::Ready
    }
    fn say(&mut self, text: &str, _percent: u32, _language: &str) {
        let mut read = self.read();
        read.0.push(text.to_owned());
        read.1 = true;
    }
    fn is_speaking(&mut self) -> bool {
        self.read().1
    }
    fn hush(&mut self) {
        self.read().1 = false;
    }
}

#[derive(Default)]
struct Said {
    open: bool,
    samples: Vec<f32>,
}

/// Takes no echo out: what was heard comes back as it was.
#[derive(Debug, Clone, Copy, Default)]
pub struct NullEcho;

impl EchoPort for NullEcho {
    fn adapter_name(&self) -> String {
        "null".to_owned()
    }
    fn clean(&mut self, played: &[f32], heard: &[f32]) -> Result<Vec<f32>, VoiceError> {
        for frame in [played, heard] {
            if frame.len() != VOICE_FRAME_SAMPLES {
                return Err(VoiceError::WrongLength(frame.len()));
            }
        }
        Ok(heard.to_vec())
    }
}

/// A microphone that hears what it is given, for checks. Clones are the
/// same microphone, so one can be kept to speak into.
#[derive(Clone, Default)]
pub struct FedMicrophone {
    said: Arc<Mutex<Said>>,
}

impl FedMicrophone {
    /// A microphone nobody has spoken into.
    pub fn new() -> Self {
        Self::default()
    }

    fn said(&self) -> std::sync::MutexGuard<'_, Said> {
        self.said.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Speaks into it. Nothing is heard while it is closed.
    pub fn speak(&self, samples: &[f32]) {
        let mut said = self.said();
        if said.open {
            said.samples.extend_from_slice(samples);
        }
    }

    /// Whether it is listening.
    pub fn is_open(&self) -> bool {
        self.said().open
    }
}

impl MicrophonePort for FedMicrophone {
    fn adapter_name(&self) -> String {
        "fed".to_owned()
    }
    fn open(&mut self) {
        self.said().open = true;
    }
    fn close(&mut self) {
        *self.said() = Said::default();
    }
    fn state(&mut self) -> MicrophoneState {
        if self.is_open() {
            MicrophoneState::Open
        } else {
            MicrophoneState::Closed
        }
    }
    fn read(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.said().samples)
    }
    fn hears_loudspeakers(&self) -> bool {
        false
    }
}

/// The largest value of the curve's 14-bit samples, with its bias.
const MU_LAW_CLIP: i32 = 32_635;
/// What is added so that every segment of the curve starts at a power of two.
const MU_LAW_BIAS: i32 = 132;

fn to_mu_law(sample: f32) -> u8 {
    let value = (sample.clamp(-1.0, 1.0) * 32_767.0) as i32;
    let sign = if value < 0 { 0x80 } else { 0 };
    let biased = value.abs().min(MU_LAW_CLIP) + MU_LAW_BIAS;
    let segment = 24 - biased.leading_zeros() as i32;
    let step = (biased >> (segment + 3)) & 0x0F;
    !((sign | (segment << 4) | step) as u8)
}

fn from_mu_law(byte: u8) -> f32 {
    let byte = i32::from(!byte);
    let segment = (byte >> 4) & 7;
    let value = ((((byte & 0x0F) << 3) + MU_LAW_BIAS) << segment) - MU_LAW_BIAS;
    let value = if byte & 0x80 != 0 { -value } else { value };
    value as f32 / 32_768.0
}

/// The plainest codec there is, one byte a sample. It works everywhere and
/// takes eight times what a real one does.
#[derive(Debug, Default)]
pub struct PlainVoiceCodec;

struct PlainEncoder;

impl VoiceEncoder for PlainEncoder {
    fn encode(&mut self, frame: &[f32]) -> Result<Vec<u8>, VoiceError> {
        if frame.len() != VOICE_FRAME_SAMPLES {
            return Err(VoiceError::WrongLength(frame.len()));
        }
        Ok(frame.iter().map(|sample| to_mu_law(*sample)).collect())
    }
}

struct PlainDecoder {
    last: Vec<f32>,
}

impl VoiceDecoder for PlainDecoder {
    fn decode(&mut self, packed: Option<&[u8]>) -> Result<Vec<f32>, VoiceError> {
        match packed {
            Some(packed) if packed.len() == VOICE_FRAME_SAMPLES => {
                self.last = packed.iter().map(|byte| from_mu_law(*byte)).collect();
            }
            Some(packed) => {
                return Err(VoiceError::Malformed(format!("{} bytes", packed.len())));
            }
            // The last frame again and quieter, down to nothing.
            None => self.last.iter_mut().for_each(|sample| *sample *= 0.5),
        }
        Ok(self.last.clone())
    }
}

impl VoiceCodecPort for PlainVoiceCodec {
    fn adapter_name(&self) -> String {
        "mu-law".to_owned()
    }
    fn format(&self) -> VoiceFormat {
        VoiceFormat::MU_LAW
    }
    fn encoder(&self) -> Result<Box<dyn VoiceEncoder>, VoiceError> {
        Ok(Box::new(PlainEncoder))
    }
    fn decoder(&self) -> Result<Box<dyn VoiceDecoder>, VoiceError> {
        Ok(Box::new(PlainDecoder {
            last: vec![0.0; VOICE_FRAME_SAMPLES],
        }))
    }
}
