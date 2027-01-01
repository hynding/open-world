//! How each gamepad is held: what its buttons do, where its sticks rest and how finely they
//! answer. One way holds for every gamepad, and any one of them can have a way of its own.

use super::ButtonMap;
use std::fmt::Write as _;

/// The most gamepads that have a way of their own.
const OWN_MOST: usize = 16;
/// What the settings call a line about a gamepad with a way of its own.
const OWN: &str = "gamepad";

/// How a stick, or the tilt of a phone, answers between its middle and all the way over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Curve {
    /// Half the way is half the effect.
    #[default]
    Even,
    /// A little finer near the middle.
    Fine,
    /// Finer near the middle: half the way is a quarter of the effect.
    Finer,
    /// Finer still: half the way is an eighth of it.
    Finest,
}

impl Curve {
    const ALL: [Self; 4] = [Self::Even, Self::Fine, Self::Finer, Self::Finest];

    /// The effect of a way gone, both -1 to 1.
    pub fn of(self, way: f32) -> f32 {
        let far = way.abs().min(1.0);
        let power = match self {
            Self::Even => 1.0,
            Self::Fine => 1.5,
            Self::Finer => 2.0,
            Self::Finest => 3.0,
        };
        far.powf(power).copysign(way)
    }

    /// The next one, going round.
    pub(super) fn next(self) -> Self {
        Self::numbered(self as u32 + 1).unwrap_or_default()
    }

    /// Its number where settings are kept.
    pub(super) fn number(self) -> u32 {
        self as u32
    }

    pub(super) fn numbered(number: u32) -> Option<Self> {
        Self::ALL.get(usize::try_from(number).ok()?).copied()
    }

    /// What the settings call it.
    pub(super) fn words(self) -> &'static str {
        match self {
            Self::Even => "even",
            Self::Fine => "a little finer in the middle",
            Self::Finer => "finer in the middle",
            Self::Finest => "much finer in the middle",
        }
    }
}

/// Which hands a gamepad is played with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PadHand {
    /// Both.
    #[default]
    Both,
    /// The left alone: its stick also turns and looks around.
    Left,
    /// The right alone.
    Right,
}

impl PadHand {
    const ALL: [Self; 3] = [Self::Both, Self::Left, Self::Right];

    fn numbered(number: u32) -> Option<Self> {
        Self::ALL.get(usize::try_from(number).ok()?).copied()
    }

    /// The next one, going round.
    pub(super) fn next(self) -> Self {
        Self::numbered(self as u32 + 1).unwrap_or_default()
    }

    /// What the settings call it.
    pub(super) fn words(self) -> &'static str {
        match self {
            Self::Both => "both hands",
            Self::Left => "the left hand alone",
            Self::Right => "the right hand alone",
        }
    }
}

/// How a gamepad is held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PadProfile {
    /// Which hands it is played with.
    pub hand: PadHand,
    /// What each button does.
    pub buttons: ButtonMap,
    /// It shakes with what happens to the player.
    pub rumble: bool,
    /// The right stick moves and the left one looks around.
    pub swapped: bool,
    /// How far the stick that moves may lie from its middle and still be at rest, in percent
    /// of all the way.
    pub move_rest_percent: u32,
    /// The same for the stick that looks around.
    pub look_rest_percent: u32,
    /// How far a stick has to go to count as all the way over, in percent of all the way. A
    /// worn one no longer reaches its rim.
    pub full_percent: u32,
    /// How far a trigger may be pulled and still be at rest, in percent of all the way.
    pub trigger_rest_percent: u32,
    /// How the stick that moves answers on foot, in the water and at a camera of its own.
    pub walk: Curve,
    /// The same at the wheel, the handlebars or the helm.
    pub steer: Curve,
    /// The same in the air and under water, with an engine.
    pub fly: Curve,
    /// How the stick that looks around answers.
    pub look: Curve,
    /// How fast the view turns, as percent of the usual.
    pub look_percent: u32,
    /// Looking up is down, as in an aeroplane.
    pub inverted: bool,
}

impl Default for PadProfile {
    fn default() -> Self {
        Self {
            hand: PadHand::Both,
            buttons: ButtonMap::default(),
            rumble: true,
            swapped: false,
            move_rest_percent: 15,
            look_rest_percent: 15,
            full_percent: 100,
            trigger_rest_percent: 6,
            walk: Curve::Even,
            steer: Curve::Even,
            fly: Curve::Even,
            look: Curve::Finer,
            look_percent: 100,
            inverted: false,
        }
    }
}

impl PadProfile {
    /// Writes it as lines that each begin with `before`.
    fn write(&self, before: &str, text: &mut String) {
        for (name, value) in [
            ("pad_hand", self.hand as u32),
            ("rumble", u32::from(self.rumble)),
            ("sticks_swapped", u32::from(self.swapped)),
            // First, for it is both where the other is not said.
            ("stick_rest_percent", self.move_rest_percent),
            ("look_stick_rest_percent", self.look_rest_percent),
            ("stick_full_percent", self.full_percent),
            ("trigger_rest_percent", self.trigger_rest_percent),
            ("walk_curve", self.walk.number()),
            ("steer_curve", self.steer.number()),
            ("fly_curve", self.fly.number()),
            ("look_curve", self.look.number()),
            ("pad_look_percent", self.look_percent),
            ("pad_look_inverted", u32::from(self.inverted)),
        ] {
            let _ = writeln!(text, "{before}{name} {value}");
        }
        self.buttons.write(before, text);
    }

