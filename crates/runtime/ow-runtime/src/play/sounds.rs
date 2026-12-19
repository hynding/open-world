//! The sounds of play, made from arithmetic rather than recordings.
//!
//! Until the asset library has recorded sounds, each one is synthesised
//! here as a small WAV file and handed to the audio port like any other
//! sound file. They are plain: enough to hear a footstep, a splash and an
//! engine that rises with its speed.

use ow_math::SeededRng;
use ow_port_audio::{AudioBus, AudioPort, PlayDesc, SoundHandle, VoiceHandle};
use ow_session::{PlayerActivity, PlayerStatus};

/// Samples per second of every synthesised sound.
const SAMPLE_RATE_HZ: u32 = 22_050;
/// The engine speed the engine sound was made at, in turns per minute.
const ENGINE_RECORDED_RPM: f32 = 1_800.0;
/// How quickly the surf fades in and out as the player nears the sea, per second.
const SURF_FADE_PER_S: f32 = 0.6;
/// The loudest the surf plays.
const SURF_GAIN: f32 = 0.5;

/// The sounds play can make.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundKind {
    /// One foot coming down.
    Footstep,
    /// Landing from a jump or a fall.
    Landing,
    /// Going into the water.
    Splash,
    /// A car engine, as a loop.
    Engine,
    /// Waves on a shore, as a loop.
    Surf,
}

impl SoundKind {
    /// Every kind.
    pub const ALL: [Self; 5] = [
        Self::Footstep,
        Self::Landing,
        Self::Splash,
        Self::Engine,
        Self::Surf,
    ];
}

fn samples_for(kind: SoundKind) -> Vec<f32> {
    let rate = SAMPLE_RATE_HZ as f32;
    let mut rng = SeededRng::new(match kind {
        SoundKind::Footstep => 11,
        SoundKind::Landing => 12,
        SoundKind::Splash => 13,
        SoundKind::Engine => 14,
        SoundKind::Surf => 15,
    });
    let mut noise = move || rng.range(-1.0, 1.0) as f32;
    let count = |seconds: f32| (seconds * rate) as usize;
    match kind {
        SoundKind::Footstep => {
            // A short, dull tap: noise through a low-pass, dying quickly.
            let mut held = 0.0;
            (0..count(0.09))
                .map(|i| {
                    let t = i as f32 / rate;
                    held += (noise() - held) * 0.18;
                    held * (-t * 55.0).exp() * 2.2
                })
                .collect()
        }
        SoundKind::Landing => {
            let mut held = 0.0;
            (0..count(0.22))
                .map(|i| {
                    let t = i as f32 / rate;
                    held += (noise() - held) * 0.08;
                    let thump = (std::f32::consts::TAU * 68.0 * t).sin() * (-t * 22.0).exp();
                    thump * 0.9 + held * (-t * 30.0).exp() * 1.5
                })
                .collect()
        }
        SoundKind::Splash => {
            let mut held = 0.0;
            let mut slow = 0.0;
            (0..count(0.7))
                .map(|i| {
                    let t = i as f32 / rate;
                    let raw = noise();
                    held += (raw - held) * 0.45;
                    slow += (raw - slow) * 0.04;
                    // Hiss with the rumble taken out, swelling then fading.
                    (held - slow) * (t * 60.0).min(1.0) * (-t * 6.0).exp() * 1.6
                })
                .collect()
        }
        SoundKind::Engine => {
            // One second at 30 firings a second, so the loop joins cleanly.
            let base = ENGINE_RECORDED_RPM / 60.0;
            (0..count(1.0))
                .map(|i| {
                    let t = i as f32 / rate;
                    let turn = std::f32::consts::TAU * base * t;
                    let tone = turn.sin() * 0.5
                        + (turn * 2.0).sin() * 0.3
                        + (turn * 3.0 + 0.4).sin() * 0.18
                        + (turn * 0.5).sin() * 0.22;
                    tone * 0.6 + noise() * 0.05
                })
                .collect()
        }
        SoundKind::Surf => {
            // Four seconds: one wave coming in and drawing back.
            let length = count(4.0);
            let mut held = 0.0;
            let mut body: Vec<f32> = (0..length)
                .map(|i| {
                    let phase = i as f32 / length as f32;
                    held += (noise() - held) * 0.12;
                    let swell = (std::f32::consts::PI * phase).sin().powi(2);
                    held * (0.25 + 0.75 * swell) * 1.8
                })
                .collect();
            // Blend the end into the start so the loop has no click.
            let blend = count(0.15);
            for i in 0..blend {
                let share = i as f32 / blend as f32;
                let from_end = body[length - blend + i];
                body[i] = body[i] * share + from_end * (1.0 - share);
            }
            body.truncate(length - blend);
            body
        }
    }
}

