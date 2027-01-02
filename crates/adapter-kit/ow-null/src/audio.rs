//! An audio adapter that plays nothing but tracks what would be playing.

use ow_math::{Transform, Vec3};
use ow_port_audio::{
    AudioBus, AudioCapabilities, AudioError, AudioPort, AudioTape, Outlet, PlayDesc, Played,
    SoundHandle, Space, VoiceHandle,
};
use std::collections::{BTreeMap, BTreeSet};

/// An audio adapter with no device.
#[derive(Debug, Default)]
pub struct NullAudio {
    next_id: u64,
    sounds: BTreeSet<SoundHandle>,
    voices: BTreeSet<VoiceHandle>,
    /// The streams that are open: how each was last asked to play, and what
    /// it was fed.
    streams: BTreeMap<VoiceHandle, (PlayDesc, Vec<f32>)>,
}

impl NullAudio {
    /// A new adapter with no sounds.
    pub fn new() -> Self {
        Self::default()
    }

    /// The streams that are open: how each was last asked to play, and
    /// everything it has been fed.
    pub fn streams(&self) -> impl Iterator<Item = (&PlayDesc, &[f32])> {
        self.streams
            .values()
            .map(|(desc, fed)| (desc, fed.as_slice()))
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

    fn load_sound_within(
        &mut self,
        _bytes: &[u8],
        _most_s: f64,
    ) -> Result<SoundHandle, AudioError> {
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

    fn open_stream(
        &mut self,
        _sample_rate_hz: u32,
        desc: PlayDesc,
    ) -> Result<VoiceHandle, AudioError> {
        let voice = VoiceHandle(self.allocate());
        self.voices.insert(voice);
        self.streams.insert(voice, (desc, Vec::new()));
        Ok(voice)
    }

    fn open_wide_stream(
        &mut self,
        sample_rate_hz: u32,
        desc: PlayDesc,
    ) -> Result<VoiceHandle, AudioError> {
        self.open_stream(sample_rate_hz, desc)
    }

    fn feed_stream(&mut self, stream: VoiceHandle, samples: &[f32]) -> Result<(), AudioError> {
        self.streams
            .get_mut(&stream)
            .ok_or(AudioError::UnknownVoice(stream))?
            .1
            .extend_from_slice(samples);
        Ok(())
    }

    fn stream_waiting_seconds(&self, stream: VoiceHandle) -> Result<f64, AudioError> {
        if self.streams.contains_key(&stream) {
            Ok(0.0)
        } else {
            Err(AudioError::UnknownVoice(stream))
        }
    }

    fn update_voice(&mut self, voice: VoiceHandle, desc: PlayDesc) -> Result<(), AudioError> {
        if let Some(stream) = self.streams.get_mut(&voice) {
            stream.0 = desc;
        }
        if self.voices.contains(&voice) {
            Ok(())
        } else {
            Err(AudioError::UnknownVoice(voice))
        }
    }

    fn stop(&mut self, voice: VoiceHandle, _fade_out_seconds: f32) -> Result<(), AudioError> {
        self.streams.remove(&voice);
        if self.voices.remove(&voice) {
            Ok(())
        } else {
            Err(AudioError::UnknownVoice(voice))
        }
    }

    fn set_listener(&mut self, _transform: Transform, _velocity: Vec3) {}

    fn set_outlet(&mut self, _outlet: Outlet) {}

    fn set_space(&mut self, _space: Space) {}

    fn set_bus_gain(&mut self, _bus: AudioBus, _gain: f32) {}

    fn keep_played(&mut self, _keep: bool) {}

    fn take_played(&mut self) -> Played {
        // It plays nothing.
        Played::default()
    }

    fn open_tape(&mut self, _rate_hz: u32) -> Option<Box<dyn AudioTape>> {
        Some(Box::new(Self {
            next_id: self.next_id,
            sounds: self.sounds.clone(),
            ..Self::default()
        }))
    }

    fn active_voices(&self) -> usize {
        self.voices.len()
    }
}

impl AudioTape for NullAudio {
    /// Silence, as long as it should be.
    fn wind(&mut self, moments: u32) -> Vec<f32> {
        vec![0.0; moments as usize * 2]
    }
}
