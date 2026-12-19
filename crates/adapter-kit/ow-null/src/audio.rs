//! An audio adapter that plays nothing but tracks what would be playing.

use ow_math::{Transform, Vec3};
use ow_port_audio::{
    AudioBus, AudioCapabilities, AudioError, AudioPort, PlayDesc, SoundHandle, VoiceHandle,
};
use std::collections::BTreeSet;

/// An audio adapter with no device.
#[derive(Debug, Default)]
pub struct NullAudio {
    next_id: u64,
    sounds: BTreeSet<SoundHandle>,
    voices: BTreeSet<VoiceHandle>,
}

impl NullAudio {
    /// A new adapter with no sounds.
    pub fn new() -> Self {
        Self::default()
    }

    fn allocate(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
}

impl AudioPort for NullAudio {
    fn capabilities(&self) -> AudioCapabilities {
        AudioCapabilities {
            adapter_name: "null".to_owned(),
            audible: false,
            spatial: false,
            max_voices: u32::MAX,
        }
    }

    fn load_sound(&mut self, _bytes: &[u8]) -> Result<SoundHandle, AudioError> {
        let handle = SoundHandle(self.allocate());
        self.sounds.insert(handle);
        Ok(handle)
    }

    fn unload_sound(&mut self, sound: SoundHandle) -> Result<(), AudioError> {
        if self.sounds.remove(&sound) {
            Ok(())
        } else {
            Err(AudioError::UnknownSound(sound))
        }
    }

    fn play(&mut self, sound: SoundHandle, desc: PlayDesc) -> Result<VoiceHandle, AudioError> {
        if !self.sounds.contains(&sound) {
            return Err(AudioError::UnknownSound(sound));
        }
        let voice = VoiceHandle(self.allocate());
        // A one-shot sound has no duration here, so only loops stay active.
        if desc.looped {
            self.voices.insert(voice);
        }
        Ok(voice)
    }

    fn update_voice(&mut self, voice: VoiceHandle, _desc: PlayDesc) -> Result<(), AudioError> {
        if self.voices.contains(&voice) {
            Ok(())
        } else {
            Err(AudioError::UnknownVoice(voice))
        }
    }

    fn stop(&mut self, voice: VoiceHandle, _fade_out_seconds: f32) -> Result<(), AudioError> {
        if self.voices.remove(&voice) {
            Ok(())
        } else {
            Err(AudioError::UnknownVoice(voice))
        }
    }

    fn set_listener(&mut self, _transform: Transform, _velocity: Vec3) {}

    fn set_bus_gain(&mut self, _bus: AudioBus, _gain: f32) {}

    fn active_voices(&self) -> usize {
        self.voices.len()
    }
}
