//! An interface adapter that draws nothing.

use ow_port_ui::{UiCapabilities, UiError, UiEvent, UiFrame, UiPort};

/// An interface adapter with no screen. It keeps the last frame so tests can
/// read what the player would have seen, and lets tests press buttons.
#[derive(Debug, Default)]
pub struct NullUi {
    last_frame: UiFrame,
    queued: Vec<UiEvent>,
}

impl NullUi {
    /// The most widgets accepted in one frame.
    pub const MAX_WIDGETS: usize = 4096;

    /// A new adapter with nothing drawn.
    pub fn new() -> Self {
        Self::default()
    }

    /// The frame most recently submitted.
    pub fn last_frame(&self) -> &UiFrame {
        &self.last_frame
    }

    /// Queues an event as if the player had caused it.
    pub fn queue_event(&mut self, event: UiEvent) {
        self.queued.push(event);
    }
}

impl UiPort for NullUi {
    fn capabilities(&self) -> UiCapabilities {
        UiCapabilities {
            adapter_name: "null".to_owned(),
            draws: false,
            max_widgets: Self::MAX_WIDGETS,
        }
    }

    fn submit(&mut self, frame: UiFrame) -> Result<(), UiError> {
        if frame.widgets.len() > Self::MAX_WIDGETS {
            return Err(UiError::TooManyWidgets(frame.widgets.len()));
        }
        frame.check_images()?;
        self.last_frame = frame;
        Ok(())
    }

    fn poll(&mut self) -> Vec<UiEvent> {
        std::mem::take(&mut self.queued)
    }
}
