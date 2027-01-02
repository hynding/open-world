//! The audio port.
//!
//! The core decides what makes a sound, where, and how loud; an adapter mixes
//! and plays it. Positions are in world metres, like everything else.

mod hearing;
mod recorded;
mod through;

pub use hearing::Hearing;
pub use ow_math::{DVec3, Transform, Vec3};
pub use recorded::{RecordedAudio, Recorder, recorded};

use std::fmt;

/// A decoded sound held by the adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SoundHandle(pub u64);
/// One playing sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VoiceHandle(pub u64);

/// Why an audio call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioError {
    /// The sound is not loaded.
    UnknownSound(SoundHandle),
    /// The voice has finished or never existed.
    UnknownVoice(VoiceHandle),
    /// The sound data could not be decoded; the text says why.
    Malformed(String),
    /// The sound goes on for longer than was allowed.
    TooLong,
    /// No audio device is available.
    NoDevice,
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownSound(s) => write!(f, "unknown sound {}", s.0),
            Self::UnknownVoice(v) => write!(f, "unknown voice {}", v.0),
            Self::Malformed(why) => write!(f, "sound data is malformed: {why}"),
            Self::TooLong => write!(f, "the sound is too long"),
            Self::NoDevice => write!(f, "no audio device is available"),
        }
    }
}

impl std::error::Error for AudioError {}

/// What an audio adapter can do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioCapabilities {
    /// A name for logs.
    pub adapter_name: String,
    /// Sound actually reaches a device. False for the null adapter.
    pub audible: bool,
    /// Sounds can be placed in space and attenuate with distance.
    pub spatial: bool,
    /// The most sounds that can play at once.
    pub max_voices: u32,
}

/// The mixing group a sound belongs to, so the player can set volumes by kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioBus {
    /// World sound effects.
    Effects,
    /// Background ambience.
    Ambience,
    /// Music.
    Music,
    /// Speech.
    Voice,
    /// Interface sounds.
    Interface,
}

/// The longest sound that [`AudioPort::load_sound`] takes, in seconds.
pub const LONGEST_SOUND_S: f64 = 600.0;

/// How to play a sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayDesc {
    /// Where the sound comes from in world metres, or `None` to play it
    /// without position, as for music and interface sounds.
    pub position: Option<DVec3>,
    /// The source's velocity in metres per second, for the Doppler effect: a
    /// sound with a position that comes nearer is heard higher.
    pub velocity: Vec3,
    /// Volume as a linear gain, where 1 is the recorded level.
    pub gain: f32,
    /// Playback speed, where 1 is the recorded pitch.
    pub pitch: f32,
    /// Start again from the beginning when the end is reached.
    pub looped: bool,
    /// The distance in metres at which the sound is at its recorded level. From there on it is
    /// softer by as much as it is farther: half as large at twice the distance.
    pub reference_distance_m: f32,
    /// The distance in metres beyond which the sound is silent. It may fade to that over the
    /// last fifth of the way, so that it does not break off.
    pub max_distance_m: f32,
    /// The pitch in hertz above which nothing of it is left, for a sound that
    /// came a long way, through a wall or through water. Infinite for one
    /// that is as clear as it was recorded.
    pub clear_below_hz: f32,
    /// How much of it the space around gives back as an echo, from 0 for
    /// none to 1 for as much again. See [`Space`].
    pub echo: f32,
    /// The mixing group.
    pub bus: AudioBus,
}

impl Default for PlayDesc {
    fn default() -> Self {
        Self {
            position: None,
            velocity: Vec3::ZERO,
            gain: 1.0,
            pitch: 1.0,
            looped: false,
            reference_distance_m: 1.0,
            max_distance_m: 200.0,
            clear_below_hz: f32::INFINITY,
            echo: 0.0,
            bus: AudioBus::Effects,
        }
    }
}

/// What the listener is surrounded by, which gives sounds back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Space {
    /// How long an echo takes to die to a thousandth, in seconds: half a
    /// second in a room, one or two between tall buildings, more in a hall.
    pub dies_s: f32,
    /// How much duller each return is, from 0 for bare concrete to 1 for
    /// curtains and carpets.
    pub dulls: f32,
}

impl Default for Space {
    fn default() -> Self {
        Self {
            dies_s: 0.8,
            dulls: 0.5,
        }
    }
}

/// What the player listens with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Outlet {
    /// Loudspeakers before them: a sound is louder from the one it is nearer to.
    #[default]
    Speakers,
    /// Headphones: each ear is given what it would hear, so that a sound can also come from
    /// behind or from above.
    Headphones,
}

