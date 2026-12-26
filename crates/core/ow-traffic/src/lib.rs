//! Traffic.
//!
//! The cars that fill the roads are not simulated as machines; each is a
//! [`Driver`] that keeps to a line, holds a speed that suits the road and
//! the weather, and follows whatever is ahead at a safe distance by the
//! Intelligent Driver Model (Treiber, Hennecke and Helbing, 2000). The
//! hour of the day says how many are out, and [`controls`] who goes first
//! where roads meet. [`WorksRules`] say which roads have works, and [`EmergencyRules`] when an
//! ambulance is needed. All of it is plain maths, the same on every machine.

mod driver;
mod emergency;
mod flow;
mod junction;
mod line;
mod rails;
mod works;

pub use driver::{Ahead, Driver, DriverStep};
pub use emergency::EmergencyRules;
pub use flow::{RoadClass, TrafficRules, TramRules, share_on_road, weather_speed_factor};
pub use junction::{Arm, Control, Lamp, controls};
pub use line::{height_on, length_of, place_on};
pub use rails::{Consist, Leg, PieceId, Rails, TrackLine};
pub use works::WorksRules;
