//! Experiments: the same stretch of a town lived through many times over, with one thing or
//! several changed from one time to the next, and what was counted there as tables.
//!
//! An experiment is plain text, as a scenario is:
//!
//! ```text
//! experiment closed-street
//! title A street is shut
//! about What becomes of the traffic beside it.
//! start 10.0100 20.0100 90
//! hour 17.5
//! rule traffic.density 2
//! settles 120
//! lasts 600
//! every 60
//! runs 8
//! do closing shut 10.0102 20.0120 12 from -120
//! vary do closing off on
//! vary rule weather.fixed clear=0 rain=4
//! line street vehicles 10.0101 20.0120 10.0103 20.0120
//! area corner vehicles 10.0102 20.0110 30
//! ```
//!
//! Each way to combine what is varied is a *setting*, and each setting is lived through `runs`
//! times. A run differs from the next in who is about: its seed draws other people and other
//! drivers, by the rule [`ow_rules::ChanceRules`]. Run 3 of one setting has the seed of run 3 of
//! every other, so that two settings can be compared run by run, and the same experiment gives
//! the same tables each time.
//!
//! Lines and what follows them:
//!
//! - `experiment ID`, `title TEXT`, `about TEXT`, which may be there more than once.
//! - `start LATITUDE LONGITUDE HEADING`, in degrees, as in a scenario: where somebody stands and
//!   looks on. The town goes about its day only near whoever is there.
//! - `watch LATITUDE LONGITUDE`: another place round which it does.
//! - `date YEAR MONTH DAY` and `hour HOUR`, 0 to 24 by the sun: when it begins.
//! - `rule NAME VALUE`.
//! - `settles SECONDS`: how long the town is let go before anything is counted. Moments are
//!   told from the end of that.
//! - `lasts SECONDS`, `every SECONDS`: how long is counted, and how long each row of the table
//!   is.
//! - `runs NUMBER`, `seed NUMBER`.
//! - `do NAME shut LATITUDE LONGITUDE METRES from SECOND [until SECOND]`: shuts the streets that
//!   come that near a place to vehicles.
//! - `do NAME EVENT [SIZE] from SECOND`: something that happens, as in a mission: see
//!   [`crate::Happening`].
//! - `vary rule NAME VALUES`, `vary hour VALUES`, `vary do NAME off on`, or `off 5 6 7` for
//!   something that has a strength. A value may be given a
//!   name for the tables: `rain=4`.
//! - `line NAME WHAT LATITUDE LONGITUDE LATITUDE LONGITUDE [on HEIGHT]` counts `vehicles`,
//!   `bicycles` or `people` who cross a line, `on` so many metres above the ellipsoid where
//!   there is something above or below it.
//! - `area NAME WHAT LATITUDE LONGITUDE METRES [on HEIGHT]` says how many are round a place, how
//!   fast they go and how many stand.
//! - `trip NAME LINE LINE`: how long it takes from crossing one line to crossing another.
//! - `tally WHAT`: what the world itself counts, see [`Tally`].

mod record;
mod sums;
mod tables;
#[cfg(test)]
mod tests;
mod text;

pub use record::{Recorder, Row, Seen};
pub use sums::{Change, Summary, margin_95};
pub use tables::Results;
pub use text::ExperimentError;

use crate::{Happening, Start};
use ow_rules::RuleSet;

/// The most places besides the start that are watched.
pub const MAX_WATCHED: usize = 16;
/// The most times an experiment has the town lived through, all settings together.
pub const MAX_TRIALS: usize = 20_000;

/// What can be counted one by one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Counted {
    /// Whatever drives on the roads by an engine.
    Vehicles,
    /// People on bicycles.
    Bicycles,
    /// People on foot.
    People,
}

impl Counted {
    /// Every kind.
    pub const ALL: [Self; 3] = [Self::Vehicles, Self::Bicycles, Self::People];

    /// The kind as an experiment's file writes it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Vehicles => "vehicles",
            Self::Bicycles => "bicycles",
            Self::People => "people",
        }
    }
}

