//! Reading, writing and looking over the goals that only a mission has.

use crate::parse::{number, positive};
use crate::plot_text::{count, member, thing};
use crate::{Goal, Plot, Scenario, Subject};
use std::str::SplitWhitespace;

/// The place among `all` of the one that goes by a word; `kind` is the line that puts one in.
fn placed<'a>(
    mut all: impl Iterator<Item = &'a str>,
    kind: &str,
    word: Option<&str>,
) -> Result<usize, String> {
    let word = word.ok_or("what it is about is missing")?;
    all.position(|id| id == word)
        .ok_or_else(|| format!("there is no `{kind} {word}` line before this"))
}

/// The place among the objects of the one that goes by a word.
pub(crate) fn object(plot: &Plot, word: Option<&str>) -> Result<usize, String> {
    placed(plot.objects.iter().map(|it| it.id.as_str()), "object", word)
}

/// What a picture is to be of: a sight, an object or somebody of the cast.
fn subject(plot: &Plot, word: Option<&str>) -> Result<Subject, String> {
    let sight = placed(plot.sights.iter().map(|it| it.id.as_str()), "sight", word);
    (sight.map(Subject::Sight)).or_else(|problem| {
        (object(plot, word).map(Subject::Object))
            .or_else(|_| member(plot, word).map(Subject::Member))
            .map_err(|_| problem)
    })
}

/// The goals that only a mission has, from the words after the first.
pub(crate) fn mission_goal(
    kind: &str,
    words: &mut SplitWhitespace<'_>,
    plot: &Plot,
) -> Result<Option<(Goal, String)>, String> {
    let mut item = String::new();
    let goal = match kind {
        "talk" => Goal::Talk(member(plot, words.next())?),
        "harm" => Goal::Harm(member(plot, words.next())?),
        "take" => Goal::Take(thing(plot, words.next())?),
        "arrive" => Goal::Arrive {
            member: member(plot, words.next())?,
            latitude_deg: number(words.next(), "the latitude in degrees")?,
            longitude_deg: number(words.next(), "the longitude in degrees")?,
            within_m: positive(words.next(), "the distance in metres")?,
        },
        "escort" => Goal::Escort {
            member: member(plot, words.next())?,
            latitude_deg: number(words.next(), "the latitude in degrees")?,
            longitude_deg: number(words.next(), "the longitude in degrees")?,
            within_m: positive(words.next(), "the distance in metres")?,
        },
        "disheartened" => Goal::Disheartened(member(plot, words.next())?),
        "near" => Goal::Near {
            member: member(plot, words.next())?,
            within_m: positive(words.next(), "the distance in metres")?,
            for_s: positive(words.next(), "the time in seconds")?,
        },
        "far" => Goal::Far {
            member: member(plot, words.next())?,
            beyond_m: positive(words.next(), "the distance in metres")?,
        },
        "have" => {
            words
                .next()
                .ok_or("the item is missing")?
                .clone_into(&mut item);
            Goal::Have(f64::from(count(words.next())?))
        }
        "seen" => Goal::Seen {
            member: member(plot, words.next())?,
            for_s: positive(words.next(), "the time in seconds")?,
        },
        "photo" => Goal::Photo(subject(plot, words.next())?),
        "repair" => Goal::Repair(object(plot, words.next())?),
        "defend" => Goal::Defend {
            object: object(plot, words.next())?,
            for_s: positive(words.next(), "the time in seconds")?,
        },
        "ruined" => Goal::Ruined(object(plot, words.next())?),
        "direct" => Goal::Direct {
            latitude_deg: number(words.next(), "the latitude in degrees")?,
            longitude_deg: number(words.next(), "the longitude in degrees")?,
            cars: positive(words.next(), "the number of cars")?,
        },
        "score" => Goal::Score(positive(words.next(), "the number of points")?),
        "leads" => {
            let teams = plot.teams.iter().map(|it| it.id.as_str());
            Goal::Leads(placed(teams, "team", words.next())?)
        }
        "tasks" => Goal::Tasks(match words.next() {
            None => 0.0,
            word => positive(word, "how many of the tasks")?.round(),
        }),
        _ => return Ok(None),
    };
    Ok(Some((goal, item)))
}

