//! The telemetry port.
//!
//! The core marks what it is doing and how long it takes. An adapter sends
//! that to a profiler or a log, or drops it. Nothing leaves the device unless
//! the player has opted in; that choice is the adapter's to enforce.
//!
//! An adapter that has a clock can also be asked what it measured, for a page in the
//! game that shows how fast each part of it is.

use ow_speed::{Measured, Recent};
use std::sync::Arc;

/// How serious a log line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Severity {
    /// Detail useful only when investigating.
    Debug,
    /// Something worth noting in normal running.
    Info,
    /// Something unexpected that was handled.
    Warning,
    /// Something that failed.
    Error,
}

/// A timing span that is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpanId(pub u64);

/// What the core needs from a profiler or log.
pub trait TelemetryPort: Send {
    /// Records a log line. `subject` names the system that wrote it.
    fn log(&mut self, severity: Severity, subject: &str, message: &str);
    /// Records a value that changes over time, such as loaded cells or frame milliseconds.
    fn gauge(&mut self, name: &str, value: f64);
    /// Adds to a running total, such as tiles fetched.
    fn count(&mut self, name: &str, amount: u64);
    /// Opens a timing span.
    fn begin_span(&mut self, name: &str) -> SpanId;
    /// Closes a timing span.
    fn end_span(&mut self, span: SpanId);
    /// Marks the end of a frame, so a profiler can group what came before.
    fn frame_mark(&mut self);
    /// Has the adapter measure what it is told of from now on, or no longer, for
    /// [`TelemetryPort::recent`] and [`TelemetryPort::measured`]. It begins anew each time it
    /// is turned on, and to say the same again changes nothing. An adapter without a clock does nothing.
    fn watch(&mut self, _watched: bool) {}
    /// What the frames of the last whole second were like, while it is watched.
    fn recent(&self) -> Arc<Recent> {
        Arc::default()
    }
    /// Everything that was measured since it is watched.
    fn measured(&self) -> Measured {
        Measured::default()
    }
}
