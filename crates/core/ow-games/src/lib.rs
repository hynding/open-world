//! Games people play with a ball.
//!
//! A game here knows its court, its ball, its rules and how someone who
//! knows it plays. It knows nothing of the world around the court: whoever
//! runs it says where the ground is and where the players taking part are.

mod volleyball;

pub use volleyball::{
    Ball, Event, Fault, Hand, Hit, PLAYERS, Phase, Player, Side, Volleyball, VolleyballRules,
};
