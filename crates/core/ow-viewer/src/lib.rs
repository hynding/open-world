//! Looking at the whole Earth, from space down to a street.
//!
//! A [`CameraPose`] says where a camera is. [`dragged`], [`zoomed`] and
//! [`orbited`] move one as a hand moves a globe, and a [`Flight`] carries one
//! from place to place. An [`Atlas`] holds the names and borders of the world
//! and says which are shown from how high. A [`MapStyle`] is a kind of map, and
//! gives the ground its colour in it.
//!
//! Nothing here draws or reads input: a client does both.

mod atlas;
mod flight;
mod navigate;
mod pose;
mod style;

pub use atlas::{
    ATLAS_FORMAT_VERSION, Atlas, AtlasArea, AtlasError, AtlasPlace, Border, BorderKind, Found,
    PlaceKind, folded, names_reach_m,
};
pub use flight::Flight;
pub use navigate::{PIVOT_LOWEST_RAD, dragged, orbited, zoomed};
pub use pose::{CameraPose, MAX_PITCH_RAD, ground_at};
pub use style::{GroundShape, MapStyle};
