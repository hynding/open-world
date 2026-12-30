//! The settings as lists to choose from, like every other list in the game.

use super::{
    ACTIONS, BUTTONS, Hands, LOOK_PERCENT, NARRATOR_PERCENT, PACE_PERCENT, STICK_REST_PERCENT,
    Settings, TEXT_PERCENT, Units, VIEW_DEG, VOLUME_PERCENT, after, button_name, percent,
};
use crate::Spelling;
use crate::devices::{Learner, Learns, Rig, Rigs};
use ow_port_platform::{GamepadButton, InputEvent, Key};

/// How many keys are on a page of them.
const KEYS_A_PAGE: usize = 5;
/// How many lines of what was said are on a page.
const SAID_A_PAGE: usize = 6;

/// A list of settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Main,
    Screen,
    Sound,
    Controls,
    /// What is done for the player.
    Help,
    /// What a world of the player's own is like.
    World,
    /// The keys, from a number on.
    Keys(usize),
    /// What the player was told, from a line on, the last first.
    Told(usize),
    /// Steering wheels and flight sticks, and showing one to the game.
    Rigs,
    /// Waiting for the key for an action, by its place in [`ACTIONS`].
    Key(usize),
    /// How a gamepad and a touch screen are held.
    Held,
    /// The buttons of a gamepad, from a number on.
    Buttons(usize),
    /// Waiting for the button for an action, by its place in [`BUTTONS`].
    Button(usize),
}

/// What a key did in the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressed {
    /// The settings are still open.
    Open,
    /// They were closed.
    Closed,
    /// They were closed for the player's challenges, or for their runs of the one they are in.
    Challenges,
    /// They were closed for the player's friends.
    Friends,
    /// They were closed to spell something out.
    Spell(Spelling),
}

