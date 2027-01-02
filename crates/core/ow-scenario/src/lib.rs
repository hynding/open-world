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
//! A scenario may also carry a script, between a `script` line and an
//! `end script` line, in whatever language the world's scripting adapter
//! runs. A `step script NAME | TEXT` step is done when the script's
//! function `NAME` says so. What the script may call is up to the world
//! that runs it; this crate only carries the text.
//!
//! A challenge is a scenario with a clock. `limit SECONDS` and
//! `medal gold SECONDS` (or `silver`, `bronze`) time it from the end of
//! the first step to the end of the last; an attempt that fails or is
//! finished begins again at the first step. `place boat LATITUDE
//! LONGITUDE HEADING` puts a vehicle out for it.
//!
//! A [`Draft`] is a challenge that is still being laid out in the game, and
//! [`Scenario::from_player`] reads one that came from a player a server has
//! no reason to trust.
//!
//! A [`MissionDraft`] is a mission that is being made there, and a [`Trace`]
//! what a player did in free play that one begins with.
//!
//! A mission is a scenario with a cast, talks, stages that lead to one
//! another in more ways than one and several endings: see [`Plot`]. What came of one can matter
//! in another, so that several make a story: see [`past`].
//!
//! An [`experiment`] has no player who follows steps: a town is lived through many times over,
//! and what is counted there comes out as tables.
//!
//! A place to practise in is a scenario in which nothing counts: see [`Practice`].
//!
//! The [`Runner`] is fed what the player did each tick as an
//! [`Observation`] and reports steps as they complete. It knows nothing
//! about how the world is simulated.

mod builtin;
mod draft;
pub mod experiment;
mod mission_draft;
mod mission_rules;
mod parse;
pub mod past;
mod plot;
mod plot_goals;
mod plot_text;
mod practice;
mod runner;
mod sharing;
mod story;
mod timing;

