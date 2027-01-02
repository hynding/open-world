//! The platform port.
//!
//! The operating system, the browser, the window and the input devices sit
//! behind this port. It has two halves: [`PlatformPort`], which the core
//! queries each frame, and [`HostPort`], which owns the frame loop and calls
//! the application back once per frame. Beside them, a [`FilePort`] passes files
//! between a player and the game, where the platform has somewhere to put them, and a
//! [`DevicePort`] says how the device is doing.

mod device;
mod files;
mod input;

pub use device::{DevicePort, FAULT_NAME, MAX_NOTE_BYTES, Power, Vitals};
pub use files::{FileError, FilePort, MAX_TAKEN, MAX_TAKEN_BYTES, TakenFile, is_plain_file_name};
pub use input::{GamepadAxis, GamepadButton, InputEvent, Key, PointerButton, TouchPhase};

use std::fmt;

/// Why a platform call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformError {
    /// The window or graphics surface could not be created; the text says why.
    StartupFailed(String),
    /// The platform cannot do this; the text names what is missing.
    Unsupported(String),
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StartupFailed(why) => write!(f, "the platform could not start: {why}"),
            Self::Unsupported(what) => write!(f, "the platform does not support {what}"),
        }
    }
}

impl std::error::Error for PlatformError {}

/// What the device and its host environment offer. The quality tier is
/// chosen from this together with the render capabilities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformCapabilities {
    /// A name for logs.
    pub adapter_name: String,
    /// The number of processor threads the application may use.
    pub worker_threads: u32,
    /// Main memory the application may use, in bytes, when the platform can tell.
    pub memory_bytes: Option<u64>,
    /// Files can be written to a local disk.
    pub local_files: bool,
    /// A touch screen is the main input.
    pub touch: bool,
    /// The device is held in the hands and may be able to say how it is tilted. Whether it
    /// does is only known once it is asked, with [`PlatformPort::watch_tilt`].
    pub tilt: bool,
    /// The application runs inside a browser tab.
    pub browser: bool,
}

/// The size of the drawing area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    /// Width in physical pixels.
    pub width_px: u32,
    /// Height in physical pixels.
    pub height_px: u32,
    /// Physical pixels per logical pixel, for high-density displays.
    pub scale_factor: f32,
}

impl Viewport {
    /// Width divided by height, or 1 when the height is zero.
    pub fn aspect_ratio(&self) -> f32 {
        if self.height_px == 0 {
            1.0
        } else {
            self.width_px as f32 / self.height_px as f32
        }
    }
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            width_px: 1280,
            height_px: 720,
            scale_factor: 1.0,
        }
    }
}

/// A shake of a gamepad, which has a heavy motor and a light one.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rumble {
    /// How hard the heavy, slow motor goes, from 0 to 1.
    pub strong: f32,
    /// How hard the light, fast motor goes, from 0 to 1.
    pub weak: f32,
    /// How long it lasts, in seconds.
    pub seconds: f32,
}

impl Rumble {
    /// The same within what a motor can do, or none when there is nothing to feel.
    pub fn felt(self) -> Option<Self> {
        let share = |value: f32| {
            if value.is_finite() {
                value.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        let felt = Self {
            strong: share(self.strong),
            weak: share(self.weak),
            seconds: if self.seconds.is_finite() {
                self.seconds.clamp(0.0, MOST_RUMBLE_S)
            } else {
                0.0
            },
        };
        (felt.seconds > 0.0 && felt.strong.max(felt.weak) > 0.0).then_some(felt)
    }
}

/// The longest one rumble goes on, in seconds.
const MOST_RUMBLE_S: f32 = 5.0;

/// What the core needs from the device it runs on.
pub trait PlatformPort: Send {
    /// What the device offers.
    fn capabilities(&self) -> PlatformCapabilities;
    /// The current size of the drawing area.
    fn viewport(&self) -> Viewport;
    /// Collects input since the last call, in the order it happened.
    fn poll_input(&mut self) -> Vec<InputEvent>;
    /// Hides the pointer and reports its movement without limit, for looking
    /// around, or releases it again.
    fn set_pointer_captured(&mut self, captured: bool);
    /// Has the device say how it is tilted from now on, as [`InputEvent::Tilted`], or no
    /// longer. A browser may first have to ask the player, which it does at their next touch.
    /// Where [`PlatformCapabilities::tilt`] is false it is refused or does nothing.
    fn watch_tilt(&mut self, watched: bool);
    /// Shakes the gamepads. Those that overlap add up. Does nothing where there is no
    /// gamepad or it has no motors.
    fn rumble(&mut self, rumble: Rumble);
    /// Puts a text where the player can paste it from in any program. An error says
    /// in words why it could not. In a browser it may only be known later that it was
    /// refused; then it is an error only in the page's log.
    fn copy_text(&mut self, text: &str) -> Result<(), String>;
    /// Asks the host to stop the frame loop and close.
    fn request_exit(&mut self);
}

/// Whether the frame loop should keep going.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameControl {
    /// Run another frame.
    Continue,
    /// Stop the loop and close.
    Exit,
}

/// The application, as the host sees it: something to call once per frame.
pub trait FrameHandler: Send {
    /// Runs one frame. `elapsed_seconds` is the real time since the previous
    /// frame, measured by the host; the simulation reads time from nowhere else.
    fn frame(&mut self, elapsed_seconds: f64) -> FrameControl;
}

/// The owner of the frame loop.
pub trait HostPort {
    /// Runs the loop, calling `handler` once per frame, until it asks to exit
    /// or the window is closed. In a browser this returns straight away and
    /// the loop continues on animation frames.
    fn run(self: Box<Self>, handler: Box<dyn FrameHandler>) -> Result<(), PlatformError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rumble_stays_within_what_a_motor_can_do() {
        let wild = Rumble {
            strong: 7.0,
            weak: f32::NAN,
            seconds: 900.0,
        };
        let felt = Rumble {
            strong: 1.0,
            weak: 0.0,
            seconds: MOST_RUMBLE_S,
        };
        assert_eq!(wild.felt(), Some(felt));
        assert_eq!(Rumble::default().felt(), None);
    }
}
