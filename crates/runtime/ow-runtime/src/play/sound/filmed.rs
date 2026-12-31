//! The sound of a film that is written to a file: heard onto a tape, one frame of the film
//! after another, however long each takes to draw.

use super::WorldSound;
use super::scene::{FixedSound, SoundScene};
use ow_math::Vec3;
use ow_port_audio::{AudioPort, AudioTape};
use std::fmt;

/// How many moments of sound a film has to a second: as every camera writes it.
pub(crate) const FILM_SOUND_HZ: u32 = 48_000;

/// What is heard in a film as it is written.
pub(crate) struct FilmSound {
    tape: Box<dyn AudioTape>,
    sound: WorldSound,
    /// Whether a shot has begun of which nothing was heard yet.
    is_cut: bool,
}

impl fmt::Debug for FilmSound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilmSound")
            .field("is_cut", &self.is_cut)
            .finish()
    }
}

impl FilmSound {
    /// The sound of a film for whoever hears the world as `live` through `audio`. `None` where
    /// there are no tapes.
    pub(crate) fn new(audio: &mut dyn AudioPort, live: &WorldSound) -> Option<Self> {
        Some(Self {
            tape: audio.open_tape(FILM_SOUND_HZ)?,
            sound: live.onto_tape(),
            is_cut: false,
        })
    }

    /// Whether a sound goes on in it now.
    #[cfg(test)]
    pub(super) fn goes_on(&self, recipe: ow_sound::Recipe) -> bool {
        self.sound.mixer.going_on().any(|other| other == recipe)
    }

    /// Another shot begins with what is heard next.
    pub(crate) fn cut(&mut self) {
        self.is_cut = true;
    }

    /// Makes one of the sounds that will be wanted ready, while the film waits for the place.
    pub(crate) fn get_ready(&mut self, fixed: &[FixedSound]) {
        self.sound.get_ready(self.tape.as_mut(), fixed);
    }

    /// Plays one frame of the film, `moments` long, by an ear that moves at `velocity` metres
    /// per second. Returns it as a file has it: two whole numbers of 16 bits for each moment,
    /// the left one and then the right one, the lower byte first.
    pub(crate) fn frame(
        &mut self,
        scene: &SoundScene<'_>,
        velocity: Vec3,
        moments: u32,
    ) -> Vec<u8> {
        if std::mem::take(&mut self.is_cut) {
            self.sound.cut();
        }
        self.tape.set_listener(scene.ear, velocity);
        self.sound.update(self.tape.as_mut(), scene);
        let wound = self.tape.wind(moments);
        let whole = |sample: f32| (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        wound
            .into_iter()
            .flat_map(|sample| whole(sample).to_le_bytes())
            .collect()
    }
}
