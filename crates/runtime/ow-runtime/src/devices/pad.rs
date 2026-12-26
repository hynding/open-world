//! A gamepad: which button stands for which key, and what its sticks and
//! triggers ask for.

use super::{Moment, Steering, Way};
use ow_port_platform::{GamepadAxis, GamepadButton, Key};

/// How far a stick may lie from its middle and still be at rest, of 1.
const STICK_REST: f32 = 0.15;
/// How far a trigger may be pulled and still be at rest, of 1.
const TRIGGER_REST: f32 = 0.06;
/// How far a stick or a trigger goes before it counts as pressed, of 1.
const PRESSED_FROM: f32 = 0.4;
/// How fast the view turns with the stick held right over, in radians per
/// second.
const TURN_RAD_S: f64 = 2.8;
/// How much slower it tilts than it turns.
const TILT_SHARE: f64 = 0.6;

/// The buttons that stand for keys, in the order they are looked through
/// for the name of one.
const BUTTONS: [GamepadButton; 15] = [
    GamepadButton::South,
    GamepadButton::East,
    GamepadButton::West,
    GamepadButton::North,
    GamepadButton::LeftShoulder,
    GamepadButton::RightShoulder,
    GamepadButton::LeftTrigger,
    GamepadButton::RightTrigger,
    GamepadButton::RightStick,
    GamepadButton::DpadUp,
    GamepadButton::DpadDown,
    GamepadButton::DpadLeft,
    GamepadButton::DpadRight,
    GamepadButton::Start,
    GamepadButton::Select,
];

/// The key a button stands for in play with no list open.
fn key_for(button: GamepadButton, way: Way) -> Option<Key> {
    Some(match (button, way) {
        (GamepadButton::LeftTrigger, Way::Hover) => Key::C,
        (GamepadButton::RightTrigger, Way::Hover) => Key::Space,
        // They are the throttle and the brake.
        (GamepadButton::LeftTrigger | GamepadButton::RightTrigger, Way::Wheels | Way::Plane) => {
            return None;
        }
        // The stick is what pulls an aeroplane's nose up and down.
        (GamepadButton::South | GamepadButton::East, Way::Plane) => return None,
        (GamepadButton::South, _) => Key::Space,
        (GamepadButton::East, _) => Key::C,
        (GamepadButton::West, _) => Key::E,
        (GamepadButton::North, _) => Key::F,
        (GamepadButton::LeftShoulder, _) => Key::Q,
        (GamepadButton::RightShoulder, _) => Key::G,
        (GamepadButton::LeftTrigger, _) => Key::X,
        (GamepadButton::RightTrigger, _) => Key::R,
        (GamepadButton::RightStick, _) => Key::V,
        (GamepadButton::DpadUp, _) => Key::I,
        (GamepadButton::DpadDown, _) => Key::B,
        (GamepadButton::DpadLeft, _) => Key::M,
        (GamepadButton::DpadRight, _) => Key::Period,
        (GamepadButton::Start, _) => Key::O,
        (GamepadButton::Select, _) => Key::P,
        (GamepadButton::LeftStick, _) => return None,
    })
}

/// What a button is called on most gamepads.
fn name(button: GamepadButton) -> &'static str {
    match button {
        GamepadButton::South => "A",
        GamepadButton::East => "B",
        GamepadButton::West => "X",
        GamepadButton::North => "Y",
        GamepadButton::LeftShoulder => "LB",
        GamepadButton::RightShoulder => "RB",
        GamepadButton::LeftTrigger => "LT",
        GamepadButton::RightTrigger => "RT",
        GamepadButton::LeftStick => "the left stick",
        GamepadButton::RightStick => "the right stick",
        GamepadButton::DpadUp => "D-pad up",
        GamepadButton::DpadDown => "D-pad down",
        GamepadButton::DpadLeft => "D-pad left",
        GamepadButton::DpadRight => "D-pad right",
        GamepadButton::Start => "Start",
        GamepadButton::Select => "Select",
    }
}

