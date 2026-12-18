//! The interface port.
//!
//! The core's interface model decides what the player should see: prompts,
//! menus, the map. Each frame it submits that as a flat list of widgets, and
//! an adapter draws them with whatever toolkit it wraps. Presses come back as
//! events that name the widget by the identifier the core gave it.

use std::fmt;

/// Where a widget is anchored on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Anchor {
    /// The top-left corner.
    TopLeft,
    /// The middle of the top edge.
    TopCenter,
    /// The top-right corner.
    TopRight,
    /// The centre of the screen.
    Center,
    /// The bottom-left corner.
    BottomLeft,
    /// The middle of the bottom edge.
    BottomCenter,
    /// The bottom-right corner.
    BottomRight,
}

/// One thing to draw over the scene.
#[derive(Debug, Clone, PartialEq)]
pub enum Widget {
    /// A line or block of text.
    Text {
        /// The text.
        text: String,
        /// The height of a line in logical pixels.
        size_px: f32,
        /// Linear red, green, blue and alpha, each 0 to 1.
        color: [f32; 4],
    },
    /// A button the player can press.
    Button {
        /// The identifier reported in [`UiEvent::Pressed`].
        id: String,
        /// The text on the button.
        label: String,
        /// Whether the button can be pressed.
        enabled: bool,
    },
    /// A bar filled by a fraction, for health, fuel or loading.
    Progress {
        /// How full the bar is, 0 to 1.
        fraction: f32,
        /// The text beside the bar.
        label: String,
    },
}

/// A widget and where it goes.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedWidget {
    /// The screen position the offset is measured from.
    pub anchor: Anchor,
    /// The offset from the anchor in logical pixels, right and down.
    pub offset_px: [f32; 2],
    /// The widget.
    pub widget: Widget,
}

/// Everything to draw over the scene this frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UiFrame {
    /// The widgets, drawn in order so later ones are on top.
    pub widgets: Vec<PlacedWidget>,
}

/// Something the player did to the interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiEvent {
    /// A button was pressed.
    Pressed {
        /// The identifier the core gave the button.
        id: String,
    },
}

/// Why an interface call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiError {
    /// The frame holds more widgets than the adapter will draw.
    TooManyWidgets(usize),
}

impl fmt::Display for UiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyWidgets(n) => write!(
                f,
                "{n} widgets is more than the interface adapter will draw"
            ),
        }
    }
}

impl std::error::Error for UiError {}

/// What an interface adapter can do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiCapabilities {
    /// A name for logs.
    pub adapter_name: String,
    /// Widgets are actually drawn. False for the null adapter.
    pub draws: bool,
    /// The most widgets drawn in one frame.
    pub max_widgets: usize,
}

/// What the core needs from an interface toolkit.
pub trait UiPort: Send {
    /// What this adapter can do.
    fn capabilities(&self) -> UiCapabilities;
    /// Replaces what is drawn over the scene.
    fn submit(&mut self, frame: UiFrame) -> Result<(), UiError>;
    /// Collects what the player did since the last call.
    fn poll(&mut self) -> Vec<UiEvent>;
}
