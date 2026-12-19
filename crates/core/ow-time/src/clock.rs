//! Tick counting and simulated time.

/// The number of fixed simulation steps since the simulation began.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Tick(pub u64);

/// Counts simulation ticks and converts them to simulated seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct SimClock {
    tick: Tick,
    step_seconds: f64,
    time_scale: f64,
    simulated_seconds: f64,
}

impl SimClock {
    /// The default tick rate, in ticks per real second.
    pub const DEFAULT_TICK_RATE_HZ: f64 = 60.0;

    /// A clock that advances `1 / tick_rate_hz` seconds per tick. A rate that is
    /// not a positive finite number falls back to the default.
    pub fn new(tick_rate_hz: f64) -> Self {
        let rate = if tick_rate_hz.is_finite() && tick_rate_hz > 0.0 {
            tick_rate_hz
        } else {
            Self::DEFAULT_TICK_RATE_HZ
        };
        Self {
            tick: Tick(0),
            step_seconds: 1.0 / rate,
            time_scale: 1.0,
            simulated_seconds: 0.0,
        }
    }

    /// The current tick.
    pub fn tick(&self) -> Tick {
        self.tick
    }

    /// Real seconds covered by one tick.
    pub fn step_seconds(&self) -> f64 {
        self.step_seconds
    }

    /// Simulated seconds that pass in one tick: the step multiplied by the time scale.
    pub fn scaled_step_seconds(&self) -> f64 {
        self.step_seconds * self.time_scale
    }

    /// Simulated seconds since the simulation began.
    pub fn simulated_seconds(&self) -> f64 {
        self.simulated_seconds
    }

    /// How many simulated seconds pass per real second (1 is real time).
    pub fn time_scale(&self) -> f64 {
        self.time_scale
    }

    /// Sets how fast simulated time runs. Negative or non-finite values are ignored.
    pub fn set_time_scale(&mut self, scale: f64) {
        if scale.is_finite() && scale >= 0.0 {
            self.time_scale = scale;
        }
    }

    /// Moves the clock forward by one tick and returns the new tick.
    pub fn advance(&mut self) -> Tick {
        self.tick = Tick(self.tick.0 + 1);
        self.simulated_seconds += self.scaled_step_seconds();
        self.tick
    }
}

impl Default for SimClock {
    fn default() -> Self {
        Self::new(Self::DEFAULT_TICK_RATE_HZ)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advancing_counts_ticks_and_seconds() {
        let mut clock = SimClock::new(50.0);
        for _ in 0..100 {
            clock.advance();
        }
        assert_eq!(clock.tick(), Tick(100));
        assert!((clock.simulated_seconds() - 2.0).abs() < 1e-9);
    }

    #[test]
    fn time_scale_speeds_up_simulated_time_only() {
        let mut clock = SimClock::new(60.0);
        clock.set_time_scale(30.0);
        clock.advance();
        assert!((clock.simulated_seconds() - 0.5).abs() < 1e-12);
        assert!((clock.step_seconds() - 1.0 / 60.0).abs() < 1e-12);
        clock.set_time_scale(f64::NAN);
        clock.set_time_scale(-1.0);
        assert_eq!(clock.time_scale(), 30.0);
    }

    #[test]
    fn a_bad_rate_falls_back_to_the_default() {
        assert_eq!(SimClock::new(0.0), SimClock::default());
        assert_eq!(SimClock::new(f64::INFINITY), SimClock::default());
    }
}
