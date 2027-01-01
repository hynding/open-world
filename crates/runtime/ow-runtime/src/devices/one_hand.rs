//! A gamepad in one hand: everything lies on the half that the hand is on.
//!
//! The stick moves and turns. The four buttons beside it do what is needed most, the shoulder
//! uses what is near, and while the trigger is pulled all of them do something else and the
//! stick looks around. What is then still missing is in the menu.

use super::Way;
use crate::settings::PadHand;
use ow_port_platform::GamepadButton;

/// What is on one half of a gamepad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Up,
    Down,
    Left,
    Right,
    Shoulder,
    Stick,
    /// Start or the one across from it.
    Middle,
}

const PARTS: [Part; 7] = [
    Part::Down,
    Part::Left,
    Part::Right,
    Part::Up,
    Part::Shoulder,
    Part::Stick,
    Part::Middle,
];

/// The trigger of a half, which is held for what the rest does besides.
fn trigger(hand: PadHand) -> GamepadButton {
    match hand {
        PadHand::Right => GamepadButton::RightTrigger,
        PadHand::Left | PadHand::Both => GamepadButton::LeftTrigger,
    }
}

/// Whether a button is that trigger.
pub(super) fn is_trigger(hand: PadHand, button: GamepadButton) -> bool {
    hand != PadHand::Both && button == trigger(hand)
}

fn button_of(hand: PadHand, part: Part) -> GamepadButton {
    let (left, right) = match part {
        Part::Up => (GamepadButton::DpadUp, GamepadButton::North),
        Part::Down => (GamepadButton::DpadDown, GamepadButton::South),
        Part::Left => (GamepadButton::DpadLeft, GamepadButton::West),
        Part::Right => (GamepadButton::DpadRight, GamepadButton::East),
        Part::Shoulder => (GamepadButton::LeftShoulder, GamepadButton::RightShoulder),
        Part::Stick => (GamepadButton::LeftStick, GamepadButton::RightStick),
        Part::Middle => (GamepadButton::Select, GamepadButton::Start),
    };
    if hand == PadHand::Right { right } else { left }
}

/// The button whose work a part does, with the trigger pulled or not.
fn work_of(part: Part, with_trigger: bool, way: Option<Way>) -> GamepadButton {
    match (part, with_trigger) {
        // An engine in the air has nothing else to go faster, higher or lower with.
        (Part::Up, false) => GamepadButton::RightTrigger,
        (Part::Down, false) if matches!(way, Some(Way::Plane | Way::Hover)) => {
            GamepadButton::LeftTrigger
        }
        (Part::Down, false) => GamepadButton::South,
        (Part::Left, false) => GamepadButton::East,
        (Part::Right, false) => GamepadButton::North,
        (Part::Shoulder, false) => GamepadButton::West,
        (Part::Stick, false) => GamepadButton::LeftStick,
        (Part::Middle, false) => GamepadButton::Start,
        (Part::Up, true) => GamepadButton::DpadUp,
        (Part::Down, true) => GamepadButton::RightShoulder,
        (Part::Left, true) => GamepadButton::DpadLeft,
        (Part::Right, true) => GamepadButton::DpadRight,
        (Part::Shoulder, true) => GamepadButton::LeftShoulder,
        (Part::Stick, true) => GamepadButton::RightStick,
        (Part::Middle, true) => GamepadButton::LeftTrigger,
    }
}

/// The button whose work another does for a hand, with the trigger pulled or not and a list
/// open or not. The other half stays what it is.
pub(super) fn meant(
    hand: PadHand,
    pressed: GamepadButton,
    (with_trigger, in_a_list): (bool, bool),
    way: Option<Way>,
) -> GamepadButton {
    let part = PARTS
        .into_iter()
        .find(|part| hand != PadHand::Both && button_of(hand, *part) == pressed);
    match part {
        None => pressed,
        Some(Part::Shoulder) if in_a_list => GamepadButton::South,
        Some(Part::Middle) if in_a_list => GamepadButton::Start,
        // The buttons of a half go through a list as they would for two hands.
        Some(_) if in_a_list => pressed,
        Some(part) => work_of(part, with_trigger, way),
    }
}

/// Where a hand finds the work of a button: whether the trigger has to be pulled for it, and
/// what to press. `None` for what is on neither.
pub(super) fn place_of(
    hand: PadHand,
    usual: GamepadButton,
    way: Way,
) -> Option<(Option<GamepadButton>, GamepadButton)> {
    [false, true].into_iter().find_map(|with_trigger| {
        let part = PARTS
            .into_iter()
            .find(|part| work_of(*part, with_trigger, Some(way)) == usual)?;
        let held = with_trigger.then(|| trigger(hand));
        Some((held, button_of(hand, part)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatever_is_on_a_half_is_where_it_is_said_to_be() {
        for hand in [PadHand::Left, PadHand::Right] {
            for way in [Way::OnFoot, Way::Wheels, Way::Plane, Way::Hover] {
                for usual in [
                    GamepadButton::West,
                    GamepadButton::RightTrigger,
                    GamepadButton::DpadUp,
                    GamepadButton::DpadLeft,
                    GamepadButton::Start,
                    GamepadButton::RightStick,
                    GamepadButton::LeftShoulder,
                ] {
                    let (held, button) = place_of(hand, usual, way).expect("it is there");
                    let now = (held.is_some(), false);
                    assert_eq!(meant(hand, button, now, Some(way)), usual);
                }
            }
        }
    }

    #[test]
    fn two_hands_and_the_other_half_keep_their_buttons() {
        let now = (false, false);
        for button in [GamepadButton::South, GamepadButton::DpadUp] {
            assert_eq!(meant(PadHand::Both, button, now, None), button);
        }
        let other = meant(PadHand::Left, GamepadButton::South, now, None);
        assert_eq!(other, GamepadButton::South);
        assert!(!is_trigger(PadHand::Both, GamepadButton::LeftTrigger));
        assert!(!is_trigger(PadHand::Left, GamepadButton::RightTrigger));
    }
}
