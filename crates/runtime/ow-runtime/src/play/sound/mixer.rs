//! From what there is to hear to what the audio port plays.
//!
//! Each frame the rest of the module says what sounds and how loud it really
//! is. The mixer works out what is left of it where the ear is, lets the ear
//! get used to the loudest of it, and starts, changes and stops the port's
//! voices to match. Nothing drowned by something louder is played, which is
//! also what keeps the number of voices down.

use super::brought::{Brought, Heard};
use super::radio::{Playing, Receivers, Set};
use super::scene::{Around, Shut, SoundScene};
use crate::earth::TileInbox;
use crate::errands;
use crate::{ClientPorts, ModsHere};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_audio::{AudioBus, AudioPort, PlayDesc, SoundHandle, VoiceHandle};
use ow_port_task::TaskId;
use ow_sound::{Ear, EarRules, Recipe, clear_below_hz, delay_s, level_at_db, louder_together_db};
use std::collections::BTreeMap;

/// The most sounds that go on and on at once. The quietest beyond that are
/// left out.
const MOST_LOOPS: usize = 26;
/// The most sounds on their way that are kept.
const MOST_WAITING: usize = 64;
/// How late something may be heard because its sound was still being made, in seconds.
const LATE_S: f64 = 0.3;
/// How long a sound that goes on takes to end when nothing makes it any
/// more, in seconds.
const ENDS_S: f32 = 0.25;
/// How long the ear minds a sound that is played once, in seconds.
const MINDED_S: f64 = 0.3;
/// The mixer has done the work of distance by the time it asks for a sound,
/// so the port is told of distances at which it does none, in metres.
const NO_FALL_OFF_M: (f32, f32) = (1.0e7, 1.0e9);
/// What a wall between a sound and the ear takes from it, in decibels, and
/// the pitch it leaves nothing above, in hertz.
const BEHIND_WALL: (f32, f32) = (11.0, 900.0);
/// The same for being indoors with the sound outside or the other way
/// round, in a vehicle with its windows up, and under water.
const THROUGH_HOUSE: (f32, f32) = (22.0, 700.0);
/// The same for the floor between two storeys.
const THROUGH_FLOOR: (f32, f32) = (16.0, 600.0);
const THROUGH_WINDOWS: (f32, f32) = (14.0, 1_600.0);
const THROUGH_WATER: (f32, f32) = (26.0, 450.0);
/// Nothing is between the ear and what is nearer than this, in metres.
const AT_HAND_M: f64 = 3.0;
/// How long a line for someone who cannot hear stays, in seconds.
const CAPTION_S: f64 = 3.0;
/// The most of them at once.
const MOST_CAPTIONS: usize = 4;
/// How loud a sound must come out to be worth a line, as a gain.
const CAPTION_GAIN: f32 = 0.12;
/// A sound this share of the way to one side is said to be on it.
const ASIDE: f64 = 0.35;

/// The sounds that are music, and how near they have to be for other music to give way, in metres.
const TUNES: [Recipe; 5] = [
    Recipe::Organ,
    Recipe::LanternTune,
    Recipe::BlossomTune,
    Recipe::SeasideTune,
    Recipe::HarvestTune,
];
const MUSIC_WITHIN_M: f64 = 80.0;

/// What makes a sound that goes on: a word for the kind of thing, and which
/// of them.
pub(super) type Source = (&'static str, u64);

/// Something that sounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Sounding {
    pub(super) recipe: Recipe,
    /// How loud it is a metre away, or where the ear is if it has no place,
    /// in decibels.
    pub(super) level_db: f32,
    /// How fast it is played: 1 as it was made.
    pub(super) pitch: f32,
    /// Where it is, in Earth-centred metres, and how fast it moves, in
    /// metres per second. `None` for what is all around, or the player's
    /// own.
    pub(super) from: Option<(DVec3, Vec3)>,
    pub(super) bus: AudioBus,
}

impl Sounding {
    /// A sound as it was made, at a place that stands still.
    pub(super) fn at(recipe: Recipe, place: DVec3) -> Self {
        Self {
            from: Some((place, Vec3::ZERO)),
            ..Self::here(recipe)
        }
    }

    /// A sound of the player's own.
    pub(super) fn here(recipe: Recipe) -> Self {
        Self {
            recipe,
            level_db: recipe.level_db(),
            pitch: 1.0,
            from: None,
            bus: AudioBus::Effects,
        }
    }

