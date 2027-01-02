//! People.
//!
//! Everyone is invented. A person is made from a seed: a name, an age, an
//! occupation and a few traits that colour what they do and say. The hour
//! of the day says what they should be doing, a small set of needs says
//! what they want, a [`Walker`] moves them along a path, a
//! [`Crossing`] takes them over a road, and [`say`] gives
//! them their lines. What a player asks in their own words is
//! [`understand`]ed as far as it goes, and people [`answer`] it. All of it is plain maths and text, the same on every
//! machine.

mod answers;
mod asking;
mod beat;
mod bound;
mod composure;
mod crossing;
mod crowd;
mod daily;
mod festival;
mod gala;
mod getaway;
mod groups;
mod holidays;
mod identity;
mod law;
mod life;
mod living;
mod lore;
mod mood;
mod night;
mod quarrel;
mod reactions;
mod regard;
mod rooms;
mod routine;
mod running;
mod shows;
mod speech;
mod street;
mod surprises;
mod theft;
mod ties;
mod visits;
mod walker;

pub use answers::{Answer, Happening, Impression, Outlook, answer};
pub use asking::{Goal, Question, asks_the_way, goal_of, plain_words, understand};
pub use beat::{Beat, BeatPlace, BeatStop};
pub use bound::{DayPart, Habit, Purpose, bound_line};
pub use composure::{Composure, ConflictRules, Thrown};
pub use crossing::{Crossing, Oncoming};
pub use crowd::{crowd_pace, room_round_m2};
pub use daily::{DailyRules, Seen, ShopVisit, meal_appeal};
pub use festival::{Festival, FestivalRules, Held};
pub use gala::{GalaPhase, GalaRules};
pub use getaway::{GetawayRules, Outcome, Run};
pub use groups::{Group, GroupKind, GroupRules, Kin, company_line};
pub use holidays::{BeachRules, FindRules, Holiday, HolidayRules};
pub use identity::{Identity, Occupation, Traits, identity};
pub use law::{Attention, LawRules, Offence, Search, SearchEnd, Standing, looks_at};
pub use life::{Change, LifeRules};
pub use living::LivingRules;
pub use lore::{Lore, QuizQuestion};
pub use mood::{Mood, small_thing};
pub use night::NightRules;
pub use quarrel::{Quarrel, QuarrelRules};
pub use reactions::{Event, Gesture, Reaction, exclaims};
pub use regard::{Acquaintance, Deed, KeptAcquaintance, Recall, Regard, RegardRules, Stance};
pub use rooms::{ROOM_STEP_M, RoomFloor, RoomGoal, RoomPlace, RoomSearch, RoomWay};
pub use routine::{Activity, Needs, activity_at, share_outdoors};
pub use running::{RaceMorning, RaceResult, RunRules};
pub use shows::{ShowRules, month_and_day};
pub use speech::{Topic, compass_words, say};
pub use street::StreetRules;
pub use surprises::{Cause, LostHikerRules, MarchRules, WrongWayRules};
pub use theft::TheftRules;
pub use ties::{
    Expected, Roots, SmallTalk, Talker, Tie, regular_line, small_talk, the_usual, tie_between,
};
pub use visits::{Caller, Drawer, VisitRules, Welcome, is_asleep};
pub use walker::{Walker, WalkerStep, going_round};