/// What the world keeps count of itself, from when it began.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tally {
    /// Vehicles that have gone across a junction.
    Junctions,
    /// People who have crossed a road.
    RoadsCrossed,
    /// Trees that have come down.
    TreesDown,
    /// Street lights that have come down.
    LightsDown,
    /// Poles that have come down.
    PolesDown,
    /// Benches, bins and other things along the streets that were knocked down.
    ThingsDown,
    /// Windows that have broken.
    WindowsBroken,
    /// Buildings that have fallen, or a wing of one.
    BuildingsDown,
    /// Vehicles that had stood before a traffic light and went on across its junction.
    QueuedThrough,
    /// For how long lights were green to lanes in which somebody had stood before them, in
    /// seconds of one lane.
    GreenToQueues,
    /// Drivers who came to where they were going.
    Arrived,
    /// Drivers who turned round in a street that was shut.
    TurnedBack,
}

impl Tally {
    /// Every kind.
    pub const ALL: [Self; 12] = [
        Self::Junctions,
        Self::RoadsCrossed,
        Self::TreesDown,
        Self::LightsDown,
        Self::PolesDown,
        Self::ThingsDown,
        Self::WindowsBroken,
        Self::BuildingsDown,
        Self::QueuedThrough,
        Self::GreenToQueues,
        Self::Arrived,
        Self::TurnedBack,
    ];

    /// The kind as an experiment's file and its tables write it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Junctions => "junctions_crossed",
            Self::RoadsCrossed => "roads_crossed",
            Self::TreesDown => "trees_down",
            Self::LightsDown => "lights_down",
            Self::PolesDown => "poles_down",
            Self::ThingsDown => "things_down",
            Self::WindowsBroken => "windows_broken",
            Self::BuildingsDown => "buildings_down",
            Self::QueuedThrough => "queued_through",
            Self::GreenToQueues => "green_to_queues_s",
            Self::Arrived => "arrived",
            Self::TurnedBack => "turned_back",
        }
    }

    fn about(self) -> &'static str {
        match self {
            Self::Junctions => "vehicles that went across a junction",
            Self::RoadsCrossed => "people who crossed a road",
            Self::TreesDown => "trees that came down",
            Self::LightsDown => "street lights that came down",
            Self::PolesDown => "poles that came down",
            Self::ThingsDown => "things along the streets that were knocked down",
            Self::WindowsBroken => "windows that broke",
            Self::BuildingsDown => "buildings, or wings of one, that fell",
            Self::QueuedThrough => {
                "vehicles that had stood before a traffic light and went on across its junction"
            }
            Self::GreenToQueues => {
                "seconds of green to lanes in which somebody had stood, all lanes added up"
            }
            Self::Arrived => "drivers who came to where they were going",
            Self::TurnedBack => "drivers who turned round in a street that was shut",
        }
    }
}

/// A place on the map: latitude and longitude in degrees.
pub type Place = (f64, f64);

/// What an experiment does to the town.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum What {
    /// Shuts the streets that come this near a place to vehicles.
    Shut {
        /// The place.
        at: Place,
        /// How near, in metres.
        within_m: f64,
    },
    /// Something happens.
    Happen(Happening),
}

/// Something an experiment does, and when, in seconds from when counting begins.
#[derive(Debug, Clone, PartialEq)]
pub struct Doing {
    /// What the experiment calls it.
    pub name: String,
    /// What is done.
    pub what: What,
    /// When it is done, or begins.
    pub from_s: f64,
    /// When it ends, if it does.
    pub until_s: Option<f64>,
}

impl Doing {
    /// How strong it is, and the least and the most that it can be, if it has a strength.
    fn sized(&self) -> Option<(f64, f64, f64)> {
        let What::Happen(happening) = self.what else {
            return None;
        };
        let (least, most, _) = happening.sizes();
        happening.size().map(|size| (size, least, most))
    }

    /// The same of another strength, if it has one.
    fn of_size(mut self, size: f64) -> Self {
        if let What::Happen(happening) = &mut self.what {
            *happening = happening.of_size(size);
        }
        self
    }
}

