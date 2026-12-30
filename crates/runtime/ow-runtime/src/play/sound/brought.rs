//! The sounds that mods bring in files: those that their places make by
//! themselves, and those a script has played.
//!
//! A file is decoded when it is first to be heard, one in a frame, and no
//! further than [`LONGEST_S`]. Only a few are kept decoded, whatever a world
//! asks for.

use super::scene::{FromMods, SoundScene};
use crate::{ModSound, ModsHere};
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_audio::{AudioPort, PlayDesc, SoundHandle, VoiceHandle};
use ow_sound::{delay_s, level_at_db};
use std::collections::BTreeMap;

/// The longest that a sound of a mod may go on, in seconds. One that is
/// longer is not heard at all.
pub(crate) const LONGEST_S: f64 = 30.0;
/// How many are kept decoded.
const MOST_LOADED: usize = 8;
/// How many that scripts have had played are heard at once.
const MOST_ONCE: usize = 16;
/// How loud a sound still is where a mod says it is last heard, in decibels:
/// as a quiet street is.
const LAST_HEARD_DB: f32 = 37.0;
/// From this share of the way there it is turned down further, and by how
/// much in the end, in decibels, so that it does not break off.
const FADES_FROM: f64 = 0.75;
const FADES_DB: f64 = 20.0;
/// How loud one is that is heard as if at the ear, in decibels.
const AT_EAR_DB: f32 = 66.0;
/// How high over the foot of its place a sound comes from, in metres.
const UP_M: f64 = 1.5;
/// How late one that comes again and again may still begin, in seconds.
const LATE_S: f64 = 1.0;
/// How long one takes to end when it is no longer heard, in seconds.
const ENDS_S: f32 = 0.25;

/// Which sound it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Key {
    /// What a place makes on and on, by its number among the sound lines of
    /// all mods.
    On(usize),
    /// One that is played once, by a number of its own.
    Once(u64),
}

/// A sound that is to be heard in this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Heard {
    pub(super) key: Key,
    file: u32,
    /// Where it comes from, in Earth-centred metres.
    pub(super) from: Option<DVec3>,
    /// How loud it is a metre away, or at the ear if it comes from nowhere,
    /// in decibels.
    pub(super) level_db: f32,
}

/// One that is played once.
struct Once {
    number: u64,
    sound: ModSound,
    /// When it set out, in seconds of play.
    since_s: f64,
}

/// A sound line of a mod, as it stands in the world.
struct Line {
    place: u32,
    at_deg: (f64, f64),
    file: u32,
    within_m: f32,
    every_s: Option<f64>,
    /// How many times it had come round when it was last looked at.
    round: Option<f64>,
}

/// A file made ready for the port, or not to be.
struct Loaded {
    sound: Option<SoundHandle>,
    /// When it was last of use, by a count of frames.
    used: u64,
}

/// Plays the sounds of mods.
#[derive(Default)]
pub(super) struct Brought {
    /// The mods it was last told of, by when they came.
    read: Option<u64>,
    lines: Vec<Line>,
    /// What is to be heard for those who cannot hear it, by file.
    words: Vec<String>,
    once: Vec<Once>,
    many_once: u64,
    loaded: BTreeMap<u32, Loaded>,
    voices: BTreeMap<Key, (u32, VoiceHandle)>,
    frames: u64,
    /// What there is to hear in this frame, for the mixer.
    pub(super) wanted: Vec<Heard>,
}

/// Where a place of a mod is, once its foot is known.
fn place_of(mods: &ModsHere, place: u32, at_deg: (f64, f64)) -> Option<DVec3> {
    let foot_m = mods.feet.get(&place)?;
    Some(Geodetic::from_degrees(at_deg.0, at_deg.1, foot_m + UP_M).to_ecef())
}

/// How loud something has to be a metre away to be heard as far as
/// `within_m`, when it is `away_m` metres off. `None` from further.
fn level_db(within_m: f32, away_m: f64) -> Option<f32> {
    let share = away_m / f64::from(within_m);
    let faded = ((share - FADES_FROM) / (1.0 - FADES_FROM)).max(0.0) * FADES_DB;
    (share < 1.0).then(|| LAST_HEARD_DB - level_at_db(0.0, within_m) - faded as f32)
}

