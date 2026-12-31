//! A platform with no window, and a host that runs a fixed number of frames.

use ow_port_platform::{
    FrameControl, FrameHandler, HostPort, InputEvent, PlatformCapabilities, PlatformError,
    PlatformPort, Rumble, Viewport,
};

/// A platform adapter with no window or devices. Tests queue the input they
/// want the core to see.
#[derive(Debug, Default)]
pub struct NullPlatform {
    viewport: Viewport,
    queued: Vec<InputEvent>,
    exit_requested: bool,
    pointer_captured: bool,
    tilt_watched: bool,
    rumbles: Vec<Rumble>,
    copied: Option<String>,
}

impl NullPlatform {
    /// A platform reporting the default viewport.
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues an input event as if a device had produced it.
    pub fn queue_input(&mut self, event: InputEvent) {
        self.queued.push(event);
    }

    /// True once the core has asked to exit.
    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }

    /// The rumbles the core has asked for, oldest first.
    pub fn rumbles(&self) -> &[Rumble] {
        &self.rumbles
    }

    /// The last text the core has put where it can be pasted from.
    pub fn copied(&self) -> Option<&str> {
        self.copied.as_deref()
    }

    /// True while the core wants to be told how the device is tilted.
    pub fn tilt_watched(&self) -> bool {
        self.tilt_watched
    }

    /// True while the core has the pointer captured.
    pub fn pointer_captured(&self) -> bool {
        self.pointer_captured
    }
}

impl PlatformPort for NullPlatform {
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities {
            adapter_name: "null".to_owned(),
            worker_threads: 1,
            memory_bytes: None,
            local_files: false,
            touch: false,
            tilt: false,
            browser: false,
        }
    }

    fn viewport(&self) -> Viewport {
        self.viewport
    }

    fn poll_input(&mut self) -> Vec<InputEvent> {
        std::mem::take(&mut self.queued)
    }

    fn set_pointer_captured(&mut self, captured: bool) {
        self.pointer_captured = captured;
    }

    fn watch_tilt(&mut self, watched: bool) {
        self.tilt_watched = watched;
    }

    fn rumble(&mut self, rumble: Rumble) {
        self.rumbles.extend(rumble.felt());
    }

    fn copy_text(&mut self, text: &str) -> Result<(), String> {
        self.copied = Some(text.to_owned());
        Ok(())
    }

    fn request_exit(&mut self) {
        self.exit_requested = true;
    }
}

/// A host that calls the application a fixed number of times, as fast as it
/// can, reporting the same elapsed time for every frame. It never reads a
/// clock, so a run is repeatable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeadlessHost {
    frames: u64,
    frame_seconds: f64,
}

impl HeadlessHost {
    /// A host that runs `frames` frames, each reported as `frame_seconds` long.
    pub fn new(frames: u64, frame_seconds: f64) -> Self {
        Self {
            frames,
            frame_seconds,
        }
    }
}

impl HostPort for HeadlessHost {
    fn run(self: Box<Self>, mut handler: Box<dyn FrameHandler>) -> Result<(), PlatformError> {
        for _ in 0..self.frames {
            if handler.frame(self.frame_seconds) == FrameControl::Exit {
                break;
            }
        }
        Ok(())
    }
}