/// What is changed from one setting to another.
#[derive(Debug, Clone, PartialEq)]
pub enum Knob {
    /// A rule of the world, by its name.
    Rule(String),
    /// The hour it begins at.
    Hour,
    /// Whether one of the doings is done, and how strong it is: 0 is not at all, and 1 as it is
    /// written where it has no strength.
    Doing(usize),
}

/// One thing that is changed, and the values it is given.
#[derive(Debug, Clone, PartialEq)]
pub struct Varied {
    /// What is changed.
    pub knob: Knob,
    /// What it is called in the tables.
    pub name: String,
    /// What each value is called there, and the value.
    pub values: Vec<(String, f64)>,
}

/// How what was counted in the rows of a run comes to one number for the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comes {
    /// It is added up and told for an hour.
    PerHour,
    /// It is added up.
    InAll,
    /// It is the mean over the rows.
    Mean,
    /// It is the mean over the rows, each counting for as much as the column of this number has
    /// in it.
    MeanBy(usize),
}

/// A column of the table.
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    /// Its name: small letters, digits and underscores.
    pub name: String,
    /// The unit of what is in each row.
    pub unit: &'static str,
    /// What it is, in words.
    pub about: String,
    /// How it comes to one number for a run.
    pub comes: Comes,
}

/// What is looked at to measure something.
#[derive(Debug, Clone, PartialEq)]
pub enum Look {
    /// Who crosses a line between two places.
    Line {
        /// Who is counted.
        counted: Counted,
        /// Where it begins and ends.
        between: (Place, Place),
        /// The height it is at, in metres above the ellipsoid, if that matters.
        height_m: Option<f64>,
    },
    /// Who is round a place.
    Area {
        /// Who is counted.
        counted: Counted,
        /// Its middle.
        at: Place,
        /// How far it goes from there, in metres.
        within_m: f64,
        /// The height it is at, in metres above the ellipsoid, if that matters.
        height_m: Option<f64>,
    },
    /// How long it takes from one line to another, each by its number among the gauges.
    Trip(usize, usize),
    /// What the world counts itself.
    Tally(Tally),
}

/// One thing that is measured.
#[derive(Debug, Clone, PartialEq)]
pub struct Gauge {
    /// What the experiment calls it.
    pub name: String,
    /// What is looked at.
    pub look: Look,
}

impl Gauge {
    /// The columns it fills.
    fn columns(&self, first: usize) -> Vec<Column> {
        let name = &self.name;
        let column = |end: &str, unit, about: String, comes| Column {
            name: format!("{name}{end}"),
            unit,
            about,
            comes,
        };
        match &self.look {
            Look::Line { counted, .. } => {
                let who = counted.word();
                let over = |end, from, to| {
                    let about = format!(
                        "{who} that crossed the line {name} from its {from} to its {to}, seen \
                         from its first place towards its second"
                    );
                    column(end, "count", about, Comes::PerHour)
                };
                vec![
                    over("_right", "left", "right"),
                    over("_left", "right", "left"),
                ]
            }
            Look::Area {
                counted, within_m, ..
            } => {
                let who = counted.word();
                let there = format!("within {within_m} m of {name}");
                vec![
                    column(
                        "_there",
                        "count",
                        format!("{who} {there}, on average"),
                        Comes::Mean,
                    ),
                    column(
                        "_m_s",
                        "m/s",
                        format!("how fast {who} {there} went, those who stood among them"),
                        Comes::MeanBy(first),
                    ),
                    column(
                        "_standing",
                        "count",
                        format!("{who} {there} who stood still, on average"),
                        Comes::Mean,
                    ),
                ]
            }
            Look::Trip(..) => vec![
                column(
                    "_done",
                    "count",
                    format!("how many came to the end of {name}"),
                    Comes::PerHour,
                ),
                column(
                    "_s",
                    "s",
                    format!("how long {name} took them"),
                    Comes::MeanBy(first),
                ),
            ],
            Look::Tally(tally) => vec![column("", "count", tally.about().to_owned(), Comes::InAll)],
        }
    }
}