impl Brought {
    /// Says what there is to hear in this frame.
    pub(super) fn sound(&mut self, scene: &SoundScene<'_>, audio: &mut dyn AudioPort) {
        self.wanted.clear();
        let Some(from) = scene.from_mods else {
            return;
        };
        if self.read != Some(from.mods.count) {
            self.read = Some(from.mods.count);
            self.turn_to(from.mods, audio);
        }
        self.come_round(&from, scene.seconds);
        for sound in from.played {
            if self.once.len() < MOST_ONCE {
                self.many_once += 1;
                self.once.push(Once {
                    number: self.many_once,
                    sound: *sound,
                    since_s: scene.seconds,
                });
            }
        }
        let ear = scene.ear.translation;
        for (number, line) in self.lines.iter().enumerate() {
            if line.every_s.is_some() || from.quiet.contains(&line.place) {
                continue;
            }
            let at = place_of(from.mods, line.place, line.at_deg);
            let level = at.and_then(|at| level_db(line.within_m, at.distance(ear)));
            self.wanted.extend(level.map(|level_db| Heard {
                key: Key::On(number),
                file: line.file,
                from: at,
                level_db,
            }));
        }
        let places = place_list(from.mods);
        let voices = &self.voices;
        self.once.retain(|once| {
            let key = Key::Once(once.number);
            let place = once.sound.place;
            let at = place.and_then(|place| {
                let at_deg = places.get(place as usize)?;
                place_of(from.mods, place, *at_deg)
            });
            if place.is_some() && at.is_none() {
                return false;
            }
            let away_m = at.map_or(0.0, |at| at.distance(ear));
            // It is on its way for a while.
            let is_begun = voices.contains_key(&key);
            let on_way_s = scene.seconds - once.since_s;
            if !is_begun && on_way_s < delay_s(away_m) {
                return true;
            }
            // An adapter need not say when one has ended.
            if on_way_s > delay_s(away_m) + LATE_S + LONGEST_S {
                return false;
            }
            // Begun and ended, or never begun.
            if !is_begun && on_way_s > delay_s(away_m) + LATE_S {
                return false;
            }
            let level_db = match at {
                Some(_) => level_db(once.sound.within_m, away_m),
                None => Some(AT_EAR_DB),
            };
            let Some(level_db) = level_db else {
                return false;
            };
            self.wanted.push(Heard {
                key,
                file: once.sound.file,
                from: at,
                level_db,
            });
            true
        });
    }

    /// Lets the sounds come round that places make every so often, for
    /// everyone at the same time.
    fn come_round(&mut self, from: &FromMods<'_>, seconds: f64) {
        for line in &mut self.lines {
            let Some(every_s) = line.every_s else {
                continue;
            };
            let round = (seconds / every_s).floor();
            if line.round.replace(round) == Some(round) || seconds - round * every_s > LATE_S {
                continue;
            }
            if !from.quiet.contains(&line.place) && self.once.len() < MOST_ONCE {
                self.many_once += 1;
                self.once.push(Once {
                    number: self.many_once,
                    sound: ModSound {
                        file: line.file,
                        place: Some(line.place),
                        within_m: line.within_m,
                    },
                    since_s: seconds,
                });
            }
        }
    }

    /// Takes up what the mods of another world have to be heard.
    fn turn_to(&mut self, mods: &ModsHere, audio: &mut dyn AudioPort) {
        self.end(audio);
        let mut first_place = 0;
        for (number, it) in mods.mods.iter().enumerate() {
            let notes = &it.things.files;
            self.words
                .extend(notes.iter().map(|note| note.words.clone()));
            for sound in &it.things.sounds {
                let file = notes.iter().position(|note| note.name == sound.file);
                let file = file.and_then(|file| mods.files.number(number, file));
                let place = it.things.places.get(sound.place);
                if let Some((file, place)) = file.zip(place) {
                    self.lines.push(Line {
                        place: (first_place + sound.place) as u32,
                        at_deg: place.at_deg,
                        file,
                        within_m: sound.within_m as f32,
                        every_s: sound.every_s,
                        round: None,
                    });
                }
            }
            first_place += it.things.places.len();
        }
    }

