//! How the device the game runs on is doing.

use std::fmt;

/// What the device lives on.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Power {
    /// The device does not say, or has nothing to say: it may have no battery.
    #[default]
    Unknown,
    /// It is plugged in.
    Mains,
    /// It runs down its battery.
    Battery {
        /// How full the battery is, 0 to 1.
        charge: f32,
    },
}

impl Power {
    /// How full the battery is that is being run down, 0 to 1, or `None` while none is.
    pub fn running_down(self) -> Option<f32> {
        match self {
            Self::Battery { charge } if charge.is_finite() => Some(charge.clamp(0.0, 1.0)),
            _ => None,
        }
    }
}

/// How the device is doing just now.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vitals {
    /// Main memory the whole program takes, in bytes, where the device says. In a browser it
    /// is the program's own memory, without what the browser keeps for the page.
    pub memory_used_bytes: Option<u64>,
    /// What it lives on.
    pub power: Power,
}

/// Where the report of a stop is found in the store that is given to the client, as text. It
/// is there from a start after the program stopped by itself, until the player has said what
/// is to become of it; then the file is empty.
pub const FAULT_NAME: &str = "last-stop.txt";

/// The longest note that goes with a report, in bytes.
pub const MAX_NOTE_BYTES: usize = 2_000;

/// What the core needs to know of how the device is doing, and leaves with it for the case
/// that the program stops by itself.
pub trait DevicePort: Send {
    /// How the device is doing. It is asked about once a second and answers at once: what
    /// takes longer to find out is looked up beside the frames.
    fn vitals(&mut self) -> Vitals;
    /// What the game is doing just now, in a few lines, in place of what was said before. It
    /// goes with the report if the program stops by itself, and nowhere else. What is past
    /// [`MAX_NOTE_BYTES`] may be left out.
    fn note(&mut self, doing: &str);
}

impl fmt::Display for Power {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => write!(f, "unknown"),
            Self::Mains => write!(f, "plugged in"),
            Self::Battery { charge } => write!(f, "battery at {:.0}%", charge * 100.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Power;

    #[test]
    fn only_a_battery_that_runs_down_counts_as_one() {
        assert_eq!(Power::Mains.running_down(), None);
        assert_eq!(Power::Unknown.running_down(), None);
        assert_eq!(Power::Battery { charge: 1.4 }.running_down(), Some(1.0));
        assert_eq!(Power::Battery { charge: f32::NAN }.running_down(), None);
    }
}