/// The settings, open.
#[derive(Debug, Clone, PartialEq)]
pub struct Menu {
    page: Page,
    /// A wheel or a stick that is being shown to the game.
    learner: Option<Learner>,
    /// What the player was told, a line to a sentence, the last first.
    told: Vec<String>,
    /// What there is to say about the last choice.
    said: String,
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

/// How a switch reads.
fn on(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

impl Menu {
    /// The settings at their first page.
    pub fn new() -> Self {
        Self {
            page: Page::Main,
            learner: None,
            told: Vec::new(),
            said: String::new(),
        }
    }

    /// The settings at their first page, with what the player was told lately to read
    /// again, the oldest first.
    pub fn with_told<'a>(told: impl DoubleEndedIterator<Item = &'a String>) -> Self {
        Self {
            told: told
                .rev()
                .flat_map(|text| crate::play::prompt_lines(text))
                .collect(),
            ..Self::new()
        }
    }

    /// Whether the next key is one the player is choosing, whatever it does.
    pub fn takes_any_key(&self) -> bool {
        matches!(self.page, Page::Key(_))
    }

    /// Whether the next button of a gamepad is one the player is choosing, whatever it does.
    pub fn takes_any_button(&self) -> bool {
        matches!(self.page, Page::Button(_))
    }

    /// The open list: a heading, what there is to say, and the choices, each
    /// after its number.
    pub fn lines(&self, settings: &Settings) -> Vec<String> {
        let hearing = &settings.hearing;
        let volumes = &hearing.volumes;
        let (heading, hint, choices): (&str, &str, Vec<String>) = match self.page {
            Page::Main => (
                "Settings",
                "Choose by number",
                vec![
                    "Screen".to_owned(),
                    "Sound".to_owned(),
                    "Controls".to_owned(),
                    "Keys".to_owned(),
                    "Set everything back".to_owned(),
                    match settings.narration_percent {
                        0 => "Read aloud: off".to_owned(),
                        100 => "Read aloud: on".to_owned(),
                        percent => format!("Read aloud: at {percent}% speed"),
                    },
                    "What you were told".to_owned(),
                    "Find a place by its name".to_owned(),
                    "Say something to those nearby".to_owned(),
                ],
            ),
            Page::Screen => (
                "Settings: screen",
                "Choose a line again for its next value",
                vec![
                    format!("Text size: {}%", settings.text_percent),
                    format!("Dark ground behind text: {}", on(settings.contrast)),
                    format!("View: {} degrees", settings.view_deg),
                    format!("Camera stays still in earthquakes: {}", on(settings.steady)),
                    format!(
                        "Units: {}",
                        match settings.units {
                            Units::Metric => "metres, kilometres, Celsius",
                            Units::Imperial => "feet, miles, Fahrenheit",
                        }
                    ),
                    // Said in the language itself, for whoever reads no other.
                    format!("Language: {}", settings.language.name()),
                    format!("Colours easy to tell apart: {}", on(settings.easy_colors)),
                    format!("No flashing lights: {}", on(settings.calm_lights)),
                ],
            ),
            Page::Sound => (
                "Settings: sound",
                "Choose a line again for its next value",
                vec![
                    format!("The world: {}%", percent(volumes.effects)),
                    format!("Air, sea and town: {}%", percent(volumes.ambience)),
                    format!("Music: {}%", percent(volumes.music)),
                    format!("Voices: {}%", percent(volumes.voice)),
                    format!("Captions for sounds: {}", on(hearing.captions)),
                    format!("Everything in the middle: {}", on(hearing.mono)),
                    format!("Quiet for the night: {}", on(settings.is_night())),
                ],
            ),
            Page::Controls => (
                "Settings: controls",
                "Choose a line again for its next value",
                vec![
                    format!("Looking around: {}%", settings.look_percent),
                    format!("Up looks down: {}", on(settings.inverted)),
                    format!("Press once to run: {}", on(settings.run_toggles)),
                    "Gamepad and touch screen".to_owned(),
                    format!(
                        "Press once to crouch, guard and speak: {}",
                        on(settings.holds_toggle)
                    ),
                    format!("Left and right turn you: {}", on(settings.sides_turn)),
                    format!(
                        "Keys for: {}",
                        match settings.hands() {
                            Hands::Both => "both hands",
                            Hands::Left => "the left hand alone",
                            Hands::Right => "the right hand alone",
                            Hands::Own => "your own choice",
                        }
                    ),
                    "Help with driving, climbing and aiming".to_owned(),
                    "Steering wheel or flight stick".to_owned(),
                ],
            ),
            Page::Help => (
                "Settings: help",
                "Choose a line again for its next value",
                vec![
                    format!(
                        "Cars keep their lane and brake in time: {}",
                        on(settings.drive_help)
                    ),
                    format!("Walls are climbed without jumping: {}", on(settings.climbs)),
                    format!("Throws go to who is close by: {}", on(settings.aim_help)),
                    format!("Race against: {}", settings.race.words()),
                    "Challenges".to_owned(),
                    format!("Speed of a world of your own: {}%", settings.pace_percent),
                    "Friends".to_owned(),
                    "Physics of a world of your own".to_owned(),
                ],
            ),
            Page::World => (
                "Settings: physics",
                "Holds in your own world, or one you moderate",
                settings.world.lines(),
            ),
            Page::Held => (
                "Settings: gamepad and touch screen",
                "Choose a line again for its next value",
                vec![
                    "What the buttons do".to_owned(),
                    format!("Gamepad shakes: {}", on(settings.rumble)),
                    format!(
                        "Sticks at rest within: {}% of the way",
                        settings.stick_rest_percent
                    ),
                    format!("Right stick moves you: {}", on(settings.sticks_swapped)),
                    format!("Touch buttons at the left: {}", on(settings.left_handed)),
                ],
            ),
            Page::Buttons(from) => (
                "Settings: buttons",
                "Choose what to put on another button",
                BUTTONS
                    .iter()
                    .skip(from)
                    .take(KEYS_A_PAGE)
                    .map(|(words, _, _, usual)| {
                        format!(
                            "{words}: {}",
                            button_name(settings.buttons.button_for(*usual))
                        )
                    })
                    .chain([
                        "More buttons".to_owned(),
                        "Put every button back".to_owned(),
                    ])
                    .collect(),
            ),
            Page::Button(action) => {
                let words = BUTTONS.get(action).map_or("", |(words, ..)| *words);
                return vec![
                    "Settings: buttons".to_owned(),
                    format!("{words}: press the button for it, or Start for none"),
                    "0 Leave it as it is".to_owned(),
                ];
            }
            Page::Rigs => {
                if let Some(learner) = &self.learner {
                    return vec![
                        "Settings: wheel and stick".to_owned(),
                        learner.asks().to_owned(),
                        "1 It has none".to_owned(),
                        "0 Leave it as it is".to_owned(),
                    ];
                }
                let known = |rig: &Rig| {
                    if rig.is_empty() {
                        "not set up"
                    } else {
                        "set up"
                    }
                };
                (
                    "Settings: wheel and stick",
                    "Plug it in, then choose it",
                    vec![
                        format!("Steering wheel and pedals: {}", known(&settings.rigs.wheel)),
                        format!("Flight stick and throttle: {}", known(&settings.rigs.stick)),
                        "Forget both".to_owned(),
                    ],
                )
            }
            Page::Keys(from) => (
                "Settings: keys",
                "Choose what to put on another key",
                ACTIONS
                    .iter()
                    .skip(from)
                    .take(KEYS_A_PAGE)
                    .map(|(words, _, usual)| {
                        format!("{words}: {}", settings.keys.key_for(*usual).words())
                    })
                    .chain(["More keys".to_owned(), "Put every key back".to_owned()])
                    .collect(),
            ),
            Page::Told(from) => {
                let mut lines = vec![
                    "What you were told".to_owned(),
                    if self.told.is_empty() {
                        "Nothing yet".to_owned()
                    } else {
                        "The last first".to_owned()
                    },
                ];
                lines.extend(self.told.iter().skip(from).take(SAID_A_PAGE).cloned());
                if self.told.len() > from + SAID_A_PAGE {
                    lines.push("1 Before that".to_owned());
                }
                lines.push("0 Back".to_owned());
                return lines;
            }
            Page::Key(action) => {
                let words = ACTIONS.get(action).map_or("", |(words, _, _)| *words);
                return vec![
                    "Settings: keys".to_owned(),
                    format!("{words}: press the key for it, or Escape for none"),
                    // For a gamepad or a touch screen, which have no keys.
                    "0 Leave it as it is".to_owned(),
                ];
            }
        };
        let hint = if self.said.is_empty() {
            hint
        } else {
            &self.said
        };
        let mut lines = vec![heading.to_owned(), hint.to_owned()];
        lines.extend(
            choices
                .into_iter()
                .enumerate()
                .map(|(place, words)| format!("{} {words}", place + 1)),
        );
        lines.push(if self.page == Page::Main {
            "0 Back to the game".to_owned()
        } else {
            "0 Back".to_owned()
        });
        lines
    }

    /// Takes what was done with a wheel or a stick that is being shown to the game,
    /// `elapsed_s` seconds after the last.
    pub(crate) fn feel(&mut self, input: &[InputEvent], elapsed_s: f64, settings: &mut Settings) {
        let pressed = input.iter().find_map(|event| match event {
            InputEvent::GamepadButton {
                button,
                pressed: true,
                ..
            } => Some(*button),
            _ => None,
        });
        if let (Page::Button(action), Some(button)) = (self.page, pressed) {
            self.take_button(action, button, settings);
        }
        let learned = self.learner.as_mut().and_then(|learner| {
            let rig = learner.take(input, elapsed_s)?;
            Some((learner.learns, rig))
        });
        if let Some((learns, rig)) = learned {
            self.learned(learns, rig, settings);
        }
    }

    fn learned(&mut self, learns: Learns, rig: Rig, settings: &mut Settings) {
        self.learner = None;
        self.said = if rig.is_empty() {
            "Nothing was set up".to_owned()
        } else {
            "It is set up".to_owned()
        };
        match learns {
            Learns::Wheel => settings.rigs.wheel = rig,
            Learns::Stick => settings.rigs.stick = rig,
        }
    }

    /// Takes a key that was pressed. While [`Menu::takes_any_key`] it is the
    /// key itself, and otherwise what it means.
    pub fn press(&mut self, key: Key, settings: &mut Settings) -> Pressed {
        self.said.clear();
        if let Page::Key(action) = self.page {
            self.take_key(action, key, settings);
            return Pressed::Open;
        }
        let number = match key {
            Key::O => return Pressed::Closed,
            Key::Escape => 0,
            other => match crate::play::digit(other) {
                Some(number) => usize::from(number),
                None => return Pressed::Open,
            },
        };
        if let Page::Button(action) = self.page {
            if number == 0 {
                self.page = Page::Buttons(action / KEYS_A_PAGE * KEYS_A_PAGE);
            }
            return Pressed::Open;
        }
        if let Some(learner) = &mut self.learner {
            match number {
                0 => self.learner = None,
                1 => {
                    let learns = learner.learns;
                    if let Some(rig) = learner.skip() {
                        self.learned(learns, rig, settings);
                    }
                }
                _ => {}
            }
            return Pressed::Open;
        }
        if number == 0 {
            if self.page == Page::Main {
                return Pressed::Closed;
            }
            self.page = Page::Main;
            return Pressed::Open;
        }
        match (self.page, number) {
            (Page::Main, 8) => return Pressed::Spell(Spelling::Finding),
            (Page::Main, 9) => return Pressed::Spell(Spelling::Saying),
            (Page::Help, 5) => return Pressed::Challenges,
            (Page::Help, 7) => return Pressed::Friends,
            _ => self.choose(number, settings),
        }
        Pressed::Open
    }

    fn take_key(&mut self, action: usize, key: Key, settings: &mut Settings) {
        self.page = Page::Keys(action / KEYS_A_PAGE * KEYS_A_PAGE);
        let Some((words, _, usual)) = ACTIONS.get(action) else {
            return;
        };
        if matches!(key, Key::Escape | Key::Digit0) {
            return;
        }
        self.said = if settings.keys.bind(*usual, key) {
            format!("{words}: on {} now", key.words())
        } else {
            format!("{} keeps its meaning", key.words())
        };
    }

    fn take_button(&mut self, action: usize, button: GamepadButton, settings: &mut Settings) {
        self.page = Page::Buttons(action / KEYS_A_PAGE * KEYS_A_PAGE);
        let Some((words, _, _, usual)) = BUTTONS.get(action) else {
            return;
        };
        self.said.clear();
        if settings.buttons.bind(*usual, button) {
            self.said = format!("{words}: on {} now", button_name(button));
        }
    }

    fn choose(&mut self, number: usize, settings: &mut Settings) {
        let volumes = &mut settings.hearing.volumes;
        let louder = |gain: &mut f32| *gain = after(&VOLUME_PERCENT, percent(*gain)) as f32 / 100.0;
        match (self.page, number) {
            (Page::Main, 1) => self.page = Page::Screen,
            (Page::Main, 2) => self.page = Page::Sound,
            (Page::Main, 3) => self.page = Page::Controls,
            (Page::Main, 4) => self.page = Page::Keys(0),
            (Page::Main, 5) => {
                *settings = Settings::default();
                "Everything is as it was at first".clone_into(&mut self.said);
            }
            (Page::Main, 6) => {
                settings.narration_percent = after(&NARRATOR_PERCENT, settings.narration_percent);
            }
            (Page::Main, 7) => self.page = Page::Told(0),
            (Page::Told(from), 1) if self.told.len() > from + SAID_A_PAGE => {
                self.page = Page::Told(from + SAID_A_PAGE);
            }
            (Page::Screen, 1) => {
                settings.text_percent = after(&TEXT_PERCENT, settings.text_percent);
            }
            (Page::Screen, 2) => settings.contrast = !settings.contrast,
            (Page::Screen, 3) => settings.view_deg = after(&VIEW_DEG, settings.view_deg),
            (Page::Screen, 4) => settings.steady = !settings.steady,
            (Page::Screen, 5) => {
                settings.units = match settings.units {
                    Units::Metric => Units::Imperial,
                    Units::Imperial => Units::Metric,
                };
            }
            (Page::Screen, 6) => settings.language = settings.language.next(),
            (Page::Screen, 7) => settings.easy_colors = !settings.easy_colors,
            (Page::Screen, 8) => settings.calm_lights = !settings.calm_lights,
            (Page::Sound, 1) => louder(&mut volumes.effects),
            (Page::Sound, 2) => louder(&mut volumes.ambience),
            (Page::Sound, 3) => louder(&mut volumes.music),
            (Page::Sound, 4) => louder(&mut volumes.voice),
            (Page::Sound, 5) => settings.hearing.captions = !settings.hearing.captions,
            (Page::Sound, 6) => settings.hearing.mono = !settings.hearing.mono,
            (Page::Sound, 7) => settings.set_night(!settings.is_night()),
            (Page::Controls, 1) => {
                settings.look_percent = after(&LOOK_PERCENT, settings.look_percent);
            }
            (Page::Controls, 2) => settings.inverted = !settings.inverted,
            (Page::Controls, 3) => settings.run_toggles = !settings.run_toggles,
            (Page::Controls, 4) => self.page = Page::Held,
            (Page::Controls, 5) => settings.holds_toggle = !settings.holds_toggle,
            (Page::Controls, 6) => settings.sides_turn = !settings.sides_turn,
            (Page::Controls, 8) => self.page = Page::Help,
            (Page::Controls, 9) => self.page = Page::Rigs,
            (Page::Rigs, 1) => self.learner = Some(Learner::new(Learns::Wheel)),
            (Page::Rigs, 2) => self.learner = Some(Learner::new(Learns::Stick)),
            (Page::Rigs, 3) => settings.rigs = Rigs::default(),
            (Page::Help, 1) => settings.drive_help = !settings.drive_help,
            (Page::Help, 2) => settings.climbs = !settings.climbs,
            (Page::Help, 3) => settings.aim_help = !settings.aim_help,
            (Page::Help, 4) => settings.race = settings.race.next(),
            (Page::Help, 6) => settings.pace_percent = after(&PACE_PERCENT, settings.pace_percent),
            (Page::Help, 8) => self.page = Page::World,
            (Page::World, number) => settings.world.choose(number),
            (Page::Held, 1) => self.page = Page::Buttons(0),
            (Page::Held, 2) => settings.rumble = !settings.rumble,
            (Page::Held, 3) => {
                settings.stick_rest_percent =
                    after(&STICK_REST_PERCENT, settings.stick_rest_percent);
            }
            (Page::Held, 4) => settings.sticks_swapped = !settings.sticks_swapped,
            (Page::Held, 5) => settings.left_handed = !settings.left_handed,
            (Page::Controls, 7) => settings.set_hands(match settings.hands() {
                Hands::Both => Hands::Left,
                Hands::Left => Hands::Right,
                Hands::Right | Hands::Own => Hands::Both,
            }),
            (Page::Buttons(from), number) => {
                let shown = BUTTONS.len().saturating_sub(from).min(KEYS_A_PAGE);
                if number <= shown {
                    self.page = Page::Button(from + number - 1);
                } else if number == shown + 1 {
                    let next = from + KEYS_A_PAGE;
                    self.page = Page::Buttons(if next < BUTTONS.len() { next } else { 0 });
                } else if number == shown + 2 {
                    settings.buttons.reset();
                    "Every button is back where it was".clone_into(&mut self.said);
                }
            }
            (Page::Keys(from), number) => {
                let shown = ACTIONS.len().saturating_sub(from).min(KEYS_A_PAGE);
                if number <= shown {
                    self.page = Page::Key(from + number - 1);
                } else if number == shown + 1 {
                    let next = from + KEYS_A_PAGE;
                    self.page = Page::Keys(if next < ACTIONS.len() { next } else { 0 });
                } else if number == shown + 2 {
                    settings.keys.reset();
                    "Every key is back where it was".clone_into(&mut self.said);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(menu: &mut Menu, settings: &mut Settings, keys: &[Key]) -> Pressed {
        let mut pressed = Pressed::Open;
        for key in keys {
            pressed = menu.press(*key, settings);
        }
        pressed
    }

    #[test]
    fn a_place_can_be_looked_for_without_a_keyboard() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        let pressed = press(&mut menu, &mut settings, &[Key::Digit8]);
        assert_eq!(pressed, Pressed::Spell(Spelling::Finding));
        let pressed = press(&mut menu, &mut settings, &[Key::Digit9]);
        assert_eq!(pressed, Pressed::Spell(Spelling::Saying));
    }

    #[test]
    fn a_wheel_is_shown_to_the_game_and_forgotten() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        let keys = [Key::Digit3, Key::Digit9, Key::Digit1];
        press(&mut menu, &mut settings, &keys);
        assert!(menu.lines(&settings)[1].starts_with("Turn the wheel"));
        let turned = |value: f32| InputEvent::DeviceAxis {
            gamepad: 0,
            make: 7,
            axis: 0,
            value,
        };
        menu.feel(&[turned(0.0), turned(1.0)], 0.1, &mut settings);
        for _ in 0..10 {
            menu.feel(&[], 0.1, &mut settings);
        }
        assert!(menu.lines(&settings)[1].starts_with("Press the pedal"));
        // It has no pedals.
        press(&mut menu, &mut settings, &[Key::Digit1, Key::Digit1]);
        let lines = menu.lines(&settings);
        assert_eq!(lines[1], "It is set up");
        assert_eq!(lines[2], "1 Steering wheel and pedals: set up");
        press(&mut menu, &mut settings, &[Key::Digit3]);
        assert_eq!(settings.rigs, Rigs::default());
    }

    #[test]
    fn a_line_goes_round_its_values() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit1, Key::Digit1]);
        assert_eq!(settings.text_percent, 120);
        assert_eq!(menu.lines(&settings)[2], "1 Text size: 120%");
        press(&mut menu, &mut settings, &[Key::Digit1; 5]);
        assert_eq!(settings.text_percent, 100);
        press(
            &mut menu,
            &mut settings,
            &[Key::Digit0, Key::Digit2, Key::Digit3],
        );
        assert_eq!(settings.hearing.volumes.music, 0.0);
        press(&mut menu, &mut settings, &[Key::Digit3; 2]);
        assert_eq!(settings.hearing.volumes.music, 0.4);
        let closed = press(&mut menu, &mut settings, &[Key::Digit0, Key::Escape]);
        assert_eq!(closed, Pressed::Closed);
    }

