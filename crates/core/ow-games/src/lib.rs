//! Games people play with a ball or at a board, laps on a running track, and playgrounds.
//!
//! A game here knows its court, its ball, its rules and how someone who
//! knows it plays. It knows nothing of the world around the court: whoever
//! runs it says where the ground is and where the players taking part are.

mod basketball;
mod chess;
mod golf;
mod laps;
mod playground;
mod rings;
mod tennis;
mod volleyball;

pub use basketball::{
    Basketball, BasketballRules, HoopEvent, HoopHand, HoopPhase, SHOOTERS, Shooter,
};
pub use chess::{Chess, ChessMove, ChessPiece, ChessRules, ChessSide, ChessState, square_name};
pub use golf::{Club, Golf, GolfEvent, GolfPhase, GolfRules, Links, Turf, putt_power, score_name};
pub use laps::{LapClock, LapNews, LapRules, Runner};
pub use playground::{
    PlaygroundRules, SEESAW_MOST_RAD, SWING_LONG_M, SeatSwing, SeesawPlank, SlideRun,
};
pub use rings::{RING_HANGS_M, RINGS, RINGS_APART_M, RingSwing, RingSwinger, RingsRules};
pub use tennis::{
    RALLIERS, Rallier, Stroke, Tennis, TennisEvent, TennisFault, TennisPhase, TennisRules,
};
pub use volleyball::{
    Ball, Event, Fault, Hand, Hit, PLAYERS, Phase, Player, Side, Volleyball, VolleyballRules,
};
