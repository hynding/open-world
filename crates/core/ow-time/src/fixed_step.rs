//! Turning uneven frame times into whole simulation ticks.

/// Accumulates real elapsed time and reports how many fixed ticks to run.
#[derive(Debug, Clone, PartialEq)]
pub struct FixedStep {
    step_seconds: f64,
    accumulated_seconds: f64,
    max_ticks_per_update: u32,
}

impl FixedStep {
    /// The most ticks one update may run, so a long stall cannot snowball.
    pub const DEFAULT_MAX_TICKS_PER_UPDATE: u32 = 8;

    /// An accumulator for ticks that are `step_seconds` long.
    pub fn new(step_seconds: f64) -> Self {
        let step = if step_seconds.is_finite() && step_seconds > 0.0 {
            step_seconds
        } else {
            1.0 / 60.0
        };
        Self {
            step_seconds: step,
            accumulated_seconds: 0.0,
            max_ticks_per_update: Self::DEFAULT_MAX_TICKS_PER_UPDATE,
        }
    }

    /// The same accumulator with a different cap on ticks per update (at least 1).
    pub fn with_max_ticks_per_update(mut self, max: u32) -> Self {
        self.max_ticks_per_update = max.max(1);
        self
    }

    /// Adds `elapsed_seconds` of real time and returns the number of ticks to run
    /// now. Time beyond the cap is dropped, which slows the simulation down
    /// instead of freezing the host.
    pub fn update(&mut self, elapsed_seconds: f64) -> u32 {
        if elapsed_seconds.is_finite() && elapsed_seconds > 0.0 {
            self.accumulated_seconds += elapsed_seconds;
        }
        let due = (self.accumulated_seconds / self.step_seconds).floor();
        let ticks = due.min(f64::from(self.max_ticks_per_update)) as u32;
        if due > f64::from(self.max_ticks_per_update) {
            self.accumulated_seconds = 0.0;
        } else {
            self.accumulated_seconds -= f64::from(ticks) * self.step_seconds;
        }
        ticks
    }

    /// How far the present moment lies between the last tick and the next, 0 to 1.
    /// Renderers use it to interpolate between the two most recent states.
    pub fn interpolation(&self) -> f64 {
        (self.accumulated_seconds / self.step_seconds).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uneven_frames_add_up_to_the_right_tick_count() {
        let mut step = FixedStep::new(1.0 / 60.0);
        let mut ticks = 0;
        for frame in 0..600 {
            let dt = if frame % 2 == 0 { 0.011 } else { 0.022 };
            ticks += step.update(dt);
        }
        let expected = (300.0 * 0.033 * 60.0f64).floor() as u32;
        assert!(
            ticks == expected || ticks + 1 == expected,
            "{ticks} vs {expected}"
        );
    }

    #[test]
    fn a_long_stall_is_capped_and_then_forgotten() {
        let mut step = FixedStep::new(0.01).with_max_ticks_per_update(5);
        assert_eq!(step.update(10.0), 5);
        assert_eq!(step.update(0.0), 0);
    }

    #[test]
    fn bad_elapsed_values_are_ignored() {
        let mut step = FixedStep::new(0.01);
        assert_eq!(step.update(f64::NAN), 0);
        assert_eq!(step.update(-5.0), 0);
        assert_eq!(step.update(0.025), 2);
        assert!((step.interpolation() - 0.5).abs() < 1e-9);
    }
}
