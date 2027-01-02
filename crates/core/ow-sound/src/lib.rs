//! Sound.
//!
//! A [`Recipe`] is one sound of the world: an engine, a gull, glass
//! breaking. [`Recipe::render`] works it out from arithmetic, so that the
//! world is heard before there is a library of recordings, and a recording
//! can take the place of any one of them. Each says how loud the real thing
//! is, in decibels a metre away ([`Recipe::level_db`]), and
//! [`Recipe::nature`] says what it should measure like, which the tests hold
//! it to with [`Measured`].
//!
//! [`level_at_db`], [`clear_below_hz`] and [`delay_s`] are how loud, how dull
//! and how late it is some way off. [`Ear`] turns true loudness, which spans
//! more than any loudspeaker can, into what is played: it opens to quiet
//! places and closes to loud ones, as hearing does.
//!
//! A [`Score`] is music of the world's own, written as it is played to follow what happens.
//!
//! [`Head`] is what a head does to a sound on its way to each ear, for who listens with
//! headphones.
//!
//! A [`Noise`] is something that happened and was heard: what struck what,
//! how hard and where. The server says them and clients play them.
//!
//! All of it is plain maths with no clock of its own.

mod ear;
mod head;
mod measure;
mod noise;
mod radio;
mod recipe;
mod score;
mod synth;
mod tape;
mod travel;
mod wave;

pub use ear::{Ear, EarRules};
pub use head::Head;
pub use measure::{BANDS_HZ, Measured};
pub use noise::{MOST_NOISES, NOISES_MAGIC, Noise, NoiseKind, Noises, Voicing, voice_of};
pub use radio::{OnAir, RADIO_HZ, Radio, Station};
pub use recipe::{Nature, Recipe};
pub use score::{Follows, Mood, SCORE_HZ, Score, Turn};
pub use travel::{SPEED_OF_SOUND_M_S, clear_below_hz, delay_s, level_at_db, louder_together_db};
pub use wave::{RATE_HZ, read_wav, wav, wav_of};
