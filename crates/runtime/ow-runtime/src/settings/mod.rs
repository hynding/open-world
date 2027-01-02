//! How a player wants the game to look, sound and be steered.
//!
//! Settings belong to the player and not to the world: the server never hears
//! of them, but for what a world of the player's own is to be like. They are kept as text, a name and a value to a line, so that they
//! can be read and mended by hand, and lines that mean nothing are passed over.

mod buttons;
mod ease;
mod keys;
mod language;
mod look;
mod menu;
mod pads;
mod touch;
mod units;
mod world;

pub use buttons::ButtonMap;
pub(crate) use buttons::{BUTTONS, button_name};
pub use ease::{Framing, Steadiness};
pub use keys::{ACTIONS, KeyMap};
pub(crate) use language::Interpreter;
pub use language::{Language, Phrasebooks};
pub(crate) use menu::{Elsewhere, OUTINGS_FIRST, Stands, Todo, Whereabouts};
pub use menu::{Menu, Pressed};
pub use pads::{Curve, PadHand, PadProfile, Pads};
pub use touch::{Tilting, TouchProfile};
pub use units::Units;
pub use world::{Fate, OwnWorld};

use crate::deeds::Deeds;
use crate::devices::{Rig, Rigs};
use crate::first_steps::FirstSteps;
use crate::play::runs::Race;
use crate::play::sound::Hearing;
use ow_port_audio::Outlet;
use ow_port_platform::Viewport;
use ow_port_storage::StoragePort;
use ow_port_voice::NARRATION_PERCENT;
use ow_session::{Guise, PlayerActivity};
use ow_sound::EarRules;
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// The name the settings are kept under.
pub const SETTINGS_NAME: &str = "settings.txt";
/// The sizes text can have, as percent of the usual.
const TEXT_PERCENT: [u32; 6] = [100, 120, 140, 160, 180, 200];
/// How much can be seen from top to bottom, in degrees.
const VIEW_DEG: [u32; 7] = [45, 50, 55, 60, 70, 80, 90];
/// How fast the view turns, as percent of the usual.
const LOOK_PERCENT: [u32; 8] = [25, 50, 75, 100, 125, 150, 200, 300];
/// How fast text can be read aloud, as percent of the usual; 0 for not at all.
const NARRATOR_PERCENT: [u32; 5] = [0, 100, 150, 200, 300];
/// How fast a world of the player's own goes, as percent of the usual.
const PACE_PERCENT: [u32; 5] = [50, 60, 70, 85, 100];
/// How far a gamepad's stick may lie from its middle and still be at rest, in percent.
const STICK_REST_PERCENT: [u32; 8] = [3, 5, 10, 15, 20, 25, 35, 50];
/// How far it goes to count as all the way over, in percent.
const STICK_FULL_PERCENT: [u32; 5] = [70, 80, 90, 95, 100];
/// How far a trigger may be pulled and still be at rest, in percent.
const TRIGGER_REST_PERCENT: [u32; 5] = [3, 6, 12, 20, 35];
/// How far a phone is tilted for all the way over, in degrees.
const TILT_FULL_DEG: [u32; 6] = [15, 20, 25, 30, 40, 50];
/// How loud a group of sounds can be, as percent.
const VOLUME_PERCENT: [u32; 6] = [0, 20, 40, 60, 80, 100];
/// The height and width of the screen that text of the usual size needs, in
/// logical pixels: ten lines of a list, and one of a prompt.
const NEEDS_PX: (f32, f32) = (640.0, 380.0);
/// The height of a window below which the interface is drawn smaller so that all of it fits,
/// in logical pixels, and the least it is drawn at, as a share of the usual.
const FITS_FROM_PX: f32 = 380.0;
const SMALLEST: f32 = 0.7;
/// The longest a character's mod and name may be together, in bytes.
const LONGEST_CHARACTER: usize = 200;
/// How often a store is asked for an answer before it is given up on.
const ASKS: u32 = 4;

