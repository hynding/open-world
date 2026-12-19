//! How vehicles move.
//!
//! A vehicle here is a set of rules (its mass, its engine, its tyres) and a
//! model that turns the driver's controls and the state of the body into
//! forces. The model owns no physics: the runtime asks a physics adapter
//! where each wheel meets the ground, hands the answers to the model, and
//! applies the forces it returns. Handling is therefore the same on every
//! physics adapter.
//!
//! A vehicle's own axes are X to the right, Y up and -Z forward, with the
//! origin at its balance point.

mod car;

pub use car::{Car, CarControls, CarForce, CarRules, CarView, WHEELS, WheelContact};
