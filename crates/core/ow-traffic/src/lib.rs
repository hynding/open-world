//! Traffic.
//!
//! The cars that fill the roads are not simulated as machines; each is a
//! [`Driver`] that keeps to a line, holds a speed that suits the road and
//! the weather, and follows whatever is ahead at a safe distance by the
//! Intelligent Driver Model (Treiber, Hennecke and Helbing, 2000). The
//! hour of the day says how many are out, and [`controls`] who goes first
//! where roads meet. [`WorksRules`] say which roads have works,
//! [`BreakdownRules`] how often a car breaks down and [`RefuelRules`] when a driver stops to
//! fill up, and [`EmergencyRules`] when an
//! ambulance is needed; [`FarRescueRules`] say when a crew has to fetch somebody no road
//! leads to. [`CollectionRules`] say when garbage trucks come and
//! [`IceCreamRules`] when ice cream trucks do, and [`SchoolRules`] when schools begin and end. A [`BusLine`] is where the buses of a number go.
//! All of it is plain maths, the same on every
//! machine.

mod breakdown;
mod bus_line;
mod collection;
mod curve;
mod driver;
mod emergency;
mod far_rescue;
mod flow;
mod ice_cream;
mod journey;
mod junction;
mod line;
mod rails;
mod refuel;
mod school;
mod signal_fault;
mod signals;
mod works;

pub use breakdown::{BreakdownRules, Fault};
pub use bus_line::{Along, BusLine, corner_name};
pub use collection::{CollectionRules, ROUNDS, round_of};
pub use curve::{Curve, Pose};
pub use driver::{Ahead, Driver, DriverStep, Manner};
pub use emergency::EmergencyRules;
pub use far_rescue::FarRescueRules;
pub use flow::{
    DriversDay, RailwayRules, RoadClass, TrafficRules, TramRules, share_on_road,
    weather_speed_factor,
};
pub use ice_cream::IceCreamRules;
pub use journey::{Journeys as JourneyRules, NO_WAY, RoadNet, Step};
pub use junction::{Arm, Control, Movement, controls};
pub use line::{height_on, length_of, place_on};
pub use rails::{Consist, Leg, PieceId, PointsAhead, Rails, Route, TrackLine};
pub use refuel::{RefuelRules, cruising_w};
pub use school::{SchoolRules, is_school_holiday};
pub use signal_fault::SignalFaultRules;
pub use signals::{Lamp, SignalPlan, SignalSite, Signals};
pub use works::WorksRules;
