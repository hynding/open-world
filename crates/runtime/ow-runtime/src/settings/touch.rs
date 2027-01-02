//! How a touch screen is held, and what tilting it does.

use super::Curve;
use std::fmt::Write as _;

/// When a phone or a tablet that is tilted steers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tilting {
    /// Never.
    #[default]
    Off,
    /// At the wheel, the handlebars or the helm.
    Ground,
    /// There, and in an aeroplane, under a parachute and in the wingsuit.
    Everywhere,
}

impl Tilting {
    const ALL: [Self; 3] = [Self::Off, Self::Ground, Self::Everywhere];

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
            Self::Off => "off",
            Self::Ground => "on roads and water",
            Self::Everywhere => "in the air as well",
        }
    }
}

/// How a touch screen is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TouchProfile {
    /// The buttons are under the left thumb and the stick is under the right.
    pub left_handed: bool,
    /// One thumb does everything: the stick is wherever it lands beside the buttons, and it
    /// turns as well.
    pub one_thumb: bool,
    /// How fast the view turns with a finger, as percent of the usual.
    pub look_percent: u32,
    /// Looking up is down, as in an aeroplane.
    pub inverted: bool,
    /// When tilting it steers.
    pub tilting: Tilting,
    /// How far it is tilted for all the way over, in degrees.
    pub tilt_full_deg: u32,
    /// How it answers before that.
    pub tilt_curve: Curve,
}

impl Default for TouchProfile {
    fn default() -> Self {
        Self {
            left_handed: false,
            one_thumb: false,
            look_percent: 100,
            inverted: false,
            tilting: Tilting::Off,
            tilt_full_deg: 30,
            tilt_curve: Curve::Even,
        }
    }
}

impl TouchProfile {
    pub(super) fn write(&self, text: &mut String) {
        for (name, value) in [
            ("left_handed", u32::from(self.left_handed)),
            ("one_thumb", u32::from(self.one_thumb)),
            ("touch_look_percent", self.look_percent),
            ("touch_look_inverted", u32::from(self.inverted)),
            ("tilting", self.tilting as u32),
            ("tilt_full_degrees", self.tilt_full_deg),
            ("tilt_curve", self.tilt_curve.number()),
        ] {
            let _ = writeln!(text, "{name} {value}");
        }
    }

    /// Takes in a line of the settings, if it is about touch screens.
    pub(super) fn read(&mut self, name: &str, number: u32) {
        match name {
            "left_handed" => self.left_handed = number != 0,
            "one_thumb" => self.one_thumb = number != 0,
            "touch_look_percent" => self.look_percent = number.clamp(10, 400),
            "touch_look_inverted" => self.inverted = number != 0,
            "tilting" => self.tilting = Tilting::numbered(number).unwrap_or(self.tilting),
            "tilt_full_degrees" => self.tilt_full_deg = number.clamp(10, 60),
            "tilt_curve" => {
                self.tilt_curve = Curve::numbered(number).unwrap_or(self.tilt_curve);
            }
            _ => {}
        }
    }
}