/// Which hand is on the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hands {
    /// One on the keys and one on the mouse.
    Both,
    /// The left alone, without a mouse.
    Left,
    /// The right alone, without a mouse.
    Right,
    /// The player's own choice of keys.
    Own,
}

/// What a player has chosen.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// The size of text, as percent of the usual.
    pub text_percent: u32,
    /// Puts a dark ground behind text.
    pub contrast: bool,
    /// Draws what is told apart by colour in colours that nobody confuses.
    pub easy_colors: bool,
    /// Lights that flash glow instead, and there are no fireworks to be seen.
    pub calm_lights: bool,
    /// How still the view is kept.
    pub steady: Steadiness,
    /// When corners are drawn round what can be used.
    pub framing: Framing,
    /// How much is seen from top to bottom, in degrees.
    pub view_deg: u32,
    /// The language the game is read in.
    pub language: Language,
    /// The books it is read by. They are not the player's to choose, and are not kept.
    pub books: Phrasebooks,
    /// The units measures are read in.
    pub units: Units,
    /// How the world is heard.
    pub hearing: Hearing,
    /// How fast the view turns with a mouse, as percent of the usual.
    pub look_percent: u32,
    /// Looking up with a mouse is down, as in an aeroplane.
    pub inverted: bool,
    /// The key to run with is pressed to begin and pressed again to stop.
    pub run_toggles: bool,
    /// So are the keys to crouch, to guard and to speak.
    pub holds_toggle: bool,
    /// The keys for left and right turn someone on foot, who then needs no mouse.
    pub sides_turn: bool,
    /// A car keeps its lane and brakes in time by itself.
    pub drive_help: bool,
    /// Keys turn the wheel of a car little by little.
    pub keys_ease: bool,
    /// An aeroplane is kept in trim and from stalling.
    pub fly_help: bool,
    /// Whether a throw that would pass close by somebody goes to them.
    pub aim_help: bool,
    /// The mouse looks around from a click on, and its buttons strike and guard. Otherwise
    /// it does while a button is held.
    pub mouse_looks: bool,
    /// Whoever does something for the first time is told the controls for it.
    pub hints: bool,
    /// What they were told them for already, a word each.
    pub hints_seen: BTreeSet<String>,
    /// How far they have come with their first steps.
    pub first_steps: FirstSteps,
    /// What they have done so far.
    pub deeds: Deeds,
    /// Someone who walks against a wall climbs it without being told to.
    pub climbs: bool,
    /// How the player looks, once they have chosen.
    pub look: Option<Guise>,
    /// The character of a mod that they look like in worlds that have it, by its mod and its
    /// name.
    pub character: Option<String>,
    /// Which of their own runs of a challenge they race.
    pub race: Race,
    /// How fast a world of the player's own goes, as percent of the usual.
    pub pace_percent: u32,
    /// What a world of the player's own is like.
    pub world: OwnWorld,
    /// How a touch screen is held.
    pub touch: TouchProfile,
    /// How gamepads are held.
    pub pads: Pads,
    /// How fast lists and what the player is told are read aloud, in percent of the
    /// usual speed; 0 for not at all.
    pub narration_percent: u32,
    /// The player's own keys.
    pub keys: KeyMap,
    /// The steering wheel and the flight stick the game was shown.
    pub rigs: Rigs,
    /// How fast each part of the game is, is shown while it is played.
    pub shows_speed: bool,
    /// Everything is drawn a little coarser while the device runs down its battery.
    pub spares_battery: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            text_percent: 100,
            contrast: false,
            easy_colors: false,
            calm_lights: false,
            steady: Steadiness::Moves,
            framing: Framing::Learning,
            view_deg: 55,
            language: Language::English,
            books: Phrasebooks::default(),
            units: Units::Metric,
            hearing: Hearing::default(),
            look_percent: 100,
            inverted: false,
            run_toggles: false,
            holds_toggle: false,
            sides_turn: false,
            drive_help: false,
            keys_ease: true,
            fly_help: true,
            aim_help: false,
            mouse_looks: true,
            hints: true,
            hints_seen: BTreeSet::new(),
            first_steps: FirstSteps::default(),
            deeds: Deeds::default(),
            climbs: false,
            look: None,
            character: None,
            race: Race::Best,
            pace_percent: 100,
            world: OwnWorld::default(),
            touch: TouchProfile::default(),
            pads: Pads::default(),
            narration_percent: 0,
            keys: KeyMap::default(),
            rigs: Rigs::default(),
            shows_speed: false,
            spares_battery: true,
        }
    }
}

