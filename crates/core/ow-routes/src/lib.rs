//! Finding the way.
//!
//! A [`RoadGraph`] is made from the centre lines of roads and paths, given
//! in metres on a flat plane the caller chooses. Lines that meet or cross
//! are joined there. [`RoadGraph::route`] finds the quickest way between
//! two points on foot or by car. [`search`] finds places by name.

mod graph;
mod search;

pub use graph::{RoadGraph, Route, Travel, WayClass};
pub use search::search;
