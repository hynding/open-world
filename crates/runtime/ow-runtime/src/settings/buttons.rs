//! The player's own gamepad: which button does what another one usually does.

use ow_port_platform::GamepadButton;
use std::fmt::Write as _;

/// Every button that can be chosen for something: what it does on foot, its name where
/// settings are kept, what it is called on most gamepads, and which it is. Start is not
/// among them: it always opens the menu, whose settings put buttons back.
pub(crate) const BUTTONS: [(&str, &str, &str, GamepadButton); 15] = [
    ("Jump or handbrake", "south", "A", GamepadButton::South),
    ("Crouch or dive", "east", "B", GamepadButton::East),
    ("Use", "west", "X", GamepadButton::West),
    ("Wings and packs", "north", "Y", GamepadButton::North),
    (
        "Push or lift",
        "left_shoulder",
        "LB",
        GamepadButton::LeftShoulder,
    ),
    (
        "Grappling hook",
        "right_shoulder",
        "RB",
        GamepadButton::RightShoulder,
    ),
    (
        "Guard or brake",
        "left_trigger",
        "LT",
        GamepadButton::LeftTrigger,
    ),
    (
        "Strike or accelerate",
        "right_trigger",
        "RT",
        GamepadButton::RightTrigger,
    ),
    (
        "Run",
        "left_stick",
        "the left stick",
        GamepadButton::LeftStick,
    ),
    (
        "Change the view",
        "right_stick",
        "the right stick",
        GamepadButton::RightStick,
    ),
    ("Belongings", "up", "D-pad up", GamepadButton::DpadUp),
    ("Speak", "down", "D-pad down", GamepadButton::DpadDown),
    ("Map", "left", "D-pad left", GamepadButton::DpadLeft),
    (
        "Radio, or what is offered",
        "right",
        "D-pad right",
        GamepadButton::DpadRight,
    ),
    ("Photo mode", "select", "Select", GamepadButton::Select),
];

/// What a button is called on most gamepads.
pub(crate) fn button_name(button: GamepadButton) -> &'static str {
    BUTTONS
        .iter()
        .find(|(.., known)| *known == button)
        .map_or("Start", |(_, _, name, _)| name)
}

/// Which button does what. Two that are changed for each other stay two, so nothing is
/// ever left without a button.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ButtonMap {
    /// Each button that does something else than usual, with the one that usually does it.
    moved: Vec<(GamepadButton, GamepadButton)>,
}

impl ButtonMap {
    /// Whether every button does what it usually does.
    pub fn is_usual(&self) -> bool {
        self.moved.is_empty()
    }

    /// The button that usually does what `pressed` does now.
    pub fn meant(&self, pressed: GamepadButton) -> GamepadButton {
        self.moved
            .iter()
            .find(|(from, _)| *from == pressed)
            .map_or(pressed, |(_, usual)| *usual)
    }

    /// The button to press for what `usual` usually does.
    pub fn button_for(&self, usual: GamepadButton) -> GamepadButton {
        self.moved
            .iter()
            .find(|(_, to)| *to == usual)
            .map_or(usual, |(from, _)| *from)
    }

    /// Puts what `usual` usually does on the button `pressed`. What was on that one goes
    /// to the one that is given up. Returns false, and changes nothing, for Start.
    pub fn bind(&mut self, usual: GamepadButton, pressed: GamepadButton) -> bool {
        if usual == GamepadButton::Start || pressed == GamepadButton::Start {
            return false;
        }
        let (given_up, was_there) = (self.button_for(usual), self.meant(pressed));
        self.moved
            .retain(|(from, _)| *from != pressed && *from != given_up);
        for (from, to) in [(pressed, usual), (given_up, was_there)] {
            if from != to && !self.moved.iter().any(|(known, _)| *known == from) {
                self.moved.push((from, to));
            }
        }
        self.moved
            .sort_by_key(|(from, _)| BUTTONS.iter().position(|(.., button)| button == from));
        true
    }

    /// Puts every button back.
    pub fn reset(&mut self) {
        self.moved.clear();
    }

    /// Writes a line that begins with `before` for each button whose work is done by another
    /// than usual.
    pub(super) fn write(&self, before: &str, text: &mut String) {
        for (_, name, _, usual) in BUTTONS {
            let button = self.button_for(usual);
            if let Some((_, on, ..)) = BUTTONS.iter().find(|(.., known)| *known == button)
                && button != usual
            {
                let _ = writeln!(text, "{before}button {name} {on}");
            }
        }
    }

    /// Takes in the end of such a line, as `south east`.
    pub(super) fn read(&mut self, line: &str) {
        let of = |name: &str| {
            BUTTONS
                .iter()
                .find(|(_, known, ..)| *known == name)
                .map(|(.., button)| *button)
        };
        if let Some((usual, pressed)) = line.trim().split_once(' ')
            && let (Some(usual), Some(pressed)) = (of(usual), of(pressed))
        {
            self.bind(usual, pressed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_change_places_and_every_one_keeps_some_work() {
        let mut map = ButtonMap::default();
        assert!(map.bind(GamepadButton::South, GamepadButton::RightTrigger));
        assert!(map.bind(GamepadButton::West, GamepadButton::South));
        assert!(!map.bind(GamepadButton::Start, GamepadButton::South));
        assert!(!map.bind(GamepadButton::South, GamepadButton::Start));
        for (.., usual) in BUTTONS {
            assert_eq!(map.meant(map.button_for(usual)), usual);
        }
        let mut text = String::new();
        map.write("", &mut text);
        let mut read = ButtonMap::default();
        for line in text.lines() {
            read.read(line.strip_prefix("button ").unwrap());
        }
        assert_eq!(read, map);
        read.read("south start");
        read.read("nonsense");
        assert_eq!(read, map);
        map.reset();
        assert!(map.is_usual());
    }
}