/// A sound as the bytes of a WAV file: one channel, 16 bits, 22,050 samples
/// a second. The same kind always gives the same bytes.
pub fn synthesize(kind: SoundKind) -> Vec<u8> {
    let samples = samples_for(kind);
    let data_bytes = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + samples.len() * 2);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // one channel
    wav.extend_from_slice(&SAMPLE_RATE_HZ.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE_HZ * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        wav.extend_from_slice(&value.to_le_bytes());
    }
    wav
}

/// Plays the sounds of one player's play through the audio port.
#[derive(Default)]
pub struct PlaySounds {
    loaded: Option<[Option<SoundHandle>; 5]>,
    engine: Option<VoiceHandle>,
    surf: Option<VoiceHandle>,
    surf_gain: f32,
    footsteps: u32,
    landings: u32,
    splashes: u32,
    primed: bool,
}

impl PlaySounds {
    /// Nothing loaded or playing yet.
    pub fn new() -> Self {
        Self::default()
    }

    fn sound(&mut self, audio: &mut dyn AudioPort, kind: SoundKind) -> Option<SoundHandle> {
        let loaded = self.loaded.get_or_insert_with(|| {
            // An adapter that cannot take a sound simply stays silent for it.
            SoundKind::ALL.map(|kind| audio.load_sound(&synthesize(kind)).ok())
        });
        let at = SoundKind::ALL.iter().position(|each| *each == kind)?;
        loaded[at]
    }

    fn once(&mut self, audio: &mut dyn AudioPort, kind: SoundKind, gain: f32, pitch: f32) {
        if let Some(sound) = self.sound(audio, kind) {
            let _ = audio.play(
                sound,
                PlayDesc {
                    gain,
                    pitch,
                    ..PlayDesc::default()
                },
            );
        }
    }

