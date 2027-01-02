//! A telemetry adapter that keeps counts in memory.

use ow_port_telemetry::{Severity, SpanId, TelemetryPort};
use std::collections::BTreeMap;

/// A telemetry adapter that sends nothing anywhere. It keeps the latest
/// gauges, the running counts and the number of log lines by severity, so
/// tests can assert on them.
#[derive(Debug, Default)]
pub struct NullTelemetry {
    next_span: u64,
    open_spans: u64,
    gauges: BTreeMap<String, f64>,
    counts: BTreeMap<String, u64>,
    warnings: u64,
    errors: u64,
    frames: u64,
}

impl NullTelemetry {
    /// A new adapter with nothing recorded.
    pub fn new() -> Self {
        Self::default()
    }

    /// The latest value of a gauge.
    pub fn gauge_value(&self, name: &str) -> Option<f64> {
        self.gauges.get(name).copied()
    }

    /// The running total of a counter.
    pub fn count_value(&self, name: &str) -> u64 {
        self.counts.get(name).copied().unwrap_or(0)
    }

    /// The number of warnings logged.
    pub fn warnings(&self) -> u64 {
        self.warnings
    }

    /// The number of errors logged.
    pub fn errors(&self) -> u64 {
        self.errors
    }

    /// The number of frames marked.
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// The number of spans begun but not yet ended.
    pub fn open_spans(&self) -> u64 {
        self.open_spans
    }
}

impl TelemetryPort for NullTelemetry {
    fn log(&mut self, severity: Severity, _subject: &str, _message: &str) {
        match severity {
            Severity::Warning => self.warnings += 1,
            Severity::Error => self.errors += 1,
            Severity::Debug | Severity::Info => {}
        }
    }

    fn gauge(&mut self, name: &str, value: f64) {
        self.gauges.insert(name.to_owned(), value);
    }

    fn count(&mut self, name: &str, amount: u64) {
        *self.counts.entry(name.to_owned()).or_insert(0) += amount;
    }

    fn begin_span(&mut self, _name: &str) -> SpanId {
        self.next_span += 1;
        self.open_spans += 1;
        SpanId(self.next_span)
    }

    fn end_span(&mut self, _span: SpanId) {
        self.open_spans = self.open_spans.saturating_sub(1);
    }

    fn frame_mark(&mut self) {
        self.frames += 1;
    }
}