/// The words of a goal that only a mission has.
pub(crate) fn mission_goal_words(goal: Goal, item: &str, plot: &Plot) -> Option<String> {
    let who = |member: usize| plot.cast.get(member).map_or("", |it| &it.id);
    let what = |object: usize| plot.objects.get(object).map_or("", |it| &it.id);
    Some(match goal {
        Goal::Talk(member) => format!("talk {}", who(member)),
        Goal::Harm(member) => format!("harm {}", who(member)),
        Goal::Take(thing) => {
            let id = plot.things.get(thing).map_or("", |thing| &thing.id);
            format!("take {id}")
        }
        Goal::Arrive {
            member,
            latitude_deg,
            longitude_deg,
            within_m,
        } => format!(
            "arrive {} {latitude_deg} {longitude_deg} {within_m}",
            who(member)
        ),
        Goal::Escort {
            member,
            latitude_deg,
            longitude_deg,
            within_m,
        } => format!(
            "escort {} {latitude_deg} {longitude_deg} {within_m}",
            who(member)
        ),
        Goal::Disheartened(member) => format!("disheartened {}", who(member)),
        Goal::Near {
            member,
            within_m,
            for_s,
        } => format!("near {} {within_m} {for_s}", who(member)),
        Goal::Far { member, beyond_m } => format!("far {} {beyond_m}", who(member)),
        Goal::Have(count) => format!("have {item} {count}"),
        Goal::Seen { member, for_s } => format!("seen {} {for_s}", who(member)),
        Goal::Photo(subject) => format!(
            "photo {}",
            match subject {
                Subject::Sight(sight) => plot.sights.get(sight).map_or("", |it| &it.id),
                Subject::Member(member) => who(member),
                Subject::Object(object) => what(object),
            }
        ),
        Goal::Repair(object) => format!("repair {}", what(object)),
        Goal::Defend { object, for_s } => format!("defend {} {for_s}", what(object)),
        Goal::Ruined(object) => format!("ruined {}", what(object)),
        Goal::Direct {
            latitude_deg,
            longitude_deg,
            cars,
        } => format!("direct {latitude_deg} {longitude_deg} {cars}"),
        Goal::Score(points) => format!("score {points}"),
        Goal::Leads(team) => {
            let id = plot.teams.get(team).map_or("", |it| &it.id);
            format!("leads {id}")
        }
        Goal::Tasks(0.0) => "tasks".to_owned(),
        Goal::Tasks(count) => format!("tasks {count}"),
        _ => return None,
    })
}

impl Scenario {
    /// What something is called that there can be a picture of.
    pub fn name_of(&self, subject: Subject) -> Option<&str> {
        let plot = &self.plot;
        Some(match subject {
            Subject::Sight(sight) => &plot.sights.get(sight)?.name,
            Subject::Member(member) => &plot.cast.get(member)?.name,
            Subject::Object(object) => &plot.objects.get(object)?.name,
        })
    }

    /// What is wrong with the tasks and the teams of a mission, if anything.
    pub(crate) fn goals_problem(&self) -> Option<String> {
        for step in &self.steps {
            let text = &step.text;
            let Goal::Tasks(count) = step.goal else {
                if step.tasks.is_empty() {
                    continue;
                }
                return Some(format!(
                    "the step {text:?} has a `task` and is no `step tasks`"
                ));
            };
            if step.tasks.is_empty() || count > step.tasks.len() as f64 {
                return Some(format!(
                    "the step {text:?} has fewer tasks than it asks for"
                ));
            }
            if (step.tasks.iter()).any(|task| task.needs.iter().any(|need| !need.is_noted())) {
                return Some("a `task` needs only what was noted".to_owned());
            }
        }
        let has_tasks_within = |goal: &Goal| matches!(goal, Goal::Tasks(_));
        let others = (self.steps.iter())
            .flat_map(|step| step.ways.iter().map(|it| it.goal))
            .chain(self.plot.whens.iter().map(|it| it.goal));
        if others.into_iter().any(|goal| has_tasks_within(&goal)) {
            return Some("only a step can have tasks".to_owned());
        }
        let scores = self.goals().any(|(goal, _)| matches!(goal, Goal::Score(_)))
            || self
                .effects()
                .any(|it| matches!(it, crate::Effect::Score(_)));
        match self.plot.teams.len() {
            0 if scores => Some("nothing can be scored without a `team` line".to_owned()),
            1 => Some("a mission has no teams, or at least two".to_owned()),
            _ => None,
        }
    }
}
