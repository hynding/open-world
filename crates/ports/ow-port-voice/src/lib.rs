//! The voice ports: a microphone, and a codec that packs speech small.
//!
//! The core decides when the player is heard, by whom and from where; a
//! [`MicrophonePort`] gives it what the player says and a [`VoiceCodecPort`]
//! turns that into something small enough to send. All speech has one form:
//! one channel at [`VOICE_RATE_HZ`], in frames of [`VOICE_FRAME_SAMPLES`],
//! with samples from -1 to 1.

mod resample;

pub use resample::Resampler;

use std::fmt;

/// Samples a second of all speech.
pub const VOICE_RATE_HZ: u32 = 24_000;
/// Samples in one frame of speech.
pub const VOICE_FRAME_SAMPLES: usize = 480;
/// How long one frame lasts, in seconds.
pub const VOICE_FRAME_SECONDS: f64 = VOICE_FRAME_SAMPLES as f64 / VOICE_RATE_HZ as f64;
/// The most bytes one packed frame may take.
pub const MAX_PACKED_BYTES: usize = 512;

/// Whether the player can be heard, as far as the microphone goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MicrophoneState {
    /// Not listening.
    Closed,
    /// Asked to listen, and waiting for the device or for the player to
    /// allow it.
    Opening,
    /// Listening.
    Open,
    /// It cannot listen; the text says why. Opening it again tries again.
    Failed(String),
}

/// What the core needs from a microphone.
///
/// It listens only between `open` and `close`, so that whatever the
/// player's system shows while a microphone is in use tells the truth.
pub trait MicrophonePort: Send {
    /// A name for logs.
    fn adapter_name(&self) -> String;
    /// Starts to listen. Returns at once; [`MicrophonePort::state`] tells
    /// what came of it. Does nothing while open or opening.
    fn open(&mut self);
    /// Stops listening and forgets what was not yet read.
    fn close(&mut self);
    /// Whether it is listening.
    fn state(&mut self) -> MicrophoneState;
    /// What was heard since the last call, at [`VOICE_RATE_HZ`].
    fn read(&mut self) -> Vec<f32>;
}

/// Why speech could not be packed or unpacked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceError {
    /// The frame is not [`VOICE_FRAME_SAMPLES`] long.
    WrongLength(usize),
    /// The packed bytes are not speech in this codec's format.
    Malformed(String),
    /// The codec failed; the text says why.
    Failed(String),
}

impl fmt::Display for VoiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongLength(samples) => write!(
                f,
                "a frame of speech is {VOICE_FRAME_SAMPLES} samples, not {samples}"
            ),
            Self::Malformed(why) => write!(f, "packed speech is malformed: {why}"),
            Self::Failed(why) => write!(f, "the voice codec failed: {why}"),
        }
    }
}

impl std::error::Error for VoiceError {}

/// Which format packed speech is in, so that a listener does not take one
/// for another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VoiceFormat(pub u8);

impl VoiceFormat {
    /// Eight bits a sample on the mu-law curve of ITU-T G.711.
    pub const MU_LAW: Self = Self(1);
    /// Opus, RFC 6716.
    pub const OPUS: Self = Self(2);
}

/// Packs what one player says. It may keep what came before in mind, so
/// frames go through it in order.
pub trait VoiceEncoder: Send {
    /// Packs one frame, into at most [`MAX_PACKED_BYTES`].
    fn encode(&mut self, frame: &[f32]) -> Result<Vec<u8>, VoiceError>;
}

/// Unpacks what one player said, in the order they said it.
pub trait VoiceDecoder: Send {
    /// Unpacks one frame. With `None`, for a frame that was lost, makes one
    /// up from those before it.
    fn decode(&mut self, packed: Option<&[u8]>) -> Result<Vec<f32>, VoiceError>;
}

/// What the core needs from a voice codec.
pub trait VoiceCodecPort: Send {
    /// A name for logs.
    fn adapter_name(&self) -> String;
    /// The format it packs into and unpacks.
    fn format(&self) -> VoiceFormat;
    /// A packer for one player's speech.
    fn encoder(&self) -> Result<Box<dyn VoiceEncoder>, VoiceError>;
    /// An unpacker for one player's speech.
    fn decoder(&self) -> Result<Box<dyn VoiceDecoder>, VoiceError>;
}