    /// What is all around, so loud in decibels.
    pub(super) fn around(recipe: Recipe, level_db: f32) -> Self {
        Self {
            level_db,
            bus: AudioBus::Ambience,
            ..Self::here(recipe)
        }
    }

    pub(super) fn louder(self, by_db: f32) -> Self {
        Self {
            level_db: self.level_db + by_db,
            ..self
        }
    }

    pub(super) fn pitched(self, pitch: f32) -> Self {
        Self { pitch, ..self }
    }

    pub(super) fn moving(self, velocity: Vec3) -> Self {
        Self {
            from: self.from.map(|(place, _)| (place, velocity)),
            ..self
        }
    }
}

/// What is left of a sound where the ear is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Arrives {
    level_db: f32,
    clear_below_hz: f32,
    echo: f32,
}

/// Something heard, in words.
struct Caption {
    words: String,
    side: &'static str,
    until: f64,
}

/// Plays what is heard. See the module.
pub(super) struct Mixer {
    ear: Ear,
    /// Whether everything is played in the middle.
    mono: bool,
    loaded: BTreeMap<Recipe, Option<SoundHandle>>,
    /// Loaded when there is a frame to spare, so that the first of each does
    /// not come late.
    to_load: Vec<Recipe>,
    /// Whether they are made beside the frame, and the jobs that make them.
    is_helped: bool,
    making: BTreeMap<TaskId, Recipe>,
    /// Whether a sound has been made ready in this frame.
    has_loaded: bool,
    loops: BTreeMap<(Source, Recipe), VoiceHandle>,
    /// What goes on in this frame.
    wanted: BTreeMap<(Source, Recipe), Sounding>,
    /// What is played once, and when its sound sets out, in seconds of the
    /// mixer's clock.
    waiting: Vec<(f64, Sounding)>,
    /// What was heard before its sound was made: until when it may still be played, in seconds
    /// of this mixer, and how.
    late: Vec<(f64, Recipe, PlayDesc)>,
    /// How loud what was started of late is, and until when it is minded.
    minded: Vec<(f64, f32)>,
    /// Whether every sound is made as soon as it is wanted, however long that takes: onto a
    /// tape nothing comes late.
    is_patient: bool,
    /// How many seconds of what is heard go by in one of the ear's.
    pace: f32,
    seconds: f64,
    rng: SeededRng,
    captions: Vec<Caption>,
    /// The radios that play, which are made as they are heard.
    receivers: Receivers,
    /// What mods bring in files.
    pub(super) brought: Brought,
    /// What was played once, and how loud, for tests.
    #[cfg(test)]
    pub(super) played: Vec<(Recipe, f32)>,
    /// How what goes on was last asked for, for tests.
    #[cfg(test)]
    pub(super) held: Vec<PlayDesc>,
    /// How loud what goes on arrives, in decibels, for tests.
    #[cfg(test)]
    pub(super) arrived: Vec<(Recipe, f32)>,
}

impl Mixer {
    /// Hears by other rules. The ear gets used to what is loud anew.
    pub(super) fn hear_as(&mut self, rules: EarRules, mono: bool) {
        self.ear = Ear::new(rules);
        self.mono = mono;
    }

    /// Ends everything that goes on, for good.
    pub(super) fn end(&mut self, audio: &mut dyn AudioPort) {
        self.wanted.clear();
        self.waiting.clear();
        self.late.clear();
        for voice in std::mem::take(&mut self.loops).into_values() {
            let _ = audio.stop(voice, ENDS_S);
        }
        self.receivers.end(audio);
        self.brought.end(audio);
        for sound in std::mem::take(&mut self.loaded).into_values().flatten() {
            let _ = audio.unload_sound(sound);
        }
    }

    pub(super) fn new(rules: EarRules, mono: bool) -> Self {
        use Recipe::*;
        Self {
            ear: Ear::new(rules),
            mono,
            loaded: BTreeMap::new(),
            // The last is made first: what takes longest, while the player
            // still waits for the world.
            to_load: vec![
                Horn,
                Door,
                Punch,
                Splash,
                Land,
                StepWet,
                StepBoards,
                StepSand,
                StepGrass,
                StepPaving,
                Tyres,
                EngineHigh,
                EngineLow,
                Diesel,
                Leaves,
                Breaker,
                ThunderFar,
                ThunderNear,
                Blast,
                Firework,
                Surf,
                Wind,
                City,
                Cheer,
                Screams,
                Murmur,
            ],
            is_helped: false,
            making: BTreeMap::new(),
            has_loaded: false,
            loops: BTreeMap::new(),
            wanted: BTreeMap::new(),
            waiting: Vec::new(),
            late: Vec::new(),
            minded: Vec::new(),
            is_patient: false,
            pace: 1.0,
            seconds: 0.0,
            rng: SeededRng::new(0x736f_756e_6473),
            captions: Vec::new(),
            receivers: Receivers::default(),
            brought: Brought::default(),
            #[cfg(test)]
            played: Vec::new(),
            #[cfg(test)]
            held: Vec::new(),
            #[cfg(test)]
            arrived: Vec::new(),
        }
    }

