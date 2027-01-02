//! Gathering what a running program says of itself.

use crate::{LongFrame, Measured};
use std::collections::BTreeMap;
use std::sync::Arc;

/// How long the time is that [`Recent`] tells of, in seconds: short enough to follow what
/// happens and long enough to be read.
const WINDOW_S: f64 = 1.0;
/// The most spans that are open at once. What is opened past it is never closed by whoever
/// opened it, or there is a fault; the oldest are forgotten.
const MOST_OPEN: usize = 64;

/// What one span took in the frames of the last second.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// The name of the span.
    pub name: String,
    /// How long it took a frame, in milliseconds, in the mean of them all.
    pub mean_ms: f64,
    /// How long it took in the frame in which it took longest, in milliseconds.
    pub most_ms: f64,
}

/// What the frames of the last second were like.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recent {
    /// How many frames there were.
    pub frames: u32,
    /// How long they took together, in seconds.
    pub seconds: f64,
    /// How long the longest of them took, in milliseconds.
    pub longest_ms: f64,
    /// The spans, in the order of their names.
    pub spans: Vec<Reading>,
    /// The last value of each gauge, in the order of their names.
    pub gauges: Vec<(String, f64)>,
}

impl Recent {
    /// What a span took, if there was one of this name.
    pub fn span(&self, name: &str) -> Option<&Reading> {
        let at = self
            .spans
            .binary_search_by(|reading| reading.name.as_str().cmp(name));
        self.spans.get(at.ok()?)
    }

    /// The last value of a gauge, if there is one of this name.
    pub fn gauge(&self, name: &str) -> Option<f64> {
        let at = self
            .gauges
            .binary_search_by(|(known, _)| known.as_str().cmp(name));
        self.gauges.get(at.ok()?).map(|(_, value)| *value)
    }
}

/// What a span took so far in the second that is running.
#[derive(Debug, Clone, Copy, Default)]
struct Sums {
    /// In this frame, in milliseconds.
    frame_ms: f64,
    /// In this frame without the spans that lay within it.
    alone_ms: f64,
    /// In all frames that are over.
    all_ms: f64,
    /// In the frame in which it took longest.
    most_ms: f64,
}

struct Open {
    id: u64,
    name: String,
    began_s: f64,
    /// How long the spans within it took, in milliseconds.
    within_ms: f64,
}

/// Gathers the spans, gauges and totals of a program. Times are seconds by any clock that
/// does not go back, the same for every call.
#[derive(Default)]
pub struct Watch {
    began_s: Option<f64>,
    open: Vec<Open>,
    measured: Measured,
    sums: BTreeMap<String, Sums>,
    window_from_s: f64,
    /// When the last frame ended.
    marked_s: Option<f64>,
    longest_ms: f64,
    frames: u32,
    recent: Arc<Recent>,
}

impl Watch {
    /// A watch that has seen nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Seconds since the first thing it was told.
    fn since_began(&mut self, now_s: f64) -> f64 {
        let began_s = *self.began_s.get_or_insert_with(|| {
            self.window_from_s = now_s;
            now_s
        });
        now_s - began_s
    }

    /// Opens a span that goes by `id` until it is closed.
    pub fn begin_span(&mut self, id: u64, name: &str, now_s: f64) {
        self.since_began(now_s);
        if self.open.len() >= MOST_OPEN {
            self.open.remove(0);
        }
        self.open.push(Open {
            id,
            name: name.to_owned(),
            began_s: now_s,
            within_ms: 0.0,
        });
    }

    /// Closes a span. One that is not open was closed before, and nothing comes of it.
    pub fn end_span(&mut self, id: u64, now_s: f64) {
        let Some(at) = self.open.iter().rposition(|open| open.id == id) else {
            return;
        };
        let Open {
            name,
            began_s,
            within_ms,
            ..
        } = self.open.remove(at);
        let milliseconds = (now_s - began_s).max(0.0) * 1_000.0;
        // Whatever was opened before it and is still open lies around it.
        let around = at.checked_sub(1).and_then(|at| self.open.get_mut(at));
        if let Some(around) = around {
            around.within_ms += milliseconds;
        }
        let at_s = self.since_began(began_s);
        self.measured.span(&name, milliseconds, at_s);
        let sums = self.sums.entry(name).or_default();
        sums.frame_ms += milliseconds;
        sums.alone_ms += (milliseconds - within_ms).max(0.0);
    }

    /// Takes in the value of a gauge.
    pub fn gauge(&mut self, name: &str, value: f64, now_s: f64) {
        let at_s = self.since_began(now_s);
        self.measured.gauge(name, value, at_s);
    }

    /// Adds to a running total.
    pub fn count(&mut self, name: &str, amount: u64) {
        self.measured.count(name, amount);
    }