/// The choice after `now` in `choices`, going round.
fn after(choices: &[u32], now: u32) -> u32 {
    choices
        .iter()
        .find(|choice| **choice > now)
        .or(choices.first())
        .copied()
        .unwrap_or(now)
}

/// A gain as percent, and the other way round.
fn percent(gain: f32) -> u32 {
    (gain.clamp(0.0, 4.0) * 100.0).round() as u32
}

impl Settings {
    /// How much larger than usual the interface is drawn on a screen: what the
    /// player asked for, as far as there is room. In a very low window it is smaller.
    pub fn text_scale(&self, viewport: Viewport) -> f32 {
        let scale = viewport.scale_factor.max(0.1);
        let high_px = viewport.height_px as f32 / scale;
        if high_px < FITS_FROM_PX {
            return (high_px / FITS_FROM_PX).max(SMALLEST);
        }
        let room = (viewport.width_px as f32 / scale / NEEDS_PX.0)
            .min(high_px / NEEDS_PX.1)
            .max(1.0);
        (self.text_percent as f32 / 100.0).clamp(1.0, 2.0).min(room)
    }

    /// Which hand the keys are set for.
    pub fn hands(&self) -> Hands {
        let alone = self.sides_turn && self.run_toggles && self.holds_toggle;
        if self.keys == KeyMap::right_hand() && alone {
            Hands::Right
        } else if !self.keys.is_usual() {
            Hands::Own
        } else if alone {
            Hands::Left
        } else {
            Hands::Both
        }
    }

    /// Sets the keys for other hands: one alone turns with the keys, and presses once
    /// for what two would hold down.
    pub fn set_hands(&mut self, hands: Hands) {
        let alone = matches!(hands, Hands::Left | Hands::Right);
        self.keys = match hands {
            Hands::Right => KeyMap::right_hand(),
            Hands::Both | Hands::Left => KeyMap::default(),
            Hands::Own => return,
        };
        self.run_toggles = alone;
        self.holds_toggle = alone;
        self.sides_turn = alone;
    }

    /// The settings as text.
    pub fn to_text(&self) -> String {
        let mut text = String::from("# Open World settings: a name and a value to a line.\n");
        let volumes = self.hearing.volumes;
        let bit = u32::from;
        for (name, value) in [
            ("text_percent", self.text_percent),
            ("contrast", bit(self.contrast)),
            ("easy_colors", bit(self.easy_colors)),
            ("calm_lights", bit(self.calm_lights)),
            ("steady_camera", self.steady as u32),
            ("outlines", self.framing as u32),
            ("view_degrees", self.view_deg),
            ("imperial_units", bit(self.units == Units::Imperial)),
            ("look_percent", self.look_percent),
            ("look_inverted", bit(self.inverted)),
            ("run_toggles", bit(self.run_toggles)),
            ("holds_toggle", bit(self.holds_toggle)),
            ("sides_turn", bit(self.sides_turn)),
            ("drive_help", bit(self.drive_help)),
            ("keys_ease", bit(self.keys_ease)),
            ("fly_help", bit(self.fly_help)),
            ("aim_help", bit(self.aim_help)),
            ("climbs", bit(self.climbs)),
            ("mouse_looks", bit(self.mouse_looks)),
            ("hints", bit(self.hints)),
            ("shows_speed", bit(self.shows_speed)),
            ("spares_battery", bit(self.spares_battery)),
            ("pace_percent", self.pace_percent),
            ("narration_percent", self.narration_percent),
            ("captions", bit(self.hearing.captions)),
            ("mono", bit(self.hearing.mono)),
            ("night_sound", bit(self.is_night())),
            ("headphones", bit(self.hearing.outlet == Outlet::Headphones)),
            ("score", bit(self.hearing.score)),
            ("effects_percent", percent(volumes.effects)),
            ("ambience_percent", percent(volumes.ambience)),
            ("music_percent", percent(volumes.music)),
            ("voices_percent", percent(volumes.voice)),
            ("interface_percent", percent(volumes.interface)),
        ] {
            let _ = writeln!(text, "{name} {value}");
        }
        let _ = writeln!(text, "language {}", self.language.tag());
        let _ = writeln!(text, "race {}", self.race.word());
        if let Some(look) = self.look {
            let _ = writeln!(text, "look {}", look.number());
        }
        if let Some(character) = &self.character {
            let _ = writeln!(text, "character {character}");
        }
        self.world.write(&mut text);
        for word in &self.hints_seen {
            let _ = writeln!(text, "hint_seen {word}");
        }
        self.first_steps.write(&mut text);
        self.deeds.write(&mut text);
        self.keys.write(&mut text);
        self.touch.write(&mut text);
        self.pads.write(&mut text);
        self.rigs.wheel.write("wheel", &mut text);
        self.rigs.stick.write("stick", &mut text);
        text
    }