    /// What this plays goes onto a tape that has the sounds which were made for `live`.
    pub(super) fn goes_onto_tape(&mut self, live: &Self) {
        self.is_patient = true;
        let made = live.loaded.iter().filter(|(_, sound)| sound.is_some());
        self.loaded = made.map(|(recipe, sound)| (*recipe, *sound)).collect();
        self.to_load
            .retain(|recipe| !self.loaded.contains_key(recipe));
    }

    /// Lets go of what has not been heard yet.
    pub(super) fn cut(&mut self) {
        self.wanted.clear();
        self.waiting.clear();
        self.late.clear();
        self.receivers.wanted.clear();
        self.brought.wanted.clear();
    }

    /// Makes a sound ready before the rest that are waiting to be.
    pub(super) fn wants(&mut self, recipe: Recipe) {
        self.to_load.push(recipe);
    }

    /// Has the sounds that wait to be made ready made beside the frame, where
    /// jobs are run there, and takes those that are.
    pub(super) fn make_beside(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox) {
        if ports.task.capabilities().runs_inline {
            return;
        }
        self.is_helped = true;
        while let Some((recipe, output)) = inbox.take_job(|job| self.making.remove(&job)) {
            let wav = errands::answer(output);
            if self.loaded.contains_key(&recipe) {
                continue;
            }
            // One that failed is made here.
            let wav = if wav.is_empty() { recipe.wav() } else { wav };
            let handle = ports.audio.load_sound(&wav).ok();
            self.loaded.insert(recipe, handle);
        }
        for recipe in std::mem::take(&mut self.to_load).into_iter().rev() {
            let is_there = self.loaded.contains_key(&recipe)
                || self.making.values().any(|making| *making == recipe);
            let Some(input) = errands::sound_input(recipe).filter(|_| !is_there) else {
                continue;
            };
            let task = ports.task.as_mut();
            let priority = errands::SOUNDS_PRIORITY;
            let job = errands::send(task, &ports.codec, priority, errands::SOUND, input);
            self.making.insert(job, recipe);
        }
    }

    /// Makes one sound ready, if any is still waiting to be.
    pub(super) fn make_ready(&mut self, audio: &mut dyn AudioPort) {
        self.has_loaded = false;
        if self.is_helped {
            return;
        }
        if let Some(recipe) = self.to_load.pop() {
            let _ = self.sound(audio, recipe, true);
        }
    }

    /// Something goes on sounding in this frame. It ends by not being said.
    pub(super) fn hold(&mut self, source: Source, sounding: Sounding) {
        self.wanted.insert((source, sounding.recipe), sounding);
    }

    /// A radio plays in this frame. It ends by not being said.
    pub(super) fn on_air(&mut self, playing: Playing) {
        self.receivers.wanted.push(playing);
    }

    /// What the player's own radio says now, in words, if it speaks.
    pub(super) fn said(&self) -> Option<&str> {
        self.receivers.said()
    }

    /// Something sounds once, a little different each time.
    pub(super) fn once(&mut self, sounding: Sounding) {
        let pitch = sounding.pitch * self.rng.range(0.95, 1.05) as f32;
        self.exactly_once(Sounding { pitch, ..sounding });
    }

    /// Something sounds once, just as it was made.
    pub(super) fn exactly_once(&mut self, sounding: Sounding) {
        if self.waiting.len() < MOST_WAITING {
            self.waiting.push((self.seconds, sounding));
        }
    }

    /// The lines for someone who cannot hear, the newest last.
    pub(super) fn captions(&self) -> impl Iterator<Item = String> {
        self.captions
            .iter()
            .map(|caption| format!("[{}{}]", caption.words, caption.side))
    }

    /// The radios that play now.
    #[cfg(test)]
    pub(super) fn stations(&self) -> Vec<(super::radio::Set, ow_sound::Station)> {
        self.receivers.stations()
    }

