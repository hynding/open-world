//! Engines that stand for another one.

/// Implements [`AudioPort`](crate::AudioPort) for a type by passing every call on to another
/// engine it holds: `audio_through!(Mine, |mine| mine.engine)`, where the words after the bar
/// lead from a reference to the engine.
#[macro_export]
macro_rules! audio_through {
    ($holder:ty, |$it:ident| $engine:expr) => {
        impl $crate::AudioPort for $holder {
            fn capabilities(&self) -> $crate::AudioCapabilities {
                let $it = self;
                $engine.capabilities()
            }
            fn load_sound_within(
                &mut self,
                bytes: &[u8],
                most_s: f64,
            ) -> Result<$crate::SoundHandle, $crate::AudioError> {
                let $it = self;
                $engine.load_sound_within(bytes, most_s)
            }
            fn unload_sound(
                &mut self,
                sound: $crate::SoundHandle,
            ) -> Result<(), $crate::AudioError> {
                let $it = self;
                $engine.unload_sound(sound)
            }
            fn play(
                &mut self,
                sound: $crate::SoundHandle,
                desc: $crate::PlayDesc,
            ) -> Result<$crate::VoiceHandle, $crate::AudioError> {
                let $it = self;
                $engine.play(sound, desc)
            }
            fn open_stream(
                &mut self,
                sample_rate_hz: u32,
                desc: $crate::PlayDesc,
            ) -> Result<$crate::VoiceHandle, $crate::AudioError> {
                let $it = self;
                $engine.open_stream(sample_rate_hz, desc)
            }
            fn open_wide_stream(
                &mut self,
                sample_rate_hz: u32,
                desc: $crate::PlayDesc,
            ) -> Result<$crate::VoiceHandle, $crate::AudioError> {
                let $it = self;
                $engine.open_wide_stream(sample_rate_hz, desc)
            }
            fn feed_stream(
                &mut self,
                stream: $crate::VoiceHandle,
                samples: &[f32],
            ) -> Result<(), $crate::AudioError> {
                let $it = self;
                $engine.feed_stream(stream, samples)
            }
            fn stream_waiting_seconds(
                &self,
                stream: $crate::VoiceHandle,
            ) -> Result<f64, $crate::AudioError> {
                let $it = self;
                $engine.stream_waiting_seconds(stream)
            }
            fn update_voice(
                &mut self,
                voice: $crate::VoiceHandle,
                desc: $crate::PlayDesc,
            ) -> Result<(), $crate::AudioError> {
                let $it = self;
                $engine.update_voice(voice, desc)
            }
            fn stop(
                &mut self,
                voice: $crate::VoiceHandle,
                fade_out_seconds: f32,
            ) -> Result<(), $crate::AudioError> {
                let $it = self;
                $engine.stop(voice, fade_out_seconds)
            }
            fn set_listener(&mut self, transform: $crate::Transform, velocity: $crate::Vec3) {
                let $it = self;
                $engine.set_listener(transform, velocity);
            }
            fn set_outlet(&mut self, outlet: $crate::Outlet) {
                let $it = self;
                $engine.set_outlet(outlet);
            }
            fn set_space(&mut self, space: $crate::Space) {
                let $it = self;
                $engine.set_space(space);
            }
            fn set_bus_gain(&mut self, bus: $crate::AudioBus, gain: f32) {
                let $it = self;
                $engine.set_bus_gain(bus, gain);
            }
            fn keep_played(&mut self, keep: bool) {
                let $it = self;
                $engine.keep_played(keep);
            }
            fn take_played(&mut self) -> $crate::Played {
                let $it = self;
                $engine.take_played()
            }
            fn open_tape(&mut self, rate_hz: u32) -> Option<Box<dyn $crate::AudioTape>> {
                let $it = self;
                $engine.open_tape(rate_hz)
            }
            fn active_voices(&self) -> usize {
                let $it = self;
                $engine.active_voices()
            }
        }
    };
}
