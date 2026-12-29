//! The interface port.
//!
//! The core's interface model decides what the player should see: prompts,
//! menus, the map. Each frame it submits that as a flat list of widgets, and
//! an adapter draws them with whatever toolkit it wraps. Presses come back as
//! events that name the widget by the identifier the core gave it.

use std::fmt;
use std::sync::Arc;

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
    /// A small picture the core drew itself, such as the minimap.
    Image {
        /// The width of the picture in pixels; it is drawn at this many
        /// logical pixels.
        width_px: u32,
        /// The height of the picture in pixels.
        height_px: u32,
        /// Changes whenever the pixels do, so an adapter can skip the
        /// upload when they have not.
        revision: u64,
        /// The pixels row by row from the top, four bytes each: red, green,
        /// blue and alpha, not premultiplied, in sRGB.
        rgba: Arc<[u8]>,
    },
}

impl Widget {
    /// The largest side of an image an adapter must accept, in pixels.
    pub const MAX_IMAGE_SIDE_PX: u32 = 512;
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
    /// What is behind every text, as linear red, green, blue and alpha, each 0
    /// to 1: nothing with an alpha of 0, a dark ground for whoever cannot read
    /// text over the scene.
    pub backing: [f32; 4],
    /// How much larger than usual to draw what says no size, such as buttons
    /// and bars, as a share of the usual: 0 for the usual size and 1 for twice
    /// that. Below 0 they are smaller, down to half at -0.5.
    pub enlarged: f32,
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
    /// An image's pixels do not match its size, or it is empty or too large.
    BadImage {
        /// The width given, in pixels.
        width_px: u32,
        /// The height given, in pixels.
        height_px: u32,
        /// The number of bytes given.
        bytes: usize,
    },
}

impl fmt::Display for UiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyWidgets(n) => write!(
                f,
                "{n} widgets is more than the interface adapter will draw"
            ),
            Self::BadImage {
                width_px,
                height_px,
                bytes,
            } => write!(
                f,
                "an image of {width_px} by {height_px} pixels cannot have {bytes} bytes"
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

impl UiFrame {
    /// Checks every image in the frame: its size is at least one pixel and
    /// at most [`Widget::MAX_IMAGE_SIDE_PX`] a side, and it has four bytes
    /// per pixel. Adapters call this before drawing.
    pub fn check_images(&self) -> Result<(), UiError> {
        for placed in &self.widgets {
            if let Widget::Image {
                width_px,
                height_px,
                rgba,
                ..
            } = &placed.widget
            {
                let side = 1..=Widget::MAX_IMAGE_SIDE_PX;
                let expected = *width_px as usize * *height_px as usize * 4;
                if !side.contains(width_px) || !side.contains(height_px) || rgba.len() != expected {
                    return Err(UiError::BadImage {
                        width_px: *width_px,
                        height_px: *height_px,
                        bytes: rgba.len(),
                    });
                }
            }
        }
        Ok(())
    }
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
