//! What a player hears.
//!
//! Every sound comes from [`ow_sound`], which makes each from arithmetic and
//! says how loud the real thing is. This module says what sounds in each
//! frame: the player's own steps and engine (`own`), everyone and
//! everything else that moves (`others`), radios (`radio`), the air, the sea and
//! the town (`air`), and what the server says was heard. Music of the world's own
//! follows all of it (`score`). A mixer turns that into
//! what the audio port plays.

mod air;
mod brought;
mod camps;
mod evenings;
mod filmed;
mod gatherings;
mod handling;
mod lawns;
mod loads;
mod machines;
mod mixer;
mod others;
mod outings;
mod own;
mod radio;
mod scene;
mod score;
mod squares;
mod steps;
mod talk;
mod troubles;
mod worn;

pub(crate) use brought::LONGEST_S as LONGEST_MOD_SOUND_S;
pub(crate) use filmed::{FILM_SOUND_HZ, FilmSound};
pub use scene::{
    Around, Block, Creek, Filmed, FixedSound, FromMods, Harbor, HouseWork, Ride, Shut, SmallCall,
    SoundScene, Underfoot,
};
pub(crate) use squares::is_heard;

use crate::ClientPorts;
use crate::earth::TileInbox;
use mixer::{Mixer, Sounding};
use ow_port_audio::{AudioBus, AudioPort, Outlet, Space};
use ow_session::PlayerActivity;
use ow_sound::{EarRules, NoiseKind, Recipe};

/// A splash this near the player is their own, which is played already, in
/// metres.
const OWN_WITHIN_M: f64 = 2.5;

/// What goes on longer than its sound is long: it is said anew before that ends.
const GO_ON: &[NoiseKind] = &[
    NoiseKind::Saws,
    NoiseKind::Winch,
    NoiseKind::Pump,
    NoiseKind::Pours,
    NoiseKind::Charges,
    NoiseKind::LiftRuns,
    NoiseKind::CoastSiren,
    NoiseKind::Leaks,
    NoiseKind::Washes,
    NoiseKind::HullSinks,
    NoiseKind::FireWarning,
    NoiseKind::LadderTurns,
    NoiseKind::LadderSlides,
];
/// What sounds in a bus or a tram for those who ride it: it goes with them. How near them it
/// begins, in metres, and how much is left of it under a ceiling two metres off, in decibels.
const ABOARD: &[NoiseKind] = &[
    NoiseKind::FareTaken,
    NoiseKind::NextStop,
    NoiseKind::StopBell,
];
const ABOARD_WITHIN_M: f64 = 9.0;
const ABOARD_DB: f32 = -2.0;

/// How much louder it is to put down a building than something small, in decibels, and how fast
/// the sound of it is played.
const LARGE_DB: f32 = 8.0;
const LARGE_PITCH: f32 = 0.55;

/// How a player wants to hear the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hearing {
    /// How loud and quiet sounds come out beside each other. See
    /// [`EarRules::night`] for playing late.
    pub ear: EarRules,
    /// Shows a line for each sound that matters, for a player who cannot
    /// hear it.
    pub captions: bool,
    /// Plays everything in the middle, for a player who hears with one ear or
    /// has one speaker. What passes by is then not raised and lowered.
    pub mono: bool,
    /// What the player listens through. With headphones, what sounds has a place all round the
    /// head, above and below too. Nothing can tell which it is, so the player says it.
    pub outlet: Outlet,
    /// Plays music of the world's own that follows what happens to the player.
    pub score: bool,
    /// The volume of each group of sounds.
    pub volumes: Volumes,
}

impl Default for Hearing {
    fn default() -> Self {
        Self {
            ear: EarRules::default(),
            captions: false,
            mono: false,
            outlet: Outlet::default(),
            score: true,
            volumes: Volumes::default(),
        }
    }
}

/// How loud each group of sounds is played, as a linear gain where 1 is as
/// it comes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Volumes {
    /// What happens in the world.
    pub effects: f32,
    /// The air, the sea and the town.
    pub ambience: f32,
    /// Music.
    pub music: f32,
    /// Other players speaking.
    pub voice: f32,
    /// The sounds of lists and choices.
    pub interface: f32,
}

impl Default for Volumes {
    fn default() -> Self {
        Self {
            effects: 1.0,
            ambience: 1.0,
            music: 1.0,
            voice: 1.0,
            interface: 1.0,
        }
    }
}

