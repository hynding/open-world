//! A gamepad: which button stands for which key, and what its sticks and
//! triggers ask for.

use super::{Moment, Steering, Way};
use crate::settings::{Curve, PadProfile, Pads, button_name};
use ow_port_platform::{GamepadAxis, GamepadButton, Key};

/// How far a trigger is pulled at least by somebody who takes the gamepad up, in percent.
const TRIGGER_MEANT_PERCENT: u32 = 15;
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
        (GamepadButton::Start, _) => Key::Escape,
        (GamepadButton::Select, _) => Key::P,
        (GamepadButton::LeftStick, _) => return None,
    })
}

/// What a gamepad's owner calls what stands for a key just now.
pub(super) fn name_of(key: Key, moment: &Moment<'_>, held: &PadProfile) -> Option<String> {
    let name = |usual: GamepadButton| button_name(held.buttons.button_for(usual)).to_owned();
    let pedals = [GamepadButton::RightTrigger, GamepadButton::LeftTrigger];
    let way = Way::of(moment.activity?);
    match key {
        Key::W | Key::S if matches!(way, Way::Wheels | Way::Plane) => {
            let as_usual = pedals.map(|usual| held.buttons.meant(usual)) == pedals;
            return Some(if as_usual {
                "the triggers".to_owned()
            } else {
                pedals.map(name).join(" and ")
            });
        }
        Key::W | Key::A | Key::S | Key::D => {
            let stick = if held.swapped {
                "the right stick"
            } else {
                "the left stick"
            };
            return Some(stick.to_owned());
        }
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

/// A button that is down.
#[derive(Debug, Clone, Copy)]
struct Down {
    button: GamepadButton,
    /// Which button usually does what it was pressed for.
    meant: GamepadButton,
    /// The key it stands for, if any, once that is known.
    key: Option<Option<Key>>,
}

/// The gamepad in use.
#[derive(Debug, Default)]
pub(super) struct Pad {
    /// How this player holds it.
    held: PadProfile,
    /// Which gamepad it is, counted from 0.
    number: u8,
    /// The makes of those that said what they are, by their numbers.
    makes: Vec<(u8, u32)>,
    /// Whether anything was done with a gamepad yet.
    is_used: bool,
    /// The buttons that are down. Each stays what it was pressed as until it is let go,
    /// whatever was changed meanwhile.
    down: Vec<Down>,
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

/// A percentage as a share.
fn share(percent: u32) -> f32 {
    percent as f32 / 100.0
}

/// A stick's place with its rest taken out: nothing within it, and the full 1 from `full`
/// on, all three as shares of the way to its rim.
fn from_rest((x, y): (f32, f32), rest: f32, full: f32) -> (f32, f32) {
    let far = x.hypot(y);
    if far <= rest {
        return (0.0, 0.0);
    }
    let share = ((far - rest) / (full - rest).max(0.05)).min(1.0) / far;
    (x * share, y * share)
}

/// A stick's place as it answers, the same way over but for how far.
fn curved((x, y): (f32, f32), curve: Curve) -> (f32, f32) {
    let far = x.hypot(y);
    if far <= 0.0 {
        return (0.0, 0.0);
    }
    let share = curve.of(far) / far;
    (x * share, y * share)
}

/// How far an axis may be from its rest without anybody having moved it, as a share of all
/// the way.
fn rest_of(held: &PadProfile, axis: GamepadAxis) -> f32 {
    let (moves, looks) = (held.move_rest_percent, held.look_rest_percent);
    let (left, right) = if held.swapped {
        (looks, moves)
    } else {
        (moves, looks)
    };
    share(match axis {
        GamepadAxis::LeftStickX | GamepadAxis::LeftStickY => left,
        GamepadAxis::RightStickX | GamepadAxis::RightStickY => right,
        // Barely touched it is not taken up yet.
        GamepadAxis::LeftTrigger | GamepadAxis::RightTrigger => {
            held.trigger_rest_percent.max(TRIGGER_MEANT_PERCENT)
        }
    })
}

impl Pad {
    /// Takes in how this player holds it.
    pub(super) fn hold_as(&mut self, pads: &Pads) {
        let held = pads.of(self.make());
        if self.held != *held {
            self.held.clone_from(held);
        }
    }

    /// Takes in what make a gamepad is. Zero is what a device is called that does not say.
    pub(super) fn is_of(&mut self, number: u8, make: u32, pads: &Pads) {
        let known = self.makes.contains(&(number, make));
        if known || make == 0 {
            return;
        }
        self.makes.retain(|(known, _)| *known != number);
        self.makes.push((number, make));
        if !self.is_used {
            // The one that was plugged in last is the one that will be used.
            self.number = number;
        }
        self.hold_as(pads);
    }

    fn make_of(&self, number: u8) -> Option<u32> {
        let known = self.makes.iter().find(|(known, _)| *known == number);
        known.map(|(_, make)| *make)
    }

    /// The make of the gamepad in use, once it is known.
    pub(super) fn make(&self) -> Option<u32> {
        self.make_of(self.number)
    }

    /// How far the stick that moves is from its middle, and the one that looks around, as
    /// shares of all the way. `None` until a gamepad was used.
    pub(super) fn away(&self) -> Option<(f32, f32)> {
        let far = |(x, y): (f32, f32)| x.hypot(y).min(1.0);
        let (moves, looks) = self.sticks();
        self.is_used.then(|| (far(moves), far(looks)))
    }

    /// Everything on a gamepad other than the one in use is dropped when
    /// that is taken up.
    fn take_up(&mut self, number: u8, pads: &Pads) {
        self.is_used = true;
        if number != self.number {
            self.let_go();
            self.number = number;
            self.hold_as(pads);
        }
    }

    pub(super) fn let_go(&mut self) {
        self.down.clear();
        self.left = (0.0, 0.0);
        self.right = (0.0, 0.0);
        self.triggers = (0.0, 0.0);
        self.sprinting = false;
    }

    pub(super) fn button(&mut self, number: u8, button: GamepadButton, pressed: bool, pads: &Pads) {
        if pressed {
            self.take_up(number, pads);
            if !self.down.iter().any(|held| held.button == button) {
                self.down.push(Down {
                    button,
                    meant: self.held.buttons.meant(button),
                    key: None,
                });
            }
        } else if number == self.number {
            self.down.retain(|held| held.button != button);
        }
    }

    /// Takes a stick or a trigger's new place. Returns whether it is away
    /// from its rest, which is what tells a player from a worn stick.
    pub(super) fn axis(&mut self, number: u8, axis: GamepadAxis, value: f32, pads: &Pads) -> bool {
        let value = if value.is_finite() {
            value.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let moved = value.abs() > rest_of(pads.of(self.make_of(number)), axis);
        if moved {
            self.take_up(number, pads);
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
                self.button(number, trigger, true, pads);
            } else if value < PRESSED_FROM * 0.5 {
                self.button(number, trigger, false, pads);
            }
        }
        moved
    }

    /// What is held down does nothing until it is pressed again.
    pub(super) fn rest(&mut self) {
        for held in &mut self.down {
            held.key = Some(None);
        }
        self.sprinting = false;
    }

    /// Where the stick that moves is, right and up, -1 to 1.
    pub(super) fn moves(&self) -> (f32, f32) {
        self.moved(self.sticks().0)
    }

    /// A place of the stick that moves, with its rest taken out.
    fn moved(&self, at: (f32, f32)) -> (f32, f32) {
        let held = &self.held;
        from_rest(at, share(held.move_rest_percent), share(held.full_percent))
    }

    /// Where the stick that moves is, and the one that looks around.
    fn sticks(&self) -> ((f32, f32), (f32, f32)) {
        if self.held.swapped {
            (self.right, self.left)
        } else {
            (self.left, self.right)
        }
    }

    /// How far what is usually a trigger is pulled, 0 to 1. Some gamepads only say that
    /// it is pressed, and so does any other button that does its work.
    fn pulled(&self, usual: GamepadButton) -> f32 {
        let axis = match self.held.buttons.button_for(usual) {
            GamepadButton::LeftTrigger => self.triggers.0,
            GamepadButton::RightTrigger => self.triggers.1,
            _ => 0.0,
        };
        if axis > share(self.held.trigger_rest_percent) {
            axis
        } else {
            f32::from(u8::from(self.down.iter().any(|held| held.meant == usual)))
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
            let Some(Down {
                meant: button,
                key: None,
                ..
            }) = self.down.get(slot).copied()
            else {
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
                // Whoever builds makes what they hold smaller, and takes a step back.
                Some(_) if button == GamepadButton::DpadLeft && moment.building => Some(Key::Comma),
                Some(_) if button == GamepadButton::Select && moment.building => Some(Key::Z),
                Some(way) => key_for(button, way),
                // Only a camera: the buttons that show things still do.
                None => {
                    key_for(button, Way::Plane).filter(|key| matches!(key, Key::M | Key::Escape))
                }
            };
            if button == GamepadButton::LeftStick {
                self.sprinting = true;
            }
            if let Some(held) = self.down.get_mut(slot) {
                held.key = Some(key);
            }
        }
        let mut keys: Vec<Key> = self.down.iter().filter_map(|held| held.key?).collect();

        let (moves, looks) = self.sticks();
        let held = &self.held;
        let (x, y) = self.moved(moves);
        let (look_x, look_y) = from_rest(
            looks,
            share(held.look_rest_percent),
            share(held.full_percent),
        );
        // Each way by itself, so that a view turned to the side stays level.
        let turn = f64::from(held.look_percent) / 100.0;
        let tilt = if held.inverted { -turn } else { turn };
        let look = |value: f32| f64::from(held.look.of(value));
        // Whoever walks goes the way the stick points, and wheels are only turned.
        let (right, forward) = match way {
            Some(Way::Wheels) => (held.steer.of(x), y),
            Some(Way::Plane | Way::Hover) => (held.fly.of(x), held.fly.of(y)),
            _ => curved((x, y), held.walk),
        };
        let (brake, throttle) = (
            self.pulled(GamepadButton::LeftTrigger),
            self.pulled(GamepadButton::RightTrigger),
        );
        let mut steering = Steering {
            forward,
            right,
            turn_rad: look(look_x) * turn * TURN_RAD_S * seconds,
            tilt_rad: look(look_y) * tilt * TURN_RAD_S * TILT_SHARE * seconds,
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
