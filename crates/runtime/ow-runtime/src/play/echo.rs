//! Takes what the loudspeakers play out of what the microphone hears.
//!
//! Without it, a player with loudspeakers sends everyone their own voices
//! back. What was played and what was heard come in uneven pieces at every
//! frame of the client's; here they are cut into frames that belong
//! together, for an [`EchoPort`] to compare.

use ow_port_audio::{AudioPort, Played};
use ow_port_voice::{EchoPort, Resampler, VOICE_FRAME_SAMPLES, VOICE_RATE_HZ, VoiceError};

/// How long what was heard waits for what was played, in samples: 80 ms.
/// Then the loudspeakers are taken to have been silent.
const WAITS_MOST: usize = VOICE_RATE_HZ as usize * 80 / 1000;
/// How much more may have been played than was heard, in samples: 300 ms.
/// The rest is what the microphone missed, and is dropped.
const AHEAD_MOST: usize = VOICE_RATE_HZ as usize * 300 / 1000;

/// What was played and heard and has not been compared yet.
#[derive(Default)]
pub(crate) struct EchoPath {
    keeping: bool,
    /// The rate the loudspeakers run at, in samples a second, and what turns
    /// it into the rate of speech.
    rate: Option<(u32, Resampler)>,
    played: Vec<f32>,
    heard: Vec<f32>,
    /// How many samples of silence stood in for what had not come yet. As
    /// many are dropped when it does, so that the two stay in step.
    owed: usize,
}

impl EchoPath {
    /// Forgets what was not compared, when the microphone closes.
    pub(crate) fn stop(&mut self, audio: &mut dyn AudioPort) {
        if self.keeping {
            audio.keep_played(false);
            let _ = audio.take_played();
        }
        *self = Self::default();
    }

    /// Takes what was just heard, and gives back what is ready of it without
    /// the echo.
    pub(crate) fn take(
        &mut self,
        audio: &mut dyn AudioPort,
        echo: &mut dyn EchoPort,
        heard: Vec<f32>,
    ) -> Result<Vec<f32>, VoiceError> {
        if !self.keeping {
            self.keeping = true;
            audio.keep_played(true);
        }
        let played = audio.take_played();
        self.compare(&played, echo, heard)
    }

    fn compare(
        &mut self,
        played: &Played,
        echo: &mut dyn EchoPort,
        heard: Vec<f32>,
    ) -> Result<Vec<f32>, VoiceError> {
        if played.rate_hz == 0 {
            // Nothing is played, so there is no echo.
            let mut clean = std::mem::take(&mut self.heard);
            clean.extend(heard);
            return Ok(clean);
        }
        if self
            .rate
            .as_ref()
            .is_none_or(|(hz, _)| *hz != played.rate_hz)
        {
            self.rate = Resampler::from_rate(played.rate_hz).map(|new| (played.rate_hz, new));
        }
        if let Some((_, resampler)) = &mut self.rate {
            self.played.extend(resampler.take(&played.samples));
        }
        self.heard.extend(heard);
        let late = self.owed.min(self.played.len());
        self.played.drain(..late);
        self.owed -= late;
        let missed = self
            .played
            .len()
            .saturating_sub(self.heard.len() + AHEAD_MOST);
        self.played.drain(..missed);

        let mut clean = Vec::new();
        while self.heard.len() >= VOICE_FRAME_SAMPLES {
            if self.played.len() < VOICE_FRAME_SAMPLES {
                if self.heard.len() < WAITS_MOST {
                    break;
                }
                self.owed += VOICE_FRAME_SAMPLES - self.played.len();
                self.played.resize(VOICE_FRAME_SAMPLES, 0.0);
            }
            let played: Vec<f32> = self.played.drain(..VOICE_FRAME_SAMPLES).collect();
            let heard: Vec<f32> = self.heard.drain(..VOICE_FRAME_SAMPLES).collect();
            clean.extend(echo.clean(&played, &heard)?);
        }
        Ok(clean)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Takes an echo that is exactly what was played, 720 samples later.
    #[derive(Default)]
    struct Exact {
        played: Vec<f32>,
        heard: usize,
    }

    const LATER: usize = 720;

    impl EchoPort for Exact {
        fn adapter_name(&self) -> String {
            "exact".to_owned()
        }
        fn clean(&mut self, played: &[f32], heard: &[f32]) -> Result<Vec<f32>, VoiceError> {
            self.played.extend_from_slice(played);
            Ok(heard
                .iter()
                .map(|sample| {
                    let at = self.heard;
                    self.heard += 1;
                    let echo = at.checked_sub(LATER).map_or(0.0, |at| self.played[at]);
                    sample - echo
                })
                .collect())
        }
    }

    fn sound(at: usize) -> f32 {
        ((at * at) % 97) as f32 / 97.0
    }

    /// Runs `seconds` of client frames over which played and heard sound
    /// come in the pieces `pieces` says, and gives what is left.
    fn left(path: &mut EchoPath, pieces: &[(usize, usize)]) -> Vec<f32> {
        let mut echo = Exact::default();
        let (mut played_at, mut heard_at) = (0, 0);
        let mut left = Vec::new();
        for (played, heard) in pieces {
            let samples = (played_at..played_at + played).map(sound).collect();
            played_at += played;
            let ear = (heard_at..heard_at + heard)
                .map(|at| at.checked_sub(LATER).map_or(0.0, sound))
                .collect();
            heard_at += heard;
            let played = Played {
                rate_hz: VOICE_RATE_HZ,
                samples,
            };
            left.extend(path.compare(&played, &mut echo, ear).unwrap());
        }
        left
    }

    #[test]
    fn what_comes_in_uneven_pieces_is_compared_in_step() {
        let pieces: Vec<(usize, usize)> = (0..200)
            .map(|frame| ([800, 0, 400, 400][frame % 4], [0, 240, 960, 400][frame % 4]))
            .collect();
        let left = left(&mut EchoPath::default(), &pieces);
        assert!(left.len() > 70_000, "{}", left.len());
        assert!(left.iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn a_pause_in_what_is_played_does_not_put_the_rest_out_of_step() {
        // Nothing comes of what was played for 200 ms, and then all of it.
        let mut pieces = vec![(400, 400); 20];
        pieces.extend(vec![(0, 400); 12]);
        pieces.push((12 * 400, 0));
        pieces.extend(vec![(400, 400); 60]);
        let left = left(&mut EchoPath::default(), &pieces);
        let wrong = left.iter().filter(|sample| **sample != 0.0).count();
        // What was played too late to be known of stays in.
        assert!(wrong < 5_500, "{wrong} samples of echo");
        assert!(left[left.len() - 20_000..].iter().all(|left| *left == 0.0));
    }

    #[test]
    fn with_nothing_played_what_is_heard_comes_straight_back() {
        let heard: Vec<f32> = (0..700).map(sound).collect();
        let mut path = EchoPath::default();
        let mut echo = Exact::default();
        let back = path.compare(&Played::default(), &mut echo, heard.clone());
        assert_eq!(back, Ok(heard));
    }
}