pub use builtin::{BUILT_IN, built_in};
pub use draft::{Draft, DraftPlace, MAX_PLACES};
pub use mission_draft::{MissionDraft, NEAR_M, Part, Refused, Spot, Trace, TraceSample};
pub use mission_rules::MissionRules;
pub use ow_games::StuntKind;
pub use parse::ScenarioError;
pub use past::{Past, Went};
pub use plot::{
    Answer, Effect, Ending, Failure, Happening, Leaves, Line, MAX_TALK_CHARS, MAX_TALK_LINES,
    Member, Need, Next, Object, Plot, Pose, Reached, Sight, Talk, Task, Team, Thing, Way, When,
};
pub use practice::Practice;
pub use runner::{
    Activity, Checkpoint, Known, KnownMember, Observation, Runner, ScenarioEvent, Spoken,
    distance_m,
};
pub use sharing::{
    MAX_ALL_EFFECTS, MAX_ANSWERS, MAX_CAST, MAX_ENDINGS, MAX_FACTS, MAX_MISSION_STEPS,
    MAX_MISSION_VEHICLES, MAX_NEEDS, MAX_OBJECTS, MAX_SHARED_BYTES, MAX_SIGHTS, MAX_TASKS,
    MAX_TEAMS, MAX_THINGS, MAX_TITLE_CHARS, MAX_WAYS, MAX_WHENS,
};
pub use story::story_problems;
pub use timing::{Medal, Outcome, Timing, minutes};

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
    /// Do a stunt of a kind that is at least so large: in metres, or in turns for flips.
    Stunt(StuntKind, f64),
    /// Cover a distance in, on or aboard a vehicle of this kind, in metres.
    Ride(PropKind, f64),
    /// Use this item, which the step names, while it is in the hand.
    Try,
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
        /// Whether only someone on their own feet there has reached it:
        /// not in a vehicle, in the water or on their way over it.
        on_foot: bool,
    },
    /// Let a time pass, in seconds.
    Wait(f64),
    /// Whatever the scenario's script decides: the step is done when the
    /// function the step names returns true.
    Script,
    /// Talk to this member of the mission's cast, and answer.
    Talk(usize),
    /// Have a member of the cast at a place given in degrees, whether they
    /// go there themselves or are brought.
    Arrive {
        /// Which member.
        member: usize,
        /// Latitude in degrees.
        latitude_deg: f64,
        /// Longitude in degrees.
        longitude_deg: f64,
        /// How near counts, in metres.
        within_m: f64,
    },
    /// Bring a member of the cast to a place given in degrees, safely: whoever is after them
    /// and hard knocks on the way cost them heart.
    Escort {
        /// Which member.
        member: usize,
        /// Latitude in degrees.
        latitude_deg: f64,
        /// Longitude in degrees.
        longitude_deg: f64,
        /// How near counts, in metres.
        within_m: f64,
    },
    /// Have a member of the cast lose all their heart.
    Disheartened(usize),
    /// Be near a member of the cast for a time on end.
    Near {
        /// Which member.
        member: usize,
        /// How near, in metres.
        within_m: f64,
        /// How long, in seconds.
        for_s: f64,
    },
    /// Be farther from a member of the cast than so many metres.
    Far {
        /// Which member.
        member: usize,
        /// How far, in metres.
        beyond_m: f64,
    },
    /// Do harm to a member of the cast.
    Harm(usize),
    /// Pick up this thing of the mission's.
    Take(usize),
    /// Carry so many of the item the step names.
    Have(f64),
    /// Have a member of the cast see the players for so long that they know they are followed.
    Seen {
        /// Which member.
        member: usize,
        /// How long they have to have them in sight, in seconds.
        for_s: f64,
    },
    /// Take a picture with this in it.
    Photo(Subject),
    /// Mend this of the mission's objects.
    Repair(usize),
    /// Keep an object from being broken, until so much time has passed or whoever was after it
    /// has given up.
    Defend {
        /// Which object.
        object: usize,
        /// How long, in seconds.
        for_s: f64,
    },
    /// Have an object broken altogether.
    Ruined(usize),
    /// Direct the traffic at a junction until so many cars have gone through.
    Direct {
        /// Latitude of its middle in degrees.
        latitude_deg: f64,
        /// Longitude of its middle in degrees.
        longitude_deg: f64,
        /// How many cars.
        cars: f64,
    },
    /// Have a team reach so many points.
    Score(f64),
    /// Have this team be ahead of every other.
    Leads(usize),
    /// Do so many of the tasks of the step, in any order; all of them for 0.
    Tasks(f64),
}

/// What there can be a picture of in a mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Subject {
    /// This of its sights.
    Sight(usize),
    /// This member of its cast.
    Member(usize),
    /// This of its objects.
    Object(usize),
}

/// One step of a scenario.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// What the player is told.
    pub text: String,
    /// When the step is done.
    pub goal: Goal,
    /// The script function that decides a [`Goal::Script`] step, or the
    /// item of a [`Goal::Have`] step; empty for every other goal.
    pub function: String,
    /// The name of the stage that begins here, if one does. A mission that
    /// goes wrong goes on from the last stage it came to.
    pub stage: Option<String>,
    /// What is said in a [`Goal::Talk`] step.
    pub talk: Option<Talk>,
    /// Other ways on from here than doing what the step asks.
    pub ways: Vec<Way>,
    /// Where it leads when it is done; `None` for the next step.
    pub next: Option<Next>,
    /// What is done to the world as it is done.
    pub effects: Vec<Effect>,
    /// What there is to do side by side in a [`Goal::Tasks`] step.
    pub tasks: Vec<Task>,
}

impl Step {
    /// A step that is done by its goal and leads to the next.
    pub fn new(text: String, goal: Goal, function: String) -> Self {
        Self {
            text,
            goal,
            function,
            stage: None,
            talk: None,
            ways: Vec::new(),
            next: None,
            effects: Vec::new(),
            tasks: Vec::new(),
        }
    }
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
    /// How high above the ground the player starts, in metres, falling;
    /// `None` to start on it.
    pub aloft_m: Option<f64>,
    /// About how high what the player stands on is, such as the deck of a
    /// pier, in metres above the ellipsoid; `None` for the ground.
    pub deck_m: Option<f64>,
}

