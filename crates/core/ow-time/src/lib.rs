//! The simulation clock.
//!
//! Simulation code never reads the system clock. A host measures real elapsed
//! time and feeds it to a [`FixedStep`], which turns it into whole simulation
//! ticks, so the same inputs replay the same way on any machine.

mod clock;
mod fixed_step;

pub use clock::{SimClock, Tick};
pub use fixed_step::FixedStep;
