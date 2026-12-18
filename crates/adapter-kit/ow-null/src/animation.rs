//! An animation adapter that accepts everything and moves nothing.

use ow_port_animation::{
    AnimationCapabilities, AnimationError, AnimationPort, ClipHandle, PlaybackDesc,
};
use ow_port_render::InstanceHandle;

/// An animation adapter with no skeletons. Clips load and play without effect.
#[derive(Debug, Default)]
pub struct NullAnimation {
    clips: u64,
}

impl NullAnimation {
    /// A new adapter with no clips.
    pub fn new() -> Self {
        Self::default()
    }

    fn check(&self, clip: ClipHandle) -> Result<(), AnimationError> {
        if clip.0 >= 1 && clip.0 <= self.clips {
            Ok(())
        } else {
            Err(AnimationError::UnknownClip(clip))
        }
    }
}

impl AnimationPort for NullAnimation {
    fn capabilities(&self) -> AnimationCapabilities {
        AnimationCapabilities {
            adapter_name: "null".to_owned(),
            skeletal: false,
            blending: false,
            morph_targets: false,
        }
    }

    fn load_clip(&mut self, _asset: &str, _clip_name: &str) -> Result<ClipHandle, AnimationError> {
        self.clips += 1;
        Ok(ClipHandle(self.clips))
    }

    fn play(
        &mut self,
        _instance: InstanceHandle,
        clip: ClipHandle,
        _playback: PlaybackDesc,
    ) -> Result<(), AnimationError> {
        self.check(clip)
    }

    fn stop(
        &mut self,
        _instance: InstanceHandle,
        clip: ClipHandle,
        _blend_out_seconds: f32,
    ) -> Result<(), AnimationError> {
        self.check(clip)
    }

    fn advance(&mut self, _dt_seconds: f32) {}
}