    /// A line of the game as this player reads it: in their units and language.
    pub fn line(&self, text: &str) -> String {
        self.books.line(self.language, &self.units.line(text))
    }

    /// Takes in settings kept as text. What is not there, or cannot be read,
    /// stays as it is.
    pub fn read(&mut self, text: &str) {
        for line in text.lines() {
            let line = line.trim();
            let Some((name, value)) = line.split_once(' ') else {
                continue;
            };
            if name == "key" {
                self.keys.read(value);
                continue;
            }
            self.pads.read(name, value);
            match name {
                "wheel" => self.rigs.wheel = Rig::read(value),
                "stick" => self.rigs.stick = Rig::read(value),
                _ => {}
            }
            if name == "hint_seen" {
                // No more than there are ways of going about.
                if self.hints_seen.len() < PlayerActivity::ALL.len() {
                    self.hints_seen.insert(value.trim().to_owned());
                }
                continue;
            }
            if self.first_steps.read(name, value) || self.deeds.read(name, value) {
                continue;
            }
            if name == "language" {
                self.language = Language::of_tag(value.trim()).unwrap_or(self.language);
                continue;
            }
            if name == "look" {
                let number = value.trim().parse().ok();
                self.look = number.and_then(Guise::numbered).or(self.look);
                continue;
            }
            if name == "character" {
                // Two identifiers, each of a few dozen letters.
                let key = value.trim();
                self.character = (key.len() <= LONGEST_CHARACTER).then(|| key.to_owned());
                continue;
            }
            if name == "race" {
                self.race = Race::from_word(value.trim()).unwrap_or(self.race);
                continue;
            }
            let Ok(number) = value.trim().parse::<u32>() else {
                continue;
            };
            self.world.read(name, number);
            self.touch.read(name, number);
            let on = number != 0;
            let gain = number.min(100) as f32 / 100.0;
            match name {
                "text_percent" => self.text_percent = number.clamp(100, 200),
                "contrast" => self.contrast = on,
                "easy_colors" => self.easy_colors = on,
                "calm_lights" => self.calm_lights = on,
                "steady_camera" => {
                    self.steady = Steadiness::numbered(number).unwrap_or(self.steady);
                }
                "outlines" => self.framing = Framing::numbered(number).unwrap_or(self.framing),
                "view_degrees" => self.view_deg = number.clamp(40, 100),
                "imperial_units" => {
                    self.units = if on { Units::Imperial } else { Units::Metric };
                }
                // Once it was one for every device, so it is until theirs are read, which
                // are written after it.
                "look_percent" => {
                    self.look_percent = number.clamp(10, 400);
                    self.touch.look_percent = self.look_percent;
                    self.pads.every.look_percent = self.look_percent;
                }
                "look_inverted" => {
                    self.inverted = on;
                    self.touch.inverted = on;
                    self.pads.every.inverted = on;
                }
                "run_toggles" => self.run_toggles = on,
                "holds_toggle" => self.holds_toggle = on,
                "sides_turn" => self.sides_turn = on,
                "drive_help" => self.drive_help = on,
                "keys_ease" => self.keys_ease = on,
                "fly_help" => self.fly_help = on,
                "aim_help" => self.aim_help = on,
                "climbs" => self.climbs = on,
                "mouse_looks" => self.mouse_looks = on,
                "hints" => self.hints = on,
                "shows_speed" => self.shows_speed = on,
                "spares_battery" => self.spares_battery = on,
                "pace_percent" => self.pace_percent = number.clamp(50, 100),
                "narration_percent" => {
                    let (_, fastest) = NARRATION_PERCENT;
                    self.narration_percent = number.min(fastest);
                }
                "captions" => self.hearing.captions = on,
                "mono" => self.hearing.mono = on,
                "night_sound" => self.set_night(on),
                "headphones" if on => self.hearing.outlet = Outlet::Headphones,
                "headphones" => self.hearing.outlet = Outlet::Speakers,
                "score" => self.hearing.score = on,
                "effects_percent" => self.hearing.volumes.effects = gain,
                "ambience_percent" => self.hearing.volumes.ambience = gain,
                "music_percent" => self.hearing.volumes.music = gain,
                "voices_percent" => self.hearing.volumes.voice = gain,
                "interface_percent" => self.hearing.volumes.interface = gain,
                _ => {}
            }
        }
    }