/// Plays the sounds of the world for one player through the audio port.
pub struct WorldSound {
    hearing: Hearing,
    mixer: Mixer,
    own: own::Own,
    others: others::Others,
    outings: outings::Outings,
    camps: camps::Camps,
    evenings: evenings::Evenings,
    gatherings: gatherings::Gatherings,
    troubles: troubles::Troubles,
    handling: handling::Handling,
    air: air::Air,
    radios: radio::Radios,
    music: score::Music,
    /// Whether the port has been told the volumes.
    is_set_up: bool,
    /// What the port was last told surrounds the player.
    space: Option<Space>,
}

impl WorldSound {
    /// Nothing is heard yet.
    pub fn new(hearing: Hearing) -> Self {
        Self {
            hearing,
            mixer: Mixer::new(hearing.ear, hearing.mono),
            own: own::Own::default(),
            others: others::Others::default(),
            outings: outings::Outings::default(),
            camps: camps::Camps::default(),
            evenings: evenings::Evenings::default(),
            gatherings: gatherings::Gatherings::default(),
            troubles: troubles::Troubles::default(),
            handling: handling::Handling::default(),
            air: air::Air::default(),
            radios: radio::Radios::default(),
            music: score::Music::default(),
            is_set_up: false,
            space: None,
        }
    }

    /// The sound of a film that is written, onto a tape that was just opened beside what is
    /// heard through this: with the same sounds, and as a film is heard by anybody.
    fn onto_tape(&self) -> Self {
        let mut sound = Self::new(Hearing::default());
        sound.mixer.goes_onto_tape(&self.mixer);
        sound
    }

    /// Forgets where everything was, for a moment that does not follow on the one before.
    /// What goes on sounding ends unless it is there as well.
    pub(crate) fn cut(&mut self) {
        self.own = own::Own::default();
        self.others = others::Others::default();
        self.outings = outings::Outings::default();
        self.gatherings = gatherings::Gatherings::default();
        self.troubles = troubles::Troubles::default();
        self.handling = handling::Handling::default();
        self.evenings = evenings::Evenings::default();
        self.air = air::Air::default();
        self.mixer.cut();
    }

    /// Plays nothing in this frame.
    pub(crate) fn rest(&mut self, audio: &mut dyn AudioPort, scene: &SoundScene<'_>) {
        self.mixer.cut();
        self.mixer.play(audio, scene, None);
    }

    /// Has the sounds that will be wanted made beside the frame, where jobs are
    /// run there. It is to be called once a frame.
    pub fn make_beside(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox) {
        self.mixer.make_beside(ports, inbox);
    }

    /// Makes one of the sounds that will be wanted ready, among them those of
    /// `fixed`. Making one can take longer than a frame should, which is not
    /// seen while there is no world yet.
    pub fn get_ready(&mut self, audio: &mut dyn AudioPort, fixed: &[FixedSound]) {
        if !self.is_set_up {
            self.is_set_up = true;
            for fixed in fixed {
                self.mixer.wants(fixed.recipe);
            }
            self.set_volumes(audio);
            audio.set_outlet(self.hearing.outlet);
        }
        self.mixer.make_ready(audio);
    }

    fn set_volumes(&self, audio: &mut dyn AudioPort) {
        let volumes = self.hearing.volumes;
        for (bus, gain) in [
            (AudioBus::Effects, volumes.effects),
            (AudioBus::Ambience, volumes.ambience),
            (AudioBus::Music, volumes.music),
            (AudioBus::Voice, volumes.voice),
            (AudioBus::Interface, volumes.interface),
        ] {
            audio.set_bus_gain(bus, gain);
        }
    }

    /// Hears the world as `hearing` says from now on.
    pub fn hear_as(&mut self, audio: &mut dyn AudioPort, hearing: Hearing) {
        if self.hearing == hearing {
            return;
        }
        if self.hearing.ear != hearing.ear || self.hearing.mono != hearing.mono {
            self.mixer.hear_as(hearing.ear, hearing.mono);
        }
        self.hearing = hearing;
        if self.is_set_up {
            self.set_volumes(audio);
            audio.set_outlet(hearing.outlet);
        }
    }