    /// How loud what goes on arrives, in decibels.
    #[cfg(test)]
    pub(super) fn levels(&self) -> Vec<(Recipe, f32)> {
        self.arrived.clone()
    }

    /// How many sounds were heard and are still being made.
    #[cfg(test)]
    pub(super) fn still_made(&self) -> usize {
        self.late.len()
    }

    /// Whether a sound has been made.
    #[cfg(test)]
    pub(super) fn is_ready(&self, recipe: Recipe) -> bool {
        self.loaded.get(&recipe).is_some_and(Option::is_some)
    }

    /// How many sounds go on now.
    #[cfg(test)]
    pub(super) fn going_on(&self) -> impl Iterator<Item = Recipe> {
        self.loops.keys().map(|(_, recipe)| *recipe)
    }

    /// A sound made ready for the port: made now if it must be, but no more
    /// than one that can wait in a frame.
    fn sound(
        &mut self,
        audio: &mut dyn AudioPort,
        recipe: Recipe,
        can_wait: bool,
    ) -> Option<SoundHandle> {
        if let Some(loaded) = self.loaded.get(&recipe) {
            return *loaded;
        }
        let can_wait = can_wait && !self.is_patient;
        if can_wait && self.is_helped {
            self.to_load.push(recipe);
            return None;
        }
        if can_wait && self.has_loaded {
            return None;
        }
        self.has_loaded = true;
        // An adapter that cannot take a sound simply stays silent for it.
        let handle = audio.load_sound(&recipe.wav()).ok();
        self.loaded.insert(recipe, handle);
        handle
    }

    fn arrives(sounding: &Sounding, ear: &Transform, around: &Around) -> Arrives {
        Self::arriving(sounding.level_db, sounding.from, sounding.bus, ear, around)
    }

    /// What is left of something so loud a metre away, in decibels.
    fn arriving(
        level_db: f32,
        from: Option<(DVec3, Vec3)>,
        bus: AudioBus,
        ear: &Transform,
        around: &Around,
    ) -> Arrives {
        let Some((place, _)) = from else {
            return Arrives {
                level_db,
                clear_below_hz: f32::INFINITY,
                // One's own steps ring in a hall too.
                echo: if bus == AudioBus::Effects {
                    around.echo * 0.5
                } else {
                    0.0
                },
            };
        };
        let away_m = place.distance(ear.translation);
        let mut level_db = level_at_db(level_db, away_m as f32);
        let mut clear_hz = clear_below_hz(away_m as f32);
        if away_m > AT_HAND_M {
            let between = match around.shut {
                Shut::Out if around.is_behind_wall(place) => Some(BEHIND_WALL),
                Shut::Out => around.rock_takes(place),
                Shut::House if around.is_behind_wall(place) => Some(THROUGH_HOUSE),
                Shut::House if around.is_on_another_storey(place) => Some(THROUGH_FLOOR),
                Shut::House => None,
                Shut::Vehicle => Some(THROUGH_WINDOWS),
                Shut::Water => Some(THROUGH_WATER),
            };
            if let Some((takes_db, leaves_hz)) = between {
                level_db -= takes_db;
                clear_hz = clear_hz.min(leaves_hz);
            }
        }
        Arrives {
            level_db,
            clear_below_hz: clear_hz,
            // Of what is far off, more comes by way of the walls.
            echo: (around.echo * (1.0 + (away_m / 40.0).min(1.0) as f32)).min(1.0),
        }
    }

    fn desc(&self, sounding: &Sounding, arrives: &Arrives, gain: f32, looped: bool) -> PlayDesc {
        PlayDesc {
            position: sounding.from.filter(|_| !self.mono).map(|(place, _)| place),
            velocity: sounding.from.map_or(Vec3::ZERO, |(_, velocity)| velocity),
            gain,
            pitch: sounding.pitch * self.pace,
            looped,
            reference_distance_m: NO_FALL_OFF_M.0,
            max_distance_m: NO_FALL_OFF_M.1,
            clear_below_hz: arrives.clear_below_hz,
            echo: arrives.echo,
            bus: sounding.bus,
        }
    }