    fn is_night(&self) -> bool {
        self.hearing.ear == EarRules::night()
    }

    fn set_night(&mut self, night: bool) {
        self.hearing.ear = if night {
            EarRules::night()
        } else {
            EarRules::default()
        };
    }
}

/// What a store holds under a name, if it answers at once or can be waited for.
pub(crate) fn read_now(store: &mut dyn StoragePort, name: &str) -> Option<Vec<u8>> {
    let id = store.read(name);
    for _ in 0..ASKS {
        store.settle();
        if let Some(answer) = store.poll().into_iter().find(|answer| answer.id == id) {
            return answer.result.ok();
        }
    }
    None
}

/// Keeps settings in a store.
pub(crate) struct SettingsKeeper {
    store: Box<dyn StoragePort>,
    /// The settings as they are in the store.
    kept: Settings,
}

impl SettingsKeeper {
    /// A keeper for a store, and what is in it over the settings given. The
    /// store must answer at once or be one that can be waited for.
    pub(crate) fn open(
        mut store: Box<dyn StoragePort>,
        mut settings: Settings,
    ) -> (Self, Settings) {
        let kept = read_now(store.as_mut(), SETTINGS_NAME);
        if let Some(text) = kept.and_then(|bytes| String::from_utf8(bytes).ok()) {
            settings.read(&text);
        }
        (
            Self {
                store,
                kept: settings.clone(),
            },
            settings,
        )
    }

