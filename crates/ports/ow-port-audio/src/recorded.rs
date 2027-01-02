//! A session whose sound goes onto a tape from its beginning.

use crate::AudioTape;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The most that is wound at once, in seconds.
const WOUND_MOST_S: f64 = 10.0;

type Shared = Arc<Mutex<Box<dyn AudioTape>>>;

fn lock(tape: &Shared) -> MutexGuard<'_, Box<dyn AudioTape>> {
    tape.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An engine that plays onto a tape somebody else winds.
pub struct RecordedAudio(Shared);

crate::audio_through!(RecordedAudio, |it| lock(&it.0));

/// Winds the tape on and takes what is on it.
pub struct Recorder {
    tape: Shared,
    rate_hz: u32,
    samples: Vec<f32>,
    /// The part of a moment that was asked for and not played yet.
    owed: f64,
}

/// Parts a tape with `rate_hz` moments to a second in two: the engine, for whoever makes
/// sounds, and the recorder. Nothing is heard and nothing goes on until it is wound.
pub fn recorded(tape: Box<dyn AudioTape>, rate_hz: u32) -> (RecordedAudio, Recorder) {
    let tape = Arc::new(Mutex::new(tape));
    let recorder = Recorder {
        tape: Arc::clone(&tape),
        rate_hz: rate_hz.max(1),
        samples: Vec::new(),
        owed: 0.0,
    };
    (RecordedAudio(tape), recorder)
}

impl Recorder {
    /// Plays so many seconds more onto the tape.
    pub fn wind(&mut self, seconds: f64) {
        if !seconds.is_finite() || seconds <= 0.0 {
            return;
        }
        self.owed += seconds.min(WOUND_MOST_S) * f64::from(self.rate_hz);
        let moments = self.owed.floor();
        self.owed -= moments;
        self.samples.extend(lock(&self.tape).wind(moments as u32));
    }

    /// How many moments of sound there are to a second.
    pub fn rate_hz(&self) -> u32 {
        self.rate_hz
    }

    /// Takes what was played so far: for each moment the left sample and
    /// then the right, each from -1 to 1.
    pub fn take(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.samples)
    }
}