/// What went to the loudspeakers for a while.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Played {
    /// Samples a second; 0 from an adapter that plays nothing.
    pub rate_hz: u32,
    /// Every sound together as one channel, in order.
    pub samples: Vec<f32>,
}

/// An engine whose sound goes onto a tape in place of the loudspeakers, such as the sound of a
/// film. Nothing goes on but as it is wound, however long that takes.
pub trait AudioTape: AudioPort {
    /// Plays on for so many moments, of which there are as many to a second as the tape was
    /// opened with. Returns what was played, two samples from -1 to 1 for each moment: the
    /// left one and then the right one.
    fn wind(&mut self, moments: u32) -> Vec<f32>;
}

/// What the core needs from an audio engine.
pub trait AudioPort: Send {
    /// What this adapter can do.
    fn capabilities(&self) -> AudioCapabilities;
    /// Decodes and stores a sound from the bytes of an audio file.
    fn load_sound(&mut self, bytes: &[u8]) -> Result<SoundHandle, AudioError> {
        self.load_sound_within(bytes, LONGEST_SOUND_S)
    }
    /// The same for a file from a stranger, which may be made to do harm: a
    /// small one can hold hours. One that goes on for longer than `most_s`
    /// seconds is refused, and no more of it than that is decoded, whatever
    /// the file says of its own length.
    fn load_sound_within(&mut self, bytes: &[u8], most_s: f64) -> Result<SoundHandle, AudioError>;
    /// Releases a sound.
    fn unload_sound(&mut self, sound: SoundHandle) -> Result<(), AudioError>;
    /// Starts playing a sound.
    fn play(&mut self, sound: SoundHandle, desc: PlayDesc) -> Result<VoiceHandle, AudioError>;
    /// Starts a sound that is made as it goes, such as someone speaking: one
    /// channel at `sample_rate_hz`, silent until it is fed and whenever it
    /// has run out. It plays until it is stopped, and is updated like any
    /// other. `looped` and `pitch` do not apply to it.
    fn open_stream(
        &mut self,
        sample_rate_hz: u32,
        desc: PlayDesc,
    ) -> Result<VoiceHandle, AudioError>;
    /// The same with two channels, for music: it is fed the sample of the left one and that of
    /// the right one by turns. It has no position, whatever `desc` says.
    fn open_wide_stream(
        &mut self,
        sample_rate_hz: u32,
        desc: PlayDesc,
    ) -> Result<VoiceHandle, AudioError>;
    /// Adds samples, from -1 to 1, to the end of what a stream has to play.
    fn feed_stream(&mut self, stream: VoiceHandle, samples: &[f32]) -> Result<(), AudioError>;
    /// How much a stream has been fed and not yet played, in seconds. An
    /// adapter that plays nothing answers 0, as if it kept up.
    fn stream_waiting_seconds(&self, stream: VoiceHandle) -> Result<f64, AudioError>;
    /// Updates a playing sound's position, velocity, gain and pitch.
    fn update_voice(&mut self, voice: VoiceHandle, desc: PlayDesc) -> Result<(), AudioError>;
    /// Stops a playing sound, fading out over the given seconds.
    fn stop(&mut self, voice: VoiceHandle, fade_out_seconds: f32) -> Result<(), AudioError>;
    /// Sets where the listener is and which way they face.
    fn set_listener(&mut self, transform: Transform, velocity: Vec3);
    /// Sets what the listener listens with, for every sound that has a position.
    fn set_outlet(&mut self, outlet: Outlet);
    /// Sets what the listener is surrounded by, for sounds with an echo.
    fn set_space(&mut self, space: Space);
    /// Sets the volume of one mixing group as a linear gain.
    fn set_bus_gain(&mut self, bus: AudioBus, gain: f32);
    /// Starts or stops keeping what goes to the loudspeakers, for
    /// [`AudioPort::take_played`].
    fn keep_played(&mut self, keep: bool);
    /// What went to the loudspeakers since the last call, while it was asked
    /// to be kept. Silence counts: it has as many samples as were played. An
    /// adapter keeps no more than about a second that is not taken.
    fn take_played(&mut self) -> Played;
    /// Opens a tape with `rate_hz` moments of sound to a second, beside what is heard. It has
    /// every sound that is loaded here under the same handle; what is loaded or released on
    /// either afterwards is no matter to the other. `None` if the adapter has no tapes.
    fn open_tape(&mut self, rate_hz: u32) -> Option<Box<dyn AudioTape>>;
    /// The number of sounds playing now.
    fn active_voices(&self) -> usize;
}