    /// Brings the sounds in line with a player's status. `near_sea` is how
    /// close the player is to open water, 0 for far to 1 for at the shore.
    pub fn update(
        &mut self,
        audio: &mut dyn AudioPort,
        status: &PlayerStatus,
        near_sea: f32,
        elapsed_seconds: f32,
    ) {
        // The first status only sets the counts, so joining a session late
        // does not play every footstep there has been.
        if self.primed {
            if status.footsteps != self.footsteps {
                // Alternate feet differ a little.
                let pitch = if status.footsteps.is_multiple_of(2) {
                    0.94
                } else {
                    1.06
                };
                self.once(audio, SoundKind::Footstep, 0.7, pitch);
            }
            if status.landings != self.landings {
                self.once(audio, SoundKind::Landing, 0.9, 1.0);
            }
            if status.splashes != self.splashes {
                self.once(audio, SoundKind::Splash, 0.9, 1.0);
            }
        }
        self.primed = true;
        self.footsteps = status.footsteps;
        self.landings = status.landings;
        self.splashes = status.splashes;

        // The engine runs while driving and follows its speed.
        if status.activity == PlayerActivity::Driving {
            let desc = PlayDesc {
                gain: 0.35 + 0.25 * (status.engine_rpm / 6_000.0).clamp(0.0, 1.0),
                pitch: (status.engine_rpm / ENGINE_RECORDED_RPM).clamp(0.4, 4.0),
                looped: true,
                ..PlayDesc::default()
            };
            match self.engine {
                Some(voice) => {
                    let _ = audio.update_voice(voice, desc);
                }
                None => {
                    if let Some(sound) = self.sound(audio, SoundKind::Engine) {
                        self.engine = audio.play(sound, desc).ok();
                    }
                }
            }
        } else if let Some(voice) = self.engine.take() {
            let _ = audio.stop(voice, 0.4);
        }

        // The surf fades with distance from the sea.
        let target = near_sea.clamp(0.0, 1.0) * SURF_GAIN;
        let step = SURF_FADE_PER_S * elapsed_seconds.clamp(0.0, 1.0);
        self.surf_gain += (target - self.surf_gain).clamp(-step, step);
        let desc = PlayDesc {
            gain: self.surf_gain,
            looped: true,
            bus: AudioBus::Ambience,
            ..PlayDesc::default()
        };
        match self.surf {
            Some(voice) if self.surf_gain <= 0.001 => {
                let _ = audio.stop(voice, 0.2);
                self.surf = None;
            }
            Some(voice) => {
                let _ = audio.update_voice(voice, desc);
            }
            None if self.surf_gain > 0.001 => {
                if let Some(sound) = self.sound(audio, SoundKind::Surf) {
                    self.surf = audio.play(sound, desc).ok();
                }
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullAudio;

    #[test]
    fn every_sound_is_a_well_formed_wav_that_is_heard_and_not_clipped() {
        for kind in SoundKind::ALL {
            let wav = synthesize(kind);
            assert_eq!(&wav[..4], b"RIFF");
            assert_eq!(&wav[8..16], b"WAVEfmt ");
            let data_bytes = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
            assert_eq!(wav.len(), 44 + data_bytes);
            assert_eq!(
                u32::from_le_bytes(wav[4..8].try_into().unwrap()) as usize,
                wav.len() - 8
            );
            let samples: Vec<i16> = wav[44..]
                .chunks(2)
                .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
                .collect();
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
            let clipped = samples
                .iter()
                .filter(|s| s.unsigned_abs() >= 32_767)
                .count();
            assert!(peak > 6_000, "{kind:?} is too quiet: {peak}");
            assert!(clipped * 200 < samples.len(), "{kind:?} clips");
            assert_eq!(wav, synthesize(kind), "{kind:?} is not repeatable");
        }
    }

    #[test]
    fn sounds_follow_the_status() {
        let mut audio = NullAudio::new();
        let mut sounds = PlaySounds::new();
        let mut status = PlayerStatus {
            footsteps: 40,
            ..PlayerStatus::default()
        };
        // Joining: the count so far makes no sound.
        sounds.update(&mut audio, &status, 0.0, 0.016);
        assert_eq!(audio.active_voices(), 0);
        // One-shot sounds leave nothing running on the null adapter.
        status.footsteps = 41;
        status.splashes = 1;
        sounds.update(&mut audio, &status, 0.0, 0.016);
        assert_eq!(audio.active_voices(), 0);

        // Driving starts the engine once and stopping driving ends it.
        let before = audio.active_voices();
        status.activity = PlayerActivity::Driving;
        status.engine_rpm = 3_000.0;
        sounds.update(&mut audio, &status, 0.0, 0.016);
        sounds.update(&mut audio, &status, 0.0, 0.016);
        assert_eq!(audio.active_voices(), before + 1);
        status.activity = PlayerActivity::OnFoot;
        sounds.update(&mut audio, &status, 0.0, 0.016);
        assert_eq!(audio.active_voices(), before);

        // The surf comes in near the sea and goes when far from it.
        for _ in 0..120 {
            sounds.update(&mut audio, &status, 1.0, 0.016);
        }
        assert_eq!(audio.active_voices(), before + 1);
        assert!((sounds.surf_gain - SURF_GAIN).abs() < 1e-3);
        for _ in 0..120 {
            sounds.update(&mut audio, &status, 0.0, 0.016);
        }
        assert_eq!(audio.active_voices(), before);
    }
}
