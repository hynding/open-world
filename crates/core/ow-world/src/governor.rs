//! Holding the frame rate by trading away detail.

/// How quickly the smoothed frame time follows the measured one: the weight
/// of each new frame.
const SMOOTHING: f64 = 0.05;
/// Detail is cut when frames take this much longer than the target.
const SLOW_RATIO: f64 = 1.15;
/// Detail is restored when frames take less than this fraction of the target.
const FAST_RATIO: f64 = 0.80;
/// The time between adjustments, in seconds, so that a change has taken
/// effect before the next is considered.
const ADJUST_INTERVAL_SECONDS: f64 = 0.5;
/// How much the error scale grows in one step when frames are slow.
const TIGHTEN_STEP: f64 = 1.15;
/// How much the error scale shrinks in one step when frames are fast. It is
/// gentler than tightening so that detail does not swing back and forth.
const RELAX_STEP: f64 = 0.95;
/// The largest error scale: detail is never cut below a quarter.
const MAX_SCALE: f64 = 4.0;
/// Frames longer than this, in seconds, are a stall (a window being dragged,
/// a tab in the background), not a sign of load, and are ignored.
const STALL_SECONDS: f64 = 0.5;

/// Watches frame times and scales the allowed screen error to hold a target
/// frame rate. A scale of 1 is the tier's own detail; larger means coarser.
#[derive(Debug, Clone, PartialEq)]
pub struct Governor {
    target_seconds: f64,
    smoothed_seconds: f64,
    since_adjust_seconds: f64,
    scale: f64,
}

impl Governor {
    /// A governor holding `target_frames_per_second`. Rates that are not
    /// positive and finite are treated as 60.
    pub fn new(target_frames_per_second: f64) -> Self {
        let rate = if target_frames_per_second.is_finite() && target_frames_per_second > 0.0 {
            target_frames_per_second
        } else {
            60.0
        };
        Self {
            target_seconds: 1.0 / rate,
            smoothed_seconds: 1.0 / rate,
            since_adjust_seconds: 0.0,
            scale: 1.0,
        }
    }

    /// Records one frame's length in seconds and returns the error scale to
    /// use for the next.
    pub fn frame(&mut self, elapsed_seconds: f64) -> f64 {
        if !elapsed_seconds.is_finite() || elapsed_seconds <= 0.0 || elapsed_seconds > STALL_SECONDS
        {
            return self.scale;
        }
        self.smoothed_seconds += (elapsed_seconds - self.smoothed_seconds) * SMOOTHING;
        self.since_adjust_seconds += elapsed_seconds;
        if self.since_adjust_seconds >= ADJUST_INTERVAL_SECONDS {
            self.since_adjust_seconds = 0.0;
            let ratio = self.smoothed_seconds / self.target_seconds;
            if ratio > SLOW_RATIO {
                self.scale = (self.scale * TIGHTEN_STEP).min(MAX_SCALE);
            } else if ratio < FAST_RATIO {
                self.scale = (self.scale * RELAX_STEP).max(1.0);
            }
        }
        self.scale
    }

    /// The current error scale, from 1 (full detail for the tier) upwards.
    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// The smoothed frame time, in seconds.
    pub fn smoothed_frame_seconds(&self) -> f64 {
        self.smoothed_seconds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_frames_cut_detail_and_fast_frames_restore_it() {
        let mut governor = Governor::new(60.0);
        for _ in 0..600 {
            governor.frame(1.0 / 30.0);
        }
        let cut = governor.scale();
        assert!(cut > 1.5, "{cut}");
        assert!(cut <= MAX_SCALE);
        for _ in 0..6000 {
            governor.frame(1.0 / 120.0);
        }
        assert_eq!(governor.scale(), 1.0);
    }

    #[test]
    fn frames_on_target_change_nothing() {
        let mut governor = Governor::new(60.0);
        for _ in 0..2000 {
            governor.frame(1.0 / 60.0);
        }
        assert_eq!(governor.scale(), 1.0);
    }

    #[test]
    fn stalls_and_nonsense_are_ignored() {
        let mut governor = Governor::new(60.0);
        for elapsed in [5.0, f64::NAN, -1.0, 0.0, f64::INFINITY] {
            assert_eq!(governor.frame(elapsed), 1.0);
        }
        assert!((governor.smoothed_frame_seconds() - 1.0 / 60.0).abs() < 1.0e-12);
        assert_eq!(Governor::new(f64::NAN).frame(1.0 / 60.0), 1.0);
    }
}