/// A vehicle a scenario may put out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PropKind {
    /// A car.
    Car,
    /// A motorcycle.
    Motorcycle,
    /// A bicycle.
    Bicycle,
    /// A boat, which needs water deep enough to float in.
    Boat,
    /// An aeroplane.
    Aeroplane,
    /// A helicopter.
    Helicopter,
    /// A sailing dinghy, in the water.
    Dinghy,
    /// A jet ski, in the water.
    JetSki,
    /// A seaplane, on the water.
    Seaplane,
    /// A paddleboard, in the water.
    Paddleboard,
    /// A windsurfing board, in the water.
    Windsurfer,
    /// A dirt bike.
    DirtBike,
    /// A kayak, in the water.
    Kayak,
    /// A jet.
    Jet,
    /// A heavy helicopter.
    HeavyHelicopter,
}

impl PropKind {
    /// Every kind.
    pub const ALL: &'static [Self] = &[
        Self::Car,
        Self::Motorcycle,
        Self::Bicycle,
        Self::Boat,
        Self::Aeroplane,
        Self::Helicopter,
        Self::Dinghy,
        Self::JetSki,
        Self::Seaplane,
        Self::Paddleboard,
        Self::Windsurfer,
        Self::DirtBike,
        Self::Kayak,
        Self::Jet,
        Self::HeavyHelicopter,
    ];

    /// What it is called in words that players read.
    pub fn name(self) -> &'static str {
        match self {
            Self::JetSki => "jet ski",
            Self::DirtBike => "dirt bike",
            Self::HeavyHelicopter => "heavy helicopter",
            _ => self.word(),
        }
    }

    /// The kind's name as a scenario file writes it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Car => "car",
            Self::Motorcycle => "motorcycle",
            Self::Bicycle => "bicycle",
            Self::Boat => "boat",
            Self::Aeroplane => "aeroplane",
            Self::Helicopter => "helicopter",
            Self::Dinghy => "dinghy",
            Self::JetSki => "jet-ski",
            Self::Seaplane => "seaplane",
            Self::Paddleboard => "paddleboard",
            Self::Windsurfer => "windsurfer",
            Self::DirtBike => "dirt-bike",
            Self::Kayak => "kayak",
            Self::Jet => "jet",
            Self::HeavyHelicopter => "heavy-helicopter",
        }
    }

    /// The kind a scenario file's word names.
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.word() == word)
    }
}

/// A vehicle a scenario puts out, and where.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prop {
    /// What it is.
    pub kind: PropKind,
    /// Latitude in degrees.
    pub latitude_deg: f64,
    /// Longitude in degrees.
    pub longitude_deg: f64,
    /// The compass direction it points, in degrees clockwise from north.
    pub heading_deg: f64,
    /// About how high what it stands on is, such as the deck of a pier, in
    /// metres above the ellipsoid; `None` for the ground.
    pub deck_m: Option<f64>,
    /// Whether it is a boat that has taken in water and lies low. Nobody can
    /// take it.
    pub lies_low: bool,
    /// Whether it is a boat that is to be brought in: it goes along on a line behind the
    /// motorboat of a player who came up to it.
    pub is_towed: bool,
}

/// A scenario: where it starts, the rules it changes and its steps.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Scenario {
    /// A short name with no spaces, used to ask for the scenario.
    pub id: String,
    /// The name shown to the player.
    pub title: String,
    /// Who made it; empty when it does not say.
    pub author: String,
    /// Where the player starts, if the scenario says.
    pub start: Option<Start>,
    /// Rules laid over the world's rule set while the scenario runs.
    pub rules: RuleSet,
    /// The steps, in order. None means free play.
    pub steps: Vec<Step>,
    /// The source of the scenario's script; empty when it has none.
    pub script: String,
    /// How it is timed.
    pub timing: Timing,
    /// The best time of whoever made it, in seconds, if they have finished it.
    pub tried_s: Option<f64>,
    /// The vehicles it puts out.
    pub props: Vec<Prop>,
    /// Its cast, its things and its endings, if it is a mission.
    pub plot: Plot,
    /// What makes it a place to practise in, if it is one.
    pub practice: Option<Practice>,
}