/// An experiment.
#[derive(Debug, Clone, PartialEq)]
pub struct Experiment {
    /// A short name with no spaces.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// What it is about, a line at a time.
    pub about: Vec<String>,
    /// Where somebody stands and looks on.
    pub start: Start,
    /// The other places round which the town goes about its day.
    pub watched: Vec<Place>,
    /// The day it begins on: year, month and day.
    pub date: Option<(i32, u32, u32)>,
    /// The hour of the day it begins at, by the sun.
    pub hour: Option<f64>,
    /// Rules laid over those of the world.
    pub rules: RuleSet,
    /// How long the town is let go before anything is counted, in seconds.
    pub settles_s: f64,
    /// How long is counted, in seconds.
    pub lasts_s: f64,
    /// How long each row of the table is, in seconds.
    pub every_s: f64,
    /// How many times each setting is lived through.
    pub runs: u32,
    /// The seed of the first run.
    pub seed: u32,
    /// What it does to the town.
    pub doings: Vec<Doing>,
    /// What it changes.
    pub varied: Vec<Varied>,
    /// What it measures.
    pub gauges: Vec<Gauge>,
}

/// One time that the town is lived through.
#[derive(Debug, Clone, PartialEq)]
pub struct Trial {
    /// Which setting it is, counted from 0.
    pub setting: usize,
    /// Which run of that setting it is, counted from 0.
    pub run: u32,
    /// The seed of who is about.
    pub seed: u32,
    /// The hour it begins at, if the experiment says.
    pub hour: Option<f64>,
    /// The rules laid over those of the world.
    pub rules: RuleSet,
    /// What is done to the town.
    pub doings: Vec<Doing>,
}

impl Experiment {
    /// The columns of what is measured, in their order.
    pub fn columns(&self) -> Vec<Column> {
        let mut columns = Vec::new();
        for gauge in &self.gauges {
            columns.extend(gauge.columns(columns.len()));
        }
        columns
    }

    /// How many rows a run has.
    pub fn rows(&self) -> usize {
        (self.lasts_s / self.every_s).round() as usize
    }

    /// How many settings there are.
    pub fn settings(&self) -> usize {
        self.varied
            .iter()
            .fold(1, |all, varied| all.saturating_mul(varied.values.len()))
    }

    /// Which value each of the things that are varied has in a setting. The last of them
    /// changes the fastest.
    pub fn values_in(&self, setting: usize) -> Vec<&(String, f64)> {
        let mut left = setting;
        let mut values: Vec<&(String, f64)> = self
            .varied
            .iter()
            .rev()
            .filter_map(|varied| {
                let many = varied.values.len().max(1);
                let value = varied.values.get(left % many);
                left /= many;
                value
            })
            .collect();
        values.reverse();
        values
    }

    /// Every time the town is lived through: the runs of the first setting, then those of the
    /// next.
    pub fn trials(&self) -> Vec<Trial> {
        let settings = 0..self.settings();
        settings
            .flat_map(|setting| (0..self.runs).map(move |run| self.trial(setting, run)))
            .collect()
    }

    fn trial(&self, setting: usize, run: u32) -> Trial {
        let mut trial = Trial {
            setting,
            run,
            seed: self.seed.saturating_add(run),
            hour: self.hour,
            rules: self.rules.clone(),
            doings: Vec::new(),
        };
        let mut strengths: Vec<Option<f64>> = vec![None; self.doings.len()];
        for (varied, (_, value)) in self.varied.iter().zip(self.values_in(setting)) {
            match &varied.knob {
                // A value that was read is a number.
                Knob::Rule(name) => drop(trial.rules.set(name, *value)),
                Knob::Hour => trial.hour = Some(*value),
                Knob::Doing(number) => {
                    if let Some(strength) = strengths.get_mut(*number) {
                        *strength = Some(*value);
                    }
                }
            }
        }
        let doings = self.doings.iter().cloned().zip(strengths);
        trial.doings = doings
            .filter(|(_, strength)| strength.is_none_or(|strength| strength > 0.0))
            .map(|(doing, strength)| match strength {
                Some(strength) => doing.of_size(strength),
                None => doing,
            })
            .collect();
        trial
    }
}