    /// Ends a frame.
    pub fn frame_mark(&mut self, now_s: f64) {
        self.since_began(now_s);
        self.frames += 1;
        if let Some(marked_s) = self.marked_s.replace(now_s) {
            self.longest_ms = self.longest_ms.max((now_s - marked_s) * 1_000.0);
        }
        self.keep_if_long(now_s);
        for sums in self.sums.values_mut() {
            sums.all_ms += sums.frame_ms;
            sums.most_ms = sums.most_ms.max(sums.frame_ms);
            sums.frame_ms = 0.0;
            sums.alone_ms = 0.0;
        }
        let seconds = now_s - self.window_from_s;
        if seconds < WINDOW_S {
            return;
        }
        let frames = f64::from(self.frames);
        let gauges = self.measured.gauges.iter();
        self.recent = Arc::new(Recent {
            frames: self.frames,
            seconds,
            longest_ms: std::mem::take(&mut self.longest_ms),
            spans: std::mem::take(&mut self.sums)
                .into_iter()
                .map(|(name, sums)| Reading {
                    name,
                    mean_ms: sums.all_ms / frames,
                    most_ms: sums.most_ms,
                })
                .collect(),
            gauges: gauges
                .map(|(name, spread)| (name.clone(), spread.last()))
                .collect(),
        });
        self.window_from_s = now_s;
        self.frames = 0;
    }

    /// Keeps the frame that ends now if it is among the longest.
    fn keep_if_long(&mut self, now_s: f64) {
        let milliseconds = self.sums.values().map(|sums| sums.alone_ms).sum();
        if !self.measured.longest.would_keep(milliseconds) {
            return;
        }
        let at_s = self.since_began(now_s);
        let parts = self.sums.iter().filter(|(_, sums)| sums.alone_ms > 0.0);
        self.measured.longest.add(LongFrame {
            at_s,
            milliseconds,
            parts: parts
                .map(|(name, sums)| (name.clone(), sums.alone_ms))
                .collect(),
        });
    }

    /// What the last whole second was like. Empty until there has been one.
    pub fn recent(&self) -> Arc<Recent> {
        Arc::clone(&self.recent)
    }

    /// Everything since it began.
    pub fn measured(&self) -> &Measured {
        &self.measured
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_is_told_by_its_frames_and_not_by_its_spans() {
        let mut watch = Watch::new();
        for frame in 0..11 {
            let now = f64::from(frame) * 0.1;
            // Two steps of the world in every frame, and one long one.
            let long = if frame == 4 { 0.03 } else { 0.01 };
            for (id, took) in [(1, 0.01), (2, long)] {
                watch.begin_span(id, "town", now);
                watch.end_span(id, now + took);
            }
            watch.gauge("held", f64::from(frame), now);
            watch.frame_mark(now);
        }
        let recent = watch.recent();
        assert_eq!(recent.frames, 11);
        assert!((recent.longest_ms - 100.0).abs() < 1e-6);
        let town = recent.span("town").unwrap();
        assert!((town.mean_ms - (20.0 * 11.0 + 20.0) / 11.0).abs() < 1e-6);
        assert!((town.most_ms - 40.0).abs() < 1e-6);
        assert_eq!(recent.gauge("held"), Some(10.0));
        assert_eq!((recent.span("sea"), recent.gauge("sea")), (None, None));
        assert_eq!(watch.measured().spans["town"].count(), 22);
    }

    #[test]
    fn a_long_frame_says_what_took_it() {
        let mut watch = Watch::new();
        for frame in 0..50 {
            let now = f64::from(frame);
            let sound = if frame == 30 { 0.08 } else { 0.001 };
            watch.begin_span(1, "game.frame", now);
            watch.begin_span(2, "sound", now);
            watch.end_span(2, now + sound);
            watch.begin_span(3, "sky", now + sound);
            watch.end_span(3, now + sound + 0.002);
            watch.end_span(1, now + sound + 0.005);
            watch.frame_mark(now + 0.5);
        }
        let longest = watch.measured().longest.iter().next().unwrap();
        assert!((longest.milliseconds - 85.0).abs() < 1e-6, "{longest}");
        let names: Vec<&str> = longest.parts.iter().map(|part| part.0.as_str()).collect();
        assert_eq!(names, ["sound", "game.frame", "sky"]);
        assert!((longest.parts[1].1 - 3.0).abs() < 1e-6);
        assert!((longest.at_s - 30.5).abs() < 1e-9);
    }

    #[test]
    fn spans_that_are_never_closed_take_no_room() {
        let mut watch = Watch::new();
        for id in 0..1_000 {
            watch.begin_span(id, "lost", 0.0);
        }
        assert_eq!(watch.open.len(), MOST_OPEN);
        watch.end_span(3, 1.0);
        watch.end_span(999, 1.0);
        watch.end_span(999, 1.0);
        assert_eq!(watch.measured().spans["lost"].count(), 1);
    }
}
