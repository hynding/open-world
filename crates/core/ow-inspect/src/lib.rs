//! Looking at any one thing of a world while it runs, and changing it.
//!
//! A [`Command`] is what somebody types into the console, or what a line of a list stands for:
//! both go the same way. A [`Readout`] is what is told of one thing: what it is, what it is
//! doing and why, and what may be changed. A [`Subject`] says which thing that is, so that a
//! recording can name it.
//!
//! Nothing here knows of a world. The server finds the thing, tells of it and changes it, and
//! [`InspectRules`] say who may ask for what.

mod command;
mod readout;
mod rules;
mod subject;

pub use command::{
    Action, COMMANDS, Command, CommandHelp, Field, Happening, Kind, MOST_LINE_BYTES, Needs,
    finished, help, hints,
};
pub use readout::{Change, Fact, Readout};
pub use rules::InspectRules;
pub use subject::{Subject, TileAt};