    /// Takes in one of those lines. What cannot be read changes nothing.
    fn read(&mut self, name: &str, value: &str) {
        if name == "button" {
            self.buttons.read(value);
            return;
        }
        let Ok(number) = value.trim().parse::<u32>() else {
            return;
        };
        let on = number != 0;
        let curve = |now: Curve| Curve::numbered(number).unwrap_or(now);
        match name {
            "pad_hand" => self.hand = PadHand::numbered(number).unwrap_or(self.hand),
            "rumble" => self.rumble = on,
            "sticks_swapped" => self.swapped = on,
            "stick_rest_percent" => {
                self.move_rest_percent = number.clamp(1, 50);
                self.look_rest_percent = self.move_rest_percent;
            }
            "look_stick_rest_percent" => self.look_rest_percent = number.clamp(1, 50),
            "stick_full_percent" => self.full_percent = number.clamp(60, 100),
            "trigger_rest_percent" => self.trigger_rest_percent = number.clamp(1, 50),
            "walk_curve" => self.walk = curve(self.walk),
            "steer_curve" => self.steer = curve(self.steer),
            "fly_curve" => self.fly = curve(self.fly),
            "look_curve" => self.look = curve(self.look),
            "pad_look_percent" => self.look_percent = number.clamp(10, 400),
            "pad_look_inverted" => self.inverted = on,
            _ => {}
        }
    }
}

/// How every gamepad is held.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Pads {
    /// How those are held that have no way of their own.
    pub every: PadProfile,
    /// Those that have one, by the number of their make, as the platform gives it.
    own: Vec<(u32, PadProfile)>,
}

impl Pads {
    /// How a gamepad of this make is held; `None` for one that has not said what it is.
    pub fn of(&self, make: Option<u32>) -> &PadProfile {
        let own = self.own.iter().find(|(known, _)| Some(*known) == make);
        own.map_or(&self.every, |(_, own)| own)
    }

    /// The same, to be changed: its own way if it has one, and otherwise that of every other.
    pub fn of_mut(&mut self, make: Option<u32>) -> &mut PadProfile {
        let own = self.own.iter_mut().find(|(known, _)| Some(*known) == make);
        own.map_or(&mut self.every, |(_, own)| own)
    }

    /// Whether a make has a way of its own.
    pub fn has_own(&self, make: u32) -> bool {
        self.own.iter().any(|(known, _)| *known == make)
    }

    /// Gives a make a way of its own, which begins as the one it had, or takes it away. Of
    /// more than are kept the one that got its own first loses it.
    pub fn set_own(&mut self, make: u32, own: bool) {
        if own == self.has_own(make) {
            return;
        }
        if own {
            if self.own.len() >= OWN_MOST {
                self.own.remove(0);
            }
            self.own.push((make, self.every.clone()));
        } else {
            self.own.retain(|(known, _)| *known != make);
        }
    }

    pub(super) fn write(&self, text: &mut String) {
        self.every.write("", text);
        for (make, own) in &self.own {
            own.write(&format!("{OWN} {make} "), text);
        }
    }

    /// Takes in a line of the settings, a name and its value, if it is about gamepads.
    pub(super) fn read(&mut self, name: &str, value: &str) {
        if name != OWN {
            self.every.read(name, value);
            return;
        }
        let mut words = value.trim().splitn(3, ' ');
        if let (Some(Ok(make)), Some(name), Some(value)) =
            (words.next().map(str::parse), words.next(), words.next())
        {
            if !self.has_own(make) {
                // What is not said of it is as usual, and not as with every other.
                self.set_own(make, true);
                *self.of_mut(Some(make)) = PadProfile::default();
            }
            self.of_mut(Some(make)).read(name, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_port_platform::GamepadButton;

    #[test]
    fn a_curve_begins_and_ends_where_the_way_does_and_is_finer_between() {
        for curve in Curve::ALL {
            for end in [-1.0, 0.0, 1.0] {
                assert_eq!(curve.of(end), end);
            }
            assert_eq!(curve.of(-0.5), -curve.of(0.5));
            assert_eq!(Curve::numbered(curve.number()), Some(curve));
        }
        let halves = Curve::ALL.map(|curve| curve.of(0.5));
        assert!(halves.is_sorted_by(|a, b| a > b), "{halves:?}");
        assert_eq!(Curve::Finest.next(), Curve::Even);
    }

    #[test]
    fn one_gamepad_is_held_its_own_way_and_the_others_are_not() {
        let mut pads = Pads::default();
        pads.every.steer = Curve::Fine;
        let every = &mut pads.every;
        every
            .buttons
            .bind(GamepadButton::West, GamepadButton::North);
        pads.set_own(7, true);
        let own = pads.of_mut(Some(7));
        assert_eq!(own.steer, Curve::Fine);
        own.move_rest_percent = 35;
        own.buttons.bind(GamepadButton::South, GamepadButton::East);
        pads.every.rumble = false;
        assert!(pads.of(Some(7)).rumble && !pads.of(Some(8)).rumble);
        assert_eq!(pads.of(None).move_rest_percent, 15);

        let mut text = String::new();
        pads.write(&mut text);
        let mut read = Pads::default();
        for line in text.lines() {
            let (name, value) = line.split_once(' ').unwrap();
            read.read(name, value);
        }
        assert_eq!(read, pads);
        for nonsense in ["", "x rumble 1", "9", "9 rumble"] {
            read.read(OWN, nonsense);
        }
        assert_eq!(read, pads);
        pads.set_own(7, false);
        assert_eq!(pads.of(Some(7)), &pads.every);
    }

    #[test]
    fn no_more_are_kept_than_there_is_room_for() {
        let mut pads = Pads::default();
        for make in 1..=OWN_MOST as u32 + 1 {
            pads.set_own(make, true);
        }
        assert_eq!(pads.own.len(), OWN_MOST);
        assert!(!pads.has_own(1) && pads.has_own(2));
    }
}