    /// Ends all of it and lets go of the files.
    pub(super) fn end(&mut self, audio: &mut dyn AudioPort) {
        for (_, voice) in std::mem::take(&mut self.voices).into_values() {
            let _ = audio.stop(voice, ENDS_S);
        }
        for loaded in std::mem::take(&mut self.loaded).into_values() {
            let _ = loaded.sound.map(|sound| audio.unload_sound(sound));
        }
        self.lines.clear();
        self.words.clear();
        self.once.clear();
        self.wanted.clear();
    }

    /// Plays what is heard, each as the mixer says, and ends the rest. Gives
    /// what has begun in this frame, in words, with where it comes from and
    /// how loud it is.
    pub(super) fn play(
        &mut self,
        audio: &mut dyn AudioPort,
        mods: Option<&ModsHere>,
        heard: &[(Heard, PlayDesc)],
    ) -> Vec<(String, Option<DVec3>, f32)> {
        self.frames += 1;
        let mut before = std::mem::take(&mut self.voices);
        let mut begun = Vec::new();
        let mut has_loaded = false;
        for (heard, desc) in heard {
            let is_once = matches!(heard.key, Key::Once(_));
            let desc = PlayDesc {
                looped: !is_once,
                ..*desc
            };
            if let Some(loaded) = self.loaded.get_mut(&heard.file) {
                loaded.used = self.frames;
            }
            if let Some((file, voice)) = before.remove(&heard.key) {
                if audio.update_voice(voice, desc).is_ok() {
                    self.voices.insert(heard.key, (file, voice));
                } else if let Key::Once(number) = heard.key {
                    // It has come to its end.
                    self.once.retain(|once| once.number != number);
                }
                continue;
            }
            let sound = match self.loaded.get(&heard.file) {
                Some(loaded) => loaded.sound,
                None if has_loaded => continue,
                None => {
                    let Some(bytes) = mods.and_then(|mods| mods.files.get(heard.file)) else {
                        continue;
                    };
                    has_loaded = true;
                    let sound = audio.load_sound_within(bytes, LONGEST_S).ok();
                    let used = self.frames;
                    self.loaded.insert(heard.file, Loaded { sound, used });
                    sound
                }
            };
            if let Some(voice) = sound.and_then(|sound| audio.play(sound, desc).ok()) {
                self.voices.insert(heard.key, (heard.file, voice));
                let words = self.words.get(heard.file as usize);
                if let Some(words) = words.filter(|words| !words.is_empty()) {
                    begun.push((words.clone(), heard.from, desc.gain));
                }
            }
        }
        for (_, voice) in before.into_values() {
            let _ = audio.stop(voice, ENDS_S);
        }
        self.let_go(audio);
        begun
    }

    /// Lets go of the file that was of use the longest ago, where there are
    /// too many.
    fn let_go(&mut self, audio: &mut dyn AudioPort) {
        let decoded = self.loaded.iter().filter(|(_, it)| it.sound.is_some());
        if decoded.clone().count() <= MOST_LOADED {
            return;
        }
        let playing: Vec<u32> = self.voices.values().map(|(file, _)| *file).collect();
        let oldest = decoded
            .filter(|(file, _)| !playing.contains(file))
            .min_by_key(|(_, it)| it.used)
            .map(|(file, _)| *file);
        let gone = oldest.and_then(|file| self.loaded.remove(&file)?.sound);
        let _ = gone.map(|sound| audio.unload_sound(sound));
    }

    /// The files that are decoded now.
    #[cfg(test)]
    pub(super) fn decoded(&self) -> usize {
        let loaded = self.loaded.values();
        loaded.filter(|it| it.sound.is_some()).count()
    }

    /// What sounds now.
    #[cfg(test)]
    pub(super) fn sounding(&self) -> Vec<Key> {
        self.voices.keys().copied().collect()
    }
}

/// Where every place of all mods is, in degrees north and east.
fn place_list(mods: &ModsHere) -> Vec<(f64, f64)> {
    let places = mods.mods.iter().flat_map(|it| &it.things.places);
    places.map(|place| place.at_deg).collect()
}