    /// Stores settings that have changed. Returns what went wrong with those
    /// stored before.
    pub(crate) fn keep(&mut self, settings: &Settings) -> Option<String> {
        let failed = self
            .store
            .poll()
            .into_iter()
            .find_map(|answer| answer.result.err());
        if self.kept != *settings {
            self.kept = settings.clone();
            self.store
                .write(SETTINGS_NAME, settings.to_text().into_bytes());
        }
        failed.map(|error| format!("The settings could not be kept: {error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::MemoryStorage;
    use ow_port_platform::{GamepadButton, Key};

    fn changed() -> Settings {
        let mut settings = Settings {
            text_percent: 140,
            contrast: true,
            view_deg: 70,
            language: Language::Spanish,
            units: Units::Imperial,
            look_percent: 50,
            inverted: true,
            easy_colors: true,
            calm_lights: true,
            pace_percent: 70,
            touch: TouchProfile {
                left_handed: true,
                look_percent: 75,
                tilting: Tilting::Everywhere,
                tilt_full_deg: 40,
                tilt_curve: Curve::Fine,
                ..TouchProfile::default()
            },
            race: Race::Last,
            mouse_looks: false,
            hints: false,
            shows_speed: true,
            spares_battery: false,
            hints_seen: ["driving", "on_foot"].map(str::to_owned).into(),
            narration_percent: 150,
            ..Settings::default()
        };
        settings.set_night(true);
        settings.hearing.captions = true;
        settings.hearing.volumes.music = 0.2;
        settings.hearing.outlet = Outlet::Headphones;
        settings.hearing.score = false;
        settings.keys.bind(Key::E, Key::J);
        settings.pads.every = PadProfile {
            rumble: false,
            move_rest_percent: 25,
            swapped: true,
            full_percent: 90,
            steer: Curve::Finest,
            ..PadProfile::default()
        };
        settings.pads.set_own(7, true);
        settings.pads.of_mut(Some(7)).inverted = true;
        let every = &mut settings.pads.every;
        every
            .buttons
            .bind(GamepadButton::South, GamepadButton::RightTrigger);
        settings.rigs.wheel = Rig::read("right 7 0 0 1 faster 7 2 1 -0.98");
        settings
    }

    #[test]
    fn settings_come_back_from_their_text() {
        let mut read = Settings::default();
        read.read(&changed().to_text());
        assert_eq!(read, changed());
    }

    #[test]
    fn what_was_one_setting_for_every_device_is_taken_for_each() {
        let mut read = Settings::default();
        read.read("look_percent 50\nlook_inverted 1\nstick_rest_percent 35\nbutton use south");
        let pad = &read.pads.every;
        assert_eq!((pad.look_percent, pad.inverted), (50, true));
        assert_eq!((pad.move_rest_percent, pad.look_rest_percent), (35, 35));
        assert_eq!((read.touch.look_percent, read.touch.inverted), (50, true));
    }

    #[test]
    fn text_that_means_nothing_changes_nothing() {
        let mut read = changed();
        read.read("nonsense\nmusic_percent loud\nunheard_of 3\nkey use Nothing\nkey\n\n");
        assert_eq!(read, changed());
        read.read("view_degrees 4000\ntext_percent 0");
        assert_eq!((read.view_deg, read.text_percent), (100, 100));
    }

    #[test]
    fn a_keeper_gives_back_what_it_was_given() {
        let mut store = MemoryStorage::new();
        store.write(SETTINGS_NAME, changed().to_text().into_bytes());
        let (mut keeper, read) = SettingsKeeper::open(Box::new(store), Settings::default());
        assert_eq!(read, changed());
        assert_eq!(keeper.keep(&Settings::default()), None);
        assert_eq!(keeper.kept, Settings::default());
    }

    #[test]
    fn text_grows_only_as_far_as_there_is_room() {
        let large = Settings {
            text_percent: 200,
            ..Settings::default()
        };
        let screen = |width_px, height_px, scale_factor| Viewport {
            width_px,
            height_px,
            scale_factor,
        };
        assert_eq!(large.text_scale(screen(1920, 1080, 1.0)), 2.0);
        assert!(large.text_scale(screen(844, 390, 1.0)) < 1.1);
        assert_eq!(large.text_scale(screen(1170, 2532, 3.0)), 1.0);
        assert_eq!(Settings::default().text_scale(screen(1920, 1080, 1.0)), 1.0);
        // A small window has the whole of it, smaller.
        assert_eq!(
            large.text_scale(screen(480, 270, 1.0)),
            270.0 / FITS_FROM_PX
        );
        // A heading, a hint, nine choices and the way back fit a phone on its side.
        let scale = large.text_scale(screen(740, 360, 1.0));
        assert!(crate::play::panel_line_middle_px(11, 12) * scale < 360.0 - 10.0);
        assert_eq!(large.text_scale(screen(480, 60, 1.0)), SMALLEST);
    }
}