    #[test]
    fn a_key_is_chosen_by_pressing_it() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        // The keys, the second page, its third line: "Use".
        press(
            &mut menu,
            &mut settings,
            &[Key::Digit4, Key::Digit6, Key::Digit3],
        );
        assert!(menu.takes_any_key());
        press(&mut menu, &mut settings, &[Key::J]);
        assert!(!menu.takes_any_key());
        assert_eq!(settings.keys.key_for(Key::E), Key::J);
        let lines = menu.lines(&settings);
        assert_eq!(lines[1], "Use: on J now");
        assert_eq!(lines[4], "3 Use: J");
        press(&mut menu, &mut settings, &[Key::Digit3, Key::Escape]);
        assert_eq!(settings.keys.key_for(Key::E), Key::J);
        press(&mut menu, &mut settings, &[Key::Digit7]);
        assert!(settings.keys.is_usual());
    }

    #[test]
    fn the_keys_go_from_hand_to_hand_and_back_and_are_kept() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit3]);
        for hands in [Hands::Left, Hands::Right, Hands::Both] {
            press(&mut menu, &mut settings, &[Key::Digit7]);
            assert_eq!(settings.hands(), hands);
            let mut kept = Settings::default();
            kept.read(&settings.to_text());
            assert_eq!(kept, settings);
        }
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn what_was_told_is_read_again_the_last_first() {
        let told: Vec<String> = (1..=8).map(|n| format!("News {n}")).collect();
        let (mut menu, mut settings) = (Menu::with_told(told.iter()), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit7]);
        let lines = menu.lines(&settings);
        assert_eq!((lines[2].as_str(), lines.len()), ("News 8", 10));
        press(&mut menu, &mut settings, &[Key::Digit1]);
        assert_eq!(
            menu.lines(&settings)[2..],
            ["News 2", "News 1", "0 Back"].map(str::to_owned)
        );
        press(&mut menu, &mut settings, &[Key::Digit1, Key::Digit0]);
        assert_eq!(menu.lines(&settings)[0], "Settings");
    }

    #[test]
    fn every_page_fits_a_list_and_every_action_is_on_one() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit4]);
        let mut seen = 0;
        for _ in 0..ACTIONS.len().div_ceil(KEYS_A_PAGE) {
            let lines = menu.lines(&settings);
            // What a phone's screen has room for.
            assert!(lines.len() <= 10, "{lines:?}");
            seen += lines.len() - 5;
            press(&mut menu, &mut settings, &[Key::Digit6]);
        }
        assert_eq!(seen, ACTIONS.len());
    }

    #[test]
    fn a_button_is_chosen_by_pressing_it_and_start_leaves_it() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        let keys = [Key::Digit3, Key::Digit4, Key::Digit1, Key::Digit3];
        press(&mut menu, &mut settings, &keys);
        assert!(menu.takes_any_button());
        let down = |button| InputEvent::GamepadButton {
            gamepad: 0,
            button,
            pressed: true,
        };
        menu.feel(&[down(GamepadButton::RightTrigger)], 0.1, &mut settings);
        assert!(!menu.takes_any_button());
        let lines = menu.lines(&settings);
        assert_eq!(lines[1], "Use: on RT now");
        assert_eq!(lines[4], "3 Use: RT");
        press(&mut menu, &mut settings, &[Key::Digit3]);
        menu.feel(&[down(GamepadButton::Start)], 0.1, &mut settings);
        assert!(!menu.takes_any_button());
        let now = settings.buttons.button_for(GamepadButton::West);
        assert_eq!(now, GamepadButton::RightTrigger);
        press(&mut menu, &mut settings, &[Key::Digit3, Key::Digit0]);
        press(&mut menu, &mut settings, &[Key::Digit7]);
        assert!(settings.buttons.is_usual());
    }

    #[test]
    fn whom_to_race_is_chosen_and_the_runs_are_opened_without_a_keyboard() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        let keys = [Key::Digit3, Key::Digit8, Key::Digit4];
        press(&mut menu, &mut settings, &keys);
        assert_eq!(settings.race, crate::play::runs::Race::Last);
        assert_eq!(menu.lines(&settings)[5], "4 Race against: your last run");
        let pressed = press(&mut menu, &mut settings, &[Key::Digit5]);
        assert_eq!(pressed, Pressed::Challenges);
    }

    #[test]
    fn friends_are_found_without_a_keyboard() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit3, Key::Digit8]);
        assert_eq!(menu.lines(&settings)[8], "7 Friends");
        let pressed = press(&mut menu, &mut settings, &[Key::Digit7]);
        assert_eq!(pressed, Pressed::Friends);
    }
}
