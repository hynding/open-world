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
/// A screen that waits for its next picture never has frames much faster than
/// the target, however much time is left over. So frames that are only on
/// target for this long, in seconds, are a reason to try a little more detail.
const TRY_AFTER_SECONDS: f64 = 8.0;
/// Each time more detail turns out to be too much, the next try waits twice
/// as long, up to this, in seconds.
const TRY_AFTER_AT_MOST_SECONDS: f64 = 256.0;
/// Frames that take this much longer than the target are still on target.
const ON_TARGET_RATIO: f64 = 1.05;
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
    /// For how long frames have been on target.
    on_target_seconds: f64,
    /// How long they have to be before more detail is tried.
    try_after_seconds: f64,
    /// Whether the last change was a try that has not proved good yet.
    is_trying: bool,
    /// The scale that last turned out to be too much.
    too_much: f64,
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
            on_target_seconds: 0.0,
            try_after_seconds: TRY_AFTER_SECONDS,
            is_trying: false,
            too_much: 0.0,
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
            let passed_seconds = self.since_adjust_seconds;
            self.since_adjust_seconds = 0.0;
            let ratio = self.smoothed_seconds / self.target_seconds;
            if ratio > SLOW_RATIO {
                let tried = self.scale;
                self.scale = (self.scale * TIGHTEN_STEP).min(MAX_SCALE);
                self.on_target_seconds = 0.0;
                if self.is_trying {
                    self.is_trying = false;
                    self.too_much = tried;
                    self.try_after_seconds =
                        (self.try_after_seconds * 2.0).min(TRY_AFTER_AT_MOST_SECONDS);
                }
            } else if ratio < FAST_RATIO {
                self.scale = (self.scale * RELAX_STEP).max(1.0);
                self.on_target_seconds = 0.0;
            } else if ratio <= ON_TARGET_RATIO && self.scale > 1.0 {
                self.try_more(passed_seconds);
            } else {
                self.on_target_seconds = 0.0;
            }
        }
        self.scale
    }

    /// Notes that frames were on target for a while longer, and tries a little more detail once
    /// they have been for long enough.
    fn try_more(&mut self, passed_seconds: f64) {
        self.on_target_seconds += passed_seconds;
        if self.on_target_seconds < self.try_after_seconds {
            return;
        }
        self.on_target_seconds = 0.0;
        if self.is_trying && self.scale <= self.too_much {
            // What was too much once has held, so there is less to draw here.
            self.try_after_seconds = TRY_AFTER_SECONDS;
        }
        self.is_trying = true;
        self.scale = (self.scale * RELAX_STEP).max(1.0);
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

    /// Frames on a screen of 60 pictures a second that waits for the next one, where a frame
    /// takes more than one of them once the error scale is below `needs`.
    fn play(governor: &mut Governor, needs: f64, seconds: f64) -> u32 {
        let (mut passed, mut changes, mut last) = (0.0, 0, governor.scale());
        while passed < seconds {
            let pictures = if governor.scale() < needs { 2.0 } else { 1.0 };
            governor.frame(pictures / 60.0);
            passed += pictures / 60.0;
            changes += u32::from(governor.scale() != last);
            last = governor.scale();
        }
        changes
    }

    #[test]
    fn detail_comes_back_on_a_screen_that_waits_for_its_next_picture() {
        let mut governor = Governor::new(60.0);
        play(&mut governor, f64::MAX, 20.0);
        assert!(governor.scale() > 2.0);
        play(&mut governor, 0.0, 400.0);
        assert_eq!(governor.scale(), 1.0);
    }

    #[test]
    fn detail_that_was_too_much_is_tried_ever_more_rarely() {
        let mut governor = Governor::new(60.0);
        play(&mut governor, 1.5, 900.0);
        let scale = governor.scale();
        assert!((1.5..1.9).contains(&scale), "{scale}");
        let changes = play(&mut governor, 1.5, 1_200.0);
        assert!(changes <= 30, "{changes}");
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
