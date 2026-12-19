//! Scenarios.
//!
//! A scenario is a list of steps, each with a line of text for the player
//! and a goal that says when it is done. Free play is a scenario with no
//! steps. Scenarios are plain text, so new ones need no code:
//!
//! ```text
//! scenario tutorial-on-foot
//! title Controls: on foot
//! rule character.jump_height_m 0.6
//! step travel 10 | Walk with W, A, S and D.
//! step jump 2 | Press Space to jump.
//! ```
//!
//! The [`Runner`] is fed what the player did each tick as an
//! [`Observation`] and reports steps as they complete. It knows nothing
//! about how the world is simulated.

mod builtin;
mod parse;
mod runner;

pub use builtin::{BUILT_IN, built_in};
pub use parse::ScenarioError;
pub use runner::{Activity, Observation, Runner, ScenarioEvent};

use ow_rules::RuleSet;

/// When a step is done.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Goal {
    /// Cover a distance on foot, in metres.
    Travel(f64),
    /// Sprint for a time, in seconds.
    Sprint(f64),
    /// Jump a number of times.
    Jump(f64),
    /// Turn the camera through an angle, in radians.
    Look(f64),
    /// Swim a distance, in metres.
    Swim(f64),
    /// Get into a vehicle.
    Enter,
    /// Cover a distance in a vehicle, in metres.
    Drive(f64),
    /// Reach a speed in a vehicle, in metres per second.
    Speed(f64),
    /// Get out of a vehicle.
    Exit,
    /// Come within a distance, in metres, of a place given in degrees.
    Reach {
        /// Latitude in degrees.
        latitude_deg: f64,
        /// Longitude in degrees.
        longitude_deg: f64,
        /// How near counts, in metres.
        within_m: f64,
    },
    /// Let a time pass, in seconds.
    Wait(f64),
}

/// One step of a scenario.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// What the player is told.
    pub text: String,
    /// When the step is done.
    pub goal: Goal,
}

/// Where a scenario begins.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start {
    /// Latitude in degrees.
    pub latitude_deg: f64,
    /// Longitude in degrees.
    pub longitude_deg: f64,
    /// The compass direction the player faces, in degrees clockwise from north.
    pub heading_deg: f64,
}

/// A scenario: where it starts, the rules it changes and its steps.
#[derive(Debug, Clone, PartialEq)]
pub struct Scenario {
    /// A short name with no spaces, used to ask for the scenario.
    pub id: String,
    /// The name shown to the player.
    pub title: String,
    /// Where the player starts, if the scenario says.
    pub start: Option<Start>,
    /// Rules laid over the world's rule set while the scenario runs.
    pub rules: RuleSet,
    /// The steps, in order. None means free play.
    pub steps: Vec<Step>,
}