    /// Plays this frame.
    pub(super) fn play(
        &mut self,
        audio: &mut dyn AudioPort,
        scene: &SoundScene<'_>,
        mods: Option<&ModsHere>,
    ) {
        let (ear, around) = (&scene.ear, scene.around);
        let elapsed_s = if scene.elapsed_s.is_finite() {
            scene.elapsed_s.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.seconds += elapsed_s;
        self.pace = scene.film.map_or(1.0, |film| film.pace.max(0.01));
        self.has_loaded = false;
        let now = self.seconds;

        // What has come all the way here by now.
        let mut come = Vec::new();
        self.waiting.retain(|(since, sounding)| {
            let way_m = sounding
                .from
                .map_or(0.0, |(place, _)| place.distance(ear.translation));
            let is_here = now - since >= delay_s(way_m);
            if is_here {
                come.push(*sounding);
            }
            !is_here
        });
        let come: Vec<(Sounding, Arrives)> = come
            .into_iter()
            .map(|sounding| (sounding, Self::arrives(&sounding, ear, around)))
            .collect();
        let going: Vec<((Source, Recipe), Sounding, Arrives)> = std::mem::take(&mut self.wanted)
            .into_iter()
            .map(|(key, sounding)| (key, sounding, Self::arrives(&sounding, ear, around)))
            .collect();

        #[cfg(test)]
        {
            let going = going.iter();
            self.arrived = going
                .map(|((_, recipe), _, arrives)| (*recipe, arrives.level_db))
                .collect();
        }

        let on_air: Vec<(Playing, Arrives)> = std::mem::take(&mut self.receivers.wanted)
            .into_iter()
            .map(|playing| {
                let mut arrives =
                    Self::arriving(playing.level_db, playing.from, AudioBus::Music, ear, around);
                arrives.clear_below_hz = arrives.clear_below_hz.min(playing.clear_below_hz);
                (playing, arrives)
            })
            .collect();

        let brought: Vec<(Heard, Arrives)> = std::mem::take(&mut self.brought.wanted)
            .into_iter()
            .map(|heard| {
                let from = heard.from.map(|at| (at, Vec3::ZERO));
                let bus = AudioBus::Effects;
                (
                    heard,
                    Self::arriving(heard.level_db, from, bus, ear, around),
                )
            })
            .collect();

        self.minded.retain(|(until, _)| *until > now);
        self.minded.extend(
            come.iter()
                .map(|(_, arrives)| (now + MINDED_S, arrives.level_db)),
        );
        let loudest_db = going
            .iter()
            .map(|(_, _, arrives)| arrives.level_db)
            .chain(self.minded.iter().map(|(_, level_db)| *level_db))
            .chain(on_air.iter().map(|(_, arrives)| arrives.level_db))
            .chain(brought.iter().map(|(_, arrives)| arrives.level_db))
            .fold(f32::NEG_INFINITY, louder_together_db);
        self.ear.hear(loudest_db, elapsed_s as f32);

        self.play_going(audio, going);
        self.play_radios(audio, on_air, elapsed_s);
        self.captions.retain(|caption| caption.until > now);
        self.play_late(audio, now);
        self.play_brought(audio, mods, brought, ear);
        for (sounding, arrives) in come {
            let Some(gain) = self.ear.gain(arrives.level_db) else {
                continue;
            };
            let desc = self.desc(&sounding, &arrives, gain, false);
            if self.is_helped && !self.loaded.contains_key(&sounding.recipe) {
                // It takes longer than a frame to make, and nobody hears that it is one late.
                self.to_load.push(sounding.recipe);
                self.late.push((now + LATE_S, sounding.recipe, desc));
            } else if let Some(sound) = self.sound(audio, sounding.recipe, false) {
                let _ = audio.play(sound, desc);
            }
            #[cfg(test)]
            self.played.push((sounding.recipe, gain));
            if let Some(words) = sounding.recipe.caption().filter(|_| gain >= CAPTION_GAIN) {
                self.caption(words.to_owned(), sounding.from.map(|it| it.0), ear);
            }
        }
        if !self.has_loaded {
            self.make_ready(audio);
        }
    }

    /// Plays what was still being made when it was heard, unless that took too long.
    fn play_late(&mut self, audio: &mut dyn AudioPort, now: f64) {
        let loaded = &self.loaded;
        self.late.retain(|(until, recipe, desc)| {
            let Some(sound) = loaded.get(recipe) else {
                return *until > now;
            };
            if let Some(sound) = sound.filter(|_| *until > now) {
                let _ = audio.play(sound, *desc);
            }
            false
        });
    }

    fn play_radios(
        &mut self,
        audio: &mut dyn AudioPort,
        on_air: Vec<(Playing, Arrives)>,
        elapsed_s: f64,
    ) {
        let heard: Vec<(Playing, PlayDesc)> = on_air
            .into_iter()
            .filter_map(|(playing, arrives)| {
                let gain = self.ear.gain(arrives.level_db)?;
                let as_sounding = Sounding {
                    from: playing.from,
                    bus: AudioBus::Music,
                    // Only where it is and what it goes to are asked of it.
                    ..Sounding::here(Recipe::Tick)
                };
                let desc = self.desc(&as_sounding, &arrives, gain, false);
                Some((playing, desc))
            })
            .collect();
        self.receivers.play(audio, &heard, elapsed_s);
    }

    /// Plays what mods bring.
    fn play_brought(
        &mut self,
        audio: &mut dyn AudioPort,
        mods: Option<&ModsHere>,
        brought: Vec<(Heard, Arrives)>,
        ear: &Transform,
    ) {
        let heard = brought.into_iter().filter_map(|(heard, arrives)| {
            let gain = self.ear.gain(arrives.level_db)?;
            let as_sounding = Sounding {
                from: heard.from.map(|at| (at, Vec3::ZERO)),
                // Only where it is and what it goes to are asked of it.
                ..Sounding::here(Recipe::Tick)
            };
            Some((heard, self.desc(&as_sounding, &arrives, gain, false)))
        });
        let heard: Vec<(Heard, PlayDesc)> = heard.collect();
        for (words, from, gain) in self.brought.play(audio, mods, &heard) {
            if gain >= CAPTION_GAIN {
                self.caption(words, from, ear);
            }
        }
    }

    /// Brings the voices that go on in line with what goes on.
    fn play_going(
        &mut self,
        audio: &mut dyn AudioPort,
        going: Vec<((Source, Recipe), Sounding, Arrives)>,
    ) {
        let mut heard: Vec<(f32, (Source, Recipe), Sounding, Arrives)> = going
            .into_iter()
            .filter_map(|(key, sounding, arrives)| {
                Some((self.ear.gain(arrives.level_db)?, key, sounding, arrives))
            })
            .collect();
        heard.sort_by(|a, b| b.0.total_cmp(&a.0));
        heard.truncate(MOST_LOOPS);
        let mut ending = std::mem::take(&mut self.loops);
        #[cfg(test)]
        self.held.clear();
        for (gain, key, sounding, arrives) in heard {
            let desc = self.desc(&sounding, &arrives, gain, true);
            #[cfg(test)]
            self.held.push(desc);
            if let Some(voice) = ending.remove(&key)
                && audio.update_voice(voice, desc).is_ok()
            {
                self.loops.insert(key, voice);
                continue;
            }
            if let Some(sound) = self.sound(audio, sounding.recipe, true)
                && let Ok(voice) = audio.play(sound, desc)
            {
                self.loops.insert(key, voice);
            }
        }
        for voice in ending.into_values() {
            let _ = audio.stop(voice, ENDS_S);
        }
    }

    /// A line for something that has no place.
    pub(super) fn says(&mut self, words: &str) {
        self.caption(words.to_owned(), None, &Transform::IDENTITY);
    }

    /// Whether anything that makes music is to be heard in this frame, other than the radio of a
    /// car that goes by.
    pub(super) fn has_other_music(&self, ear: DVec3) -> bool {
        let played = &self.receivers.wanted;
        let goes_on = self.wanted.iter().any(|((_, recipe), sounding)| {
            let is_near = |(place, _): (DVec3, Vec3)| place.distance(ear) < MUSIC_WITHIN_M;
            TUNES.contains(recipe) && sounding.from.is_none_or(is_near)
        });
        goes_on || played.iter().any(|it| !matches!(it.set, Set::Of(_)))
    }

    fn caption(&mut self, words: String, from: Option<DVec3>, ear: &Transform) {
        let side = from.map_or("", |place| {
            let way = (place - ear.translation).normalize_or(DVec3::ZERO);
            let right = way.dot(ear.rotation.rotate(Vec3::X).as_dvec3());
            if right > ASIDE {
                ", to the right"
            } else if right < -ASIDE {
                ", to the left"
            } else if way.dot(ear.rotation.rotate(-Vec3::Z).as_dvec3()) < 0.0 {
                ", behind"
            } else {
                ""
            }
        });
        self.captions.retain(|caption| caption.words != words);
        self.captions.push(Caption {
            words,
            side,
            until: self.seconds + CAPTION_S,
        });
        if self.captions.len() > MOST_CAPTIONS {
            self.captions.remove(0);
        }
    }
}