    /// Plays one frame of what there is to hear.
    pub fn update(&mut self, audio: &mut dyn AudioPort, scene: &SoundScene<'_>) {
        if !self.is_set_up {
            self.get_ready(audio, scene.fixed);
        }
        if self.space != Some(scene.around.space) {
            self.space = Some(scene.around.space);
            audio.set_space(scene.around.space);
        }
        if !self.hearing.score || scene.film.is_some() {
            // A film has the sounds of where it was taken, and whoever cuts it chooses its music.
            self.music.end(audio);
        }
        if scene.film.is_some_and(|film| film.pace <= 0.0) {
            // A picture that stands still makes no sound.
            self.rest(audio, scene);
            return;
        }
        if scene.status.activity != PlayerActivity::Waiting {
            // Whoever is filmed is heard among the others.
            if scene.film.is_none() {
                self.own.sound(scene, &mut self.mixer);
            }
            let passing = self.others.sound(scene, &mut self.mixer);
            talk::sound(scene, self.others.standing(), &mut self.mixer);
            // A song that is slowed down is none.
            if scene.film.is_none_or(|film| film.pace == 1.0) {
                self.radios.sound(scene, &passing, &mut self.mixer);
            }
            let has_music = self.radios.has_the_street();
            self.outings.sound(scene, has_music, &mut self.mixer);
            self.camps.sound(scene, &mut self.mixer);
            self.evenings.sound(scene, &mut self.mixer);
            self.gatherings
                .sound(scene, self.others.running(), &mut self.mixer);
            loads::sound(scene, self.others.cars(), &mut self.mixer);
            self.troubles.sound(scene, &mut self.mixer);
            self.handling.sound(scene, &mut self.mixer);
            lawns::sound(scene, &mut self.mixer);
            squares::sound(scene, &mut self.mixer);
            if self.hearing.score && scene.film.is_none() {
                let gives_way = has_music || self.mixer.has_other_music(scene.ear.translation);
                self.music.sound(scene, gives_way, audio, &mut self.mixer);
            }
            self.air
                .sound(scene, self.others.standing(), &mut self.mixer);
            self.hear_noises(scene);
            self.mixer.brought.sound(scene, audio);
        }
        let mods = scene.from_mods.map(|from| from.mods);
        self.mixer.play(audio, scene, mods);
    }

    /// Ends everything that is heard, for a player who leaves the world.
    pub fn end(&mut self, audio: &mut dyn AudioPort) {
        self.music.end(audio);
        self.mixer.end(audio);
    }

    /// Turns the dial of the radio in the player's car by so many stations.
    /// It does nothing when they drive none.
    pub fn turn_dial(&mut self, by: i32) {
        self.radios.turn = by;
    }

    /// Calls what turns the dial down and up by the names it has on the player's device, where
    /// that is not the usual keyboard.
    pub(crate) fn call_dial_keys(&mut self, names: Option<[Option<String>; 2]>) {
        self.radios.call_keys(names);
    }

    /// The player's phone takes a picture.
    pub fn takes_picture(&mut self) {
        self.mixer.exactly_once(own::interface(Recipe::Shutter));
    }

    /// The player puts something down where they build, or takes something away there: a
    /// building, or something smaller.
    pub fn builds(&mut self, puts_down: bool, is_large: bool) {
        let sounding = match (puts_down, is_large) {
            (true, false) => own::interface(Recipe::PutDown),
            (false, false) => own::interface(Recipe::Rustle),
            (true, true) => own::interface(Recipe::PutDown)
                .louder(LARGE_DB)
                .pitched(LARGE_PITCH),
            // It comes loose with a jolt.
            (false, true) => own::interface(Recipe::PutDown).pitched(LARGE_PITCH),
        };
        self.mixer.exactly_once(sounding);
    }

    /// Lines to show: the station just tuned to, and for a player who asked
    /// for it what was heard of late.
    pub fn captions(&self) -> Vec<String> {
        let mut lines: Vec<String> = self.radios.dial().into_iter().collect();
        if self.hearing.captions {
            let said = self.mixer.said();
            lines.extend(said.map(|said| format!("[radio: {said}]")));
            lines.extend(self.mixer.captions());
        }
        lines
    }

    /// What the server said was heard.
    fn hear_noises(&mut self, scene: &SoundScene<'_>) {
        for noise in scene.noises {
            let away_m = noise.at.distance(scene.ear.translation);
            let is_own = noise.kind == NoiseKind::Splash && away_m < OWN_WITHIN_M;
            if is_own && scene.film.is_none() {
                continue;
            }
            let is_aboard = scene.status.activity == PlayerActivity::OnBus
                && scene.film.is_none()
                && away_m < ABOARD_WITHIN_M
                && ABOARD.contains(&noise.kind);
            let has_voice = noise.kind.is_spoken() || noise.kind == NoiseKind::Gasp;
            let voice = if has_voice {
                talk::voice_at(scene, noise.at)
            } else {
                1.0
            };
            for voicing in noise.voicings() {
                let mut sounding = if is_aboard {
                    Sounding::here(voicing.recipe)
                } else {
                    Sounding::at(voicing.recipe, noise.at)
                };
                let aboard_db = if is_aboard { ABOARD_DB } else { 0.0 };
                sounding.level_db = voicing.level_db + aboard_db;
                sounding.pitch = voicing.pitch * voice;
                if GO_ON.contains(&noise.kind) {
                    // Each goes on where the one before ends.
                    self.mixer.exactly_once(sounding);
                } else {
                    self.mixer.once(sounding);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
