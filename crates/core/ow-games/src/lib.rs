//! Games people play with a ball or at a board, those of a pier and its arcade, laps on a
//! running track, playgrounds, and stunts.
//!
//! A game here knows its court, its ball, its rules and how someone who
//! knows it plays. It knows nothing of the world around the court: whoever
//! runs it says where the ground is and where the players taking part are.

mod baseball;
mod basketball;
mod catch;
mod chess;
mod exercise;
mod football;
mod golf;
mod laps;
mod pier;
mod playground;
mod rings;
mod soccer;
mod springboard;
mod stunts;
mod tennis;
mod volleyball;

pub use baseball::{
    BALL_PLAYERS, BATTERS, BallPlayer, Baseball, BaseballEvent, BaseballPhase, BaseballRules,
    BatHand, Batting, FIELDERS, FULL_BASE_M,
};
pub use basketball::{
    Basketball, BasketballRules, HoopEvent, HoopHand, HoopPhase, SHOOTERS, Shooter,
};
pub use catch::{CATCHERS, Catch, CatchEvent, CatchHand, CatchRules, Catcher};
pub use chess::{Chess, ChessMove, ChessPiece, ChessRules, ChessSide, ChessState, square_name};
pub use exercise::{ExerciseRules, Meeting, Move};
pub use football::{
    Football, FootballEvent, FootballHand, FootballPhase, FootballRules, GRIDDERS, Gridder, SQUAD,
    Stopped, squad_of,
};
pub use golf::{Club, Golf, GolfEvent, GolfPhase, GolfRules, Links, Turf, putt_power, score_name};
pub use laps::{LapClock, LapNews, LapRules, Runner};
pub use pier::{
    BALLOON_M, BEST_POWER, BOTTLE_M, BOTTLES_AT_M, CLAW_FLOOR_M, CLAW_REACH_M, GOPHER_TOP_M, NECKS,
    PIER_EYE_M, PIER_STANDS_M, PierEvent, PierGame, PierGameKind, PierHands, PierLook, PierPart,
    PierRegular, PierRules, PierStanding, PrizeSize, ROLLER_CUPS, ROLLER_LANE_M, RollerCup,
    SCREEN_CELLS, SCREEN_HIGH, SCREEN_WIDE, Screen, ScreenTint, Winnings, gopher_hole_at, neck_at,
    pier_balloon_at, roller_board_at,
};
pub use playground::{
    PlaygroundRules, SEESAW_MOST_RAD, SWING_LONG_M, SeatSwing, SeesawPlank, SlideRun,
};
pub use rings::{RING_HANGS_M, RINGS, RINGS_APART_M, RingSwing, RingSwinger, RingsRules};
pub use soccer::{
    KICKERS, Kicker, SIDE, Soccer, SoccerEvent, SoccerHand, SoccerPhase, SoccerRules, side_of,
};
pub use springboard::{
    BOARD_LONG_M, BOARD_ROLLER_M, BoardRider, Dive, DivingRules, EmptyBoard, Entry,
};
pub use stunts::{Doing, Moved, Stunt, StuntBests, StuntCounts, StuntKind, StuntTally};
pub use tennis::{
    RALLIERS, Rallier, Stroke, Tennis, TennisEvent, TennisFault, TennisPhase, TennisRules,
};
pub use volleyball::{
    Ball, Event, Fault, Hand, Hit, PLAYERS, Phase, Player, Side, Volleyball, VolleyballRules,
};
