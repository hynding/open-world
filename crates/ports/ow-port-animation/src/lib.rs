//! The animation port.
//!
//! The core decides which motion plays and how fast; an adapter moves the
//! bones. Inverse kinematics and motion matching are computed in the core and
//! reach the adapter as clip choices and blend weights.

use ow_port_render::InstanceHandle;
use std::fmt;

/// An animation clip held by the adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClipHandle(pub u64);

/// Why an animation call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnimationError {
    /// The clip is not loaded.
    UnknownClip(ClipHandle),
    /// The instance does not exist or has no skeleton.
    UnknownInstance(InstanceHandle),
    /// The adapter cannot do this; the text names the missing capability.
    Unsupported(String),
}

impl fmt::Display for AnimationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownClip(c) => write!(f, "unknown animation clip {}", c.0),
            Self::UnknownInstance(i) => write!(f, "instance {} cannot be animated", i.0),
            Self::Unsupported(what) => write!(f, "animation adapter does not support {what}"),
        }
    }
}

impl std::error::Error for AnimationError {}

/// What an animation adapter can do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationCapabilities {
    /// A name for logs.
    pub adapter_name: String,
    /// Skeletal clips can be played.
    pub skeletal: bool,
    /// Several clips can be blended on one instance.
    pub blending: bool,
    /// Morph targets can be driven.
    pub morph_targets: bool,
}

/// How to play a clip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaybackDesc {
    /// Playback speed, where 1 is the authored speed.
    pub speed: f32,
    /// Start again from the beginning when the end is reached.
    pub looped: bool,
    /// How much this clip contributes when blended with others, 0 to 1.
    pub weight: f32,
    /// Seconds over which to fade in from whatever was playing.
    pub blend_in_seconds: f32,
}

impl Default for PlaybackDesc {
    fn default() -> Self {
        Self {
            speed: 1.0,
            looped: true,
            weight: 1.0,
            blend_in_seconds: 0.2,
        }
    }
}

/// What the core needs from an animation system.
pub trait AnimationPort: Send {
    /// What this adapter can do.
    fn capabilities(&self) -> AnimationCapabilities;
    /// Registers a clip by its asset path and clip name inside that asset.
    fn load_clip(&mut self, asset: &str, clip_name: &str) -> Result<ClipHandle, AnimationError>;
    /// Starts a clip on an instance.
    fn play(
        &mut self,
        instance: InstanceHandle,
        clip: ClipHandle,
        playback: PlaybackDesc,
    ) -> Result<(), AnimationError>;
    /// Stops a clip on an instance, fading out over the given seconds.
    fn stop(
        &mut self,
        instance: InstanceHandle,
        clip: ClipHandle,
        blend_out_seconds: f32,
    ) -> Result<(), AnimationError>;
    /// Advances every playing clip by `dt_seconds`.
    fn advance(&mut self, dt_seconds: f32);
}