/// What a gamepad's owner calls what stands for a key just now.
pub(super) fn name_of(key: Key, moment: &Moment<'_>) -> Option<&'static str> {
    let way = Way::of(moment.activity?);
    match key {
        Key::W | Key::S if matches!(way, Way::Wheels | Way::Plane) => return Some("the triggers"),
        Key::W | Key::A | Key::S | Key::D => return Some("the left stick"),
        _ => {}
    }
    if moment.offered() == Some(key) {
        return Some(name(GamepadButton::DpadRight));
    }
    BUTTONS
        .into_iter()
        .find(|button| key_for(*button, way) == Some(key))
        .map(name)
}

/// The gamepad in use.
#[derive(Debug, Default)]
pub(super) struct Pad {
    /// Which gamepad it is, counted from 0.
    number: u8,
    /// The buttons that are down, with the key each was pressed as, once
    /// that is known. A button stays that key until it is let go.
    down: Vec<(GamepadButton, Option<Option<Key>>)>,
    left: (f32, f32),
    right: (f32, f32),
    triggers: (f32, f32),
    /// Running, until the stick comes back to its middle.
    sprinting: bool,
    /// Which choice of an open list the mark is at, counted from 0.
    at: usize,
    /// The heading of the list the mark is in.
    list: String,
}

/// A stick's place with its rest taken out: nothing within it, and the full
/// 1 at the rim.
fn from_rest((x, y): (f32, f32)) -> (f32, f32) {
    let far = x.hypot(y);
    if far <= STICK_REST {
        return (0.0, 0.0);
    }
    let share = ((far - STICK_REST) / (1.0 - STICK_REST)).min(1.0) / far;
    (x * share, y * share)
}

impl Pad {
    /// Everything on a gamepad other than the one in use is dropped when
    /// that is taken up.
    fn take_up(&mut self, number: u8) {
        if number != self.number {
            self.let_go();
            self.number = number;
        }
    }

    pub(super) fn let_go(&mut self) {
        self.down.clear();
        self.left = (0.0, 0.0);
        self.right = (0.0, 0.0);
        self.triggers = (0.0, 0.0);
        self.sprinting = false;
    }

    pub(super) fn button(&mut self, number: u8, button: GamepadButton, pressed: bool) {
        if pressed {
            self.take_up(number);
            if !self.down.iter().any(|(held, _)| *held == button) {
                self.down.push((button, None));
            }
        } else if number == self.number {
            self.down.retain(|(held, _)| *held != button);
        }
    }

    /// Takes a stick or a trigger's new place. Returns whether it is away
    /// from its rest, which is what tells a player from a worn stick.
    pub(super) fn axis(&mut self, number: u8, axis: GamepadAxis, value: f32) -> bool {
        let value = if value.is_finite() {
            value.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let moved = value.abs() > STICK_REST;
        if moved {
            self.take_up(number);
        } else if number != self.number {
            return false;
        }
        *match axis {
            GamepadAxis::LeftStickX => &mut self.left.0,
            GamepadAxis::LeftStickY => &mut self.left.1,
            GamepadAxis::RightStickX => &mut self.right.0,
            GamepadAxis::RightStickY => &mut self.right.1,
            GamepadAxis::LeftTrigger => &mut self.triggers.0,
            GamepadAxis::RightTrigger => &mut self.triggers.1,
        } = value;
        // A trigger that only says how far it is pulled is pressed too.
        let trigger = match axis {
            GamepadAxis::LeftTrigger => Some(GamepadButton::LeftTrigger),
            GamepadAxis::RightTrigger => Some(GamepadButton::RightTrigger),
            _ => None,
        };
        if let Some(trigger) = trigger {
            if value > PRESSED_FROM {
                self.button(number, trigger, true);
            } else if value < PRESSED_FROM * 0.5 {
                self.button(number, trigger, false);
            }
        }
        moved
    }

    /// What is held down does nothing until it is pressed again.
    pub(super) fn rest(&mut self) {
        for (_, key) in &mut self.down {
            *key = Some(None);
        }
        self.sprinting = false;
    }

    /// Where the left stick is, right and up, -1 to 1.
    pub(super) fn left(&self) -> (f32, f32) {
        from_rest(self.left)
    }

    fn is_down(&self, button: GamepadButton) -> bool {
        self.down.iter().any(|(held, _)| *held == button)
    }

    /// How far a trigger is pulled, 0 to 1. Some gamepads only say that it
    /// is pressed.
    fn pulled(&self, button: GamepadButton, axis: f32) -> f32 {
        if axis > TRIGGER_REST {
            axis
        } else {
            f32::from(u8::from(self.is_down(button)))
        }
    }

    /// The line of the open list the mark is at, counted from 0.
    pub(super) fn at_line(&self, moment: &Moment<'_>) -> Option<usize> {
        let choices = moment.choices();
        let last = choices.len().checked_sub(1)?;
        choices.get(self.at.min(last)).map(|(line, _)| *line)
    }

    /// The key for a button just pressed with a list open, which it may
    /// move the mark in.
    fn through_list(&mut self, button: GamepadButton, moment: &Moment<'_>) -> Option<Key> {
        let choices = moment.choices();
        let count = choices.len().max(1);
        self.at = self.at.min(count - 1);
        match button {
            GamepadButton::DpadUp => {
                self.at = (self.at + count - 1) % count;
                None
            }
            GamepadButton::DpadDown => {
                self.at = (self.at + 1) % count;
                None
            }
            GamepadButton::South | GamepadButton::West => {
                choices.get(self.at).map(|(_, digit)| *digit)
            }
            GamepadButton::East | GamepadButton::Start => Some(Key::Digit0),
            _ => None,
        }
    }

    /// The keys that are down and what the sticks ask for.
    pub(super) fn read(&mut self, moment: &Moment<'_>, seconds: f64) -> (Vec<Key>, Steering) {
        let listed = !moment.panel.is_empty();
        let heading = moment.panel.first().map_or("", String::as_str);
        if self.list != heading {
            heading.clone_into(&mut self.list);
            self.at = 0;
        }
        let way = moment.activity.map(Way::of);
        for slot in 0..self.down.len() {
            let Some((button, None)) = self.down.get(slot).copied() else {
                continue;
            };
            let key = match way {
                Some(_) if listed => self.through_list(button, moment),
                Some(_) if button == GamepadButton::DpadRight && moment.offered().is_some() => {
                    moment.offered()
                }
                // The camera of photo mode goes back an hour.
                Some(_) if button == GamepadButton::DpadLeft && moment.picturing => {
                    Some(Key::Comma)
                }
                Some(way) => key_for(button, way),
                // Only a camera: the buttons that show things still do.
                None => key_for(button, Way::Plane).filter(|key| matches!(key, Key::M)),
            };
            if button == GamepadButton::LeftStick {
                self.sprinting = true;
            }
            if let Some(held) = self.down.get_mut(slot) {
                held.1 = Some(key);
            }
        }
        let mut keys: Vec<Key> = self.down.iter().filter_map(|(_, key)| (*key)?).collect();

        let (x, y) = from_rest(self.left);
        let (look_x, look_y) = from_rest(self.right);
        // Finer near the middle.
        let look = |value: f32| f64::from(value * value.abs());
        let (brake, throttle) = (
            self.pulled(GamepadButton::LeftTrigger, self.triggers.0),
            self.pulled(GamepadButton::RightTrigger, self.triggers.1),
        );
        let mut steering = Steering {
            forward: y,
            right: x,
            turn_rad: look(look_x) * TURN_RAD_S * seconds,
            tilt_rad: look(look_y) * TURN_RAD_S * TILT_SHARE * seconds,
            ..Steering::default()
        };
        match way {
            None => steering.rise = throttle - brake,
            Some(Way::Wheels) => steering.forward = throttle - brake,
            Some(Way::Plane) => {
                steering.forward = throttle - brake;
                if y < -PRESSED_FROM {
                    keys.push(Key::Space);
                } else if y > PRESSED_FROM {
                    keys.push(Key::C);
                }
            }
            Some(_) => {}
        }
        if x == 0.0 && y == 0.0 {
            self.sprinting = false;
        }
        if self.sprinting {
            keys.push(Key::ShiftLeft);
        }
        (keys, steering)
    }
}
